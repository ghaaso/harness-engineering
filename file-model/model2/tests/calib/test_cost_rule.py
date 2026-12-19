"""The cost rule (inventory C28; spec M12 points 2 to 4) against cases worked by hand in the comments.

Breaks caught: a wrong cut (t/C for t/(t + C)); a tie sent the wrong way; a wrong pointer cut or body-over-pointer cut;
the turn cost left out of r; the shift moving the cut the wrong way or by the wrong amount; a missing argument taken
silently."""
import math

import numpy as np
import pytest

from filefind.calib.costs import CalibError, CostRule, action_names, decide, thresholds
from filefind.calib.run import decide_question
from filefind.calib.tempmap import TempMap


def logit(p):
    return math.log(p / (1.0 - p))


TWO_1900 = CostRule(C=1900, actions=2, turn_cost=None)
THREE_1900 = CostRule(C=1900, actions=3, turn_cost=0)


def names(rule, ps, t, s, lam=0.0):
    n = len(ps)
    return action_names(decide(np.array([logit(p) for p in ps]), np.full(n, t), np.full(n, s), lam, rule))


def test_two_actions_body_from_t_over_t_plus_C():
    # t 3000, C 1900: body when p >= 3000/4900 = 0.612245; 0.61 is below, 0.62 above.
    assert names(TWO_1900, [0.61, 0.62], 3000, 30) == ["none", "body"]
    # C 10200: cut 3000/13200 = 0.227273; 0.22 below, 0.23 above.
    assert names(CostRule(C=10200, actions=2, turn_cost=None), [0.22, 0.23], 3000, 30) == ["none", "body"]
    # On the logit scale the cut is log(t/C) = ln(3000/1900) = 0.4567584; at u = 0 the body is sent from that shift.
    lam_send, lam_body = thresholds(np.array([0.0]), np.array([3000]), np.array([30]), TWO_1900)
    assert lam_body[0] == pytest.approx(0.4567584, abs=1e-7) and lam_send[0] == lam_body[0]


def test_ties_send_the_body():
    # t 1, C 1: cut 1/2; at p 0.5 body (t = 1) and nothing (0.5 x 2 = 1) cost the same: the spec's >= sends the body.
    assert names(CostRule(C=1, actions=2, turn_cost=None), [0.5], 1, 1) == ["body"]
    # t 60, s 30, r 60: at p 0.5 body 60 = pointer 30 + 0.5 x 60 = 60 (nothing 0.5 x 1960 = 980): the body.
    assert names(THREE_1900, [0.5], 60, 30) == ["body"]


def test_small_span_three_actions():
    # t 60, s 30, r = t = 60, C 1900. Costs (body, pointer, nothing):
    #   p 0.9:    60,  30 + 54 = 84,    0.9 x 1960 = 1764  -> body
    #   p 0.4:    60,  30 + 24 = 54,    784                -> pointer
    #   p 0.01:   60,  30.6,            19.6               -> none
    # The pointer beats nothing from p = s/(C + t - r) = 30/1900 = 0.0157895:
    #   p 0.0157: pointer 30 + 0.942 = 30.942 > nothing 0.0157 x 1960 = 30.772 -> none
    #   p 0.0159: pointer 30 + 0.954 = 30.954 < nothing 31.164                 -> pointer
    assert names(THREE_1900, [0.9, 0.4, 0.01, 0.0157, 0.0159], 60, 30) == ["body", "pointer", "none", "none", "pointer"]


def test_turn_cost_enters_r():
    # t 3000, s 30, C 1900, turn 500 so r = 3500.
    #   p 0.7: body 3000, pointer 30 + 0.7 x 3500 = 2480, nothing 0.7 x 4900 = 3430 -> pointer
    #   p 0.9: body 3000, pointer 30 + 3150 = 3180, nothing 4410                    -> body
    # With r = t (turn 0) p 0.9 would give pointer 30 + 2700 = 2730 < 3000: the turn cost changes this answer.
    rule = CostRule(C=1900, actions=3, turn_cost=500)
    assert names(rule, [0.7, 0.9], 3000, 30) == ["pointer", "body"]
    assert names(THREE_1900, [0.9], 3000, 30) == ["pointer"]
    # Turn 2000 >= C: s + p (t + 2000) > p (t + 1900) for every p, so the pointer never beats nothing.
    #   p 0.3: body 3000, pointer 30 + 1500 = 1530, nothing 1470 -> none
    assert names(CostRule(C=1900, actions=3, turn_cost=2000), [0.3], 3000, 30) == ["none"]


def test_shift_moves_the_cut_by_lambda():
    # z 0.4 with b 0.2, T 0.5: u = (0.4 - 0.2)/0.5 = 0.4. Two actions, t 3000, C 1900: cut ln(3000/1900) = 0.456758,
    # so the body is sent from lambda = 0.056758: none at 0.05, body at 0.06.
    tmap = TempMap(stage="final", pairs={"change": (0.5, 0.2), "issue": (1.0, 0.0), "error": (1.0, 0.0)},
                   source={"change": "own", "issue": "own", "error": "own"})
    assert decide_question(tmap, "change", [0.4], [3000], [30], TWO_1900, 0.05) == ["none"]
    assert decide_question(tmap, "change", [0.4], [3000], [30], TWO_1900, 0.06) == ["body"]
    # Three actions move every cut by the same lambda (CAL 8.5). t 60, s 30, r 60, p 0.01: u = ln(0.01/0.99) =
    # -4.595120; pointer cut ln(30/1870) = -4.132544, so the pointer from lambda 0.462576; body cut ln(30/30) = 0,
    # so the body from lambda 4.595120.
    got = [names(THREE_1900, [0.01], 60, 30, lam)[0] for lam in (0.46, 0.47, 4.59, 4.60)]
    assert got == ["none", "pointer", "pointer", "body"]


def test_missing_or_bad_arguments_raise():
    with pytest.raises(CalibError):
        CostRule(C=1900, actions=3, turn_cost=None)      # the turn cost is not stated for three actions
    with pytest.raises(CalibError):
        CostRule(C=1900, actions=2, turn_cost=0)         # two actions have no pointer
    with pytest.raises(CalibError):
        CostRule(C=0, actions=2, turn_cost=None)
    with pytest.raises(CalibError):
        names(TWO_1900, [0.5], 3000, 30, lam=-0.1)        # lambda >= 0 (M12 point 4)
    with pytest.raises(CalibError):
        names(THREE_1900, [0.5], 3000, 0)                 # a pointer has at least one token
