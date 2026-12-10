"""The trees arm (spec M13 point 4, M2 points 5 and 6): LightGBM's ranker on the linear stage's rows.

The same rows; the offset as the starting score (`init_score`); each row's weight = its question's weight over its
kind's total, times 1/pi for a sampled row; the library's pairwise loss (lambdarank), so this arm differs from the
linear stage in loss as well as in learner (its report says so). The truncation level is the caller's (M2 point 5: the
median number of files in the frozen shortlist on the merge-fit group); normalisation per query on. Every other
setting is `research-tree/build/improve/code/U1/ltr.py`'s (FIXED, at least 100 and at most 1000 trees, patience 100)
with its metric replaced: trees are added while recall at 200 on the validation questions rises. `num_leaves` and
`learning_rate` were a grid in ltr.py (a sweep, rule 9): they are the caller's and handed back.
"""
from __future__ import annotations

import dataclasses

import numpy as np

from filefind.graph.columns.view import ColumnError

from .stage import ranked, recall_at, report

LTR_FIXED = dict(objective="lambdarank", min_data_in_leaf=20, feature_fraction=0.8, bagging_fraction=0.8,
                 bagging_freq=1, seed=1, deterministic=True, force_row_wise=True, num_threads=8, verbose=-1)
MAX_TREES, MIN_TREES, PATIENCE = 1000, 100, 100
LOSS_NOTE = "pairwise lambdarank loss (the library's), not the linear stage's sampled softmax"


@dataclasses.dataclass(frozen=True)
class TreesFit:
    name: str
    booster: object
    trees: int
    report: dict


def _matrix(x, cols):
    return x if cols is None else x[:, cols]


def row_weights(r) -> np.ndarray:
    return r.weight * np.where(r.sampled, 1.0 / r.pi, 1.0)


def train_set(lgb, rows, cols=None):
    x = np.vstack([_matrix(r.X, cols) for r in rows])
    return lgb.Dataset(x, np.concatenate([r.label for r in rows]), group=[len(r.label) for r in rows],
                       init_score=np.concatenate([r.b for r in rows]),
                       weight=np.concatenate([row_weights(r) for r in rows]), free_raw_data=False)


def trees_score(booster, trees, cols=None):
    def score(t):
        if booster is None:
            return t.b.copy()
        return t.b + booster.predict(_matrix(t.X, cols), num_iteration=trees, raw_score=True)
    return score


def fit_trees(train_rows, valid_tables, *, params, truncation_level, cols=None, name="trees",
              max_trees=MAX_TREES, min_trees=MIN_TREES, patience=PATIENCE) -> TreesFit:
    import lightgbm as lgb
    if "num_leaves" not in params or "learning_rate" not in params:
        raise ColumnError("num_leaves and learning_rate must be given (ltr.py swept them; handed back)")
    if not truncation_level or truncation_level < 1:
        raise ColumnError("truncation_level must be given (M2 point 5: the frozen shortlist's median size)")
    p = dict(LTR_FIXED, **params, metric="None", lambdarank_truncation_level=int(truncation_level),
             lambdarank_norm=True)
    dtr = train_set(lgb, train_rows, cols)
    xv = np.vstack([_matrix(t.X, cols) for t in valid_tables])
    yv = np.concatenate([[1.0 if c in t.right else 0.0 for c in t.candidates] for t in valid_tables])
    dva = lgb.Dataset(xv, yv, group=[len(t.candidates) for t in valid_tables],
                      init_score=np.concatenate([t.b for t in valid_tables]), reference=dtr)
    bounds = np.cumsum([0] + [len(t.candidates) for t in valid_tables])

    def recall200(preds, _data):
        vals = [recall_at(ranked(t, preds[bounds[i]:bounds[i + 1]]), t.right, 200) for i, t in enumerate(valid_tables)]
        return "recall_at_200", float(np.mean(vals)), True

    booster = lgb.train(p, dtr, num_boost_round=max_trees, valid_sets=[dva], valid_names=["valid"], feval=recall200,
                        callbacks=[lgb.early_stopping(patience, first_metric_only=True, verbose=False)],
                        keep_training_booster=True)
    best = booster.best_iteration or booster.current_iteration()
    trees = min(max(best, min_trees), booster.current_iteration())
    rep = report(name, valid_tables, trees_score(booster, trees, cols))
    rep["loss"] = LOSS_NOTE
    return TreesFit(name, booster, trees, rep)
