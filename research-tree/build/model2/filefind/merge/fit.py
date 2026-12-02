"""The merge: LightGBM's ranker over the merge's rows (plan row C17; spec M2 points 1, 2, 5, 6; RK 4, 5, 7 mb-MERGE).

Merge v0 is fitted on the merge-fit group over the untuned channels; merge v1 is the same recipe refitted on the
merge-fit group with the tuned S and P (M2 point 2, run by mb-POD); the merge without channel P (M7) is the same recipe
over five channels. A merge cuts the lists of other groups only: `cut_with` refuses a question of a cluster the merge
was fitted on (RK 6.1; M2: the merge-fit group shares no cluster with the training group).

Settings (M2 point 5): the library's lambdarank objective; truncation level T = the median number of files in the
frozen shortlist on the merge-fit group, a required argument (those shortlists are cut by this merge: handed back;
`truncation_from_shortlists` computes the median of lists handed in); normalisation per query on; `eval_at` = [T];
every other setting ltr.py's (mb-GCOL `LTR_FIXED`: min_data_in_leaf 20, feature and bagging fractions 0.8, bagging
every iteration, seed 1, deterministic, row-wise, 8 threads; at most 1000 trees, at least 100, patience 100); `kind`
categorical. num_leaves and learning_rate were a grid in ltr.py (a sweep, rule 9): required arguments, handed back.
Trees are added while the validation group's share of right files inside the shortlist's budget rises (CP 358): each
validation question's candidates in the merge's order, cut at the frozen list's budget, `cut.share_inside`; the
mean is weighted by the caller's weight per validation question (required: M9's measure weights or another rule,
handed back).

The rows the fit trains on (M13 point 1, M8 point 1; the review's B1): a question's right files among its candidates,
label 1, and its candidates outside its never-negative set (the table's, from mb-ROWS's guard), label 0; a file of that
set that is not right (its own patch's files, an incidental row's file, ...) has no row and is out of every pair and
every normalisation (`training_rows`). The validation group's rows are every candidate: its labels are read as they are
(M13 point 6) and the stop measure cuts every candidate.

Rows are sorted by question id and the group sizes come from that same order (RK 4.1). A question's weight (M9:
mb-LABEL `training_weights`, its weight over its kind's total) reaches LightGBM as the weight of each of its rows
(M2 point 6), and only after `row_weight_check` has shown on its fixture that the library gives a question the share
its weight says; if it does not, the fit raises (the other way, whole questions drawn by weight, is not built).
"""
from __future__ import annotations

import dataclasses
import functools
import math
import statistics

import numpy as np

from filefind.eval.measure import tie_key
from filefind.graph.first_stage.trees import LTR_FIXED, MAX_TREES, MIN_TREES, PATIENCE

from .cut import FROZEN_BUDGET, Shortlist, cut_list, share_inside
from .features import MergeError, MergeTable, check_channels, column_names

LIGHTGBM_DEFAULT_TRUNCATION = 30   # LightGBM's lambdarank_truncation_level when none is given (RK 4.2)


@dataclasses.dataclass(frozen=True)
class ListInputs:
    """What the cut needs of one question: {file: span ids best first} (rows.draw.best_spans) and {span id: tokens}."""
    spans_best_first: dict
    span_tokens: dict


@dataclasses.dataclass(frozen=True)
class MergeFit:
    name: str
    booster: object
    trees: int
    channels: tuple
    params: dict
    fit_questions: frozenset
    fit_clusters: frozenset
    report: dict


def merge_params(truncation_level: int, num_leaves: int, learning_rate: float) -> dict:
    for v, nm in ((truncation_level, "truncation_level"), (num_leaves, "num_leaves")):
        if isinstance(v, bool) or not isinstance(v, int) or v < 1:
            raise MergeError(f"{nm} must be given as a positive int, got {v!r}")
    if not (isinstance(learning_rate, (int, float)) and math.isfinite(learning_rate) and learning_rate > 0):
        raise MergeError(f"learning_rate must be given as a positive number, got {learning_rate!r}")
    return dict(LTR_FIXED, num_leaves=num_leaves, learning_rate=float(learning_rate), metric="None",
                lambdarank_truncation_level=truncation_level, lambdarank_norm=True, eval_at=[truncation_level])


