"""The data contract's tables, column by column, as typed specifications.

Source: docs/program/hypotheses/one-model/DATA-CONTRACT.md v0.3 (2 Dec 2026), sections 3 to 9. The column names and
their order are the contract's, letter for letter. Where the contract states a format it is enforced: times UTC with
microseconds (section 3), commit and blob ids 40-character hex, paths POSIX and relative, people as codes `p0001`,
`repo_id` as `gh-<n>` or `local-<name>`, `question_id` as `<repo_id>/<tier>/<n>`, `unit_id` as `pr-<n>` or `c-<sha12>`,
and every value set the contract lists. What the contract leaves unstated (a value's null-ability, the JSON form of a
struct, the type of `stratum`) is a reading written beside the column and listed in the unit's notes; Player 1's
fixture is the test of it (spec M15 point 2).

No silent fallback: a missing column, an extra column, a wrong type or a value outside its set raises ContractError.
"""
from __future__ import annotations

import dataclasses
import datetime as dt
import math
import re
from typing import Any

import pyarrow as pa

UTC = dt.timezone.utc


class ContractError(ValueError):
    """A value, a column or a table does not meet the data contract."""


# ---------------------------------------------------------------------------------------------------------------------
# Column kinds. Each one checks a value as read from JSON ("json") or from Arrow/Parquet ("arrow"), returns the typed
# value, gives its Arrow type, and turns a typed value back into its JSON form.


class Kind:
    nullable = False

    def check(self, v: Any, src: str, where: str) -> Any:  # pragma: no cover - abstract
        raise NotImplementedError

    def arrow(self) -> pa.DataType:  # pragma: no cover - abstract
        raise NotImplementedError

    def to_json(self, v: Any) -> Any:
        return v


def _fail(where: str, msg: str, v: Any) -> ContractError:
    return ContractError(f"{where}: {msg} (got {v!r:.120})")


class Str(Kind):
    def __init__(self, pattern: str | None = None, nonempty: bool = False):
        self.rx = re.compile(pattern) if pattern else None
        self.nonempty = nonempty

    def check(self, v, src, where):
        if not isinstance(v, str):
            raise _fail(where, "not a string", v)
        if self.nonempty and v == "":
            raise _fail(where, "empty string", v)
        if self.rx is not None and not self.rx.fullmatch(v):
            raise _fail(where, f"does not match {self.rx.pattern}", v)
        return v

    def arrow(self):
        return pa.string()


class Path(Str):
    """A POSIX path relative to the repository root (contract section 3)."""

    def check(self, v, src, where):
        v = super().check(v, src, where)
        parts = v.split("/")
        if v == "" or v.startswith("/") or "\\" in v or any(p in ("", ".", "..") for p in parts):
            raise _fail(where, "not a relative POSIX path", v)
        return v


class Int(Kind):
    def __init__(self, minimum: int | None = None):
        self.minimum = minimum

    def check(self, v, src, where):
        if isinstance(v, bool) or not isinstance(v, int):
            raise _fail(where, "not an integer", v)
        if self.minimum is not None and v < self.minimum:
            raise _fail(where, f"below {self.minimum}", v)
        return v

    def arrow(self):
        return pa.int64()


class Float(Kind):
    """A finite number; `prob` restricts it to (0, 1], the range of an inclusion probability."""

    def __init__(self, prob: bool = False, minimum: float | None = None):
        self.prob = prob
        self.minimum = minimum

    def check(self, v, src, where):
        if isinstance(v, bool) or not isinstance(v, (int, float)):
            raise _fail(where, "not a number", v)
        v = float(v)
        if not math.isfinite(v):
            raise _fail(where, "not finite", v)
        if self.prob and not (0.0 < v <= 1.0):
            raise _fail(where, "a probability must lie in (0, 1]", v)
        if self.minimum is not None and v < self.minimum:
            raise _fail(where, f"below {self.minimum}", v)
        return v

    def arrow(self):
        return pa.float64()


class Bool(Kind):
    def check(self, v, src, where):
        if not isinstance(v, bool):
            raise _fail(where, "not a boolean", v)
        return v

    def arrow(self):
        return pa.bool_()


