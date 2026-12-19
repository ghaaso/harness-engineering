"""The two readings of M5 (the two pipeline readers) and of M10 (the graph family's top 16), spec M5 point 5 and M10.

M5. The frozen list is one: files in merge v0's order, each with its two best spans, as (file, span id, tokens).
- At equal examples (a checkpoint): both readers read the top 64 files of the list (CP 355).
- At equal seconds (7:30): the 150 M reader reads the whole list, the 0.6 B reader the prefix of 64,000 tokens
  (PD 255-256).
A reader's order is the files it read by their best span, then the rest of the list in its order; the comparison is
0.6 B minus 150 M on the same questions, paired (I 3.1).

M10. The graph family.
- As trained: the reader reads the linear stage's top 16; the order is those 16 in the reader's order, then the rest of
  the linear stage's top 200 in its order.
- As used: the hybrid re-scores the top 200 and the reader reads the hybrid's 16; the same with model B in the
  hybrid's place. The family's figure is "as used" (hybrid), with "as trained" beside it; the refutation reads
  as used minus as trained.

A reader's scores must cover exactly the spans it read: a missing or extra span raises (no silent fallback).
"""
from __future__ import annotations

import dataclasses
from typing import Mapping, Sequence

from .design import Design, EvalError, Obs
from .interval import Reading, paired_gain, reading
from .measure import file_scores, first_files, list_files, prefix_by_tokens, reader_first, share_in_top_r

CHECKPOINT_FILES = 64        # CP 355
SECONDS_PREFIX = 64_000      # PD 255-256: the 0.6 B reader's prefix at use
GRAPH_READ = 16              # CP 109, 193
GRAPH_LIST = 200             # M10: the hybrid, model B and the arms read the top 200


@dataclasses.dataclass(frozen=True)
class Case:
    question_id: str
    repo_id: str
    kind: str
    tier: str
    n_in_unit: int
    p_draw: float
    right: frozenset


def _obs(c: Case, order) -> Obs:
    return Obs(c.question_id, c.repo_id, c.kind, c.tier, c.n_in_unit, c.p_draw, share_in_top_r(order, c.right))


def _read(c: Case, spans: Sequence[tuple[str, str, int]], read: Sequence[tuple[str, str, int]],
          span_scores: Mapping[str, float], who: str) -> list[str]:
    want = {s[1] for s in read}
    got = set(span_scores)
    if want != got:
        raise EvalError(f"{c.question_id}: {who} must score exactly the spans it read "
                        f"(missing {sorted(want - got)[:3]}, extra {sorted(got - want)[:3]})")
    per_file: dict[str, list[float]] = {}
    for f, sid, _ in read:
        per_file.setdefault(f, []).append(span_scores[sid])
    return reader_first(c.question_id, list_files(spans), file_scores(per_file))


def reader_spans(spans: Sequence[tuple[str, str, int]], how: str) -> list[tuple[str, str, int]]:
    """Which spans of the frozen list a reader reads: 'top64' (a checkpoint), 'whole' (150 M at 7:30), 'prefix64k'."""
    if how == "top64":
        return first_files(spans, CHECKPOINT_FILES)
    if how == "whole":
        return list(spans)
    if how == "prefix64k":
        return prefix_by_tokens(spans, SECONDS_PREFIX)
    raise EvalError(f"unknown reading {how!r}")


@dataclasses.dataclass(frozen=True)
class ReaderComparison:
    name: str                     # equal_examples or equal_seconds
    reader_150m: Reading
    reader_0_6b: Reading
    difference: Reading           # 0.6 B minus 150 M, paired


def m5_reading(name: str, cases: Sequence[Case], lists: Mapping[str, Sequence[tuple[str, str, int]]],
               scores_150m: Mapping[str, Mapping[str, float]], scores_0_6b: Mapping[str, Mapping[str, float]],
               design: Design, *, stratum_order: Sequence[str]) -> ReaderComparison:
    if name == "equal_examples":
        how150, how06 = "top64", "top64"
    elif name == "equal_seconds":
        how150, how06 = "whole", "prefix64k"
    else:
        raise EvalError("the two readings of M5 are equal_examples and equal_seconds")
    a, b = [], []
    for c in cases:
        spans = lists[c.question_id]
        if len({s[1] for s in spans}) != len(spans):
            raise EvalError(f"{c.question_id}: a span id repeats in the frozen list")
        a.append(_obs(c, _read(c, spans, reader_spans(spans, how150), scores_150m[c.question_id], "the 150 M reader")))
        b.append(_obs(c, _read(c, spans, reader_spans(spans, how06), scores_0_6b[c.question_id], "the 0.6 B reader")))
    return ReaderComparison(name, reading(a, design, stratum_order=stratum_order),
                            reading(b, design, stratum_order=stratum_order),
                            paired_gain(a, b, design, stratum_order=stratum_order))


def graph_order(c: Case, upstream: Sequence[str], file_reader_scores: Mapping[str, float]) -> list[str]:
    """The reader's 16 in its order, then the rest of the top 200 in `upstream`'s order. The scored files must be
    exactly `upstream`'s first 16."""
    top = list(upstream[:GRAPH_LIST])
    if len(top) != len(set(top)):
        raise EvalError(f"{c.question_id}: an order names a file twice")
    if set(file_reader_scores) != set(top[:GRAPH_READ]):
        raise EvalError(f"{c.question_id}: the reader must score exactly the first {GRAPH_READ} files of the list it "
                        "reads")
    return reader_first(c.question_id, top, file_reader_scores)


@dataclasses.dataclass(frozen=True)
class GraphFamilyReading:
    as_trained: Reading
    as_used_hybrid: Reading      # the family's figure in the comparison with the pipeline
    as_used_model_b: Reading
    used_minus_trained: Reading  # refutation of M10: below zero beyond the interval


def m10_reading(cases: Sequence[Case], linear: Mapping[str, Sequence[str]], hybrid: Mapping[str, Sequence[str]],
                model_b: Mapping[str, Sequence[str]], reader_on_linear: Mapping[str, Mapping[str, Sequence[float]]],
                reader_on_hybrid: Mapping[str, Mapping[str, Sequence[float]]],
                reader_on_model_b: Mapping[str, Mapping[str, Sequence[float]]], design: Design, *,
                stratum_order: Sequence[str]) -> GraphFamilyReading:
    """Reader scores are per file, its two spans' scores (M4: the reader scores two spans per file)."""
    t, h, m = [], [], []
    for c in cases:
        q = c.question_id
        for name, o in (("the hybrid", hybrid[q]), ("model B", model_b[q])):
            if set(o[:GRAPH_LIST]) != set(linear[q][:GRAPH_LIST]):
                raise EvalError(f"{q}: {name} must re-score the linear stage's top {GRAPH_LIST}, not another list")
        t.append(_obs(c, graph_order(c, linear[q], file_scores(reader_on_linear[q]))))
        h.append(_obs(c, graph_order(c, hybrid[q], file_scores(reader_on_hybrid[q]))))
        m.append(_obs(c, graph_order(c, model_b[q], file_scores(reader_on_model_b[q]))))
    so = dict(stratum_order=stratum_order)
    return GraphFamilyReading(reading(t, design, **so), reading(h, design, **so), reading(m, design, **so),
                              paired_gain(t, h, design, **so))
