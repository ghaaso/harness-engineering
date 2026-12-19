"""One calibration (spec M12; inventory C27 to C29): the maps fitted on half A, the level fixed on half A, the shift
set on half B, for every cost rule and every kind of unit handed in; and the decision for one question.

Every reading the specification leaves open is a required argument (NOTES.md, "Handed back"): the map's span weights
and the "too few questions" count, the cost rules (C, two or three actions, turn cost), whether a pointer counts as
sent, the units with their weights, the grid, and w' per kind of unit.
"""
from __future__ import annotations

import dataclasses
from collections.abc import Mapping, Sequence

import numpy as np

from .costs import CalibError, CostRule, action_names, decide
from .data import KINDS, CalibSet
from .shift import Shift, Units, check_sent, level, shift
from .tempmap import TempMap, fit_map


@dataclasses.dataclass(frozen=True, eq=False)
class Calibration:
    final_map: TempMap
    pass1_map: TempMap | None
    shifts: Mapping[tuple[str, str], Shift]     # (rule name, unit kind) -> Shift

    def text(self) -> str:
        lines = []
        for name, m in (("final", self.final_map), ("pass 1", self.pass1_map)):
            if m is not None:
                lines.append(f"map {name}: " + "; ".join(
                    f"{k} T {m.pairs[k][0]:.4f} b {m.pairs[k][1]:.4f} ({m.source[k]})" for k in KINDS))
        lines += [s.text() for s in self.shifts.values()]
        return "\n".join(lines)


def calibrate(half_a: CalibSet, half_b: CalibSet, *, map_weight, min_questions: int, rules: Sequence[CostRule],
              sent: str, units: Sequence[Units], grid, w_test: Mapping[str, object]) -> Calibration:
    if not (isinstance(half_a, CalibSet) and isinstance(half_b, CalibSet)):
        raise CalibError("calibrate takes the two halves as CalibSet")
    if half_a.half != "A" or half_b.half != "B":
        raise CalibError(f"calibrate takes half A then half B, got {half_a.half} and {half_b.half}")
    if half_a.family != half_b.family:
        raise CalibError("the two halves come from different families")
    shared = set(half_a.cluster_ids) & set(half_b.cluster_ids)
    if shared:
        raise CalibError(f"the halves share clusters {sorted(shared)[:5]}")
    if set(half_a.question_ids) & set(half_b.question_ids):
        raise CalibError("the halves share a question")
    check_sent(sent)
    rules, units = list(rules), list(units)
    if not rules or not all(isinstance(r, CostRule) for r in rules):
        raise CalibError("rules must be a non-empty list of CostRule")
    if not units or not all(isinstance(u, Units) for u in units) or len({u.kind for u in units}) != len(units):
        raise CalibError("units must be a non-empty list of Units, one per kind of unit")
    for u in units:
        if u.kind not in w_test:
            raise CalibError(f"no w' for {u.kind} units (NOTES.md point 6)")
    final = fit_map(half_a, stage="final", span_weight=map_weight, min_questions=min_questions)
    pass1 = (fit_map(half_a, stage="pass1", span_weight=map_weight, min_questions=min_questions)
             if half_a.family == "pipeline" else None)
    shifts = {}
    for r in rules:
        for u in units:
            alpha = level(half_a, final, r, sent, u)
            shifts[(r.name(), u.kind)] = shift(half_b, final, r, sent, u, alpha=alpha, grid=grid, w_test=w_test[u.kind])
    return Calibration(final, pass1, shifts)


def decide_question(tmap: TempMap, kind: str, logits, t, s, rule: CostRule, lam: float) -> list[str]:
    """The action per span of one question (none, pointer, body) at the shift lam."""
    return action_names(decide(tmap.u(np.asarray(logits, float), kind), t, s, lam, rule))
