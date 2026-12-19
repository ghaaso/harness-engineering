"""The action taken is the cheapest of the three (spec M12 point 2; CAL 8.2, Bishop eq. 1.81), also after the shift,
where it is the cheapest at the shifted probability sigmoid(u + lambda) (CAL 8.5).

Breaks caught: a sequential rule (body whenever it beats nothing, the pointer only otherwise); the pointer in a
two-action reading; the turn cost left out of r; a shift that moves the cuts unevenly. The costs are computed here from
M12 point 2's table, not with the code's helpers.

Property-based test with Hypothesis (from the build's list), after the property-based-testing skill of Trail of Bits
(trailofbits/skills, CC-BY-SA-4.0)."""
import math

import numpy as np
import pytest
from hypothesis import example, given, settings, strategies as st

from filefind.calib.costs import BODY, NONE, POINTER, CostRule, decide, expected_cost_taken


def test_cal_8_2_case():
    # t 3000, C 1900, s 30, r = t, p 0.7 (CAL 8.2):
    #   body 3000; pointer 30 + 0.7 x 3000 = 2130; nothing 0.7 x (1900 + 3000) = 3430 -> the pointer.
    # A sequential rule sends the body here, since 0.7 >= 3000/4900 = 0.612.
    rule = CostRule(C=1900, actions=3, turn_cost=0)
    u = np.array([math.log(0.7 / 0.3)])
    code = decide(u, np.array([3000]), np.array([30]), 0.0, rule)
    assert code.tolist() == [POINTER]
    assert expected_cost_taken(code, np.array([0.7]), np.array([3000]), np.array([30]), rule)[0] == pytest.approx(2130)


@settings(max_examples=600, deadline=None)
@given(p=st.floats(1e-6, 1 - 1e-6), t=st.integers(0, 20000), s=st.integers(1, 500), C=st.floats(1.0, 50000.0),
       turn=st.floats(0.0, 5000.0), lam=st.one_of(st.just(0.0), st.floats(0.0, 8.0)), actions=st.sampled_from([2, 3]))
@example(p=0.7, t=3000, s=30, C=1900.0, turn=0.0, lam=0.0, actions=3)
@example(p=0.7, t=3000, s=30, C=1900.0, turn=500.0, lam=0.0, actions=3)
@example(p=0.3, t=3000, s=30, C=1900.0, turn=2000.0, lam=0.0, actions=3)
@example(p=0.01, t=60, s=30, C=1900.0, turn=0.0, lam=0.47, actions=3)
def test_taken_action_is_cheapest_at_the_shifted_probability(p, t, s, C, turn, lam, actions):
    rule = CostRule(C=C, actions=actions, turn_cost=None if actions == 2 else turn)
    u = math.log(p) - math.log1p(-p)
    code = int(decide(np.array([u]), np.array([t]), np.array([s]), lam, rule)[0])
    q = 1.0 / (1.0 + math.exp(-(u + lam)))
    cost = {BODY: float(t), NONE: q * (C + t)}           # M12 point 2: body t, nothing p (C + t)
    if actions == 3:
        cost[POINTER] = s + q * (t + turn)                # pointer s + p r, r = t + turn
    assert code in cost, "a pointer in a two-action reading"
    best = min(cost.values())
    assert cost[code] <= best + 1e-9 * max(1.0, best), (code, cost)
