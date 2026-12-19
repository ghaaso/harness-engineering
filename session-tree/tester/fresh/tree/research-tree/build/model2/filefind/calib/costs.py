"""The cost table and the decision it gives (inventory C28; spec M12 points 2 to 4; CAL 8.1, 8.2).

For a span of t tokens whose calibrated probability of being needed is p (M12 point 2):

    body     costs t
    pointer  costs s + p r        s: the pointer's own tokens, per span; r: one later exact read, t + one agent turn
    nothing  costs p (C + t)      C: the tokens the agent spends finding a needed span alone

The action taken is the cheapest of the three (Bishop eq. 1.81, CAL 8.2). With two actions the table has no pointer
and the rule is the specification's own: body if p >= t/(t + C), else nothing. Until the turn cost is counted from our
transcripts the reading is made twice (M12 point 2): with two actions, and with three at r = t (turn cost 0, the
pointer's most favourable case). `CostRule` takes the number of actions and the turn cost as required arguments.

The shift (M12 point 4): a span is sent when (z - b)/T - logit(its cost cut) >= -lambda, lambda >= 0, so lambda = 0
is the cost rule itself and a larger lambda sends more. With three actions every cut of the table moves by the same
lambda on the logit scale: the action taken is the table's choice at the shifted probability sigmoid((z - b)/T +
lambda) (CAL 8.5: the shift "moves every cut by one shift"). As lambda grows the choice moves only from nothing to
pointer to body, so the sets sent and the sets of bodies are both nested (CAL 4.3). Both are computed here as one
threshold per span: the span is sent from lambda >= `lam_send`, its body from lambda >= `lam_body`.

Ties: the specification's ">=" sends the body when its cost equals nothing's; the table is read the same way
throughout: at a tie the action that sends more is taken (body, then pointer). Listed in NOTES.md, "Handed back".

No silent fallback: a cost, a token count or a lambda outside its range raises CalibError.
"""
from __future__ import annotations

import dataclasses
import math

import numpy as np

NONE, POINTER, BODY = 0, 1, 2
ACTIONS = ("none", "pointer", "body")      # by code; the names mb-EVAL's 7:30 table reads (table730.SpanOutcome)
C_CARD = 1900.0     # CP 360 and count 3's median: the 7:30 reading's C (M12 point 3)
C_MEAN = 10200.0    # count 3's mean, read beside it (M12 point 3; CAL 8.3)


class CalibError(ValueError):
    """An input to the calibration step is missing, malformed or outside what the specification allows."""


class NotStated(CalibError):
    """A value the designs and the specification do not state; handed back (NOTES.md), never chosen here."""


def _number(v, what, minimum=None, strict=False):
    if isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v):
        raise CalibError(f"{what} must be a finite number, got {v!r}")
    if minimum is not None and (v <= minimum if strict else v < minimum):
        raise CalibError(f"{what} must be {'>' if strict else '>='} {minimum}, got {v!r}")
    return float(v)


def tokens(v, what) -> np.ndarray:
    """A token count per span: integers >= 0 (floats that are whole numbers are taken as such)."""
    a = np.asarray(v)
    if a.dtype == bool or not (np.issubdtype(a.dtype, np.integer) or np.issubdtype(a.dtype, np.floating)):
        raise CalibError(f"{what}: token counts must be numbers, got dtype {a.dtype}")
    a = a.astype(float)
    if not np.all(np.isfinite(a)) or np.any(a < 0) or np.any(a != np.floor(a)):
        raise CalibError(f"{what}: token counts must be whole numbers >= 0")
    return a


def logit_frac(num, den) -> np.ndarray:
    """logit(num/den) for num >= 0 and den > 0, elementwise: log(num) - log(den - num), -inf at num = 0 and +inf at
    num >= den (a cut at or above probability 1 is never reached)."""
    num, den = np.broadcast_arrays(np.asarray(num, float), np.asarray(den, float))
    if np.any(den <= 0) or np.any(num < 0):
        raise CalibError("logit_frac needs num >= 0 and den > 0")
    rest = den - num
    with np.errstate(divide="ignore", invalid="ignore"):
        v = np.log(num) - np.log(rest)
    v = np.where(num == 0, -np.inf, v)
    return np.where(rest <= 0, np.inf, v)


