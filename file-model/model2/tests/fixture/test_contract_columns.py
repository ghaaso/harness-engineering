"""Every contract column is read back by the typed readers (row mb-FIX; DC sections 3 to 9; spec M15 point 2).

The break each test catches: a column dropped, renamed or reordered against the contract; a value of a column not
read (or read as another type) from the JSON fixture or from Parquet; a malformed value let through silently.
Property tests after the method of Trail of Bits' property-based-testing skill (CC-BY-SA-4.0), with Hypothesis.
"""
import dataclasses
import datetime as dt
import json

import pyarrow as pa
import pyarrow.parquet as pq
import pytest
from hypothesis import HealthCheck, given, settings
from hypothesis import strategies as st

from filefind.contract import schema as S
from filefind.contract.readers import (fixture_to_json, read_json_fixture, read_meta, read_parquet, read_row,
                                       row_to_json, write_parquet)
from filefind.contract.schema import ContractError

UTC = dt.timezone.utc

# Copied by hand from DATA-CONTRACT.md v0.3, in its order (section 5: repos, mainline, units; 6: questions;
# 7: answers; 8: the host records).
CONTRACT = {
    "repos": ["repo_id", "full_name", "host_id", "cluster_id", "stratum", "p_incl", "group", "depth", "p_depth",
              "default_branch", "head_commit", "created_at", "cloned_at", "has_host", "licence", "main_language",
              "n_commits_mainline", "n_files_head", "archived"],
    "mainline": ["idx", "sha", "author_time", "committer_time", "landed_at", "landed_src", "time_suspect"],
    "units": ["unit_id", "kind", "commits", "first_commit", "landed_commit", "merge_method", "opened_at", "landed_at",
              "author_code", "is_bot", "n_files", "lines_added", "lines_removed", "is_bulk"],
    "questions": ["question_id", "kind", "tier", "asked_at", "base_commit", "patch", "text", "unit_id", "n_in_unit",
                  "source", "flags"],
    "answers": ["question_id", "path", "old_path", "change", "label_base", "hunks", "lines_added", "lines_removed",
                "is_test", "incidental"],
    "issues": ["number", "created_at", "closed_at", "state", "author_code", "is_bot", "title_v0", "body_v0", "labels",
               "n_versions"],
    "issue_versions": ["number", "version", "edited_at", "title", "body"],
    "pulls": ["number", "opened_at", "merged_at", "closed_at", "base_ref", "base_sha_at_open", "head_sha",
              "merge_commit", "merge_method", "author_code", "title_v0", "body_v0", "n_commits"],
    "pull_commits": ["number", "idx", "sha"],
    "links": ["from_kind", "from_id", "to_kind", "to_id", "kind", "visible_at", "source"],
    "ci_runs": ["pr", "head_sha", "check", "conclusion", "started_at", "ended_at", "log_ref", "log_kept"],
    "errors": ["error_id", "tier", "text", "source", "frames"],
}
HUNK_KEYS = ["old_start", "old_len", "new_start", "new_len"]
FRAME_KEYS = ["raw_path", "path", "line", "func", "in_repo"]
FLAG_KEYS = ["is_bot", "is_bulk", "time_suspect", "text_edited_later", "several_fixes", "trace_present"]
# rows the stand-in holds per table, counted by hand from standin_history
ROWS = {"repos": 1, "mainline": 13, "units": 12, "questions": 8, "answers": 15, "issues": 2, "issue_versions": 3,
        "pulls": 5, "pull_commits": 9, "links": 3, "ci_runs": 2, "errors": 2}


def test_the_readers_have_exactly_the_contracts_columns():
    assert {t: [c for c, _ in cols] for t, cols in S.TABLES.items()} == CONTRACT
    assert [f for f, _ in S.HUNK.fields] == HUNK_KEYS
    assert [f for f, _ in S.FRAME.fields] == FRAME_KEYS
    assert [f for f, _ in S.FLAGS.fields] == FLAG_KEYS
    assert [k for k, _ in S.META] == ["train_until", "gap_days", "test_from"]


