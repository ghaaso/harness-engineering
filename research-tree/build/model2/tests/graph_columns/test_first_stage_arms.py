"""The first-stage arms include "linear without the sampling correction" (row check 5; spec M7, M13 point 4).

Hand count of the arms M7 gives this unit: linear and trees on the same columns (2), trees without one block at a time
(A, B, C, D, E, F, G, H, R: 9), raw logarithms in place of the relative forms (on each learner: 2), the linear stage
without M13's correction (1): 14. Columns an arm reads, from the manifest's hand-derived count (5102): without D,
5102 - 1404 x 3 = 890 (D has no missing flags); without E, 5102 - 36 x 4 = 4958 (every E column may be missing); raw
logarithms, 1656 log forms + 4 flags + 130 missing flags = 1790.
"""
import dataclasses

import numpy as np

from filefind.graph.columns import column_spec, manifest
from filefind.graph.first_stage import ARMS, arm_columns, fit_linear, loss_grad, run_arms

from fixture import first_stage, with_sampled

LINEAR = dict(lr=0.5, max_steps=20, patience=5, eval_every=1)
TREES = dict(params=dict(num_leaves=4, learning_rate=0.1, min_data_in_leaf=1), truncation_level=20, max_trees=10,
             min_trees=1, patience=3)


def setup(fx):
    spec = column_spec()
    tables, rows = first_stage(fx, spec)
    train = [with_sampled(rows["q1"], 2, 0.5), rows["q3"]]
    return manifest(spec), train, [tables["q2"]]


def test_the_arms_are_the_fourteen_of_m7():
    names = [a[0] for a in ARMS]
    assert len(names) == len(set(names)) == 14
    assert "linear without the sampling correction" in names
    assert {"linear", "trees", "linear raw logarithms", "trees raw logarithms"} <= set(names)
    assert {f"trees without {b}" for b in "ABCDEFGHR"} <= set(names)


def test_each_arm_reads_its_columns():
    entries = manifest(column_spec())
    without_d = arm_columns(entries, ("without", "D"))
    assert len(without_d) == 890 and all(entries[i]["block"] != "D" for i in without_d)
    assert len(arm_columns(entries, ("without", "E"))) == 4958
    logs = arm_columns(entries, ("raw_logs",))
    assert len(logs) == 1790 and {entries[i]["form"] for i in logs} == {"log", "flag", "missing"}


def test_the_uncorrected_arm_fits_the_uncorrected_loss(fx):
    entries, train, valid = setup(fx)
    arm = next(a for a in ARMS if a[0] == "linear without the sampling correction")
    fits = run_arms(train, valid, entries, linear=LINEAR, trees=TREES, arms=(arm, ARMS[0]))
    unc, cor = fits[arm[0]], fits["linear"]
    direct = fit_linear(train, valid, corrected=False, **LINEAR)
    assert np.array_equal(unc.w, direct.w)
    assert unc.report["corrected"] is False and cor.report["corrected"] is True
    assert unc.report["train_loss"] == loss_grad(train, unc.w, corrected=False)[0]
    assert abs(loss_grad(train, unc.w, corrected=False)[0] - loss_grad(train, unc.w, corrected=True)[0]) > 1e-6


def test_every_arm_fits_on_the_fixture(fx):
    entries, train, valid = setup(fx)
    fits = run_arms(train, valid, entries, linear=LINEAR, trees=TREES)
    assert set(fits) == {a[0] for a in ARMS}
    assert fits["trees without E"].booster.num_feature() == 4958
    assert fits["trees"].report["loss"].startswith("pairwise")
