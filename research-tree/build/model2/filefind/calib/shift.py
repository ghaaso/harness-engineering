"""The shift lambda by conformal risk control on half B (spec M12 point 4; inventory C29; CAL 4, 8.5).

A span is sent at lambda when lambda >= its threshold (costs.thresholds): `lam_send` when a pointer counts as sent,
`lam_body` when only a body does (the reading is required, NOTES.md point 7). The loss of a unit is its miss share:
over its questions with a needed span read, the mean (weights `within` for a repository unit) of the share of needed
spans read and not sent. A question with no needed span read has no share (0/0): it is out of the loss and counted.
Units are repositories (the clusters of half B, M12 point 4) or questions, each with a weight w.

On a grid with grid[0] = 0 the weighted sum S(g) = sum_u w_u L_u(grid[g]) is a reverse cumulative sum over the grid
index at which each needed span is first sent, so it can only fall as lambda grows (CAL point 1; checked). The bound
at g is (S(g) + w' x 1)/(sum w + w') (B = 1, the loss is a share); lambda is the smallest grid value whose bound is
<= alpha, else the grid's top, flagged `none_qualified`. The breakpoint grid (0, every positive threshold of a needed
span, +inf) gives the exact smallest lambda >= 0. The level alpha is the miss share the cost rule alone gives on
half A (`level`, lambda = 0), fixed before half B is read.
"""
from __future__ import annotations

import dataclasses
import math
from collections.abc import Mapping

import numpy as np
from scipy.special import expit

from .costs import BODY, NONE, POINTER, CalibError, CostRule, decide, expected_cost_taken, thresholds
from .data import KINDS, CalibSet
from .tempmap import TempMap

SENT = ("body", "body_or_pointer")
UNIT_KINDS = ("repository", "question")


def _weights(d, what):
    if not isinstance(d, Mapping) or not d:
        raise CalibError(f"{what} must be a non-empty mapping")
    for k, v in d.items():
        if isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v) or v <= 0:
            raise CalibError(f"{what}[{k!r}] must be finite and > 0, got {v!r}")


@dataclasses.dataclass(frozen=True, kw_only=True)
class Units:
    """`kind` repository (unit = cluster) or question. `weight`: {unit id: w}. `within`: {question id: a}, the weight
    of a question inside its repository unit; required for repository units, None for question units."""
    kind: str
    weight: Mapping[str, float]
    within: Mapping[str, float] | None

    def __post_init__(self):
        if self.kind not in UNIT_KINDS:
            raise CalibError(f"units must be one of {UNIT_KINDS}, got {self.kind!r}")
        _weights(self.weight, "weight")
        if self.kind == "repository":
            if self.within is None:
                raise CalibError("repository units need each question's weight within its unit (NOTES.md point 5)")
            _weights(self.within, "within")
        elif self.within is not None:
            raise CalibError("question units take no within-unit weights")


def _get(d, key, what):
    try:
        return float(d[key])
    except KeyError:
        raise CalibError(f"no {what} for {key!r}") from None


def check_sent(sent):
    if sent not in SENT:
        raise CalibError(f"sent must be one of {SENT} (NOTES.md point 7), got {sent!r}")
    return sent


def check_grid(grid) -> np.ndarray:
    g = np.asarray(grid, float)
    if g.ndim != 1 or g.size == 0 or np.any(np.isnan(g)):
        raise CalibError("the grid must be a non-empty list of numbers")
    if g[0] != 0.0:
        raise CalibError(f"the grid starts at lambda = 0 (the cost rule itself), got {g[0]!r}")
    if np.any(np.diff(g) <= 0):
        raise CalibError("the grid must be strictly increasing (+inf only as its last value)")
    return g


def breakpoint_grid(lams) -> np.ndarray:
    """0, every positive finite threshold, +inf: the smallest lambda >= 0 with the bound <= alpha is on it."""
    lams = np.asarray(lams, float)
    pos = lams[np.isfinite(lams) & (lams > 0)]
    return np.concatenate(([0.0], np.unique(pos), [np.inf]))


def span_thresholds(cs: CalibSet, tmap: TempMap, rule: CostRule, sent: str) -> np.ndarray:
    """Per span of `cs`: the lambda from which it counts as sent."""
    check_sent(sent)
    lam_send, lam_body = thresholds(tmap.u(cs.z, cs.span_kind()), cs.t, cs.s, rule)
    return lam_body if sent == "body" else lam_send


@dataclasses.dataclass(frozen=True, eq=False)
class _Layout:
    unit_ids: tuple           # the units in the loss
    w: np.ndarray             # their weights
    spans: np.ndarray         # the needed spans in the loss (indices into cs)
    span_unit: np.ndarray     # per such span: index into unit_ids
    m: np.ndarray             # per such span: w_u a_q / A_u / n_q, so sum over a unit's missed spans = w_u L_u
    n_questions_out: int      # questions with no needed span read
    n_units_out: int          # units none of whose questions has a needed span read


