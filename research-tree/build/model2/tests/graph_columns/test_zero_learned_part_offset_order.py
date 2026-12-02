"""With no trees and zero weights the order is the offset's (row check 3; spec M1 "The offset b", A7.c.1).

Hand-worked offsets (M1: change log(1 + baseline 1); task words log(1 + baseline 5), a named file the question's
largest such value plus its named weight; error 1 + 1/depth for a trace file, else 0):
- q2, an error whose frames are core.py (text first) then extra.py (text last, the innermost): extra.py 1 + 1/1 = 2,
  core.py 1 + 1/2 = 1.5, every other file 0; so extra.py, core.py, then the five others by the shared tie key.
- q1, a change: pkg/util.py's canonical count is 0.47063 (worked in test_columns_bruteforce_asof.py), so its offset is
  log(1.47063) = 0.38569; the order is that of the canonical count (log is increasing), ties by the tie key.
- q3, task words: core.py is named (the identifier Engine is defined there only, weight 1), so it comes first; the
  rest follow their best span BM25.
"""
import math

import numpy as np

from filefind.eval.measure import tie_key
from filefind.graph.columns import column_spec, raw_columns
from filefind.graph.first_stage import question_table, ranked
from filefind.graph.first_stage.stage import linear_score
from filefind.graph.first_stage.trees import trees_score


def by_key(qid, values):
    """The order of `values` (path -> number), highest first, ties by the shared key: written out here."""
    return sorted(values, key=lambda p: (-values[p], tie_key(qid, p)))


def tables(fx):
    spec = column_spec()
    out = {}
    for q in ("q1", "q2", "q3"):
        raw = raw_columns(fx[q][0])
        out[q] = (raw, question_table(raw, spec, right=()))
    return out


def test_zero_weights_and_no_trees_give_the_offsets_order(fx):
    for q, (raw, t) in tables(fx).items():
        zero = linear_score(np.zeros(t.X.shape[1]))
        assert ranked(t, zero(t)) == ranked(t, trees_score(None, 0)(t)) == ranked(t, t.b), q
        assert np.array_equal(zero(t), t.b), q


def test_hand_worked_offsets(fx):
    tb = tables(fx)
    raw, t = tb["q2"]
    others = {p: 0.0 for p in t.candidates if p not in ("pkg/extra.py", "pkg/core.py")}
    want = ["pkg/extra.py", "pkg/core.py"] + by_key(t.question_id, others)
    assert ranked(t, linear_score(np.zeros(t.X.shape[1]))(t)) == want
    assert t.b[t.candidates.index("pkg/extra.py")] == 2.0 and t.b[t.candidates.index("pkg/core.py")] == 1.5
    raw, t = tb["q1"]
    assert abs(t.b[t.candidates.index("pkg/util.py")] - math.log(1.47063)) < 5e-5
    count = dict(zip(t.candidates, raw.cols["A.change.inv.d365"]))
    assert ranked(t, linear_score(np.zeros(t.X.shape[1]))(t)) == by_key(t.question_id, count)
    raw, t = tb["q3"]
    words = {p: v for p, v in zip(t.candidates, raw.cols["G.span_bm25"]) if p != "pkg/core.py"}
    assert ranked(t, linear_score(np.zeros(t.X.shape[1]))(t)) == ["pkg/core.py"] + by_key(t.question_id, words)
