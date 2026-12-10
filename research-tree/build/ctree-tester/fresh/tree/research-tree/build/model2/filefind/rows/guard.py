"""What is never a negative (plan row C19; spec M13 points 1 and 6; PD 436-438; DC 85-88).

M13 point 1, as written: never a negative, in any trained stage: a span of a right file; a span of the question's own
files (its patch); a file of an incidental row (M8); and, on the training group only, a file that changes in one event
with a right file within `gap_days` after `asked_at`. All of these stay out of every denominator and every draw.
M13 point 6: validation, calibration and test labels are read as they are; the guard reads later history and is for
training.

    later = later_history(head_replay, base_replay)          # the repository's events after the question
    g = guard(question, file_labels, group, later=..., gap_days=meta.gap_days)   # train
    g = guard(question, file_labels, "valid")                # every other group: no later history is read
    g.files                                                   # the files no stage may draw or count as wrong

Right files are M8 point 1's (status `right` of mb-LABEL's carry: rankable, incidental none), at their path at
`base_commit`. An incidental row is a `masked` row of the carry. "Changes in one event with a right file" is read on
the paths the later event touches (both sides of a rename), matched against the right file's path at `base_commit`,
at `label_base` and as the answer gives it. The window is `asked_at <= committer time <= asked_at + gap_days` (the
text gives no closed or open end: handed back). `gap_days` is the contract's (`meta.json`), a required argument.
"""
from __future__ import annotations

import dataclasses
import datetime as dt
import math

from filefind.labels.carry import MASKED, RIGHT
from filefind.stores.changes import parse_time

GROUPS = ("train", "merge_fit", "valid", "calib", "test")   # DC section 5, spec M9 point 1


class RowsError(ValueError):
    """A row cannot be written as the specification says (no silent fallback)."""


def patch_paths(patch: str) -> frozenset:
    """Both sides of every `diff --git a/X b/Y` header of a patch (mb-GCOL point 25; mb-LABEL's carry reads the same)."""
    paths = set()
    for line in (patch or "").splitlines():
        if line.startswith("diff --git "):
            rest = line[len("diff --git "):]
            if not rest.startswith("a/") or " b/" not in rest:
                raise RowsError(f"a patch header that is not 'diff --git a/X b/Y': {line!r}")
            a, b = rest.split(" b/", 1)
            paths.update({a[2:], b})
    return frozenset(paths)


@dataclasses.dataclass(frozen=True)
class LaterEvent:
    """An event of the repository after the question: a commit that is not a merge, reachable from the repository's
    head and not from the question's base commit."""
    sha: str
    committer_time: str
    paths: tuple          # every path it touches; a rename gives both its paths


def later_history(head_replay, base_replay) -> tuple:
    """The events of `head_replay` (mb-REPLAY's replay of the repository's head commit) that `base_replay` (the
    question's) does not hold, in committer time then sha order. Merges are not events (M1's term)."""
    have = {c.sha for c in base_replay.commits}
    touched: dict = {}
    for t in head_replay.touches:
        touched.setdefault(t.commit, set()).update({t.path} | ({t.old_path} if t.old_path else set()))
    out = [LaterEvent(c.sha, c.committer_time, tuple(sorted(touched.get(c.sha, ()))))
           for c in head_replay.commits if c.sha not in have and len(c.parents) <= 1]
    return tuple(sorted(out, key=lambda e: (e.committer_time, e.sha)))


@dataclasses.dataclass(frozen=True)
class Guard:
    question_id: str
    group: str
    right: frozenset        # rankable right files, paths at base_commit
    own: frozenset          # the question's own files (its patch)
    incidental: frozenset   # files of incidental rows
    soon: frozenset         # training group only: changed in one event with a right file within gap_days

    @property
    def files(self) -> frozenset:
        return self.right | self.own | self.incidental | self.soon


def guard(question, labels, group: str, *, later=None, gap_days=None) -> Guard:
    """The guard of one question. `question` is mb-REPLAY's QuestionInput (or anything with question_id, asked_at and
    patch); `labels` are the question's FileLabels from mb-LABEL's carry; `group` is its repository's group."""
    if group not in GROUPS:
        raise RowsError(f"group {group!r} is not one of {GROUPS}")
    qid = question.question_id
    for lb in labels:
        if lb.question_id != qid:
            raise RowsError(f"a label of {lb.question_id} handed in with question {qid}")
    right = frozenset(lb.base_path for lb in labels if lb.status == RIGHT)
    incidental = frozenset(lb.base_path for lb in labels if lb.status == MASKED)
    own = patch_paths(question.patch)
    if group != "train":
        if later is not None or gap_days is not None:
            raise RowsError(f"{qid}: group {group}: the guard reads later history on the training group only "
                            "(M13 points 1 and 6)")
        return Guard(qid, group, right, own, incidental, frozenset())
    if later is None:
        raise RowsError(f"{qid}: the training group's guard needs the repository's later history")
    if not (isinstance(gap_days, (int, float)) and not isinstance(gap_days, bool) and math.isfinite(gap_days)
            and gap_days > 0):
        raise RowsError(f"{qid}: gap_days must be the contract's positive number of days, got {gap_days!r}")
    if question.asked_at is None:
        raise RowsError(f"{qid}: no asked_at, so 'within gap_days after asked_at' has no start")
    t0 = parse_time(question.asked_at)
    t1 = t0 + dt.timedelta(days=gap_days)
    names = set()
    for lb in labels:
        if lb.status == RIGHT:
            names.update(p for p in (lb.path, lb.label_path, lb.base_path) if p)
    soon = set()
    for e in later:
        if t0 <= parse_time(e.committer_time) <= t1 and names.intersection(e.paths):
            soon.update(e.paths)
    return Guard(qid, group, right, own, incidental, frozenset(soon - names))
