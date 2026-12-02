"""The more-hours rule (spec M9 points 5 and 6; CP M8) and the whole-rule simulation on flat curves and on curves
rising by the noise floor (row mb-EVAL; the learning file's points 8 to 12).

The rule's cases are built by hand from intervals; the simulation runs six jobs through the real rule. Its figures are
fixed outcomes of fixed seeds (printed with -s); the cases are stated cases, not our data: the real run's counts, run
noise and floor are measured first (spec, "What stays to be measured").
"""
import math

import pytest

from filefind.eval import simulate as S
from filefind.eval.design import EvalError
from filefind.eval.interval import Interval
from filefind.eval.rule import JOINT_LEVEL, MAIN_JOBS, MoreHoursRule, RuleNotReady, classify


def iv(est, half, level=JOINT_LEVEL):
    # 60 leave-one-out values equal to the estimate, each with its cluster: no cluster decides the sign here.
    return Interval(est, est - half, est + half, half / 2.5, level, 50, 60, 6, (est,) * 60,
                    cluster_names=tuple(f"k{i}" for i in range(60)))


# ---------------------------------------------------------------------------------------------------------------------
# The rule on hand-built intervals.


def test_joint_level_is_one_minus_alpha_over_six():
    # M9 point 5: 1 - 0.05/6 = 0.991666...
    assert JOINT_LEVEL == pytest.approx(0.9916666667)
    assert len(MAIN_JOBS) == 6


def test_classify_by_hand():
    floor = 0.01
    assert classify(iv(0.03, 0.02), floor, False) == "rising"       # low 0.01 > 0, gain 0.03 > floor
    assert classify(iv(0.008, 0.005), floor, False) == "undecided"  # low > 0 but gain under the floor
    assert classify(iv(0.004, 0.005), floor, False) == "flat"       # high 0.009 < floor
    assert classify(iv(0.02, 0.025), floor, False) == "undecided"   # low -0.005: not rising; high 0.045: not flat
    # the raised bar: gain must exceed twice the half width. 0.03 > 2 x 0.02? no -> undecided; 0.05 > 0.04 -> rising
    assert classify(iv(0.03, 0.02), floor, True) == "undecided"
    assert classify(iv(0.05, 0.02), floor, True) == "rising"


def test_no_floor_no_rule():
    with pytest.raises(RuleNotReady):
        MoreHoursRule(noise_floor=None, flat_curve_rate=0.1)


def test_a_proposal_needs_the_flat_curve_rate_and_says_the_bias():
    r = MoreHoursRule(noise_floor=0.01, flat_curve_rate=None)
    with pytest.raises(RuleNotReady):
        r.look({"hybrid": iv(0.03, 0.02)})
    r = MoreHoursRule(noise_floor=0.01, flat_curve_rate=0.07)
    res = r.look({"hybrid": iv(0.03, 0.02), "model_b": iv(0.0, 0.004)})
    assert res.propose_extension and res.jobs["hybrid"].status == "rising"
    assert "7.0%" in res.statement and "biased upward" in res.statement and "between-stratum" in res.statement


def test_a_gain_at_the_wrong_level_is_refused():
    with pytest.raises(EvalError):
        MoreHoursRule(noise_floor=0.01, flat_curve_rate=0.1).look({"hybrid": iv(0.03, 0.02, level=0.95)})


def test_card_passes_after_two_flat_looks_in_a_row_only():
    r = MoreHoursRule(noise_floor=0.01, flat_curve_rate=0.1)
    up, flat, und = iv(0.03, 0.02), iv(0.0, 0.004), iv(0.02, 0.025)
    a = r.look({"hybrid": up, "model_b": flat})
    b = r.look({"hybrid": up, "model_b": und})          # the streak breaks
    c = r.look({"hybrid": up, "model_b": flat})
    d = r.look({"hybrid": up, "model_b": flat})          # second flat in a row
    assert [x.jobs["model_b"].card_passes for x in (a, b, c, d)] == [False, False, False, True]
    with pytest.raises(EvalError):                       # a passed card is not read again
        r.look({"model_b": flat})


def test_passes_done_hands_the_card_on():
    r = MoreHoursRule(noise_floor=0.01, flat_curve_rate=0.1)
    res = r.look({"retriever": iv(0.03, 0.02)}, passes_done=["retriever"])
    assert res.jobs["retriever"].card_passes