def _layout(cs: CalibSet, units: Units, qmask=None) -> _Layout:
    if not isinstance(units, Units):
        raise CalibError("units must be a Units")
    Q = cs.n_questions
    nq = np.bincount(cs.q[cs.y], minlength=Q)
    inq = nq > 0
    n_q_out = int((~inq).sum())
    if qmask is not None:
        inq = inq & qmask
    if units.kind == "question":
        ids = list(cs.question_ids)
        unit_of_q = np.arange(Q)
        a = np.ones(Q)
    else:
        uniq, unit_of_q = np.unique(np.array(cs.cluster_ids, dtype=object).astype(str), return_inverse=True)
        ids = [str(v) for v in uniq]
        a = np.array([_get(units.within, x, "within-unit weight") for x in cs.question_ids])
    w_all = np.array([_get(units.weight, u, f"{units.kind} unit weight") for u in ids])
    A = np.bincount(unit_of_q[inq], weights=a[inq], minlength=len(ids))
    uin = A > 0
    if not uin.any():
        raise CalibError("no unit has a needed span read: the miss share is not defined")
    new_index = np.cumsum(uin) - 1
    spans = np.nonzero(cs.y & inq[cs.q])[0]
    qs = cs.q[spans]
    us = unit_of_q[qs]
    m = w_all[us] * a[qs] / A[us] / nq[qs]
    return _Layout(tuple(ids[i] for i in np.nonzero(uin)[0]), w_all[uin], spans, new_index[us], m, n_q_out,
                   int((~uin).sum()) if qmask is None else 0)


def _tail(gj: np.ndarray, m: np.ndarray, G: int) -> np.ndarray:
    """S(g) = sum of m_j over spans first sent after grid index g (g_j > g), for g = 0..G-1."""
    counts = np.bincount(gj, weights=m, minlength=G + 1)
    S = np.cumsum(counts[::-1])[::-1][1:G + 1]
    if np.any(np.diff(S) > 0):
        raise CalibError("the miss share rose with lambda (CAL point 1)")
    return S


def loss_curve(cs: CalibSet, tmap: TempMap, rule: CostRule, sent: str, units: Units, grid, qmask=None) -> np.ndarray:
    """The weighted miss share sum_u w_u L_u(lambda) / sum_u w_u at every value of the grid."""
    g = check_grid(grid)
    lay = _layout(cs, units, qmask)
    lam = span_thresholds(cs, tmap, rule, sent)[lay.spans]
    return _tail(np.searchsorted(g, lam, side="left"), lay.m, len(g)) / lay.w.sum()


def level(cs: CalibSet, tmap: TempMap, rule: CostRule, sent: str, units: Units) -> float:
    """alpha: the miss share of the cost rule alone (lambda = 0) on half A, fixed before half B (M12 point 4)."""
    if cs.half != "A":
        raise CalibError(f"the level is fixed on half A, got half {cs.half}")
    return float(loss_curve(cs, tmap, rule, sent, units, [0.0])[0])


def _miss_at(cs, lay, sent_mask) -> float:
    missed = ~sent_mask[lay.spans]
    return float(lay.m[missed].sum() / lay.w.sum())


def report(cs: CalibSet, tmap: TempMap, rule: CostRule, sent: str, units: Units, lam: float) -> dict:
    """What the decision does at lam: miss share (all, per kind), never-held count apart, spans and tokens sent, and
    the expected tokens of the actions taken at the calibrated p (CAL point 10)."""
    u = tmap.u(cs.z, cs.span_kind())
    codes = decide(u, cs.t, cs.s, lam, rule)
    sent_mask = codes == BODY if check_sent(sent) == "body" else codes != NONE
    out = {"lam": float(lam), "miss": _miss_at(cs, _layout(cs, units), sent_mask), "miss_by_kind": {}}
    for code, name in enumerate(KINDS):
        qm = cs.kind == code
        has = qm.any() and np.any(cs.y & qm[cs.q])
        out["miss_by_kind"][name] = _miss_at(cs, _layout(cs, units, qm), sent_mask) if has else None
    nh, nr = int(cs.never_held.sum()), int(cs.y.sum())
    out.update(never_held=nh, needed_read=nr, never_held_share=nh / (nh + nr) if nh + nr else None,
               spans=cs.n_spans, spans_sent=int((codes != NONE).sum()), bodies=int((codes == BODY).sum()),
               pointers=int((codes == POINTER).sum()), body_tokens=float(cs.t[codes == BODY].sum()),
               pointer_tokens=float(cs.s[codes == POINTER].sum()),
               expected_tokens=float(expected_cost_taken(codes, expit(u), cs.t, cs.s, rule).sum()))
    return out


