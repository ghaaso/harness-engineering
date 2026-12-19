"""The leave-one-out report (row mb-EVAL; spec M9 "Why" and "Refuted if": one cluster's removal changes a gain's sign at
a look, and the proposal names that cluster; learning I 4.2, 4.4 and point 5 of the intervals file for mb-EVAL).

The report gives G, the questions per cluster (min, median, max), each cluster's pull (its share of the total weight:
size times weight, I 4.2 derived), the statistic with the cluster left out (its jackknife replicate: the stratum's
other clusters weigh n/(n - 1)), the effective number of clusters 1/sum(pull^2), and for a gain the clusters whose
removal changes its sign. Every expected value is worked by hand in the comment beside it.

The breaks these catch: a pull that ignores size or weight; a median or effective count computed wrong; a replicate
that drops a cluster without re-weighting its stratum; a sign test that reads "below zero" instead of "the other
sign"; a rule statement that never names the deciding cluster.
"""
import pytest
from hypothesis import event, given, settings, strategies as st

from evalkit import even_design, o, repo
from filefind.eval.design import Design, EvalError, build_table
from filefind.eval.interval import Interval, deciding_clusters, leave_one_out, paired_gain
from filefind.eval.rule import JOINT_LEVEL, MoreHoursRule


def _qs(rid, values):
    return [o(f"{rid}/C1/{i}", rid, v) for i, v in enumerate(values, 1)]


def test_report_of_a_gain_by_hand():
    # Equal weights (p_incl 1, every cluster valid), one question per cluster; S1 = {k1, k2}, S2 = {k3, k4}.
    #   then: k1 0.5, k2 0.5, k3 0.0, k4 0.5     now: k1 0.4, k2 0.4, k3 1.0, k4 0.4
    # Gain = 2.2/4 - 1.5/4 = 0.55 - 0.375 = 0.175.
    # Leave one out (the other cluster of its stratum x 2):
    #   k1 out: then (2x0.5 + 0 + 0.5)/4 = 0.375, now (2x0.4 + 1.0 + 0.4)/4 = 0.55 -> 0.175
    #   k2 out: the same, 0.175
    #   k3 out: then (0.5 + 0.5 + 2x0.5)/4 = 0.5, now (0.4 + 0.4 + 2x0.4)/4 = 0.4 -> -0.1 (the sign flips)
    #   k4 out: then (0.5 + 0.5 + 0)/4 = 0.25, now (0.4 + 0.4 + 2x1.0)/4 = 0.7 -> 0.45
    # Pulls 1/4 each; effective clusters 1/(4 x 1/16) = 4.
    design = Design.for_group(even_design(("S1", "S2"), per=2), "valid")
    then = [o("gh-1/C1/1", "gh-1", 0.5), o("gh-2/C1/1", "gh-2", 0.5), o("gh-3/C1/1", "gh-3", 0.0),
            o("gh-4/C1/1", "gh-4", 0.5)]
    now = [o("gh-1/C1/1", "gh-1", 0.4), o("gh-2/C1/1", "gh-2", 0.4), o("gh-3/C1/1", "gh-3", 1.0),
           o("gh-4/C1/1", "gh-4", 0.4)]
    r = leave_one_out(build_table([then, now], design), stratum_order=["S1", "S2"], gain=True)
    assert r.estimate == pytest.approx(0.175)
    assert [x.cluster for x in r.rows] == ["k1", "k2", "k3", "k4"]
    assert [x.without for x in r.rows] == pytest.approx([0.175, 0.175, -0.1, 0.45])
    assert [x.flips_sign for x in r.rows] == [False, False, True, False]
    assert r.deciding == ("k3",)
    assert [x.pull for x in r.rows] == pytest.approx([0.25] * 4)
    assert r.effective_clusters == pytest.approx(4.0)
    assert (r.G, r.questions_min, r.questions_median, r.questions_max) == (4, 1, 1, 1)
    assert [x.stratum for x in r.rows] == ["S1", "S1", "S2", "S2"]
    text = r.text()
    assert "FLIPS SIGN" in text and "deciding clusters" in text and "k3" in text.splitlines()[-1]


