"""From labelled lines to the question's own commit (spec M8, points 1 and 2; DC section 7).

The answers number their hunks' old side at `label_base` (the fix's own parent). The pipeline reads the repository
only at `base_commit` (DC section 4), in general an earlier commit. This module carries each hunk's old-side range from
`label_base` to `base_commit` through the line map of git's diff of that file between the two commits:

- unchanged lines map one to one;
- lines changed or added in between map to the base lines their hunk replaced (none, for a hunk that replaced none);
- a range of length zero (a pure insertion: `old_len` 0, `old_start` the line it follows) maps to the line before it
  and the line after it, each carried in turn; a neighbour that is not a line of the file is not taken.

The file's path at `base_commit` comes from git's rename detection between the two commits (M15 point 3: git's own,
with its default until Player 1's `meta.json` states an option). Right files are the answer rows whose file exists at
`base_commit` (changes M, D and R, the last under its old path) with `incidental` none; other `incidental` values are
masked (neither positive nor negative); added files, and files created between the two commits, are counted and never
ranked (M8 point 1).

Nothing here reads anything later than `label_base`; git runs with no system or user configuration.
"""
from __future__ import annotations

import dataclasses
import os
import re
import subprocess
from pathlib import Path

# Statuses of an answer row (M8 point 1).
RIGHT = "right"                      # rankable, incidental none: a positive
MASKED = "masked"                    # rankable, incidental not none: neither positive nor negative; second reading
ADDED = "added"                      # change A: no file at base_commit to rank; counted and reported
CREATED_BETWEEN = "created_between"  # the file at label_base was created after base_commit; counted and reported
STATUSES = (RIGHT, MASKED, ADDED, CREATED_BETWEEN)

# Flags of a carried file.
FLAG_NOTHING = "carried_to_nothing"   # every hunk carried to no base line (binary file, change of mode, ...)
FLAG_BINARY_BETWEEN = "binary_between"  # git gives no line diff of the file between the two commits
FLAG_RENAME_LIMIT = "rename_limit_hit"  # git skipped exhaustive rename detection between the two commits


class LabelError(ValueError):
    """An input that breaks the contract or this rule's preconditions. Never swallowed."""


# --- git -------------------------------------------------------------------------------------------------------------

def git_env() -> dict:
    """No inherited GIT_* variable, no system or user configuration, a fixed locale and zone."""
    env = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "LC_ALL": "C", "TZ": "UTC",
           "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull, "GIT_TERMINAL_PROMPT": "0",
           "HOME": os.environ.get("HOME", "/nonexistent")}
    if os.name == "nt":
        for k in ("SYSTEMROOT", "COMSPEC", "PATHEXT"):
            if k in os.environ:
                env[k] = os.environ[k]
    return env


class Git:
    """Plain git calls on one repository (a bare clone, as the corpus delivers)."""

    # git's own diff, as git ships it: no external diff, no text conversion, its default algorithm.
    DIFF = ("--no-color", "--no-ext-diff", "--no-textconv", "--diff-algorithm=default")

    def __init__(self, git_dir, rename_args: tuple = ("-M",)):
        self.git_dir = Path(git_dir)
        self.rename_args = tuple(rename_args)
        self.env = git_env()
        self._ns: dict = {}

    def run(self, *args: str, ok=(0,)) -> tuple[bytes, str]:
        p = subprocess.run(["git", "-c", "core.quotePath=false", f"--git-dir={self.git_dir}", *args],
                           env=self.env, capture_output=True)
        if p.returncode not in ok:
            raise RuntimeError(f"git {' '.join(args)} failed ({p.returncode}): {p.stderr.decode(errors='replace')}")
        return p.stdout, p.stderr.decode("utf-8", "replace")

    def exists(self, rev: str, path: str) -> bool:
        p = subprocess.run(["git", f"--git-dir={self.git_dir}", "cat-file", "-e", f"{rev}:{path}"],
                           env=self.env, capture_output=True)
        return p.returncode == 0

    def blob(self, rev: str, path: str) -> bytes:
        out, _ = self.run("cat-file", "blob", f"{rev}:{path}")
        return out

    def name_status(self, base: str, other: str) -> tuple[dict, bool]:
        """{path at `other`: (status letter, path at `base` or None)} for every path that differs, with git's rename
        detection; and whether git skipped exhaustive rename detection."""
        key = (base, other)
        if key not in self._ns:
            out, err = self.run("diff", "--name-status", "-z", *self.DIFF, *self.rename_args, base, other)
            parts = out.decode("utf-8").split("\0")
            res, i = {}, 0
            while i < len(parts) and parts[i]:
                st = parts[i]
                if st[0] in "RC":
                    old, new = parts[i + 1], parts[i + 2]
                    res[new] = (st[0], old)
                    i += 3
                else:
                    p = parts[i + 1]
                    res[p] = (st[0], None if st[0] == "A" else p)
                    i += 2
            limit = "rename detection was skipped" in err  # git's warning when diff.renameLimit is exceeded
            self._ns[key] = (res, limit)
        return self._ns[key]

    def blob_hunks(self, base: str, base_path: str, other: str, other_path: str) -> list | None:
        """The hunks of git's diff (zero context) of one file from `base` to `other`, as (old_start, old_len,
        new_start, new_len); None when git gives no line diff (a binary file)."""
        out, _ = self.run("diff", "-U0", *self.DIFF, f"{base}:{base_path}", f"{other}:{other_path}", ok=(0, 1))
        return parse_hunks(out.decode("utf-8", "replace"))


