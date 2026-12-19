"""The first-stage arms this unit holds (spec M7, "First-stage arms on the PC") and the cross-fitting of M2 point 3.

Arms: the linear stage against the trees on the same columns; the trees without one block at a time; raw logarithms in
place of the relative forms (only the log form of each amount, flags kept; on both learners, M7 does not say which:
handed back); the linear stage without M13's sampling correction. The merge without channel P is mb-MERGE's.
Every fit, arm or fold, carries its report: recall at 200 and at 16.
"""
from __future__ import annotations

import numpy as np

from filefind.graph.columns.table import BLOCKS
from filefind.graph.columns.view import ColumnError

from .stage import fit_linear, linear_score, report
from .trees import fit_trees, trees_score

ARMS = (("linear", "linear", None, True), ("trees", "trees", None, True)) + tuple(
    (f"trees without {b}", "trees", ("without", b), True) for b in BLOCKS) + (
    ("linear raw logarithms", "linear", ("raw_logs",), True),
    ("trees raw logarithms", "trees", ("raw_logs",), True),
    ("linear without the sampling correction", "linear", None, False))


def arm_columns(entries, rule):
    """Indices of the manifest entries an arm reads; None for all of them."""
    if rule is None:
        return None
    if rule[0] == "without":
        if rule[1] not in BLOCKS:
            raise ColumnError(f"no block {rule[1]!r}")
        return np.array([i for i, e in enumerate(entries) if e["block"] != rule[1]], dtype=np.int64)
    if rule[0] == "raw_logs":
        return np.array([i for i, e in enumerate(entries) if e["form"] in ("log", "flag", "missing")], dtype=np.int64)
    raise ColumnError(f"unknown column rule {rule!r}")


def fit_arm(arm, train_rows, valid_tables, entries, *, linear, trees):
    name, learner, rule, corrected = arm
    cols = arm_columns(entries, rule)
    if learner == "linear":
        return fit_linear(train_rows, valid_tables, corrected=corrected, cols=cols, name=name, **linear)
    return fit_trees(train_rows, valid_tables, cols=cols, name=name, **trees)


def scorer(fit, entries, arm):
    cols = arm_columns(entries, arm[2])
    if arm[1] == "linear":
        return linear_score(fit.w, cols)
    return trees_score(fit.booster, fit.trees, cols)


def run_arms(train_rows, valid_tables, entries, *, linear, trees, arms=ARMS) -> dict:
    """{arm name: fit}; `linear`: lr, max_steps, patience, eval_every; `trees`: params, truncation_level (and, for a
    fixture, max_trees, min_trees, patience)."""
    return {a[0]: fit_arm(a, train_rows, valid_tables, entries, linear=linear, trees=trees) for a in arms}


def cross_fit(arm, rows, tables, fold_of, valid_tables, entries, *, linear, trees) -> dict:
    """M2 point 3: for each fold, fit on the training questions of the other folds (stopping on the validation
    questions) and score the fold's questions out of fold. `rows`, `tables`: {question_id: ...} of the training group;
    `fold_of`: {question_id: fold}, read from the one fold file (clusters to folds; not written here). Returns
    {"folds": {fold: {"fit": report on validation, "out_of_fold": report on the fold}}, "scores": {qid: array}}."""
    if set(fold_of) != set(tables) or set(rows) - set(tables):
        raise ColumnError("every training question needs a fold and a table, and every row set a table")
    out, scores = {}, {}
    for f in sorted(set(fold_of.values())):
        inside = [q for q in sorted(tables) if fold_of[q] == f]
        train = [rows[q] for q in sorted(rows) if fold_of[q] != f]
        if not train:
            raise ColumnError(f"fold {f}: no training question outside it")
        fit = fit_arm(arm, train, valid_tables, entries, linear=linear, trees=trees)
        sc = scorer(fit, entries, arm)
        for q in inside:
            scores[q] = sc(tables[q])
        out[f] = {"fit": fit.report, "out_of_fold": report(f"{arm[0]} fold {f}", [tables[q] for q in inside], sc)}
    return {"folds": out, "scores": scores}