def truncation_from_shortlists(shortlists) -> int:
    """M2 point 5: the median number of files in the shortlists handed in (the higher middle value of an even count,
    so that T is a list size that occurred)."""
    sizes = [len(sl.files) for sl in shortlists]
    if not sizes:
        raise MergeError("no shortlist to take the median from")
    return int(statistics.median_high(sizes))


# --- the training target at T -----------------------------------------------------------------------------------------

def ndcg_at(order, right, k: int):
    """NDCG@k with binary gains (2^1 - 1 = 1) and discount 1/log2(1 + position) (RK 1.3, 2.1) over the right files
    among the order; None when the order holds no right file (NDCG is undefined there, RK 1.3)."""
    right = set(right) & set(order)
    if not right:
        return None
    dcg = sum(1.0 / math.log2(i + 2) for i, f in enumerate(order[:k]) if f in right)
    ideal = sum(1.0 / math.log2(i + 2) for i in range(min(k, len(right))))
    return dcg / ideal


def target_loss(order, right, params: dict):
    """The training target of a fit with these settings on one question: 1 - NDCG@T, T its truncation level (the
    library's default when none is set); LambdaMART's lambdas aim at this measure (RK 1.4, 2.11, 4.2)."""
    v = ndcg_at(order, right, params.get("lambdarank_truncation_level", LIGHTGBM_DEFAULT_TRUNCATION))
    return None if v is None else 1.0 - v


# --- the weight check (M2 point 6) --------------------------------------------------------------------------------------

def _one_tree(lgb, blocks, weights=None):
    """One tree of the merge's objective on `blocks` [(labels, starting scores, feature)], one query each, with nothing
    that counts rows: no bagging or feature sampling, no minimum rows, hessian or gain per leaf, no regularisation."""
    p = dict(objective="lambdarank", lambdarank_norm=True, lambdarank_truncation_level=LIGHTGBM_DEFAULT_TRUNCATION,
             num_leaves=2, learning_rate=1.0, min_data_in_leaf=0, min_sum_hessian_in_leaf=0.0, min_gain_to_split=0.0,
             lambda_l1=0.0, lambda_l2=0.0, bagging_fraction=1.0, feature_fraction=1.0, min_data_in_bin=1,
             feature_pre_filter=False, deterministic=True, force_row_wise=True, num_threads=1, verbose=-1, seed=1)
    x = np.concatenate([b[2] for b in blocks]).reshape(-1, 1)
    d = lgb.Dataset(x, np.concatenate([b[0] for b in blocks]), group=[len(b[0]) for b in blocks],
                    init_score=np.concatenate([b[1] for b in blocks]),
                    weight=None if weights is None else np.concatenate(weights), free_raw_data=False)
    tree = lgb.train(p, d, num_boost_round=1).dump_model()["tree_info"][0]["tree_structure"]
    if "split_feature" not in tree:
        raise MergeError("the weight check's tree did not split: the fixture does not test anything")
    return {side: (tree[side]["leaf_value"], tree[side]["leaf_weight"]) for side in ("left_child", "right_child")}


@functools.lru_cache(maxsize=1)
def row_weight_check() -> dict:
    """M2 point 6's fixture check: a question whose rows are duplicated must gain exactly the share its weight says.

    Question A: four files, its right file last by the starting scores; question B: four files, its right file first.
    One feature, 1 on right files and 0 on wrong ones, so the tree's one split puts the right files of both questions
    in one leaf and the wrong files in the other; a leaf's value is -sum(g)/sum(h) and its weight sum(h) over rows from
    both questions, so it moves with A's share of the gradient. Fitted (a) with A's rows at weight 2, (b) with A
    written twice at weight 1, (c) with A at weight 1. The share is as the weight says when (a) and (b) give the same
    leaves and (c) does not."""
    import lightgbm as lgb
    a = (np.array([0.0, 0.0, 0.0, 1.0]), np.array([3.0, 2.0, 1.0, 0.0]), np.array([0.0, 0.0, 0.0, 1.0]))
    b = (np.array([1.0, 0.0, 0.0, 0.0]), np.array([3.0, 2.0, 1.0, 0.0]), np.array([1.0, 0.0, 0.0, 0.0]))
    weighted = _one_tree(lgb, [a, b], [np.full(4, 2.0), np.ones(4)])
    duplicated = _one_tree(lgb, [a, a, b])
    once = _one_tree(lgb, [a, b])

    def diff(u, v):
        return max(abs(u[s][i] - v[s][i]) / max(abs(u[s][i]), abs(v[s][i]), 1e-300) for s in u for i in (0, 1))

    d_dup, d_once = diff(weighted, duplicated), diff(weighted, once)
    return {"weighted": weighted, "duplicated": duplicated, "once": once, "relative_difference_duplicated": d_dup,
            "relative_difference_once": d_once, "passes": d_dup < 1e-6 and d_once > 1e-3}


