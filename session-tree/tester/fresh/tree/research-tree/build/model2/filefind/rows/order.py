"""The two example orders, with the training weights written into them (spec M5 point 3, M9 point 3; CP 162-163).

M5 point 3: one example order serves both readers: every training question once, in a random order drawn with M9's
weights, and a second such order for a second pass, both written before the window; the 0.6 B reads a prefix of the
same order. M9: mb-ROWS writes the training weights into the example orders.

"A random order drawn with the weights" is built as successive drawing without replacement, each next question with
probability proportional to its weight among those left. It is drawn by Efraimidis and Spirakis's keys (u ** (1 / w),
largest first), which is that draw exactly; read as an exponential race, question a comes before question b with
probability w_a / (w_a + w_b), whatever the other questions are. The weights are mb-LABEL's `training_weights` (a
question's weight and its kind's total, by which each kind's loss is divided); a question's loss weight is their ratio.
"""
from __future__ import annotations

import dataclasses
import math

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq

from .guard import RowsError

ORDER_SCHEMA = pa.schema([
    ("pass_no", pa.int8()), ("position", pa.int64()), ("question_id", pa.string()), ("kind", pa.string()),
    ("weight", pa.float64()), ("kind_total", pa.float64()), ("loss_weight", pa.float64()),
])


def weighted_order(ids, weights: dict, rng) -> tuple:
    """Every id once, drawn in order with probability proportional to its weight among those left."""
    if not isinstance(rng, np.random.Generator):
        raise RowsError("rng must be a numpy Generator")
    ids = list(ids)
    if len(set(ids)) != len(ids):
        raise RowsError("an id is listed twice")
    for i in ids:
        w = weights.get(i)
        if not (isinstance(w, float) or isinstance(w, int)) or not math.isfinite(w) or w <= 0:
            raise RowsError(f"{i}: weight {w!r} is not a positive number; a question that trains has one")
    u = rng.random(len(ids))
    u = np.where(u > 0, u, np.finfo(float).tiny)
    keys = [math.log(float(x)) / float(weights[i]) for x, i in zip(u, ids)]   # log of u ** (1 / w)
    return tuple(i for _, i in sorted(zip(keys, ids), key=lambda t: (-t[0], t[1])))


@dataclasses.dataclass(frozen=True)
class ExampleOrders:
    first: tuple         # question ids, the first pass
    second: tuple        # the second pass
    seed: int


def example_orders(tw, kinds: dict, seed: int) -> ExampleOrders:
    """The two orders over every question of `tw` (mb-LABEL's TrainingWeights: only questions that train are in it).
    `kinds`: {question id: kind}. The second order is the next draw of the same seeded generator."""
    if not isinstance(seed, int) or isinstance(seed, bool):
        raise RowsError("seed must be an int (the orders are reproduced from it)")
    ids = sorted(tw.weight)
    missing = [q for q in ids if q not in kinds]
    if missing:
        raise RowsError(f"no kind for {missing[:3]}")
    rng = np.random.default_rng(seed)
    return ExampleOrders(weighted_order(ids, tw.weight, rng), weighted_order(ids, tw.weight, rng), seed)


def order_rows(orders: ExampleOrders, tw, kinds: dict) -> list:
    rows = []
    for pass_no, order in ((1, orders.first), (2, orders.second)):
        for pos, q in enumerate(order):
            k = kinds[q]
            if k not in tw.kind_total:
                raise RowsError(f"{q}: no total for its kind {k!r}")
            rows.append({"pass_no": pass_no, "position": pos, "question_id": q, "kind": k,
                         "weight": float(tw.weight[q]), "kind_total": float(tw.kind_total[k]),
                         "loss_weight": float(tw.weight[q]) / float(tw.kind_total[k])})
    return rows


def write_orders(path, orders: ExampleOrders, tw, kinds: dict) -> None:
    t = pa.Table.from_pylist(order_rows(orders, tw, kinds), schema=ORDER_SCHEMA)
    t = t.replace_schema_metadata({"seed": str(orders.seed)})
    pq.write_table(t, path, compression="zstd")


def read_orders(path) -> tuple:
    """(ExampleOrders, rows) read back; a file of another form raises."""
    t = pq.read_table(path)
    if not t.schema.remove_metadata().equals(ORDER_SCHEMA):
        raise RowsError(f"{path}: not an orders file (schema {t.schema})")
    rows = t.to_pylist()
    seed = int((t.schema.metadata or {})[b"seed"])
    by = {1: [], 2: []}
    for r in rows:
        by[r["pass_no"]].append((r["position"], r["question_id"]))
    first, second = (tuple(q for _, q in sorted(by[i])) for i in (1, 2))
    return ExampleOrders(first, second, seed), rows


def train_orders(questions, counts, repos, group: str, seed: int):
    """The orders of one group's training questions, as mb-LABEL's notes say they are called: the questions of the
    group's repositories, those that give a pair (`training_questions`), weighted by `training_weights`. `group` is
    stated (the trained stages train on `train`), with no default. Returns (TrainingWeights, kinds, ExampleOrders)."""
    from filefind.labels.weights import repo_of, training_questions, training_weights
    group_of = {r.repo_id: r.group for r in repos}
    qs = [q for q in questions if group_of.get(repo_of(q.question_id)) == group]
    tw = training_weights(training_questions(qs, counts), counts, repos, group)
    kinds = {q.question_id: q.kind for q in qs}
    return tw, kinds, example_orders(tw, kinds, seed)
