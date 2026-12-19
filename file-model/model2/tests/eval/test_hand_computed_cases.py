"""Hand-computed cases of the measure, the weights, the ratio, the jackknife interval and the paired gain (spec M9
points 2 to 4; CP 355-358). Every expected value is worked by hand in the comment beside it, not taken from the code.

The four-cluster draw (evalkit.four_cluster_design): S1 = {k1, k2 valid; k3 train}, p_incl 0.5; S2 = {k4, k5 valid},
p_incl 0.25. The share of S1's drawn clusters in valid is 2/3, of S2's 1, so a repository weighs
S1: 1/(0.5 x 2/3) = 3, S2: 1/(0.25 x 1) = 4 (M9 point 3).
"""
import math

import pytest
from hypothesis import given, settings, strategies as st

from evalkit import even_design, four_cluster_design, o, repo
from filefind.eval.design import Design, EvalError, build_table, group_shares
from filefind.eval.interval import TooFewClusters, join_strata, paired_gain, reading
from filefind.eval.measure import expected_share_with_ties, share_in_top_r
from filefind.eval.sample import per_tier_counts

T975_DF2 = 4.302652729911275   # t distribution, 0.975 quantile, 2 degrees of freedom (printed tables give 4.303)

# Values (tier C1, n_in_unit 1, p_draw 1 unless said):
#   k1 (gh-1): 1, 0     weights 3, 3      Y = 3,  X = 6
#   k2 (gh-2): 1        weight 3          Y = 3,  X = 3
#   k4 (gh-4): 0, 0     weights 4, 4      Y = 0,  X = 8
#   k5 (gh-5): 1 with n_in_unit 2: weight 4 x 1/2 = 2    Y = 2, X = 2
# Totals Y = 8, X = 19: the estimate is 8/19 = 0.4210526. The unweighted mean of the six values is 3/6 = 0.5.
THEN = [o("gh-1/C1/1", "gh-1", 1.0), o("gh-1/C1/2", "gh-1", 0.0), o("gh-2/C1/1", "gh-2", 1.0),
        o("gh-4/C1/1", "gh-4", 0.0), o("gh-4/C1/2", "gh-4", 0.0), o("gh-5/C1/1", "gh-5", 1.0, n_in_unit=2)]


def test_measure_share_of_right_files_in_top_r():
    # right {a, b}, R = 2, the top 2 of [a, c, b, d] is {a, c}: one of two -> 1/2
    assert share_in_top_r(["a", "c", "b", "d"], {"a", "b"}) == 0.5
    # right {c}, R = 1, the top 1 of [a, c] is {a}: 0
    assert share_in_top_r(["a", "c"], {"c"}) == 0.0
    # a right file absent from a shortlist is a miss: right {a, z}, top 2 of [a, b] -> 1/2
    assert share_in_top_r(["a", "b"], {"a", "z"}) == 0.5
    with pytest.raises(EvalError):
        share_in_top_r(["a"], set())


def test_expected_measure_with_ties():
    # uniform order over 4 candidates, right {a, b}: R/N = 2/4
    assert expected_share_with_ties([{"a", "b", "c", "d"}], {"a", "b"}) == pytest.approx(0.5)
    # blocks [{a}, {b, c, d}], right {a, b}: a fills slot 1 (1 hit); slot 2 is one of the 3 tied files, b is among
    # them: 1/3 expected hit. (1 + 1/3) / 2 = 2/3
    assert expected_share_with_ties([{"a"}, {"b", "c", "d"}], {"a", "b"}) == pytest.approx(2 / 3)


def test_group_shares_and_repository_weights():
    d = four_cluster_design()
    sh = group_shares(d.repos)
    assert sh[("S1", "valid")] == pytest.approx(2 / 3) and sh[("S1", "train")] == pytest.approx(1 / 3)
    assert sh[("S2", "valid")] == 1.0
    assert d.repo_weight("gh-1", "C1") == pytest.approx(3.0)
    assert d.repo_weight("gh-4", "C1") == pytest.approx(4.0)


def test_host_tier_weight_carries_p_depth():
    # Two repositories, p_incl 1, both valid; gh-a has p_depth 0.5, gh-b 1. Tier I1 needs host records, so
    # gh-a's I1 question weighs 1/0.5 = 2, gh-b's 1. Values 1 and 0: I1's ratio is 2/(2+1) = 2/3 (without p_depth 1/2).
    # Its C1 questions (no host records needed) weigh 1 each: values 1 and 0 -> 1/2.
    repos = {"gh-a": repo("gh-a", "ka", "S", depth="host", p_depth=0.5), "gh-b": repo("gh-b", "kb", "S", depth="host"),
             "gh-c": repo("gh-c", "kc", "S"), "gh-d": repo("gh-d", "kd", "S")}
    d = Design.for_group(repos, "valid")
    obs = [o("gh-a/I1/1", "gh-a", 1.0, "issue", "I1"), o("gh-b/I1/1", "gh-b", 0.0, "issue", "I1"),
           o("gh-a/C1/1", "gh-a", 1.0), o("gh-b/C1/1", "gh-b", 0.0),
           o("gh-c/C1/1", "gh-c", 0.0), o("gh-d/C1/1", "gh-d", 1.0)]
    r = reading(obs, d, stratum_order=["S"])
    assert r.cell_estimates[("issue", "I1")] == pytest.approx(2 / 3)
    assert r.cell_estimates[("change", "C1")] == pytest.approx(2 / 4)


