"""The segments every arm's prediction is read on (spec M7, the arm table and its last paragraph; CP 362; M15 point 1).

"Segments are computed from the exact columns and the labels by the evaluation unit before any run and stored with its
package." Computed here from raw values of M1's blocks (before the three forms) and the labels of M8:

question segments
  kind:<kind>                questions of one kind (the no-marks arm: change and error; bias removed: change)
  any_joint_event            questions with at least one joint event (the no-gate arm)
  names_no_file              the "named in the text" start set is empty (the bridge; the merge without channel P)
  right_3plus, right_1       three or more / exactly one rankable right file (model B; CP 362)
  asked_after_bound, asked_before_bound, created_after_bound, created_before_bound (M15 point 1)
  stratum:<stratum>          per stratum of the draw (the first-stage arms read "the extreme size strata")
file segments (right files)
  text_and_joint             a text match and joint history with a start file (no exact columns in the start state)
  code_no_joint:<link kind>  tied to a start file by a code link of that kind and no joint change (kinds merged)
  two_links_joint            within two links of the start set and with joint history (the bridge)
  no_joint_no_code           no joint history and no code link (the bridge, the reader's side)
  no_joint_no_path2          no joint history and no path of two links (trees without blocks E and F)
  linked_to_right            tied to another right file of the question (the hybrid; model B)

A question segment is read with the measure itself; a file segment with the share of the segment's right files found
among the top R (R = all the question's rankable right files), over the questions that have such files. Every
segment reports its questions and its G (clusters): a segment with few clusters is not read as firm (I point 14).
"""
from __future__ import annotations

import dataclasses
import hashlib
import json
from collections import defaultdict
from typing import Mapping, Sequence

from .design import Design, EvalError, Obs
from .interval import Reading, TooFewClusters, reading
from .measure import share_in_top_r, share_of_subset_in_top_r

NOT_CODE = frozenset({"folder", "joint"})   # M1: folder sibling and joint change are the two kinds that are not code


@dataclasses.dataclass(frozen=True)
class RightFileFacts:
    path: str
    joint_start_files: int        # block B: the number of start files with a joint event
    code_links: frozenset         # block D: directed code-link kinds with a one-link path from a start file
    paths_le2: int                # block D: typed paths of one or two links from the start set, every kind
    text_match: bool | None       # not defined from the columns by the specification: given by the caller


@dataclasses.dataclass(frozen=True)
class QuestionFacts:
    question_id: str
    repo_id: str
    kind: str
    tier: str
    n_in_unit: int
    p_draw: float
    right: frozenset              # rankable right files (M8 point 1)
    named_files: int              # files in the "named in the text" start set (M1)
    any_joint_event: bool         # some candidate shares a joint event with the start set (block B)
    asked_after_bound: bool
    created_after_bound: bool
    files: tuple                  # RightFileFacts of every rankable right file
    linked_pairs: frozenset       # frozensets of two right files tied by any link (stores' edges)


@dataclasses.dataclass(frozen=True)
class Segments:
    questions: Mapping[str, frozenset]               # segment -> question ids
    files: Mapping[str, Mapping[str, frozenset]]     # segment -> question id -> right files
    skipped: tuple                                   # segments not computed, named by the caller

    def dump(self) -> str:
        d = {"questions": {k: sorted(v) for k, v in sorted(self.questions.items())},
             "files": {k: {q: sorted(f) for q, f in sorted(v.items())} for k, v in sorted(self.files.items())},
             "skipped": list(self.skipped)}
        return json.dumps(d, sort_keys=True, indent=1) + "\n"

    def sha256(self) -> str:
        return hashlib.sha256(self.dump().encode("utf-8")).hexdigest()


def _check(q: QuestionFacts):
    paths = [f.path for f in q.files]
    if set(paths) != set(q.right) or len(paths) != len(set(paths)):
        raise EvalError(f"{q.question_id}: the file facts must cover each rankable right file once")
    for p in q.linked_pairs:
        if len(p) != 2 or not set(p) <= set(q.right):
            raise EvalError(f"{q.question_id}: a linked pair must be two right files")
    for f in q.files:
        if f.joint_start_files < 0 or f.paths_le2 < 0:
            raise EvalError(f"{q.question_id} {f.path}: counts must be >= 0")
        if f.code_links & NOT_CODE:
            raise EvalError(f"{q.question_id} {f.path}: folder and joint change are not code links")