@dataclasses.dataclass(frozen=True, eq=False)
class Shift:
    rule: str
    units: str
    sent: str
    alpha: float
    lam: float
    index: int
    at_top: bool
    none_qualified: bool
    bound: float
    floor: float              # w' / (sum w + w'): the bound when nothing is missed
    w_test: float
    n_units: int
    n_units_out: int
    n_questions_out: int
    n_eff: float              # (sum w)^2 / sum w^2
    top_max_loss: float       # the largest unit loss at the grid's top
    top_all_le_alpha: bool    # CAL 4.1: every unit's loss at the top is <= alpha
    grid: np.ndarray
    bounds: np.ndarray
    at_zero: dict
    at_lam: dict

    def text(self) -> str:
        z, l = self.at_zero, self.at_lam
        flag = " NONE QUALIFIED (lambda at the grid's top)" if self.none_qualified else ""
        return (f"{self.rule} | {self.units} units ({self.n_units}, n_eff {self.n_eff:.1f}, out {self.n_units_out}) | "
                f"sent {self.sent} | alpha {self.alpha:.4f} | lambda {self.lam:.4f}{flag} | bound {self.bound:.4f} "
                f"floor {self.floor:.4f}\n"
                f"  at 0: miss {z['miss']:.4f}, sent {z['spans_sent']}/{z['spans']}, body tokens {z['body_tokens']:.0f},"
                f" pointer tokens {z['pointer_tokens']:.0f}, expected {z['expected_tokens']:.0f}\n"
                f"  at lambda: miss {l['miss']:.4f}, sent {l['spans_sent']}/{l['spans']}, body tokens "
                f"{l['body_tokens']:.0f}, pointer tokens {l['pointer_tokens']:.0f}, expected {l['expected_tokens']:.0f};"
                f" never held {l['never_held']} of {l['never_held'] + l['needed_read']} needed")


def shift(cs: CalibSet, tmap: TempMap, rule: CostRule, sent: str, units: Units, *, alpha, grid, w_test) -> Shift:
    """lambda on half B. `grid`: an array (grid[0] = 0) or "breakpoints". `w_test`: w', a number >= 0 or "largest"
    (the largest weight among half B's units in the loss)."""
    if cs.half != "B":
        raise CalibError(f"the shift is set on half B, got half {cs.half}")
    if isinstance(alpha, bool) or not isinstance(alpha, (int, float)) or not 0.0 <= alpha <= 1.0:
        raise CalibError(f"alpha must lie in [0, 1], got {alpha!r}")
    lay = _layout(cs, units)
    lam = span_thresholds(cs, tmap, rule, sent)[lay.spans]
    g = breakpoint_grid(lam) if isinstance(grid, str) and grid == "breakpoints" else check_grid(grid)
    gj = np.searchsorted(g, lam, side="left")
    S = _tail(gj, lay.m, len(g))
    W = float(lay.w.sum())
    if isinstance(w_test, str):
        if w_test != "largest":
            raise CalibError(f"w_test must be a number >= 0 or 'largest', got {w_test!r}")
        wt = float(lay.w.max())
    elif isinstance(w_test, bool) or not isinstance(w_test, (int, float)) or not math.isfinite(w_test) or w_test < 0:
        raise CalibError(f"w_test must be a number >= 0 or 'largest', got {w_test!r}")
    else:
        wt = float(w_test)
    bounds = (S + wt) / (W + wt)
    ok = np.nonzero(bounds <= alpha)[0]
    idx = len(g) - 1 if ok.size == 0 else int(ok[0])
    top = gj > len(g) - 1
    top_loss = np.bincount(lay.span_unit[top], weights=lay.m[top] / lay.w[lay.span_unit[top]], minlength=len(lay.w))
    at_zero = report(cs, tmap, rule, sent, units, 0.0)
    at_lam = report(cs, tmap, rule, sent, units, float(g[idx]))
    if abs(at_lam["miss"] - S[idx] / W) > 1e-9:
        raise CalibError("the decision and the loss curve disagree at lambda")
    return Shift(rule.name(), units.kind, sent, float(alpha), float(g[idx]), idx, idx == len(g) - 1, ok.size == 0,
                 float(bounds[idx]), wt / (W + wt), wt, len(lay.w), lay.n_units_out, lay.n_questions_out,
                 W * W / float((lay.w ** 2).sum()), float(top_loss.max()), bool(np.all(top_loss <= alpha)), g, bounds,
                 at_zero, at_lam)