def test_ratio_and_jackknife_interval_by_hand():
    r = reading(THEN, four_cluster_design(), stratum_order=["S1", "S2"])
    iv = r.combined
    assert iv.estimate == pytest.approx(8 / 19)
    assert iv.estimate != pytest.approx(0.5)  # the weights matter here: unweighted would be 3/6
    # Replicates (drop one cluster, the other cluster of its stratum x 2):
    #   drop k1: Y = 2x3 + 0 + 2 = 8,  X = 2x3 + 8 + 2 = 16 -> 1/2
    #   drop k2: Y = 2x3 + 0 + 2 = 8,  X = 2x6 + 8 + 2 = 22 -> 4/11
    #   drop k4: Y = 3 + 3 + 2x2 = 10, X = 6 + 3 + 2x2 = 13 -> 10/13
    #   drop k5: Y = 3 + 3 + 0 = 6,    X = 6 + 3 + 2x8 = 25 -> 6/25
    assert iv.replicates == pytest.approx((1 / 2, 4 / 11, 10 / 13, 6 / 25))
    # Deviations from 8/19: 3/38, -12/209, 86/247, -86/475; squares 9/1444, 144/43681, 7396/61009, 7396/225625.
    # V = 1/2 (9/1444 + 144/43681) + 1/2 (7396/61009 + 7396/225625) = 0.0047646575 + 0.0770040355 = 0.081768693
    v = 0.5 * (9 / 1444 + 144 / 43681) + 0.5 * (7396 / 61009 + 7396 / 225625)
    assert v == pytest.approx(0.081768693, abs=1e-9)
    assert iv.se == pytest.approx(math.sqrt(0.081768693), abs=1e-8)
    # df = 4 clusters - 2 strata = 2; half width 4.30265 x 0.28595226 = 1.2303533
    assert iv.df == 2 and iv.clusters == 4 and iv.strata == 2
    assert iv.low == pytest.approx(8 / 19 - 1.2303533, abs=1e-6)
    assert iv.high == pytest.approx(8 / 19 + 1.2303533, abs=1e-6)
    assert "between-stratum" in iv.note


def test_paired_gain_by_hand():
    # Now: the first question of k4 turns 0 -> 1, so k4's Y becomes 4. Totals Y 12, X 19: gain (12 - 8)/19 = 4/19.
    now = [x if x.question_id != "gh-4/C1/1" else o("gh-4/C1/1", "gh-4", 1.0) for x in THEN]
    g = paired_gain(THEN, now, four_cluster_design(), stratum_order=["S1", "S2"]).combined
    assert g.estimate == pytest.approx(4 / 19)
    # Replicates, now minus then on the same replicate:
    #   drop k1: now Y = 6 + 4 + 2 = 12, X 16 -> 3/4;   then 1/2   -> 1/4
    #   drop k2: now Y = 6 + 4 + 2 = 12, X 22 -> 6/11;  then 4/11  -> 2/11
    #   drop k4: now Y = 3 + 3 + 4 = 10, X 13 -> 10/13; then 10/13 -> 0
    #   drop k5: now Y = 3 + 3 + 8 = 14, X 25 -> 14/25; then 6/25  -> 8/25
    assert g.replicates == pytest.approx((1 / 4, 2 / 11, 0.0, 8 / 25))
    # V = 1/2 ((1/4 - 4/19)^2 + (2/11 - 4/19)^2) + 1/2 ((4/19)^2 + (8/25 - 4/19)^2)
    #   = 1/2 (0.00155817 + 0.00082416) + 1/2 (0.04432133 + 0.01198449) = 0.02934408; se 0.1713011
    assert g.se == pytest.approx(0.1713011, abs=1e-6)
    assert g.high - g.estimate == pytest.approx(T975_DF2 * 0.1713011, abs=1e-5)