def test_sample_grows_from_width_never_from_sign():
    # Same half width 0.02 > floor 0.01, opposite signs: both grow. Half width 0.004 < floor: no growth.
    for g in (iv(0.03, 0.02), iv(-0.03, 0.02)):
        assert MoreHoursRule(noise_floor=0.01, flat_curve_rate=0.1).look({"hybrid": g}).grow_sample
    assert not MoreHoursRule(noise_floor=0.01, flat_curve_rate=0.1).look({"hybrid": iv(0.0, 0.004)}).grow_sample


def test_bar_is_raised_after_a_weak_extension_and_applies_from_the_next_block():
    r = MoreHoursRule(noise_floor=0.01, flat_curve_rate=0.1)
    first = r.look({"hybrid": iv(0.03, 0.02)})                # rising: an extension is bought for the hybrid
    assert first.propose_extension and not first.bar_raised_now
    # In its two hours it gains 0.015 with half width 0.02: less than its interval -> raised, from the next block on.
    second = r.look({"hybrid": iv(0.015, 0.02)})
    assert second.bar_raised_now and not second.bar_in_force and "bar is raised" in second.statement
    # Next look: 0.03 +- 0.02 would be rising without the bar; with it (0.03 < 0.04) it is not.
    third = r.look({"hybrid": iv(0.03, 0.02)})
    assert third.bar_in_force and third.jobs["hybrid"].status == "undecided"


# ---------------------------------------------------------------------------------------------------------------------
# The whole rule in simulation: six jobs, 60 valid clusters in 6 strata, checkpoints every 30 minutes.

SIM = dict(clusters_per_stratum={k: 10 for k in "abcdef"}, p_incl={"a": 0.1, "b": 0.2, "c": 0.05, "d": 0.1,
                                                                    "e": 0.3, "f": 0.15},
           questions=40, questions_max=160, grow_factor=2.0, sd_cluster=0.3, base=0.5, max_looks=4)
SD_RUN = 0.01
# A stated floor for the simulation: 1.96 x sqrt(2) x the run's own sd, the 97.5th percentile of the change between
# two saves of a flat run. The real floor is measured in the smoke test.
FLOOR = 1.96 * math.sqrt(2) * SD_RUN


def test_flat_curves_with_cluster_noise_joint_level_holds_the_rate():
    # Only cluster-level run noise, which the interval sees; floor 0 so only the joint level protects. Six jobs at
    # 1 - 0.05/6 two-sided propose at most about 6 x 0.05/12 = 2.5 % on a flat curve at one look; CP's rule as
    # written (each job's 95 % lower end above zero) about 1 - 0.975^6 = 14 %.
    r = S.whole_rule(runs=400, seed=11, gain_per_two_hours=0.0, noise_floor=0.0, sd_run=0.0, sd_run_cluster=0.03,
                     **SIM)
    print("\n", r.text())
    assert r.first_look_rate <= 0.05
    assert r.cp_rule_first_look >= 0.09
    assert r.cp_rule_first_look >= 2.5 * r.first_look_rate


def test_flat_curves_with_run_noise_the_rate_shown_to_the_owner():
    # Run noise common to every repository at a checkpoint is not in the interval (I 5.9): only the floor guards
    # against it. The rate printed here is the kind of figure the proposal shows him.
    r = S.whole_rule(runs=400, seed=12, gain_per_two_hours=0.0, noise_floor=FLOOR, sd_run=SD_RUN,
                     sd_run_cluster=0.03, **SIM)
    print("\n", r.text())
    assert r.proposal_rate < r.cp_rule_first_look
    assert r.proposal_rate <= 0.25
    if r.proposal_rate > 0:   # where it fired on a flat curve, the gain it shows is above the true 0 (I 5.6)
        assert r.reported_gain_at_firing > FLOOR > r.true_gain_at_firing == 0.0


def test_curves_rising_by_the_noise_floor():
    r = S.whole_rule(runs=300, seed=13, gain_per_two_hours=FLOOR, noise_floor=FLOOR, sd_run=SD_RUN,
                     sd_run_cluster=0.03, **SIM)
    print("\n", r.text())
    assert r.stopped_while_rising <= 0.02     # a rising job is rarely stopped as flat (I 5.1)
    assert r.proposal_rate >= 0.8
    # The gain shown where the rule fired is above the curve's true gain there (I 5.6; the learning file's point 10).
    assert r.reported_gain_at_firing > r.true_gain_at_firing


def test_flat_curves_with_no_noise_never_propose():
    r = S.whole_rule(runs=50, seed=14, gain_per_two_hours=0.0, noise_floor=0.0, sd_run=0.0, sd_run_cluster=0.0,
                     **SIM)
    assert r.proposal_rate == 0.0 and r.mean_extensions == 0.0