def test_report_of_a_reading_with_unequal_sizes_and_weights_by_hand():
    # S1 = {k1, k2} p_incl 1 (weight 1); S2 = {k3, k4} p_incl 0.5 (weight 1/0.5 = 2). Sizes 1, 2, 3, 6 questions.
    #   k1: one question 1.0      X = 1,  Y = 1
    #   k2: two questions 0.0     X = 2,  Y = 0
    #   k3: three questions 1.0   X = 6,  Y = 6
    #   k4: six questions 0.0     X = 12, Y = 0      totals X 21, Y 7: estimate 1/3 (unweighted: 4/12 = 1/3 too,
    #   so the replicates below are what tells the weights apart).
    # Leave one out:
    #   k1 out (k2 x 2): Y 0 + 6 + 0 = 6,  X 4 + 6 + 12 = 22 -> 3/11
    #   k2 out (k1 x 2): Y 2 + 6 + 0 = 8,  X 2 + 6 + 12 = 20 -> 2/5
    #   k3 out (k4 x 2): Y 1 + 0 + 0 = 1,  X 1 + 2 + 24 = 27 -> 1/27
    #   k4 out (k3 x 2): Y 1 + 0 + 12 = 13, X 1 + 2 + 12 = 15 -> 13/15
    # Pulls 1/21, 2/21, 6/21, 12/21; sum of squares (1 + 4 + 36 + 144)/441 = 185/441; effective 441/185 = 2.38378.
    # Median of the sizes 1, 2, 3, 6 is 2.5. A reading (not a gain) names no deciding cluster.
    repos = {r.repo_id: r for r in [repo("gh-1", "k1", "S1", 1.0), repo("gh-2", "k2", "S1", 1.0),
                                    repo("gh-3", "k3", "S2", 0.5), repo("gh-4", "k4", "S2", 0.5)]}
    obs = _qs("gh-1", [1.0]) + _qs("gh-2", [0.0] * 2) + _qs("gh-3", [1.0] * 3) + _qs("gh-4", [0.0] * 6)
    r = leave_one_out(build_table([obs], Design.for_group(repos, "valid")), stratum_order=["S1", "S2"], gain=False)
    assert r.estimate == pytest.approx(1 / 3)
    assert [x.without for x in r.rows] == pytest.approx([3 / 11, 2 / 5, 1 / 27, 13 / 15])
    assert [x.weight for x in r.rows] == pytest.approx([1, 2, 6, 12])
    assert [x.pull for x in r.rows] == pytest.approx([1 / 21, 2 / 21, 6 / 21, 12 / 21])
    assert r.effective_clusters == pytest.approx(441 / 185)
    assert (r.G, r.questions_min, r.questions_median, r.questions_max) == (4, 1, 2.5, 6)
    assert r.deciding == () and not any(x.flips_sign for x in r.rows)


def _dominant():
    # Ten clusters c01..c10, weight 1 each; S1 = c01..c05, S2 = c06..c10. c01 holds 15 questions, the others one.
    #   then: c01's questions 0.0, the others 0.5      now: c01's 0.2, the others 0.4
    # X: c01 15, others 1 -> 24. Gain = (15 x 0.2 + 9 x (-0.1))/24 = 2.1/24 = 0.0875.
    reps = {f"gh-{i:02d}": repo(f"gh-{i:02d}", f"c{i:02d}", "S1" if i <= 5 else "S2") for i in range(1, 11)}
    then = _qs("gh-01", [0.0] * 15) + [x for i in range(2, 11) for x in _qs(f"gh-{i:02d}", [0.5])]
    now = _qs("gh-01", [0.2] * 15) + [x for i in range(2, 11) for x in _qs(f"gh-{i:02d}", [0.4])]
    return Design.for_group(reps, "valid"), then, now


def test_one_dominant_cluster_is_named():
    # Leave one out (the stratum's other four clusters x 5/4):
    #   c01 out: change in Y = 4 x 1.25 x (-0.1) + 5 x (-0.1) = -1.0; X = 4 x 1.25 + 5 = 10 -> -0.1 (the sign flips)
    #   c02 out: change in Y = 1.25 x (3.0 - 0.3) - 0.5 = 2.875; X = 1.25 x 18 + 5 = 27.5 -> 23/220 = 0.1045455
    #   c06 out: change in Y = 3.0 - 0.4 - 1.25 x 0.4 = 2.1; X = 15 + 4 + 5 = 24 -> 0.0875 (S2 moves as one)
    # Pull of c01 15/24 = 0.625, of each other 1/24; effective 1/(225/576 + 9/576) = 576/234 = 2.461538.
    # Sizes: min 1, median 1, max 15.
    design, then, now = _dominant()
    r = leave_one_out(build_table([then, now], design), stratum_order=["S1", "S2"], gain=True)
    assert r.estimate == pytest.approx(0.0875)
    w = {x.cluster: x.without for x in r.rows}
    assert (w["c01"], w["c02"], w["c06"]) == pytest.approx((-0.1, 23 / 220, 0.0875))
    assert r.deciding == ("c01",)
    assert {x.cluster: x.pull for x in r.rows}["c01"] == pytest.approx(0.625)
    assert r.effective_clusters == pytest.approx(576 / 234)
    assert (r.G, r.questions_min, r.questions_median, r.questions_max) == (10, 1, 1, 15)
    assert r.text().splitlines()[1].split()[0] == "c01"      # the report lists the largest pull first


