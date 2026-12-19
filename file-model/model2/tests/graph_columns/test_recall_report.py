"""Recall at 200 and at 16 is reported for every fit (row check 4; spec M2 points 3 and 5).

Hand-worked: 300 files scored 300, 299, ..., 1 (so file i is at rank i + 1); the right files are f000, f016 and f249,
at ranks 1, 17 and 250. In the top 16 is one of three: 1/3; in the top 200, two of three: 2/3.
The trees stop on recall at 200 computed from the scores the library holds for the validation questions; those must
be the offset plus the trees (the starting score included), or the stop reads another order than the report.
"""
import numpy as np

from filefind.graph.columns import column_spec, manifest
from filefind.graph.first_stage.trees import train_set
from filefind.graph.first_stage import ARMS, QuestionTable, cross_fit, fit_linear, fit_trees, recall_at, report

from fixture import first_stage, with_sampled

LINEAR = dict(lr=0.5, max_steps=20, patience=5, eval_every=1)
TREES = dict(params=dict(num_leaves=4, learning_rate=0.1, min_data_in_leaf=1), truncation_level=20, max_trees=10,
             min_trees=1, patience=3)


def test_hand_worked_recall():
    cands = tuple(f"f{i:03d}" for i in range(300))
    t = QuestionTable("syn/r", "issue", cands, np.zeros((300, 1)), np.zeros(300), np.zeros(300, dtype=bool),
                      frozenset({"f000", "f016", "f249"}))
    rep = report("hand", [t], lambda tt: np.arange(300, 0, -1, dtype=np.float64))
    assert rep["recall_at_16"] == 1 / 3 and rep["recall_at_200"] == 2 / 3
    assert rep["per_question"]["syn/r"] == {"recall_at_200": 2 / 3, "recall_at_16": 1 / 3}
    assert recall_at(list(cands), {"f000", "missing.py"}, 16) == 0.5      # a right file not ranked is a miss


def _has_both(rep, n):
    assert rep["questions"] == n and len(rep["per_question"]) == n
    for k in ("recall_at_200", "recall_at_16"):
        assert 0.0 <= rep[k] <= 1.0
        assert all(k in v for v in rep["per_question"].values())


def test_every_fit_and_every_fold_reports_both(fx):
    spec = column_spec()
    entries = manifest(spec)
    tables, rows = first_stage(fx, spec)
    train = [with_sampled(rows["q1"], 2, 0.5), rows["q3"]]
    valid = [tables["q2"]]
    _has_both(fit_linear(train, valid, **LINEAR).report, 1)
    tr = fit_trees(train, valid, **TREES)
    _has_both(tr.report, 1)
    rows_by_q = {"fx/q1": train[0], "fx/q3": train[1]}
    tables_by_q = {"fx/q1": tables["q1"], "fx/q3": tables["q3"]}
    for arm in (ARMS[0], ARMS[1]):
        cf = cross_fit(arm, rows_by_q, tables_by_q, {"fx/q1": 0, "fx/q3": 1}, valid, entries, linear=LINEAR,
                       trees=TREES)
        assert set(cf["folds"]) == {0, 1} and set(cf["scores"]) == {"fx/q1", "fx/q3"}
        for f in cf["folds"].values():
            _has_both(f["fit"], 1)
            _has_both(f["out_of_fold"], 1)


def test_the_stop_reads_the_offset_plus_the_trees(fx):
    """Characterisation of the library (the stop's assumption): the scores LightGBM hands a custom metric for a
    validation set built with init_score are the init score plus the trees."""
    import lightgbm as lgb
    tables, rows = first_stage(fx, column_spec())
    seen = []

    def grab(preds, _data):
        seen.append(np.array(preds))
        return "grab", 0.0, True

    dtr = train_set(lgb, [rows["q1"], rows["q3"]])
    t = tables["q2"]
    dva = lgb.Dataset(t.X, np.zeros(len(t.candidates)), group=[len(t.candidates)], init_score=t.b, reference=dtr)
    b = lgb.train(dict(objective="lambdarank", metric="None", num_leaves=4, min_data_in_leaf=1, verbose=-1, seed=1,
                       deterministic=True, num_threads=1), dtr, num_boost_round=3, valid_sets=[dva], feval=grab)
    assert np.allclose(seen[-1], t.b + b.predict(t.X, raw_score=True), rtol=1e-9, atol=1e-12)
    assert np.abs(t.b).max() > 0                       # the offset is not zero here, so leaving it out would show