_HUNK = re.compile(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@")


def parse_hunks(diff_text: str) -> list | None:
    """Hunk headers of a one-file unified diff; None if git says the files are binary."""
    hunks = []
    for line in diff_text.splitlines():
        if line.startswith("Binary files ") and line.endswith(" differ"):
            return None
        m = _HUNK.match(line)
        if m:
            o, ol, n, nl = m.groups()
            hunks.append((int(o), 1 if ol is None else int(ol), int(n), 1 if nl is None else int(nl)))
    return hunks


def count_lines(data: bytes) -> int:
    """Lines as git numbers them: a final line without a newline still counts."""
    if not data:
        return 0
    return data.count(b"\n") + (0 if data.endswith(b"\n") else 1)


# --- the line map (pure) ---------------------------------------------------------------------------------------------

def map_line(between: list, y: int) -> tuple:
    """Base lines that line `y` of the later commit maps to, through the hunks `between` of git's diff from the base
    to the later commit (old side = base). Unchanged: one line. Inside a hunk's new side: the base lines that hunk
    replaced (none if it replaced none)."""
    delta = 0
    for os_, ol, ns, nl in between:
        if nl > 0 and ns <= y <= ns + nl - 1:
            return tuple(range(os_, os_ + ol))
        if y >= ns + max(nl, 1):  # the hunk lies wholly before y (a deletion at ns sits after new line ns)
            delta += nl - ol
    return (y - delta,)


def label_lines(old_start: int, old_len: int, n_lines: int) -> tuple:
    """The lines of `label_base` one answer hunk names. A range of length zero (a pure insertion after line
    `old_start`) names the line before it and the line after it, where the file has them."""
    if old_len > 0:
        if old_start < 1 or old_start + old_len - 1 > n_lines:
            raise LabelError(f"hunk {old_start},{old_len} lies outside a file of {n_lines} lines")
        return tuple(range(old_start, old_start + old_len))
    if old_start < 0 or old_start > n_lines:
        raise LabelError(f"insertion after line {old_start} in a file of {n_lines} lines")
    return tuple(x for x in (old_start, old_start + 1) if 1 <= x <= n_lines)


def runs(lines) -> tuple:
    """Sorted distinct line numbers as maximal runs (start, end), both inclusive."""
    out = []
    for x in sorted(set(lines)):
        if out and x == out[-1][1] + 1:
            out[-1][1] = x
        else:
            out.append([x, x])
    return tuple((a, b) for a, b in out)


def carry_hunk(between: list | None, old_start: int, old_len: int, n_lines_label: int) -> tuple:
    """One answer hunk carried to the base commit: maximal runs of base lines. `between` None (no line diff between
    the two commits) carries to nothing; an empty list is the identity."""
    ys = label_lines(old_start, old_len, n_lines_label)
    if between is None:
        return ()
    xs = [x for y in ys for x in map_line(between, y)]
    return runs(xs)


# --- one question ----------------------------------------------------------------------------------------------------

@dataclasses.dataclass(frozen=True)
class CarriedHunk:
    old_start: int        # as the answer gives it, at label_base
    old_len: int
    runs: tuple           # ((start, end), ...) at base_commit, inclusive; () when it carried to nothing


@dataclasses.dataclass(frozen=True)
class FileLabel:
    question_id: str
    path: str             # the answer's path
    old_path: str | None
    change: str
    incidental: str
    status: str           # one of STATUSES
    label_base: str
    base_commit: str
    label_path: str       # the file's path at label_base (old_path for a rename)
    base_path: str | None  # the file's path at base_commit; None when it has none (added, created between)
    hunks: tuple          # CarriedHunk per answer hunk, in the answer's order; () when not carried
    flags: tuple          # sorted subset of the FLAG_* values

    @property
    def carried(self) -> tuple:
        """Every carried run of the file (a range may be several runs; see CarriedHunk.runs)."""
        return tuple(r for h in self.hunks for r in h.runs)


@dataclasses.dataclass(frozen=True)
class QuestionCounts:
    question_id: str
    n_right: int
    n_masked: int
    n_added: int
    n_created_between: int
    n_fallback: int       # right or masked files whose ranges carry to nothing
    has_pair: bool        # at least one rankable right file: the question gives a training pair
    rename_limit_hit: bool


def _patch_paths(patch: str) -> set:
    paths = set()
    for line in patch.splitlines():
        if line.startswith("diff --git "):
            a, b = line[len("diff --git "):].split(" ", 1)
            paths.update({a[2:], b[2:]})
    return paths


def carry_question(git: Git, question, answers) -> tuple[tuple, QuestionCounts]:
    """Every answer row of one question, carried to its base commit (M8 points 1 and 2).

    `question` is a contract `questions` row, `answers` its `answers` rows (DC section 7). Returns the FileLabel of
    each answer row, in the given order, and the question's counts."""
    qid, base = question.question_id, question.base_commit
    own = _patch_paths(question.patch)
    out = []
    limit_any = False
    for a in answers:
        if a.question_id != qid:
            raise LabelError(f"answer {a.question_id} {a.path} handed in with question {qid}")
        lb = a.label_base
        label_path = a.old_path if a.change == "R" else a.path
        common = dict(question_id=qid, path=a.path, old_path=a.old_path, change=a.change, incidental=a.incidental,
                      label_base=lb, base_commit=base, label_path=label_path)
        if a.change == "A":
            out.append(FileLabel(status=ADDED, base_path=None, hunks=(), flags=(), **common))
            continue
        if not git.exists(lb, label_path):
            raise LabelError(f"{qid}: {label_path} ({a.change}) is not a file at label_base {lb}")
        flags = set()
        if base == lb:
            base_path, between = label_path, []
        else:
            ns, limit = git.name_status(base, lb)
            if limit:
                flags.add(FLAG_RENAME_LIMIT)
                limit_any = True
            st, base_path = ns.get(label_path, ("=", label_path))
            if st == "A":
                out.append(FileLabel(status=CREATED_BETWEEN, base_path=None, hunks=(), flags=tuple(sorted(flags)),
                                     **common))
                continue
            between = [] if st == "=" else git.blob_hunks(base, base_path, lb, label_path)
            if between is None:
                flags.add(FLAG_BINARY_BETWEEN)
        if not git.exists(base, base_path):
            raise LabelError(f"{qid}: {base_path} not found at base_commit {base}")
        if base_path in own:
            raise LabelError(f"{qid}: {base_path} is in the question's own patch; a change question's own files are "
                             f"not answers (DC section 7)")
        n_lb = count_lines(git.blob(lb, label_path))
        hunks = tuple(CarriedHunk(h.old_start, h.old_len, carry_hunk(between, h.old_start, h.old_len, n_lb))
                      for h in a.hunks)
        if not any(h.runs for h in hunks):
            flags.add(FLAG_NOTHING)
        status = RIGHT if a.incidental == "none" else MASKED
        out.append(FileLabel(status=status, base_path=base_path, hunks=hunks, flags=tuple(sorted(flags)), **common))
    by = {s: sum(1 for f in out if f.status == s) for s in STATUSES}
    counts = QuestionCounts(question_id=qid, n_right=by[RIGHT], n_masked=by[MASKED], n_added=by[ADDED],
                            n_created_between=by[CREATED_BETWEEN],
                            n_fallback=sum(1 for f in out if FLAG_NOTHING in f.flags),
                            has_pair=by[RIGHT] > 0, rename_limit_hit=limit_any)
    return tuple(out), counts


def carry_all(git: Git, questions, answers) -> tuple[tuple, tuple]:
    """Every question of one repository: (FileLabels, QuestionCounts), questions in the given order."""
    by_q: dict = {}
    for a in answers:
        by_q.setdefault(a.question_id, []).append(a)
    known = {q.question_id for q in questions}
    stray = sorted(set(by_q) - known)
    if stray:
        raise LabelError(f"answers for questions not handed in: {stray}")
    files, counts = [], []
    for q in questions:
        f, c = carry_question(git, q, by_q.get(q.question_id, []))
        files.extend(f)
        counts.append(c)
    return tuple(files), tuple(counts)