class Sha(Str):
    def __init__(self):
        super().__init__(r"[0-9a-f]{40}")


TIME_JSON = "%Y-%m-%dT%H:%M:%S.%fZ"  # UTC, six digits of microseconds, a literal Z


class Time(Kind):
    """A moment in UTC to the microsecond. JSON: `YYYY-MM-DDTHH:MM:SS.ffffffZ`. Arrow: timestamp[us, tz=UTC]."""

    def check(self, v, src, where):
        if src == "json":
            if not isinstance(v, str):
                raise _fail(where, "a time must be a string in JSON", v)
            try:
                t = dt.datetime.strptime(v, TIME_JSON)
            except ValueError:
                raise _fail(where, f"not a UTC time of the form {TIME_JSON}", v) from None
            return t.replace(tzinfo=UTC)
        if not isinstance(v, dt.datetime):
            raise _fail(where, "not a datetime", v)
        if v.tzinfo is None or v.utcoffset() != dt.timedelta(0):
            raise _fail(where, "a time must carry the UTC zone", v)
        return v.replace(tzinfo=UTC)

    def arrow(self):
        return pa.timestamp("us", tz="UTC")

    def to_json(self, v):
        return v.astimezone(UTC).strftime(TIME_JSON)


class Date(Kind):
    """A calendar day (`meta.json` dates). JSON: `YYYY-MM-DD`."""

    def check(self, v, src, where):
        if isinstance(v, dt.datetime):
            raise _fail(where, "a date, not a time", v)
        if isinstance(v, dt.date):
            return v
        if not isinstance(v, str) or not re.fullmatch(r"\d{4}-\d{2}-\d{2}", v):
            raise _fail(where, "not a date of the form YYYY-MM-DD", v)
        try:
            return dt.date.fromisoformat(v)
        except ValueError:
            raise _fail(where, "not a calendar date", v) from None

    def arrow(self):
        return pa.date32()

    def to_json(self, v):
        return v.isoformat()


class Enum(Kind):
    def __init__(self, *values: str):
        self.values = tuple(values)

    def check(self, v, src, where):
        if not isinstance(v, str) or v not in self.values:
            raise _fail(where, f"not one of {self.values}", v)
        return v

    def arrow(self):
        return pa.string()


class Nullable(Kind):
    nullable = True

    def __init__(self, inner: Kind):
        self.inner = inner

    def check(self, v, src, where):
        return None if v is None else self.inner.check(v, src, where)

    def arrow(self):
        return self.inner.arrow()

    def to_json(self, v):
        return None if v is None else self.inner.to_json(v)


class ListOf(Kind):
    """A list; read as a tuple so that rows compare and hash."""

    def __init__(self, inner: Kind, nonempty: bool = False):
        self.inner = inner
        self.nonempty = nonempty

    def check(self, v, src, where):
        if not isinstance(v, (list, tuple)):
            raise _fail(where, "not a list", v)
        if self.nonempty and len(v) == 0:
            raise _fail(where, "empty list", v)
        return tuple(self.inner.check(x, src, f"{where}[{i}]") for i, x in enumerate(v))

    def arrow(self):
        return pa.list_(self.inner.arrow())

    def to_json(self, v):
        return [self.inner.to_json(x) for x in v]


class Struct(Kind):
    """A record inside a cell: in JSON an object with exactly these keys; read as a frozen dataclass."""

    def __init__(self, name: str, fields: list[tuple[str, Kind]]):
        self.fields = fields
        self.cls = dataclasses.make_dataclass(name, [f for f, _ in fields], frozen=True)

    def check(self, v, src, where):
        if dataclasses.is_dataclass(v) and isinstance(v, self.cls):
            v = dataclasses.asdict(v)
        if not isinstance(v, dict):
            raise _fail(where, "not an object", v)
        want = [f for f, _ in self.fields]
        if set(v) != set(want):
            raise _fail(where, f"keys must be exactly {want}", sorted(v))
        return self.cls(**{f: k.check(v[f], src, f"{where}.{f}") for f, k in self.fields})

    def arrow(self):
        return pa.struct([pa.field(f, k.arrow(), nullable=k.nullable) for f, k in self.fields])

    def to_json(self, v):
        return {f: k.to_json(getattr(v, f)) for f, k in self.fields}


