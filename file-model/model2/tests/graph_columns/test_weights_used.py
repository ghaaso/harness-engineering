"""The weights are used (row check 6; spec M13 point 4, M2 point 6): shown on a fixture question whose sampled rows are
doubled.

Linear stage, exact: a wrong row drawn with probability 1/2 enters the denominator as e^s / (1/2) = e^s + e^s, so q1
with its last two wrong rows drawn at 1/2 has the loss and gradient of q1 with those two rows written twice and taken
whole. Without the correction (M7's arm) it does not. A question of weight 2 has twice the loss and gradient.
Trees arm (M2 point 6): a question whose weight is 2 must gain exactly what the question written twice gains. Inside a
question, LightGBM's pairwise loss scales a row's lambda by its weight after the pair sums, so a sampled row of weight
2 is not that row written twice (the arm differs from the linear stage in loss, M13 point 4): checked, not assumed.
Sampling: 400 unrelated wrong rows are each kept with probability min(1, 200/400) = 1/2.
"""
import dataclasses

import numpy as np

from filefind.graph.columns import column_spec, manifest
from filefind.graph.first_stage import QuestionTable, loss_grad, select_rows
from filefind.graph.first_stage.trees import train_set

from fixture import duplicated, first_stage, with_sampled


def test_linear_sampled_rows_at_half_equal_the_rows_doubled(fx):
    _, rows = first_stage(fx, column_spec())
    r = rows["q1"]
    w = np.random.default_rng(3).normal(scale=0.01, size=r.X.shape[1])
    l_s, g_s = loss_grad([with_sampled(r, 2, 0.5)], w)
    l_d, g_d = loss_grad([duplicated(r, 2)], w)
    l_1, g_1 = loss_grad([r], w)
    assert abs(l_s - l_d) < 1e-12 and np.allclose(g_s, g_d, rtol=1e-10, atol=1e-14)
    assert l_s > l_1                                    # the doubled rows weigh in the denominator
    l_u, _ = loss_grad([with_sampled(r, 2, 0.5)], w, corrected=False)
    assert abs(l_u - l_1) < 1e-12 and abs(l_u - l_s) > 1e-6
    l_2, g_2 = loss_grad([dataclasses.replace(r, weight=2.0)], w)
    assert abs(l_2 - 2 * l_1) < 1e-12 and np.allclose(g_2, 2 * g_1, rtol=1e-12, atol=1e-15)


def test_unrelated_rows_are_drawn_at_their_probability():
    n = 404
    cands = tuple(f"f{i:03d}.py" for i in range(n))
    t = QuestionTable("syn/1", "issue", cands, np.zeros((n, 2)), np.zeros(n), np.zeros(n, dtype=bool),
                      frozenset({"f000.py", "f001.py"}))
    r = select_rows(t, {"f002.py", "f003.py"}, np.random.default_rng(5), weight=1.0)
    drawn = r.sampled.sum()
    assert r.label.sum() == 2 and 150 < drawn < 250
    assert np.all(r.pi[r.sampled] == 0.5) and np.all(r.pi[~r.sampled] == 1.0)


# Three columns with distinct values: with the fixture's 5102 columns, most of them monotone copies of each other, a
# split is a tie among many features and the rounding of a gradient sum picks one; the weighting is what is checked.
# min_data_in_leaf 0: the library's count check estimates counts from hessians (see the characterisation below).
COLS = ("A.change.inv.d365.log", "G.span_bm25.log", "H.own_sum.log")


def _cols():
    names = [e["name"] for e in manifest(column_spec())]
    return np.array([names.index(c) for c in COLS])


def _train(rows, params):
    import lightgbm as lgb
    p = dict(objective="lambdarank", metric="None", num_leaves=4, learning_rate=0.1, min_data_in_leaf=0,
             min_data_in_bin=1, feature_fraction=1.0, bagging_fraction=1.0, bagging_freq=0, seed=1,
             deterministic=True, force_row_wise=True, num_threads=1, verbose=-1, lambdarank_truncation_level=20)
    p.update(params)
    return lgb.train(p, train_set(lgb, rows, _cols()), num_boost_round=8)


def _predict(booster, tables):
    return np.concatenate([booster.predict(t.X[:, _cols()], raw_score=True) for t in tables.values()])


def test_trees_question_weight_equals_the_question_written_twice(fx):
    tables, rows = first_stage(fx, column_spec())
    q1, q3 = rows["q1"], rows["q3"]
    heavy = _train([dataclasses.replace(q1, weight=2.0), q3], {})
    twice = _train([q1, q1, q3], {})
    light = _train([q1, q3], {})
    assert np.allclose(_predict(heavy, tables), _predict(twice, tables), rtol=1e-9, atol=1e-12)
    assert not np.allclose(_predict(heavy, tables), _predict(light, tables), rtol=1e-6, atol=1e-9)
    # Characterisation (handed back): LightGBM checks min_data_in_leaf on leaf counts it estimates from the hessian
    # sums, so with the check on (ltr.py has 20) a weight of 2 allows other splits than the question written twice.
    heavy1 = _train([dataclasses.replace(q1, weight=2.0), q3], {"min_data_in_leaf": 1})
    twice1 = _train([q1, q1, q3], {"min_data_in_leaf": 1})
    assert not np.allclose(_predict(heavy1, tables), _predict(twice1, tables), rtol=1e-6, atol=1e-9)


def test_trees_sampled_row_weight_is_used_and_is_not_duplication(fx):
    tables, rows = first_stage(fx, column_spec())
    q1, q3 = rows["q1"], rows["q3"]
    half = _train([with_sampled(q1, 2, 0.5), q3], {})
    one = _train([with_sampled(q1, 2, 1.0), q3], {})
    dup = _train([duplicated(q1, 2), q3], {})
    assert not np.allclose(_predict(half, tables), _predict(one, tables), rtol=1e-6, atol=1e-9)
    assert not np.allclose(_predict(half, tables), _predict(dup, tables), rtol=1e-6, atol=1e-9)
