"""The sets are nested along the grid (spec M12 point 4; CAL 4.3; the row's check): as lambda grows a span's action
moves only from nothing to pointer to body, so the set sent and the set of bodies only grow; and the loss curve the
shift reads equals a brute-force count of the decisions at every grid value (calibkit.brute_miss_share, plain loops).

Breaks caught: a cut that depends on lambda; a shift that moves the cuts unevenly; the curve's grid index off by one
(searchsorted side); a unit's mean taken over spans instead of questions; within-unit or unit weights dropped.

Property-based test with Hypothesis (from the build's list), after the property-based-testing skill of Trail of Bits
(trailofbits/skills, CC-BY-SA-4.0)."""
import numpy as np
import pytest
from hypothesis import given, settings, strategies as st

from calibkit import brute_miss_share, small_set
from filefind.calib.costs import BODY, NONE, CostRule, decide
from filefind.calib.shift import Units, breakpoint_grid, loss_curve, span_thresholds
from filefind.calib.simulate import identity_map


@st.composite
def cases(draw):
    nq = draw(st.integers(1, 6))
    clusters = [f"k{draw(st.integers(0, 2))}" for _ in range(nq)]
    us, ts, ss, ys, qs = [], [], [], [], []
    for i in range(nq):
        for j in range(draw(st.integers(1, 5))):
            us.append(draw(st.floats(-8, 8)))
            ts.append(draw(st.integers(0, 8000)))
            ss.append(draw(st.integers(1, 300)))
            ys.append(True if i == j == 0 else draw(st.booleans()))      # at least one needed span
            qs.append(i)
    pts = draw(st.lists(st.floats(0.001, 12.0), max_size=8, unique=True))
    grid = [0.0] + sorted(pts) + ([np.inf] if draw(st.booleans()) else [])
    actions = draw(st.sampled_from([2, 3]))
    rule = CostRule(C=draw(st.floats(50.0, 20000.0)), actions=actions,
                    turn_cost=None if actions == 2 else draw(st.floats(0.0, 3000.0)))
    sent = draw(st.sampled_from(["body", "body_or_pointer"]))
    kind = draw(st.sampled_from(["repository", "question"]))
    cs = small_set("B", us, ts, ss, ys, qs, clusters)
    if kind == "question":
        weight = {x: draw(st.floats(0.1, 10.0)) for x in cs.question_ids}
        within = None
    else:
        weight = {c: draw(st.floats(0.1, 10.0)) for c in sorted(set(clusters))}
        within = {x: draw(st.floats(0.1, 10.0)) for x in cs.question_ids}
    return cs, grid, rule, sent, kind, weight, within


@settings(max_examples=300, deadline=None)
@given(case=cases())
def test_nested_and_the_curve_counts_the_decisions(case):
    cs, grid, rule, sent, kind, weight, within = case
    codes = [decide(cs.z, cs.t, cs.s, lam, rule) for lam in grid]
    for a, b in zip(codes, codes[1:]):
        assert np.all(a <= b), "an action moved back (nothing < pointer < body)"
        assert np.all((a != NONE) <= (b != NONE)) and np.all((a == BODY) <= (b == BODY))
    units = Units(kind=kind, weight=weight, within=within)
    curve = loss_curve(cs, identity_map(), rule, sent, units, grid)
    brute = [brute_miss_share(cs, c, sent, kind, weight, within) for c in codes]
    assert curve == pytest.approx(brute, rel=1e-9, abs=1e-12)
    # the breakpoint grid holds the exact infimum: the curve there equals the brute count too
    bp = breakpoint_grid(span_thresholds(cs, identity_map(), rule, sent)[cs.y])
    bp_codes = [decide(cs.z, cs.t, cs.s, lam, rule) for lam in bp]
    assert loss_curve(cs, identity_map(), rule, sent, units, bp) == pytest.approx(
        [brute_miss_share(cs, c, sent, kind, weight, within) for c in bp_codes], rel=1e-9, abs=1e-12)


def test_hand_case_one_question_three_spans():
    # One question, three needed spans, three actions, C 1900, turn 0, s 30. Identity map.
    #   span 1: t 60,   u 0     -> body cut logit(30/60) = 0: body at lambda 0
    #   span 2: t 3000, u -1    -> pointer cut ln(30/1870) = -4.1325: pointer at 0 (sent); body cut
    #           max(ln(3000/1900), ln(2970/30)) = ln(99) = 4.5951 -> body from lambda 5.5951
    #   span 3: t 3000, u -5    -> pointer from lambda -4.1325 + 5 = 0.8675
    # sent = body or pointer: missed share at 0 = 1/3 (span 3), at 1 = 0. sent = body: at 0 spans 2 and 3 are missed
    # (2/3); at 6 only span 3, whose body comes from ln(99) + 5 = 9.5951 (1/3); at 10 none.
    rule = CostRule(C=1900, actions=3, turn_cost=0)
    cs = small_set("B", [0.0, -1.0, -5.0], [60, 3000, 3000], [30, 30, 30], [True] * 3, [0, 0, 0], ["k0"])
    units = Units(kind="question", weight={cs.question_ids[0]: 1.0}, within=None)
    assert loss_curve(cs, identity_map(), rule, "body_or_pointer", units, [0.0, 1.0]) == pytest.approx([1 / 3, 0.0])
    assert loss_curve(cs, identity_map(), rule, "body", units, [0.0, 6.0, 10.0]) == pytest.approx([2 / 3, 1 / 3, 0])