# ---------------------------------------------------------------------------------------------------------------------
# Shared formats (contract section 3).

REPO_ID = r"(gh-[0-9]+|local-[A-Za-z0-9._-]+)"
TIERS = ("C1", "C2", "I1", "I2", "I3", "E1", "E2", "E3", "E4", "E5")
PERSON = Str(r"p[0-9]{4,}")
MERGE_METHODS = ("merge", "squash", "rebase", "direct")
INCIDENTAL = ("none", "lockfile", "generated", "vendored", "format_only", "binary", "bot_edit", "bulk_rename")
LINK_KINDS = ("closing_keyword_pr", "closing_keyword_commit", "timeline_closed", "cross_ref", "manual")
GROUPS = ("train", "valid", "merge_fit", "calib", "test")
QUESTION_FLAGS = ("is_bot", "is_bulk", "time_suspect", "text_edited_later", "several_fixes", "trace_present")

HUNK = Struct("Hunk", [("old_start", Int(0)), ("old_len", Int(0)), ("new_start", Int(0)), ("new_len", Int(0))])
FRAME = Struct("Frame", [("raw_path", Str()), ("path", Nullable(Path())), ("line", Nullable(Int(0))),
                         ("func", Nullable(Str())), ("in_repo", Bool())])
FLAGS = Struct("Flags", [(f, Bool()) for f in QUESTION_FLAGS])

# ---------------------------------------------------------------------------------------------------------------------
# The tables: (column, kind) in the contract's order.

TABLES: dict[str, list[tuple[str, Kind]]] = {
    # section 5
    "repos": [
        ("repo_id", Str(REPO_ID)), ("full_name", Str(nonempty=True)),
        ("host_id", Nullable(Int(0))),            # null for a repository with no host (`local-<name>`)
        ("cluster_id", Str(nonempty=True)),
        ("stratum", Str(nonempty=True)),          # the draw's stratum, read as a label
        ("p_incl", Float(prob=True)), ("group", Enum(*GROUPS)),
        ("depth", Enum("git", "host", "rerun")), ("p_depth", Float(prob=True)),
        ("default_branch", Str(nonempty=True)), ("head_commit", Sha()),
        ("created_at", Nullable(Time())),         # null when the repository has no host to state it
        ("cloned_at", Time()), ("has_host", Bool()), ("licence", Str(nonempty=True)),
        ("main_language", Str(nonempty=True)), ("n_commits_mainline", Int(0)), ("n_files_head", Int(0)),
        ("archived", Bool()),
    ],
    "mainline": [
        ("idx", Int(0)), ("sha", Sha()), ("author_time", Time()), ("committer_time", Time()), ("landed_at", Time()),
        ("landed_src", Enum("push", "committer")), ("time_suspect", Bool()),
    ],
    "units": [
        ("unit_id", Str(r"(pr-[0-9]+|c-[0-9a-f]{12})")), ("kind", Enum("pr", "commit")),
        ("commits", ListOf(Sha(), nonempty=True)), ("first_commit", Sha()), ("landed_commit", Sha()),
        ("merge_method", Enum(*MERGE_METHODS)),
        ("opened_at", Nullable(Time())),          # null for a lone commit (no PR was opened)
        ("landed_at", Time()), ("author_code", PERSON), ("is_bot", Bool()),
        ("n_files", Int(0)), ("lines_added", Int(0)), ("lines_removed", Int(0)), ("is_bulk", Bool()),
    ],
    # section 6
    "questions": [
        ("question_id", Str(REPO_ID + r"/(" + "|".join(TIERS) + r")/[0-9]+")),
        ("kind", Enum("change", "issue", "error")), ("tier", Enum(*TIERS)),
        ("asked_at", Nullable(Time())),           # null only for E4 (the tier table leaves it blank)
        ("base_commit", Sha()), ("patch", Str()), ("text", Str()), ("unit_id", Str(nonempty=True)),
        ("n_in_unit", Int(1)), ("source", Str()), ("flags", FLAGS),
    ],
    # section 7
    "answers": [
        ("question_id", Str(nonempty=True)), ("path", Path()),
        ("old_path", Nullable(Path())),           # set exactly when change is R
        ("change", Enum("M", "A", "D", "R")), ("label_base", Sha()), ("hunks", ListOf(HUNK)),
        ("lines_added", Int(0)), ("lines_removed", Int(0)), ("is_test", Bool()), ("incidental", Enum(*INCIDENTAL)),
    ],
    # section 8
    "issues": [
        ("number", Int(1)), ("created_at", Time()), ("closed_at", Nullable(Time())), ("state", Str(nonempty=True)),
        ("author_code", PERSON), ("is_bot", Bool()), ("title_v0", Str()), ("body_v0", Str()),
        ("labels", ListOf(Str())), ("n_versions", Int(1)),
    ],
    "issue_versions": [
        ("number", Int(1)), ("version", Int(0)), ("edited_at", Time()), ("title", Str()), ("body", Str()),
    ],
    "pulls": [
        ("number", Int(1)), ("opened_at", Time()), ("merged_at", Nullable(Time())), ("closed_at", Nullable(Time())),
        ("base_ref", Str(nonempty=True)), ("base_sha_at_open", Sha()), ("head_sha", Sha()),
        ("merge_commit", Nullable(Sha())), ("merge_method", Nullable(Enum(*MERGE_METHODS))), ("author_code", PERSON),
        ("title_v0", Str()), ("body_v0", Str()), ("n_commits", Int(1)),
    ],
    "pull_commits": [("number", Int(1)), ("idx", Int(0)), ("sha", Sha())],
    "links": [
        ("from_kind", Str(nonempty=True)), ("from_id", Str(nonempty=True)), ("to_kind", Str(nonempty=True)),
        ("to_id", Str(nonempty=True)), ("kind", Enum(*LINK_KINDS)), ("visible_at", Time()), ("source", Str()),
    ],
    "ci_runs": [
        ("pr", Int(1)), ("head_sha", Sha()), ("check", Str(nonempty=True)), ("conclusion", Str(nonempty=True)),
        ("started_at", Time()), ("ended_at", Time()),
        ("log_ref", Nullable(Str())),             # null when no log was kept
        ("log_kept", Bool()),
    ],
    "errors": [
        ("error_id", Str(nonempty=True)), ("tier", Enum(*TIERS)), ("text", Str()), ("source", Str()),
        ("frames", ListOf(FRAME)),
    ],
}