def test_every_column_of_the_standin_is_read_back_typed(standin):
    fx = read_json_fixture(standin.json_path)
    raw = json.loads(standin.json_path.read_text(encoding="utf-8"))
    assert {t: len(rows) for t, rows in fx.tables.items()} == ROWS
    for table, cols in CONTRACT.items():
        for col in cols:
            values = [getattr(r, col) for r in fx.tables[table]]
            assert any(v is not None for v in values), f"{table}.{col} has no value in the stand-in"
            for r_raw, v in zip(raw["tables"][table], values):
                assert r_raw[col] is None or v is not None, f"{table}.{col}"
    # one value per kind, worked by hand from standin_history
    (repo,) = fx.tables["repos"]
    assert repo.repo_id == "gh-0" and repo.p_incl == 0.125 and repo.p_depth == 0.5 and repo.host_id == 0
    assert repo.stratum == "s-small-young" and repo.group == "train" and repo.n_files_head == 63
    assert repo.n_commits_mainline == 13
    assert repo.cloned_at == dt.datetime(2025, 8, 15, tzinfo=UTC)
    q = {r.question_id: r for r in fx.tables["questions"]}["gh-0/I1/1"]
    assert q.asked_at == dt.datetime(2025, 3, 20, 12, 0, tzinfo=UTC)
    assert q.flags.text_edited_later is True and q.flags.trace_present is False
    a = [r for r in fx.tables["answers"] if r.question_id == "gh-0/I1/1" and r.path == "calc/core.py"][0]
    assert a.hunks == (S.HUNK.cls(4, 1, 4, 1), S.HUNK.cls(7, 0, 8, 1))
    e = {r.error_id: r for r in fx.tables["errors"]}["e-1"]
    assert e.frames[0].path is None and e.frames[0].in_repo is False and e.frames[1].line == 9
    assert fx.meta.gap_days == 14.0 and fx.meta.test_from == dt.date(2025, 6, 11)
    assert dict(fx.meta.other) == {"schema_version": '"0.3"'}


def test_json_text_is_canonical(standin):
    fx = read_json_fixture(standin.json_path)
    assert fixture_to_json(fx) == standin.json_path.read_text(encoding="utf-8")


def test_parquet_round_trip_of_every_table(standin, tmp_path):
    # the corpus's form: the same rows written to Parquet and read back by the same reader are equal
    fx = read_json_fixture(standin.json_path)
    for table, rows in fx.tables.items():
        path = tmp_path / f"{table}.parquet"
        write_parquet(table, rows, path)
        assert read_parquet(table, path) == rows, table
        assert pq.read_table(path).schema.names == CONTRACT[table]
    sch = pq.read_table(tmp_path / "mainline.parquet").schema
    assert sch.field("landed_at").type == pa.timestamp("us", tz="UTC")


# --- malformed input raises (hand-made rows) -------------------------------------------------------------------------

def _pull_commit(**kw):
    row = {"number": 1, "idx": 0, "sha": "a" * 40}
    row.update(kw)
    return row


def _answer(**kw):
    row = {"question_id": "gh-0/C2/1", "path": "calc/core.py", "old_path": None, "change": "M", "label_base": "b" * 40,
           "hunks": [{"old_start": 1, "old_len": 1, "new_start": 1, "new_len": 1}], "lines_added": 1,
           "lines_removed": 1, "is_test": False, "incidental": "none"}
    row.update(kw)
    return row


def test_a_good_hand_row_reads():
    r = read_row("answers", _answer(), "json")
    assert r.hunks[0].old_start == 1 and r.path == "calc/core.py"