def test_combined_number_is_mean_over_kinds_of_mean_over_tiers():
    # Equal weights. change/C1: values 1, 0 -> 1/2; change/C2: 1, 1 -> 1; issue/I3: 0, 0, 1, 0, 0 -> 1/5.
    # change = (1/2 + 1)/2 = 3/4; issue = 1/5; the one number (3/4 + 1/5)/2 = 0.475. (Pooled: 4/9 = 0.444.)
    d = Design.for_group(even_design(per=2), "valid")
    obs = [o("gh-1/C1/1", "gh-1", 1.0), o("gh-2/C1/1", "gh-2", 0.0),
           o("gh-3/C2/1", "gh-3", 1.0, tier="C2"), o("gh-4/C2/1", "gh-4", 1.0, tier="C2"),
           o("gh-1/I3/1", "gh-1", 0.0, "issue", "I3"), o("gh-2/I3/1", "gh-2", 0.0, "issue", "I3"),
           o("gh-3/I3/1", "gh-3", 1.0, "issue", "I3"), o("gh-4/I3/1", "gh-4", 0.0, "issue", "I3"),
           o("gh-4/I3/2", "gh-4", 0.0, "issue", "I3")]
    r = reading(obs, d, stratum_order=["S1", "S2"])
    assert r.combined.estimate == pytest.approx(0.475)
    assert r.kind_estimates == pytest.approx({"change": 0.75, "issue": 0.2})


def test_question_weight_uses_draw_probability():
    # Two clusters per stratum, equal repository weights. gh-1: one question, value 1, p_draw 1/4 -> weight 4;
    # gh-2..gh-4: value 0, p_draw 1 -> weight 1 each. Estimate 4/(4 + 3) = 4/7.
    d = Design.for_group(even_design(per=2), "valid")
    obs = [o("gh-1/C1/1", "gh-1", 1.0, p_draw=0.25), o("gh-2/C1/1", "gh-2", 0.0),
           o("gh-3/C1/1", "gh-3", 0.0), o("gh-4/C1/1", "gh-4", 0.0)]
    assert reading(obs, d, stratum_order=["S1", "S2"]).combined.estimate == pytest.approx(4 / 7)


def test_join_singleton_stratum_to_its_neighbour_in_draw_order():
    # order A, B, C. B has one cluster: joined to the next, C. C alone at the end would join B.
    assert join_strata(["A", "A", "B", "C", "C"], ["A", "B", "C"]) == ("A", "A", "B+C", "B+C", "B+C")
    assert join_strata(["A", "A", "C"], ["A", "B", "C"]) == ("A+C", "A+C", "A+C")
    with pytest.raises(EvalError):
        join_strata(["A", "X"], ["A"])            # the order must name every stratum
    with pytest.raises(TooFewClusters):
        join_strata(["A"], ["A"])


def test_checkpoint_sample_counts_per_tier():
    # 500 at most, the same number from every tier: k = 200 gives 200 + 100 + 200 = 500; k = 201 would give 502.
    assert per_tier_counts({"C1": 300, "C2": 100, "I1": 400}, 500) == {"C1": 200, "C2": 100, "I1": 200}
    # fewer than 500 in all: every question
    assert per_tier_counts({"C1": 30, "I1": 40}, 500) == {"C1": 30, "I1": 40}


def test_test_group_and_other_groups_are_refused():
    d = four_cluster_design()
    with pytest.raises(EvalError):
        Design.for_group(d.repos, "test")
    with pytest.raises(EvalError):   # gh-3 is in train: not readable in a valid reading
        reading(THEN + [o("gh-3/C1/1", "gh-3", 1.0)], d, stratum_order=["S1", "S2"])


def test_paired_reading_needs_the_same_questions():
    with pytest.raises(EvalError):
        paired_gain(THEN, THEN[:-1], four_cluster_design(), stratum_order=["S1", "S2"])


@settings(max_examples=60, deadline=None, database=None)
@given(st.lists(st.floats(0, 1), min_size=8, max_size=8), st.floats(0.1, 10))
def test_estimate_and_interval_do_not_move_when_every_weight_is_scaled(values, scale):
    # Invariance: the ratio and its replicates are unchanged when every repository's p_incl is divided by the same
    # factor (the weights all scale together). A code that normalised weights once outside the replicates, or mixed
    # weighted and unweighted totals, would move.
    def make(p):
        reps = {f"gh-{i}": repo(f"gh-{i}", f"k{i}", "AB"[i % 2], p * (0.2 + 0.1 * i)) for i in range(8)}
        return Design.for_group(reps, "valid")
    obs = [o(f"gh-{i}/C1/1", f"gh-{i}", v) for i, v in enumerate(values)]
    a = reading(obs, make(0.09), stratum_order=["A", "B"]).combined
    b = reading(obs, make(0.09 / scale), stratum_order=["A", "B"]).combined
    assert b.estimate == pytest.approx(a.estimate, abs=1e-9)
    assert b.se == pytest.approx(a.se, abs=1e-9)
    assert min(values) - 1e-12 <= a.estimate <= max(values) + 1e-12