# meta.json (contract sections 3 and 9). The contract names three keys; it also says meta.json holds the draw design
# and the schema version, and the specification puts the rename option and the draw's first-phase figures there
# (M15 points 1 and 3), without names. Those are kept as given, untyped, under `other`.
META: list[tuple[str, Kind]] = [("train_until", Date()), ("gap_days", Float(minimum=0.0)), ("test_from", Date())]

# Row rules the contract states in words.


def _rule_answers(r) -> None:
    if (r.change == "R") != (r.old_path is not None):
        raise ContractError(f"answers {r.question_id} {r.path}: old_path is set exactly for a rename (change R)")


def _rule_questions(r) -> None:
    if r.asked_at is None and r.tier != "E4":
        raise ContractError(f"questions {r.question_id}: asked_at is blank only for tier E4")
    if not r.question_id.split("/")[1] == r.tier:
        raise ContractError(f"questions {r.question_id}: the id's tier is not the row's tier {r.tier}")


def _rule_units(r) -> None:
    if r.first_commit != r.commits[0]:
        raise ContractError(f"units {r.unit_id}: first_commit is not the first of commits")
    if (r.kind == "pr") != r.unit_id.startswith("pr-"):
        raise ContractError(f"units {r.unit_id}: the id does not match kind {r.kind}")


ROW_RULES = {"answers": _rule_answers, "questions": _rule_questions, "units": _rule_units}

ROW_CLASSES = {name: dataclasses.make_dataclass(name.title().replace("_", "") + "Row", [c for c, _ in cols],
                                                frozen=True)
               for name, cols in TABLES.items()}


def arrow_schema(table: str) -> pa.Schema:
    return pa.schema([pa.field(c, k.arrow(), nullable=k.nullable) for c, k in TABLES[table]])