def compute(facts: Sequence[QuestionFacts], design: Design, *, skip: Sequence[str] = ()) -> Segments:
    """All segments. A file without its text-match fact raises unless `text_and_joint` is named in `skip`."""
    qs: dict[str, set] = defaultdict(set)
    fs: dict[str, dict[str, set]] = defaultdict(lambda: defaultdict(set))
    seen = set()
    for q in facts:
        if q.question_id in seen:
            raise EvalError(f"{q.question_id}: twice")
        seen.add(q.question_id)
        _check(q)
        if not q.right:
            continue   # no rankable right file: no value in any segment (counted on its own, M8)
        r = design.repo(q.repo_id)
        add = lambda name: qs[name].add(q.question_id)   # noqa: E731
        add(f"kind:{q.kind}")
        add(f"stratum:{r.stratum}")
        if q.any_joint_event:
            add("any_joint_event")
        if q.named_files == 0:
            add("names_no_file")
        if len(q.right) >= 3:
            add("right_3plus")
        if len(q.right) == 1:
            add("right_1")
        add("asked_after_bound" if q.asked_after_bound else "asked_before_bound")
        add("created_after_bound" if q.created_after_bound else "created_before_bound")
        linked = {p for pair in q.linked_pairs for p in pair}
        for f in q.files:
            joint = f.joint_start_files > 0
            if "text_and_joint" not in skip:
                if f.text_match is None:
                    raise EvalError(f"{q.question_id} {f.path}: no text-match fact; name 'text_and_joint' in skip "
                                    "to leave that segment out")
                if f.text_match and joint:
                    fs["text_and_joint"][q.question_id].add(f.path)
            if not joint:
                for k in f.code_links:
                    fs[f"code_no_joint:{k}"][q.question_id].add(f.path)
            if f.paths_le2 > 0 and joint:
                fs["two_links_joint"][q.question_id].add(f.path)
            if not joint and not f.code_links:
                fs["no_joint_no_code"][q.question_id].add(f.path)
            if not joint and f.paths_le2 == 0:
                fs["no_joint_no_path2"][q.question_id].add(f.path)
            if f.path in linked:
                fs["linked_to_right"][q.question_id].add(f.path)
    return Segments({k: frozenset(v) for k, v in qs.items()},
                    {k: {q: frozenset(p) for q, p in v.items()} for k, v in fs.items()}, tuple(skip))


@dataclasses.dataclass(frozen=True)
class SegmentReading:
    segment: str
    questions: int
    clusters: int
    reading: Reading | None       # None: too few clusters for an interval
    why_none: str = ""


def read_segment(name: str, segments: Segments, facts: Mapping[str, QuestionFacts],
                 orders: Mapping[str, Sequence[str]], design: Design, *, stratum_order: Sequence[str]) -> SegmentReading:
    """One model's order per question, read on one segment."""
    obs = []
    if name in segments.questions:
        for qid in sorted(segments.questions[name]):
            q = facts[qid]
            obs.append(Obs(qid, q.repo_id, q.kind, q.tier, q.n_in_unit, q.p_draw, share_in_top_r(orders[qid], q.right)))
    elif name in segments.files:
        for qid, sub in sorted(segments.files[name].items()):
            q = facts[qid]
            obs.append(Obs(qid, q.repo_id, q.kind, q.tier, q.n_in_unit, q.p_draw,
                           share_of_subset_in_top_r(orders[qid], q.right, sub)))
    elif name in segments.skipped:
        raise EvalError(f"segment {name}: skipped when the segments were computed")
    else:
        return SegmentReading(name, 0, 0, None, "no question falls in it")
    clusters = len({design.repo(o.repo_id).cluster_id for o in obs})
    try:
        return SegmentReading(name, len(obs), clusters, reading(obs, design, stratum_order=stratum_order))
    except TooFewClusters as e:
        return SegmentReading(name, len(obs), clusters, None, str(e))


def counts(segments: Segments, facts: Mapping[str, QuestionFacts], design: Design) -> dict[str, tuple[int, int, int]]:
    """segment -> (questions, right files, clusters): MH's count 7, which decides which predictions can be read."""
    out = {}
    for k, qids in segments.questions.items():
        out[k] = (len(qids), sum(len(facts[q].right) for q in qids),
                  len({design.repo(facts[q].repo_id).cluster_id for q in qids}))
    for k, m in segments.files.items():
        out[k] = (len(m), sum(len(v) for v in m.values()),
                  len({design.repo(facts[q].repo_id).cluster_id for q in m}))
    return dict(sorted(out.items()))