@dataclasses.dataclass(frozen=True, kw_only=True)
class CostRule:
    """One reading of the cost table. `C` > 0 tokens. `actions` 2 (body or nothing) or 3 (with the pointer).
    `turn_cost`: the cost of one more agent turn, r = t + turn_cost; required with three actions (0 is M12's reading
    at r = t), and None with two (no pointer, no r)."""
    C: float
    actions: int
    turn_cost: float | None

    def __post_init__(self):
        object.__setattr__(self, "C", _number(self.C, "C", 0, strict=True))
        if isinstance(self.actions, bool) or self.actions not in (2, 3):
            raise CalibError(f"actions must be 2 or 3, got {self.actions!r}")
        if self.actions == 2:
            if self.turn_cost is not None:
                raise CalibError("two actions have no pointer, so no turn cost: pass turn_cost=None")
        else:
            if self.turn_cost is None:
                raise CalibError("three actions need the turn cost (r = t + turn_cost); 0 reads r = t (M12 point 2)")
            object.__setattr__(self, "turn_cost", _number(self.turn_cost, "turn_cost", 0))

    def name(self) -> str:
        tc = "" if self.actions == 2 else f", turn {self.turn_cost:g}"
        return f"C {self.C:g}, {self.actions} actions{tc}"

    def cut_logits(self, t, s) -> tuple[np.ndarray, np.ndarray]:
        """Per span, on the logit scale: (send, body), the lowest calibrated probability at which the table sends
        something (body or pointer) and at which it sends the body. Two actions: both are logit(t/(t + C))."""
        t = tokens(t, "t")
        bn = logit_frac(t, t + self.C)                       # body beats nothing from p = t/(t + C)
        if self.actions == 2:
            return bn, bn
        s = tokens(s, "s")
        if t.shape != s.shape:
            raise CalibError(f"t and s differ in shape: {t.shape} and {s.shape}")
        if np.any(s < 1):
            raise CalibError("a pointer has at least one token (s >= 1)")
        d = self.C - self.turn_cost                          # C + t - r
        pn = logit_frac(s, np.full_like(s, d)) if d > 0 else np.full_like(s, np.inf)  # pointer beats nothing
        r = t + self.turn_cost
        bp = np.full_like(t, -np.inf)                        # body beats pointer from p = (t - s)/r
        pos = (t - s > 0) & (r > 0)
        bp[pos] = logit_frac((t - s)[pos], r[pos])
        return np.minimum(bn, pn), np.maximum(bn, bp)

    def expected_costs(self, p, t, s) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
        """(body, pointer, nothing) expected tokens per span at probability p; the pointer is +inf with two actions."""
        p = np.asarray(p, float)
        if np.any(~np.isfinite(p)) or np.any(p < 0) or np.any(p > 1):
            raise CalibError("p must lie in [0, 1]")
        t = tokens(t, "t")
        body = np.broadcast_to(t, np.broadcast(p, t).shape).astype(float)
        nothing = p * (self.C + t)
        if self.actions == 2:
            return body, np.full_like(body, np.inf), nothing
        s = tokens(s, "s")
        return body, s + p * (t + self.turn_cost), nothing


def thresholds(u, t, s, rule: CostRule) -> tuple[np.ndarray, np.ndarray]:
    """Per span with mapped logit u = (z - b)/T: (lam_send, lam_body), the shift from which the span is sent (body or
    pointer) and from which its body is sent. Sent at lambda exactly when lambda >= lam_send (M12 point 4)."""
    u = np.asarray(u, float)
    if np.any(~np.isfinite(u)):
        raise CalibError("mapped logits must be finite")
    send, body = rule.cut_logits(t, s)
    if send.shape != u.shape:
        raise CalibError(f"u and t differ in shape: {u.shape} and {send.shape}")
    return send - u, body - u


def check_lambda(lam) -> float:
    if isinstance(lam, bool) or not isinstance(lam, (int, float)) or math.isnan(lam) or lam < 0:
        raise CalibError(f"lambda must be a number >= 0 (M12 point 4), got {lam!r}")
    return float(lam)


def decide(u, t, s, lam, rule: CostRule) -> np.ndarray:
    """The action code per span (NONE, POINTER, BODY) at shift lam >= 0; lam = 0 is the cost rule itself."""
    lam = check_lambda(lam)
    lam_send, lam_body = thresholds(u, t, s, rule)
    return np.where(lam >= lam_body, BODY, np.where(lam >= lam_send, POINTER, NONE)).astype(np.int8)


def action_names(codes) -> list[str]:
    return [ACTIONS[int(c)] for c in np.asarray(codes).ravel()]


def expected_cost_taken(codes, p, t, s, rule: CostRule) -> np.ndarray:
    """The expected tokens of the action taken, at the calibrated probability p (not the shifted one: the shift moves
    the decision, not the belief). Summed over spans this is CAL point 10's price of the bound."""
    body, pointer, nothing = rule.expected_costs(p, t, s)
    codes = np.asarray(codes)
    if rule.actions == 2 and np.any(codes == POINTER):
        raise CalibError("a pointer in a two-action reading")
    return np.where(codes == BODY, body, np.where(codes == POINTER, pointer, nothing))
