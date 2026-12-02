"""The retriever's examples as mb-ROWS wrote them, and the batches the trainer hands the loss (C21; M13 points 1, 2).

An example is a question and one right span with its drawn wrong spans and their log probabilities (`rows.store`'s
`retriever.parquet` and `retriever/` shard set). Per batch the collator builds the candidates (the batch's right spans,
then each example's drawn spans) and the corrections matrix of `loss.py`:

- row i, its own right span: 0;
- row i, the right span of another example j: +inf (out) when it is a span of one of i's guarded files in i's repository
  (M13 point 1: right files, the patch's files, incidental files, on training the later change partners; another right
  span of i's question is a span of a right file); else log(count_j x b / N), the log of its expected count in a batch
  (M13 point 2: count_j the times its key is a positive in the example order, N the order's length, b the batch's
  size);
- row i, its own drawn spans: their stored log probabilities; every other example's drawn spans: +inf (not row i's
  candidates; the in-batch spans are the other examples' right spans, whose correction the text gives).

What the text leaves to the caller is a required argument: the example order (`order`), the key that says when two
right spans are the same span (`count_key(repository, base_commit, span_id)`), the files of the right spans
(`RowsSet.span_file`), the pad id.
"""
from __future__ import annotations

import dataclasses
import math
from pathlib import Path

import numpy as np
import torch
from sentence_transformers.base.sampler import DefaultBatchSampler

from filefind.rows.store import read_rows

from .loss import EXCLUDED


class RetrieverError(ValueError):
    pass


@dataclasses.dataclass(frozen=True)
class RowsSet:
    repository: str
    rows_dir: object
    span_file: dict      # {question id: {span id: its file at the question's base}}, the question's store's spans


@dataclasses.dataclass(frozen=True)
class Example:
    repository: str
    question_id: str
    base_commit: str
    positive: str
    positive_file: str
    set_index: int
    row: int             # the example's row in its set's retriever shard


class RetrieverData:
    """Every example of the sets given, in set order then row order; the shards stay memory-mapped."""

    def __init__(self, sets, *, count_key):
        if not callable(count_key):
            raise RetrieverError("count_key is required: it says when two right spans are the same span")
        self.count_key = count_key
        self.shards, self.examples, self.guarded = [], [], {}
        for si, s in enumerate(sets):
            r = read_rows(s.rows_dir)
            ex_rows, shard = r["retriever"], r["retriever_shard"]
            if (shard is None) != (not ex_rows) or (shard is not None and len(shard) != len(ex_rows)):
                raise RetrieverError(f"{s.rows_dir}: the retriever table and its shard do not agree")
            self.shards.append(shard)
            questions = {}
            for q in r["questions"]:
                key = (s.repository, q["question_id"])
                if key in self.guarded:
                    raise RetrieverError(f"question {key} is in two sets")
                self.guarded[key] = frozenset(q["guarded"])
                questions[q["question_id"]] = q
            for row, e in enumerate(ex_rows):
                q = questions.get(e["question_id"])
                files = s.span_file.get(e["question_id"])
                if q is None or files is None or e["positive"] not in files:
                    raise RetrieverError(f"{s.rows_dir}: example {row} ({e['question_id']}): no question row or "
                                         f"no file for its right span {e['positive']}")
                if int(shard.arrays["neg_n"][row]) != len(e["negatives"]):
                    raise RetrieverError(f"{s.rows_dir}: example {row}: the shard and the table hold different draws")
                self.examples.append(Example(s.repository, e["question_id"], q["base_commit"], e["positive"],
                                             files[e["positive"]], si, row))

    def __len__(self) -> int:
        return len(self.examples)

    def key(self, i: int):
        e = self.examples[i]
        return self.count_key(e.repository, e.base_commit, e.positive)

    def excluded_for(self, i: int, j: int) -> bool:
        """True when example j's right span is never a negative for example i's question (M13 point 1)."""
        a, b = self.examples[i], self.examples[j]
        return a.repository == b.repository and b.positive_file in self.guarded[(a.repository, a.question_id)]

    def tokens(self, i: int, pad_id: int) -> tuple:
        """(question ids, right span ids, [drawn span ids], [their log probabilities]) without padding."""
        e = self.examples[i]
        a = self.shards[e.set_index].arrays
        q = np.asarray(a["q_ids"][e.row][: int(a["q_len"][e.row])])
        p = np.asarray(a["pos_ids"][e.row][: int(a["pos_len"][e.row])])
        k = int(a["neg_n"][e.row])
        negs = []
        for t in range(k):
            ids = np.asarray(a["neg_ids"][e.row, t])
            n = int((ids != pad_id).sum())   # the shard keeps no length for a drawn span: its non-pad prefix
            if n == 0 or (ids[:n] == pad_id).any():
                raise RetrieverError(f"example {i}: drawn span {t} is empty or holds the pad id inside")
            negs.append(ids[:n])
        return q, p, negs, [float(x) for x in a["neg_logp"][e.row][:k]]