# --- the fit --------------------------------------------------------------------------------------------------------------

def _stack(tables):
    """Every candidate of each table (the validation group's rows: read as they are, M13 point 6)."""
    X = np.vstack([t.X for t in tables])
    y = np.concatenate([[1.0 if c in t.right else 0.0 for c in t.candidates] for t in tables])
    return X, y, [len(t.candidates) for t in tables]


def training_rows(t: MergeTable):
    """The rows the merge trains on for one question (M2 point 1, M13 point 1, M8 point 1): every right file among its
    candidates, label 1, and every candidate outside its never-negative set, label 0; a file of that set that is not
    right is neither a positive nor a negative and has no row. Returns (indices into `t.candidates`, labels)."""
    if not isinstance(t.never_negative, frozenset):
        raise MergeError(f"{t.question_id}: its table carries no never-negative set (M13 point 1)")
    idx = [i for i, c in enumerate(t.candidates) if c in t.right or c not in t.never_negative]
    return np.array(idx, dtype=np.int64), np.array([1.0 if t.candidates[i] in t.right else 0.0 for i in idx])


def merge_scores(fit: MergeFit, t: MergeTable) -> np.ndarray:
    if t.channels != fit.channels:
        raise MergeError(f"{t.question_id}: its columns are for channels {t.channels}, the merge's are {fit.channels}")
    if not t.candidates:
        return np.zeros(0)
    return fit.booster.predict(t.X, num_iteration=fit.trees, raw_score=True)


def order_by(question_id: str, candidates, scores) -> list:
    """Highest score first, ties by mb-EVAL's tie key (the one key every order of the build shares)."""
    return [candidates[i] for i in sorted(range(len(candidates)),
                                          key=lambda i: (-scores[i], tie_key(question_id, candidates[i])))]


def merge_order(fit: MergeFit, t: MergeTable) -> list:
    return order_by(t.question_id, t.candidates, merge_scores(fit, t))


def cut_with(fit: MergeFit, t: MergeTable, lists: ListInputs, cluster: str, budget: int = FROZEN_BUDGET) -> Shortlist:
    """The question's shortlist cut by this merge; a question of a cluster the merge was fitted on raises."""
    if cluster in fit.fit_clusters or t.question_id in fit.fit_questions:
        raise MergeError(f"{t.question_id}: its cluster {cluster} is one the merge {fit.name} was fitted on")
    return cut_list(t.question_id, merge_order(fit, t), lists.spans_best_first, lists.span_tokens, budget)


def stop_measure(question_id, candidates, scores, right, lists: ListInputs, budget: int) -> float:
    """CP 358: the share of the question's right files inside the shortlist cut from this order at `budget`."""
    sl = cut_list(question_id, order_by(question_id, candidates, scores), lists.spans_best_first, lists.span_tokens,
                  budget)
    return share_inside(sl, right)