@pytest.mark.parametrize("table,row", [
    ("pull_commits", {"number": 1, "idx": 0}),                                    # column missing
    ("pull_commits", _pull_commit(extra=1)),                                      # column not in the contract
    ("pull_commits", _pull_commit(sha="A" * 40)),                                 # id not lower-case hex
    ("pull_commits", _pull_commit(sha="a" * 39)),                                 # id short
    ("pull_commits", _pull_commit(idx=True)),                                     # a bool is not an integer
    ("pull_commits", _pull_commit(idx="0")),                                      # a string is not an integer
    ("pull_commits", _pull_commit(number=0)),                                     # PR numbers start at 1
    ("answers", _answer(path="../etc/passwd")),                                   # not a relative POSIX path
    ("answers", _answer(path="/calc/core.py")),
    ("answers", _answer(path="calc\\core.py")),
    ("answers", _answer(change="X")),                                             # outside the contract's set
    ("answers", _answer(old_path="calc/old.py")),                                 # old_path without a rename
    ("answers", _answer(change="R")),                                             # a rename without old_path
    ("answers", _answer(hunks=[{"old_start": 1, "old_len": 1, "new_start": 1}])),  # hunk key missing
    ("answers", _answer(incidental=None)),                                        # not null-able
    ("issue_versions", {"number": 1, "version": 0, "edited_at": "2025-03-03T09:00:00Z", "title": "", "body": ""}),
    ("issue_versions", {"number": 1, "version": 0, "edited_at": "2025-03-03T09:00:00.000000+05:00", "title": "",
                        "body": ""}),
    ("issue_versions", {"number": 1, "version": 0, "edited_at": 1740992400, "title": "", "body": ""}),
])
def test_malformed_rows_raise(table, row):
    with pytest.raises(ContractError):
        read_row(table, row, "json")


def test_a_naive_or_shifted_time_from_arrow_raises():
    row = {"number": 1, "version": 0, "edited_at": dt.datetime(2025, 3, 3, 9), "title": "", "body": ""}
    with pytest.raises(ContractError):
        read_row("issue_versions", row, "arrow")
    row["edited_at"] = dt.datetime(2025, 3, 3, 9, tzinfo=dt.timezone(dt.timedelta(hours=5)))
    with pytest.raises(ContractError):
        read_row("issue_versions", row, "arrow")


def test_question_rules_raise():
    q = {"question_id": "gh-0/I1/1", "kind": "issue", "tier": "I1", "asked_at": None, "base_commit": "c" * 40,
         "patch": "", "text": "t", "unit_id": "pr-4", "n_in_unit": 1, "source": "issue-3",
         "flags": {f: False for f in FLAG_KEYS}}
    with pytest.raises(ContractError):  # asked_at is blank only for E4
        read_row("questions", q, "json")
    q["asked_at"] = "2025-03-20T12:00:00.000000Z"
    q["tier"] = "I2"
    with pytest.raises(ContractError):  # the id's tier must be the row's
        read_row("questions", q, "json")
    q["tier"] = "I1"
    q["flags"] = {f: False for f in FLAG_KEYS[:-1]}
    with pytest.raises(ContractError):  # a flag missing
        read_row("questions", q, "json")


def test_parquet_with_another_time_unit_or_a_missing_column_raises(tmp_path):
    t = pa.table({"number": pa.array([1], pa.int64()), "version": pa.array([0], pa.int64()),
                  "edited_at": pa.array([dt.datetime(2025, 3, 3, 9, tzinfo=UTC)], pa.timestamp("ns", tz="UTC")),
                  "title": ["t"], "body": ["b"]})
    pq.write_table(t, tmp_path / "ns.parquet")
    with pytest.raises(ContractError):
        read_parquet("issue_versions", tmp_path / "ns.parquet")
    pq.write_table(t.drop(["body"]), tmp_path / "short.parquet")
    with pytest.raises(ContractError):
        read_parquet("issue_versions", tmp_path / "short.parquet")


