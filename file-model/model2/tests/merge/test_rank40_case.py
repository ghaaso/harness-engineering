"""The rank-40 case: a right file moved from rank 40 to above the cut changes the training loss (spec M2 point 5 and
units; RK 1.3, 1.4, 4.2, 5.2, 7 mb-MERGE point 5: the truncation level and the target measure are set from the cut,
not from a default; the silent mistake is LightGBM's defaults, truncation 30 and eval_at 1 to 5, which train and stop
the merge for the top while the reader reads the whole list).

The fixture's cut holds 36 files: 60 files in the merge's order, one span of 100 tokens each, a budget of 3,600
tokens. The truncation level is the median number of files of the shortlists (M2 point 5): 36. The right file sits at
rank 40 (below the cut) and is then moved to rank 36 (the last place above it), the files between moving down one.

Worked by hand. Training target at T = 36, 1 - NDCG@36 with binary gains and discount 1/log2(1 + rank):
- rank 40: no right file in the top 36, DCG = 0, loss = 1;
- rank 36: DCG = 1/log2(37) = 1/5.20945 = 0.191959; the ideal DCG with one right file = 1/log2(2) = 1;
  loss = 1 - 0.191959 = 0.808041.
At LightGBM's default truncation 30 both ranks lie beyond the top 30: the loss is 1 in both (the move is not seen).
Stop measure (the share of right files inside the shortlist cut at the budget): 0 at rank 40, 1 at rank 36; NDCG@5,
the default eval_at, is 0 in both.

The breaks these catch: the truncation level left at the library's default or set apart from the cut; eval_at at
its default; a stop measure that does not read the cut.
"""
import math

import numpy as np
from hypothesis import given, settings, strategies as st

from mergefx import merge_question
from filefind.merge import fit as F
from filefind.merge.cut import cut_list
from filefind.merge.features import CHANNELS

FILES = [f"src/f{i:02d}.py" for i in range(1, 61)]
LISTS = F.ListInputs({f: [f + "#1"] for f in FILES}, {f + "#1": 100 for f in FILES})
BUDGET = 3600
RIGHT = {"src/f40.py"}


def order_with_right_at(rank):
    rest = [f for f in FILES if f not in RIGHT]
    return rest[:rank - 1] + sorted(RIGHT) + rest[rank - 1:]


def scores_for(order):
    """Scores that give `order` (the first file the highest)."""
    return np.array([float(len(order) - order.index(f)) for f in FILES])


def test_the_move_above_the_cut_changes_the_training_loss():
    at40, at36 = order_with_right_at(40), order_with_right_at(36)
    assert at40.index("src/f40.py") == 39 and at36.index("src/f40.py") == 35
    cuts = [cut_list(f"q{i}", order, LISTS.spans_best_first, LISTS.span_tokens, BUDGET) for i, order in
            enumerate([at40, at36, FILES])]
    assert [len(sl.files) for sl in cuts] == [36, 36, 36]
    T = F.truncation_from_shortlists(cuts)
    assert T == 36
    params = F.merge_params(T, num_leaves=7, learning_rate=0.1)
    assert params["lambdarank_truncation_level"] == 36 and params["eval_at"] == [36]
    assert F.target_loss(at40, RIGHT, params) == 1.0
    assert math.isclose(F.target_loss(at36, RIGHT, params), 1 - 1 / math.log2(37), rel_tol=1e-12)
    assert math.isclose(F.target_loss(at36, RIGHT, params), 0.808041, abs_tol=1e-6)
    # the stop measure reads the cut: 0 below it, 1 above it
    assert F.stop_measure("q", FILES, scores_for(at40), RIGHT, LISTS, BUDGET) == 0.0
    assert F.stop_measure("q", FILES, scores_for(at36), RIGHT, LISTS, BUDGET) == 1.0
    # what the library's defaults would see: nothing (truncation 30; eval_at 1 to 5)
    default = {k: v for k, v in params.items() if k not in ("lambdarank_truncation_level", "eval_at")}
    assert F.target_loss(at40, RIGHT, default) == F.target_loss(at36, RIGHT, default) == 1.0
    assert F.ndcg_at(at40, RIGHT, 5) == F.ndcg_at(at36, RIGHT, 5) == 0.0


def test_the_fit_hands_the_library_the_cut_s_truncation_level():
    rng = np.random.default_rng(40)
    train, valid, vlists = {}, {}, {}
    for i in range(12):
        t, _ = merge_question(rng, f"m{i // 3}r0/q{i}", 50, 2)
        train[t.question_id] = t
    for i in range(4):
        t, li = merge_question(rng, f"v{i}r0/q{i}", 50, 2)
        valid[t.question_id], vlists[t.question_id] = t, li
    fit = F.fit_merge("merge v0", train, {q: 1.0 for q in train}, {q: q.split("r")[0] for q in train}, valid,
                      vlists, {q: 1.0 for q in valid}, channels=CHANNELS, truncation_level=36, num_leaves=7,
                      learning_rate=0.1, budget=3000)
    assert fit.booster.params["lambdarank_truncation_level"] == 36
    assert fit.booster.params["lambdarank_norm"] is True and fit.booster.params["objective"] == "lambdarank"
    assert fit.report["truncation_level"] == 36 and fit.report["train_target_loss_at_T"] is not None


@settings(max_examples=200, deadline=None)
@given(st.integers(31, 59).flatmap(lambda c: st.tuples(st.just(c), st.integers(c + 1, 60), st.integers(1, c))))
def test_any_move_across_the_cut_is_seen(case):
    c, below, above = case
    lists = F.ListInputs(LISTS.spans_best_first, LISTS.span_tokens)
    params = F.merge_params(c, num_leaves=7, learning_rate=0.1)        # the cut holds c files: T = c
    lo, hi = order_with_right_at(below), order_with_right_at(above)
    assert F.target_loss(lo, RIGHT, params) == 1.0 > F.target_loss(hi, RIGHT, params)
    assert F.stop_measure("q", FILES, scores_for(lo), RIGHT, lists, 100 * c) == 0.0
    assert F.stop_measure("q", FILES, scores_for(hi), RIGHT, lists, 100 * c) == 1.0