def fit_merge(name: str, train: dict, weights: dict, cluster_of: dict, valid: dict, valid_lists: dict,
              valid_weights: dict, *, channels, truncation_level: int, num_leaves: int, learning_rate: float,
              budget: int = FROZEN_BUDGET, max_trees: int = MAX_TREES, min_trees: int = MIN_TREES,
              patience: int = PATIENCE) -> MergeFit:
    """`train`: {question: MergeTable} of the merge-fit group, each with the question's never-negative set (its rows
    are `training_rows`); `weights`: {question: its weight over its kind's total};
    `cluster_of`: {question: cluster} of the training questions; `valid`: {question: MergeTable} of the validation
    group with `valid_lists` {question: ListInputs} and `valid_weights` {question: weight in the stop measure}."""
    import lightgbm as lgb
    channels = check_channels(channels)
    check = row_weight_check()
    if not check["passes"]:
        raise MergeError(f"LightGBM does not give a weighted question the share its weight says ({check}); M2 point "
                         "6 then draws whole questions by weight instead, which is not built here")
    params = merge_params(truncation_level, num_leaves, learning_rate)
    for group, tabs in (("training", train), ("validation", valid)):
        for q, t in tabs.items():
            if t.question_id != q or t.channels != channels:
                raise MergeError(f"{group} question {q}: its table is not one of channels {channels}")
    if set(weights) != set(train) or set(cluster_of) < set(train):
        raise MergeError("every training question needs a weight and a cluster, and only those have weights")
    if any(not (math.isfinite(w) and w > 0) for w in weights.values()):
        raise MergeError("a training weight must be a positive finite number")
    scored_valid = sorted(q for q, t in valid.items() if t.right)
    if not scored_valid or set(scored_valid) - set(valid_lists) or set(scored_valid) - set(valid_weights):
        raise MergeError("the stop measure needs validation questions with a right file, each with its lists and weight")
    tq = sorted(train)
    rows = {q: training_rows(train[q]) for q in tq}
    tabs = [train[q] for q in tq if len(rows[q][0])]
    X = np.vstack([t.X[rows[t.question_id][0]] for t in tabs])
    y = np.concatenate([rows[t.question_id][1] for t in tabs])
    sizes = [len(rows[t.question_id][0]) for t in tabs]
    w = np.concatenate([np.full(n, weights[t.question_id]) for t, n in zip(tabs, sizes)])
    kind_col = len(column_names(channels)) - 1
    dtr = lgb.Dataset(X, y, group=sizes, weight=w, categorical_feature=[kind_col], free_raw_data=False)
    vq = [q for q in scored_valid if valid[q].candidates]
    vtabs = [valid[q] for q in vq]
    Xv, yv, vsizes = _stack(vtabs)
    dva = lgb.Dataset(Xv, yv, group=vsizes, reference=dtr)
    bounds = np.cumsum([0] + vsizes)
    vw = np.array([valid_weights[q] for q in scored_valid])
    no_cand = [q for q in scored_valid if not valid[q].candidates]     # every right file missed by every channel

    def share(preds, _data):
        vals = {q: stop_measure(q, valid[q].candidates, preds[bounds[i]:bounds[i + 1]], valid[q].right,
                                valid_lists[q], budget) for i, q in enumerate(vq)}
        vals.update({q: 0.0 for q in no_cand})
        return "share_inside_budget", float(np.dot(vw, [vals[q] for q in scored_valid]) / vw.sum()), True

    booster = lgb.train(params, dtr, num_boost_round=max_trees, valid_sets=[dva], valid_names=["valid"], feval=share,
                        callbacks=[lgb.early_stopping(patience, first_metric_only=True, verbose=False)],
                        keep_training_booster=True)
    best = booster.best_iteration or booster.current_iteration()
    trees = min(max(best, min_trees), booster.current_iteration())
    fit = MergeFit(name, booster, trees, channels, params, frozenset(tq), frozenset(cluster_of[q] for q in tq), {})
    final = share(np.concatenate([merge_scores(fit, t) for t in vtabs]) if vtabs else np.zeros(0), None)[1]

    def trained_order(t):          # the question's training rows in the merge's order (the target is over these)
        idx = rows[t.question_id][0]
        return order_by(t.question_id, [t.candidates[i] for i in idx], merge_scores(fit, t)[idx])

    losses = [target_loss(trained_order(t), t.right, params) for t in tabs]
    fit.report.update({
        "fit": name, "channels": list(channels), "trees": trees, "truncation_level": truncation_level,
        "budget": budget, "valid_share_inside_budget": final, "valid_questions": len(scored_valid),
        "valid_questions_no_candidate": len(no_cand),
        "train_questions": len(tq), "train_rows": int(len(y)),
        "train_rows_never_negative": sum(len(train[q].candidates) - len(rows[q][0]) for q in tq),
        "train_questions_no_right_candidate": sum(1 for t in [train[q] for q in tq] if not (t.right & set(t.candidates))),
        "train_target_loss_at_T": float(np.mean([v for v in losses if v is not None])) if any(
            v is not None for v in losses) else None,
        "weight_check": {k: check[k] for k in ("relative_difference_duplicated", "relative_difference_once",
                                               "passes")}})
    return fit