def test_fixture_and_meta_shape_raise(standin, tmp_path):
    obj = json.loads(standin.json_path.read_text(encoding="utf-8"))
    del obj["tables"]["errors"]
    p = tmp_path / "f.json"
    p.write_text(json.dumps(obj))
    with pytest.raises(ContractError):
        read_json_fixture(p)
    with pytest.raises(ContractError):
        read_meta({"train_until": "2025-05-28", "test_from": "2025-06-11"})
    with pytest.raises(ContractError):
        read_meta({"train_until": "2025-06-12", "gap_days": 14, "test_from": "2025-06-11"})


# --- property: any valid row survives JSON and Parquet unchanged ------------------------------------------------------

def _strategy(kind):
    if isinstance(kind, S.Nullable):
        return st.one_of(st.none(), _strategy(kind.inner))
    if isinstance(kind, S.Sha):
        return st.text("0123456789abcdef", min_size=40, max_size=40)
    if isinstance(kind, S.Path):
        seg = st.text("abcdefghijklmnopqrstuvwxyz0123456789_.-", min_size=1, max_size=8).filter(
            lambda x: x not in (".", ".."))
        return st.lists(seg, min_size=1, max_size=4).map("/".join)
    if isinstance(kind, S.Str):
        if kind.rx is not None:
            return st.from_regex(kind.rx, fullmatch=True)
        return st.text(min_size=1 if kind.nonempty else 0, max_size=20)
    if isinstance(kind, S.Int):
        return st.integers(min_value=kind.minimum if kind.minimum is not None else -2**40, max_value=2**40)
    if isinstance(kind, S.Float):
        if kind.prob:
            return st.floats(min_value=1e-9, max_value=1.0)
        return st.floats(min_value=kind.minimum if kind.minimum is not None else -1e9, max_value=1e9)
    if isinstance(kind, S.Bool):
        return st.booleans()
    if isinstance(kind, S.Time):
        return st.datetimes(min_value=dt.datetime(1990, 1, 1), max_value=dt.datetime(2100, 1, 1)).map(
            lambda d: d.replace(tzinfo=UTC).strftime(S.TIME_JSON))
    if isinstance(kind, S.Enum):
        return st.sampled_from(kind.values)
    if isinstance(kind, S.ListOf):
        return st.lists(_strategy(kind.inner), min_size=1 if kind.nonempty else 0, max_size=3)
    if isinstance(kind, S.Struct):
        return st.fixed_dictionaries({f: _strategy(k) for f, k in kind.fields})
    raise AssertionError(kind)


def _rows(table):
    s = st.fixed_dictionaries({c: _strategy(k) for c, k in S.TABLES[table]})
    if table == "answers":  # the contract's rule: old_path exactly for a rename
        s = s.filter(lambda r: (r["change"] == "R") == (r["old_path"] is not None))
    if table == "questions":
        s = s.map(lambda r: dict(r, question_id=f"gh-1/{r['tier']}/1",
                                 asked_at=r["asked_at"] or "2025-01-01T00:00:00.000000Z"))
    if table == "units":
        s = s.map(lambda r: dict(r, first_commit=r["commits"][0],
                                 unit_id="pr-1" if r["kind"] == "pr" else "c-" + r["commits"][0][:12]))
    return s


@pytest.mark.parametrize("table", list(CONTRACT))
@settings(max_examples=40, deadline=None, database=None, suppress_health_check=[HealthCheck.function_scoped_fixture,
                                                                   HealthCheck.filter_too_much, HealthCheck.too_slow])
@given(data=st.data())
def test_any_valid_row_round_trips(table, data, tmp_path):
    rec = data.draw(_rows(table))
    row = read_row(table, rec, "json")
    assert row_to_json(table, row) == {c: rec[c] if not isinstance(rec[c], float) else float(rec[c])
                                       for c in CONTRACT[table]}
    path = tmp_path / f"{table}.parquet"
    write_parquet(table, [row], path)
    assert read_parquet(table, path) == (row,)
    assert dataclasses.asdict(read_row(table, row_to_json(table, row), "json")) == dataclasses.asdict(row)
