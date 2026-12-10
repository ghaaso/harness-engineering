"""The sampled rows, each with its probability (plan rows C19, C64; spec M13 points 1 to 4, M5 point 3, M4).

- Retriever (M13 point 2): an example is a question and one right span. Its wrong spans are 7 drawn uniformly without
  replacement from a pool (the top 50 spans of BM25, the top 50 of the base encoder, the best span of each of the top
  20 change partners, after point 1), each with probability 7 over the pool's size. In-batch spans are the trainer's;
  what their correction needs from here is how often each span is a positive among the examples (`positive_counts`).
- Readers (M13 point 3): 12 wrong spans (all, if 12 or fewer) drawn uniformly from the spans read after point 1, each
  weighted by one over its probability. The positives: for the pipeline all right spans of the list (M5 point 3,
  `reader_items`); for the graph family all right spans of the 16 files of its frozen list, read or not (M4,
  `graph_reader_items`).
- Linear stage and trees arm (M13 point 4): mb-GCOL's `select_rows` (taken whole, the rest kept with
  pi = min(1, 200 / their number)); here only the guard's files are handed to it and each row keeps its file.

"After point 1" is read on the pool as formed: the tops are taken from the full rankings, then every span of a guarded
file leaves the pool (the other reading, tops taken among unguarded spans, is handed back). A pool of 7 or fewer is
taken whole with probability 1 (the text's 7 / size is above 1 there; handed back).
"""
from __future__ import annotations

import dataclasses

import numpy as np

from filefind.channels.common import RRF_K, channel_ranks
from filefind.graph.first_stage.stage import select_rows

from .guard import RowsError

RETRIEVER_DRAWN = 7            # M13 point 2 (PD 436)
POOL_BM25, POOL_ENCODER, POOL_PARTNERS = 50, 50, 20   # M13 point 2 (the assumption it names)
READER_WRONG = 12              # M13 point 3, M5 point 3 (PD 440)


def _rng(rng):
    if not isinstance(rng, np.random.Generator):
        raise RowsError("rng must be a numpy Generator: every draw is reproduced from its seed")
    return rng


def draw_uniform(pool, k: int, rng) -> tuple:
    """k items of `pool` uniformly without replacement: ((item, probability), ...) in the pool's order. Each item's
    inclusion probability is k / len(pool); a pool of k or fewer is taken whole, each with probability 1."""
    items = list(pool)
    if len(set(items)) != len(items):
        raise RowsError("the pool holds an item twice")
    if k < 1:
        raise RowsError("k must be at least 1")
    n = len(items)
    if n <= k:
        return tuple((x, 1.0) for x in items)
    idx = sorted(_rng(rng).choice(n, size=k, replace=False).tolist())
    return tuple((items[i], k / n) for i in idx)


def retriever_pool(bm25, encoder, partner_best, span_file: dict, banned_files) -> tuple:
    """The pool of one question: `bm25` and `encoder` are span ids ranked best first (the full rankings; the top 50 of
    each are taken here), `partner_best` the best span of each change partner, partners ranked best first (the top 20
    taken here). Each span once, in that order; then no span of a guarded file (M13 point 1)."""
    seen, out = set(), []
    for s in list(bm25)[:POOL_BM25] + list(encoder)[:POOL_ENCODER] + list(partner_best)[:POOL_PARTNERS]:
        if s in seen:
            continue
        seen.add(s)
        if s not in span_file:
            raise RowsError(f"span {s} has no file")
        if span_file[s] not in banned_files:
            out.append(s)
    return tuple(out)


@dataclasses.dataclass(frozen=True)
class RetrieverExample:
    question_id: str
    positive: str        # one right span
    negatives: tuple     # the drawn wrong spans
    p: tuple             # each drawn span's inclusion probability
    pool_size: int


def retriever_examples(question_id: str, right_spans, pool, rng) -> tuple:
    """One example per right span of the question; each example draws its own 7 from the pool."""
    pool = tuple(pool)
    bad = set(right_spans) & set(pool)
    if bad:
        raise RowsError(f"{question_id}: right spans in the pool of wrong ones: {sorted(bad)[:3]}")
    out = []
    for pos in right_spans:
        d = draw_uniform(pool, RETRIEVER_DRAWN, rng) if pool else ()
        out.append(RetrieverExample(question_id, pos, tuple(s for s, _ in d), tuple(p for _, p in d), len(pool)))
    return tuple(out)


def positive_counts(examples) -> dict:
    """{span id: the number of examples whose positive it is}: with the batch size and the number of examples, the
    expected count of a span in a batch (M13 point 2), known before training."""
    out: dict = {}
    for e in examples:
        out[e.positive] = out.get(e.positive, 0) + 1
    return out