def test_the_rule_names_the_deciding_cluster_at_the_look():
    # At one look: "retriever" rises by 0.2 on every question (every replicate 0.2: rising, so a proposal is put);
    # "hybrid" is the dominant case above: its interval holds zero (undecided), and its sign rests on c01. The
    # statement put to the owner names c01 for hybrid and no cluster for retriever.
    design, then, now = _dominant()
    up = [o(x.question_id, x.repo_id, x.value + 0.2) for x in then]
    gains = {"retriever": paired_gain(then, up, design, stratum_order=["S1", "S2"], level=JOINT_LEVEL).combined,
             "hybrid": paired_gain(then, now, design, stratum_order=["S1", "S2"], level=JOINT_LEVEL).combined}
    res = MoreHoursRule(noise_floor=0.01, flat_curve_rate=0.07).look(gains)
    assert res.propose_extension and res.jobs["retriever"].status == "rising"
    assert res.jobs["hybrid"].status == "undecided"
    assert res.deciding == {"retriever": (), "hybrid": ("c01",)}
    named = [ln for ln in res.statement.splitlines() if "rests on one cluster" in ln]
    assert len(named) == 1 and named[0].startswith("hybrid") and "c01" in named[0]


def test_an_interval_without_its_clusters_cannot_say_who_decides():
    # No silent fallback: leave-one-out values with no cluster names (or none at all) raise.
    bare = Interval(0.1, -0.1, 0.3, 0.05, 0.95, 2, 4, 2, (0.1, -0.2, 0.1, 0.1))
    with pytest.raises(EvalError):
        deciding_clusters(bare)
    with pytest.raises(EvalError):
        deciding_clusters(Interval(0.1, -0.1, 0.3, 0.05, 0.95, 2, 4, 2, ()))


@st.composite
def gain_case(draw):
    """2 or 3 strata of 2 to 4 clusters, 1 to 3 questions each, p_incl per stratum 1, 0.5 or 0.25; values on a coarse
    grid so that zero gains and zero replicates occur."""
    vals = st.sampled_from([0.0, 0.25, 0.5, 0.75, 1.0])
    reps, then, now, n = {}, [], [], 0
    nstrata = draw(st.integers(2, 3))
    for s in range(nstrata):
        p = draw(st.sampled_from([1.0, 0.5, 0.25]))
        for _ in range(draw(st.integers(2, 4))):
            n += 1
            rid = f"gh-{n:02d}"
            reps[rid] = repo(rid, f"k{n:02d}", f"S{s}", p)
            for q in range(draw(st.integers(1, 3))):
                then.append(o(f"{rid}/C1/{q}", rid, draw(vals)))
                now.append(o(f"{rid}/C1/{q}", rid, draw(vals)))
    return Design.for_group(reps, "valid"), then, now, [f"S{s}" for s in range(nstrata)]


@settings(max_examples=200, deadline=None, database=None)
@given(gain_case())
def test_swapping_the_two_checkpoints_names_the_same_clusters(case):
    # Metamorphic: now - then and then - now are negatives of each other on every replicate, so the clusters whose
    # removal changes the sign are the same. A sign test written as "the replicate is below zero" fails this whenever
    # the gain is negative.
    design, then, now, order = case
    a = leave_one_out(build_table([then, now], design), stratum_order=order, gain=True)
    b = leave_one_out(build_table([now, then], design), stratum_order=order, gain=True)
    assert b.deciding == a.deciding
    assert b.estimate == pytest.approx(-a.estimate, abs=1e-12)
    assert [x.without for x in b.rows] == pytest.approx([-x.without for x in a.rows], abs=1e-12)


@settings(max_examples=200, deadline=None, database=None)
@given(gain_case())
def test_a_cluster_that_decides_the_sign_puts_zero_inside_the_interval(case):
    # Derived by hand: if leaving out cluster j gives a value r_j of the other sign (or zero), then |r_j - est| >= |est|,
    # and the jackknife variance holds the term (n_h - 1)/n_h x (r_j - est)^2 >= est^2 / 2 (n_h >= 2 after joining), so
    # se >= |est|/sqrt(2). The t quantile at 95 % is at least 1.96 > sqrt(2), so the interval holds zero: a job whose
    # sign rests on one cluster is never "rising", and the rule never proposes hours on it.
    design, then, now, order = case
    g = paired_gain(then, now, design, stratum_order=order).combined
    event("a cluster decides the sign" if deciding_clusters(g) else "no cluster decides the sign")
    if deciding_clusters(g):
        assert g.low <= 0 <= g.high
