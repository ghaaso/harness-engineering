"""The weights are used (the row's check; spec M13 point 3: each wrong span drawn is weighted by one over its
probability in the yes-or-no loss; M9 point 3: a question weighs its training weight). Shown on a fixture question
whose sampled rows are doubled.

Worked by the loss's form: an item drawn with probability 1/2 enters as 2 x its term, which is the term of the same item
written twice at probability 1. So the stand-in's question with its drawn wrong rows at p = 1/2 must give the loss and
the gradient (on every weight of the reader) of the question with those rows written twice at p = 1, under each of the
three divisor readings; and the rows once at p = 1 (what a loss that ignores the probability reads) must not. A question
of weight 2 must give what the question written twice gives, beside another question, under the two weight divisors.
The break it catches: the probability not carried from the rows into the shards, the collator or the loss; a weight
applied to the wrong item; a divisor that counts rows (then doubling rows is not weighting them).
"""
import dataclasses

import pyarrow as pa
import pyarrow.parquet as pq
import pytest
import torch

from filefind.reader.loss import DIVISORS, WeightedYesNoLoss, divisor_of
from filefind.reader.shards import ReaderCollator, ReaderShards, write_reader_shards
from filefind.rows.store import SCHEMAS

from .conftest import LENGTH


def _rows(ps, question_ids, edit):
    reader = [r for r in pq.read_table(ps.out / "reader.parquet").to_pylist() if r["question_id"] in question_ids]
    questions = [q for q in pq.read_table(ps.out / "questions.parquet").to_pylist() if q["question_id"] in question_ids]
    return edit(reader), questions


def _shards(tmp, name, reader, questions, template, tok):
    d = tmp / name
    d.mkdir()
    pq.write_table(pa.Table.from_pylist(reader, schema=SCHEMAS["reader"]), d / "reader.parquet")
    pq.write_table(pa.Table.from_pylist(questions, schema=SCHEMAS["questions"]), d / "questions.parquet")
    write_reader_shards(d, tmp / f"{name}-shards", template, tok, LENGTH, tok.pad_token_id)
    return ReaderShards(tmp / f"{name}-shards")


def _loss_grad(model, sh, qweights, batch_ids, rule):
    model.zero_grad()
    b = ReaderCollator(sh, qweights)(batch_ids)
    d = divisor_of(rule, [b["question_weights"]], [b["weights"]])
    feats = {k: v for k, v in b.items() if k not in ("labels", "weights", "question_weights")}
    loss = WeightedYesNoLoss(model)(feats, b["labels"], b["weights"], d)
    loss.backward()
    return loss.item(), torch.cat([p.grad.reshape(-1) for p in model.parameters() if p.grad is not None])


def _close(a, b):
    return abs(a[0] - b[0]) <= 1e-5 * abs(a[0]) and torch.allclose(a[1], b[1], rtol=1e-4, atol=1e-7)


@pytest.mark.parametrize("template", ["150m", "0.6b"])
def test_rows_drawn_at_half_equal_the_rows_doubled(pipeline, toks, reader, tmp_path, template):
    stored = pq.read_table(pipeline.out / "reader.parquet").to_pylist()
    q = sorted({r["question_id"] for r in stored if r["label"] == 0 and r["p"] < 1})[0]
    half = _rows(pipeline, {q}, lambda rs: [dict(r, p=0.5) if r["label"] == 0 else r for r in rs])
    twice = _rows(pipeline, {q}, lambda rs: [dict(r, p=1.0) for r in rs for _ in range(1 if r["label"] else 2)])
    once = _rows(pipeline, {q}, lambda rs: [dict(r, p=1.0) for r in rs])
    assert sum(r["label"] == 0 for r in half[0]) >= 2 and any(r["label"] == 1 for r in half[0])
    sh = {k: _shards(tmp_path, k, *v, template, toks[template]) for k, v in
          (("half", half), ("twice", twice), ("once", once))}
    model = reader(template)
    model.eval()
    for rule in DIVISORS:
        a = _loss_grad(model, sh["half"], {q: 1.0}, [q], rule)
        b = _loss_grad(model, sh["twice"], {q: 1.0}, [q], rule)
        c = _loss_grad(model, sh["once"], {q: 1.0}, [q], rule)
        assert _close(a, b), (rule, a[0], b[0])
        assert not _close(a, c), (rule, a[0], c[0])


def test_a_question_of_weight_two_is_the_question_written_twice(pipeline, shards, reader):
    sh = shards[("pipeline", "150m")]
    q1, q2 = sh.question_ids[0], sh.question_ids[1]
    model = reader("150m")
    model.eval()
    for rule in ("question_weight", "item_weight"):
        heavy = _loss_grad(model, sh, {**{q: 1.0 for q in sh.question_ids}, q1: 2.0}, [q1, q2], rule)
        twice = _loss_grad(model, sh, {q: 1.0 for q in sh.question_ids}, [q1, q1, q2], rule)
        light = _loss_grad(model, sh, {q: 1.0 for q in sh.question_ids}, [q1, q2], rule)
        assert _close(heavy, twice), rule
        assert not _close(heavy, light), rule