@dataclasses.dataclass(frozen=True)
class ReaderItem:
    question_id: str
    span_id: str
    file: str
    label: int           # 1 a right span, 0 a drawn wrong one
    p: float             # inclusion probability (1 for right spans and for a list of 12 or fewer wrong ones)


def _with_files(spans, span_file: dict) -> list:
    out = list(spans)
    for s in out:
        if s not in span_file:
            raise RowsError(f"span {s} has no file")
    return out


def _reader_draw(question_id: str, positives, read, span_file: dict, right: set, banned_files, rng) -> tuple:
    """The positives, each with p 1; then 12 wrong spans (all, if 12 or fewer) drawn uniformly from the spans read
    that are not right and not of a guarded file (M13 points 1 and 3), each with its probability."""
    items = [ReaderItem(question_id, s, span_file[s], 1, 1.0) for s in positives]
    wrong_pool = [s for s in read if s not in right and span_file[s] not in banned_files]
    if wrong_pool:
        for s, p in draw_uniform(wrong_pool, READER_WRONG, rng):
            items.append(ReaderItem(question_id, s, span_file[s], 0, p))
    return tuple(items)


def reader_items(question_id: str, list_spans, span_file: dict, right_spans, banned_files, rng) -> tuple:
    """The pipeline reader's items of one question (M5 point 3): every right span of the list, then 12 wrong spans
    drawn from the list's spans after point 1. `list_spans`: the spans of mb-MERGE's frozen list, in its order. The
    graph family's items are `graph_reader_items` (M4): its positives are not taken from the spans read."""
    lst = _with_files(list_spans, span_file)
    right = set(right_spans)
    return _reader_draw(question_id, [s for s in lst if s in right], lst, span_file, right, banned_files, rng)


def graph_reader_items(question_id: str, files, spans_read, span_file: dict, right_spans, banned_files, rng) -> tuple:
    """The graph family reader's items of one question (M4): every right span of `files`, the 16 files of its frozen
    list, each with p 1 whether read or not; then 12 wrong spans drawn from `spans_read` (each file's two best spans,
    M5's cut) after point 1. A right span of another file is not an item; a span read of another file raises."""
    fs = set(files)
    read = _with_files(spans_read, span_file)
    outside = sorted({span_file[s] for s in read} - fs)
    if outside:
        raise RowsError(f"{question_id}: spans read of files that are not the reader's files: {outside[:3]}")
    right = _with_files(right_spans, span_file)
    positives = [s for s in right if span_file[s] in fs]
    return _reader_draw(question_id, positives, read, span_file, set(right), banned_files, rng)


@dataclasses.dataclass(frozen=True)
class LinearRows:
    question_id: str
    files: tuple         # the file of each row
    rows: object         # mb-GCOL's Rows (X, b, label, pi, sampled, weight)
    whole: np.ndarray    # bool per row: a wrong row taken whole


def linear_rows(table, banned_files, rng, weight: float) -> LinearRows:
    """mb-GCOL's `select_rows` with the guard's files as its never-negatives; every row keeps its file (the selection
    is mb-GCOL's own: an index column rides through it and is taken off again)."""
    n = len(table.candidates)
    tagged = dataclasses.replace(table, X=np.column_stack([table.X, np.arange(n, dtype=np.float64)]))
    r = select_rows(tagged, frozenset(banned_files) - table.right, _rng(rng), weight)
    idx = r.X[:, -1].astype(np.int64)
    rows = dataclasses.replace(r, X=np.ascontiguousarray(r.X[:, :-1]))
    whole = (rows.label == 0) & ~rows.sampled
    return LinearRows(table.question_id, tuple(table.candidates[i] for i in idx), rows, whole)


def best_spans(spans_by_file: dict, bm25: dict, cosine: dict, name_hits=frozenset()) -> dict:
    """{file: its spans best first}, by M5 point 1's order inside a file: exact-name hits first, then the rank fusion
    (M1's constant) of the spans' ranks under BM25 and under the base encoder's cosine within the file; the skeleton
    span breaks a tie; then span id. `spans_by_file`: {file: [(span id, kind)]}."""
    out = {}
    for f, spans in spans_by_file.items():
        ids = [s for s, _ in spans]
        kinds = dict(spans)
        rb = channel_ranks([(s, bm25[s]) for s in ids if s in bm25])
        rc = channel_ranks([(s, cosine[s]) for s in ids if s in cosine])
        fused = {s: (1.0 / (RRF_K + rb[s]) if s in rb else 0.0) + (1.0 / (RRF_K + rc[s]) if s in rc else 0.0)
                 for s in ids}
        out[f] = sorted(ids, key=lambda s: (s not in name_hits, -fused[s], kinds[s] != "skeleton", s))
    return out