def order_counts(data: RetrieverData, order) -> dict:
    """{key: the times it is a positive in the example order}."""
    out: dict = {}
    for i in order:
        k = data.key(int(i))
        out[k] = out.get(k, 0) + 1
    return out


def log_expected_count(count: int, batch_size: int, n_order: int) -> float:
    """M13 point 2: the log of a right span's expected count in a batch, log(count x batch size / N), with count the times
    its key is a positive in the example order and N the order's length. A span the order never names raises."""
    if count < 1 or batch_size < 1 or n_order < 1:
        raise RetrieverError(f"no expected count for count {count}, batch {batch_size}, order {n_order}")
    return math.log(count * batch_size / n_order)


def batch_corrections(b: int, drawn_logp, excluded, logcount) -> np.ndarray:
    """The (b, b + sum of drawn) corrections of one batch. `drawn_logp[i]`: row i's drawn spans' log probabilities;
    `excluded(i, j)`: j's right span is out of row i's softmax; `logcount[j]`: the log of j's expected count."""
    widths = [len(x) for x in drawn_logp]
    out = np.full((b, b + sum(widths)), EXCLUDED, dtype=np.float64)
    col = b
    for i in range(b):
        out[i, i] = 0.0
        for j in range(b):
            if j != i and not excluded(i, j):
                out[i, j] = logcount[j]
        out[i, col:col + widths[i]] = drawn_logp[i]
        col += widths[i]
    return out


def _pad(seqs, pad_id: int):
    n = max(len(s) for s in seqs)
    ids = np.full((len(seqs), n), pad_id, dtype=np.int64)
    mask = np.zeros((len(seqs), n), dtype=np.int64)
    for r, s in enumerate(seqs):
        ids[r, : len(s)] = s
        mask[r, : len(s)] = 1
    return torch.from_numpy(ids), torch.from_numpy(mask)


class RetrieverCollator:
    """Batches of dataset rows {"example": index} into the two features and the corrections (label column)."""

    def __init__(self, data: RetrieverData, order, *, pad_id: int):
        self.data, self.pad_id = data, int(pad_id)
        order = [int(i) for i in order]
        if not order or min(order) < 0 or max(order) >= len(data):
            raise RetrieverError("the example order is empty or names an example that does not exist")
        self.n_order = len(order)
        self.counts = order_counts(data, order)

    def __call__(self, features) -> dict:
        idx = [int(f["example"]) for f in features]
        b = len(idx)
        toks = [self.data.tokens(i, self.pad_id) for i in idx]
        logcount = []
        for i in idx:
            c = self.counts.get(self.data.key(i), 0)
            if c == 0:
                raise RetrieverError(f"example {i} is not in the example order: its expected count is unknown")
            logcount.append(log_expected_count(c, b, self.n_order))
        corr = batch_corrections(b, [t[3] for t in toks],
                                 lambda r, c: self.data.excluded_for(idx[r], idx[c]), logcount)
        q_ids, q_mask = _pad([t[0] for t in toks], self.pad_id)
        d_ids, d_mask = _pad([t[1] for t in toks] + [n for t in toks for n in t[2]], self.pad_id)
        return {"query_input_ids": q_ids, "query_attention_mask": q_mask,
                "docs_input_ids": d_ids, "docs_attention_mask": d_mask,
                "label": torch.tensor(corr, dtype=torch.float32)}


class OrderBatchSampler(DefaultBatchSampler):
    """Consecutive windows of the example order (all its passes, in its order); a short last batch is kept."""

    def __init__(self, order, dataset, batch_size, drop_last, valid_label_columns=None, generator=None, seed=0):
        super().__init__(dataset, batch_size=batch_size, drop_last=drop_last,
                         valid_label_columns=valid_label_columns, generator=generator, seed=seed)
        if drop_last:
            raise RetrieverError("no batch of the example order is dropped")
        self.order = tuple(int(i) for i in order)

    def __iter__(self):
        for s in range(0, len(self.order), self.batch_size):
            yield list(self.order[s:s + self.batch_size])

    def __len__(self) -> int:
        return math.ceil(len(self.order) / self.batch_size)


def order_batch_sampler(order):
    """The trainer's `batch_sampler` argument for a fixed example order."""
    order = tuple(int(i) for i in order)

    def make(dataset, batch_size, drop_last, valid_label_columns=None, generator=None, seed=0):
        return OrderBatchSampler(order, dataset, batch_size, drop_last, valid_label_columns, generator, seed)

    return make
