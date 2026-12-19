"""lambda moves when alpha moves (spec M12 point 4; the row's check): a larger level gives a strictly smaller lambda on
a simulated half B; lambda never rises with alpha (property); lambda is the smallest grid value whose bound is <= alpha,
the bound one grid step below being above alpha; and a case worked by hand.

Breaks caught: the bound without its w' term or without its 1/(n + 1) part; the largest qualifying lambda taken for the
smallest; the shift's direction reversed (a larger lambda sending less); alpha ignored.

The property uses Hypothesis (from the build's list), after the property-based-testing skill of Trail of Bits
(trailofbits/skills, CC-BY-SA-4.0)."""
import math

import numpy as np
import pytest
from hypothesis import given, settings, strategies as st

from calibkit import small_set
from filefind.calib import simulate as sim
from filefind.calib.costs import CostRule
from filefind.calib.shift import Units, shift

RULE = CostRule(C=1900, actions=2, turn_cost=None)
TV = (300, 1000, 3000)


def half_b(seed, n=40):
    rng = np.random.default_rng(seed)
    return sim.world(rng, mu_unit=np.zeros(n), q_per_unit=10, needed_per_q=3, sd_repo=1.0, t_values=TV, s=30,
                     half="B", unneeded_per_q=4)


def test_hand_two_question_units():
    # Two question units, one needed span each; two actions, t 3000, C 1900: cut c0 = ln(3000/1900) = 0.456758.
    # u = c0 - 0.3 and c0 - 0.8, so the spans are sent from lambda 0.3 and 0.8. w = 1 each, w' = 1:
    #   lambda 0:   both missed, bound (2 + 1)/(2 + 1) = 1
    #   lambda 0.3: one missed,  bound (1 + 1)/(2 + 1) = 0.6667
    #   lambda 0.8: none missed, bound (0 + 1)/(2 + 1) = 0.3333 (the floor)
    # alpha 0.7 -> 0.3; alpha 0.5 -> 0.8; alpha 0.2 -> none qualifies, lambda at the grid's top (+inf).
    # (Without w', S/W = 0.5 at 0.3 would qualify for alpha 0.5; so would S/(W + w') = 0.3333.)
    c0 = math.log(3000 / 1900)
    cs = small_set("B", [c0 - 0.3, c0 - 0.8], [3000, 3000], [30, 30], [True, True], [0, 1], ["k0", "k1"])
    units = Units(kind="question", weight={x: 1.0 for x in cs.question_ids}, within=None)
    got = {a: shift(cs, sim.identity_map(), RULE, "body", units, alpha=a, grid="breakpoints", w_test=1.0)
           for a in (0.7, 0.5, 0.2)}
    assert got[0.7].lam == pytest.approx(0.3) and got[0.7].bound == pytest.approx(2 / 3)
    assert got[0.5].lam == pytest.approx(0.8) and got[0.5].bound == pytest.approx(1 / 3)
    assert got[0.2].none_qualified and got[0.2].lam == math.inf and got[0.2].floor == pytest.approx(1 / 3)


@pytest.mark.parametrize("kind", ["repository", "question"])
def test_strictly_smaller_lambda_at_larger_alpha_and_minimal(kind):
    cs = half_b(7)
    units = sim.repository_units(40, 10) if kind == "repository" else sim.question_units(40, 10)
    shifts = [shift(cs, sim.identity_map(), RULE, "body", units, alpha=a, grid="breakpoints", w_test=1.0)
              for a in (0.05, 0.1, 0.2)]
    lams = [s.lam for s in shifts]
    assert all(not s.none_qualified and 0 < s.lam < math.inf for s in shifts), lams
    assert lams[0] > lams[1] > lams[2], lams
    for s, a in zip(shifts, (0.05, 0.1, 0.2)):
        assert s.bounds[s.index] <= a < s.bounds[s.index - 1]
        assert s.at_lam["miss"] < s.at_zero["miss"] and s.at_lam["spans_sent"] > s.at_zero["spans_sent"]


@settings(max_examples=40, deadline=None)
@given(seed=st.integers(0, 3), a1=st.floats(0.03, 0.9), a2=st.floats(0.03, 0.9), fixed=st.booleans())
def test_lambda_never_rises_with_alpha(seed, a1, a2, fixed):
    lo, hi = min(a1, a2), max(a1, a2)
    cs = half_b(seed, n=20)
    units = sim.repository_units(20, 10)
    grid = np.concatenate(([0.0], np.linspace(0.05, 8.0, 160), [np.inf])) if fixed else "breakpoints"
    s_lo = shift(cs, sim.identity_map(), RULE, "body", units, alpha=lo, grid=grid, w_test=1.0)
    s_hi = shift(cs, sim.identity_map(), RULE, "body", units, alpha=hi, grid=grid, w_test=1.0)
    assert s_lo.lam >= s_hi.lam
    for s, a in ((s_lo, lo), (s_hi, hi)):
        if not s.none_qualified:
            assert s.bounds[s.index] <= a
            assert s.index == 0 or s.bounds[s.index - 1] > a
