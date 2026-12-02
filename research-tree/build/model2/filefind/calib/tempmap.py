"""The temperature map (spec M12 point 1; inventory C27): p = sigmoid((z - b)/T), one pair (T, b) per kind of
question, fitted by weighted log-loss on half A only; a kind with too few questions takes the pair pooled over every
span of half A. The pipeline family has a second map for its pass-1 logits (M4); the graph family has none.

The fit works on u = a z + c (a = 1/T, c = -b/T): the weighted mean log-loss is convex in (a, c), so scipy's
trust-exact with the exact gradient and Hessian finds its minimum; it starts at a = 0, c = logit(weighted mean y).
A pair that is not identifiable raises CalibError instead of returning a number: all spans of one label; the labels
separated by z (the loss has no minimum, T goes to 0); the order reversed; a fitted slope a <= 0 (T would not be a
temperature); no convergence. How many questions are "too few", and which weights, are required arguments (NOTES.md,
"Handed back", points 1 and 2).
"""
from __future__ import annotations

import dataclasses
import json
import math
from collections.abc import Mapping

import numpy as np
from scipy.optimize import minimize
from scipy.special import expit

from .costs import CalibError
from .data import KINDS, CalibSet

STAGES = ("final", "pass1")
SOURCES = ("own", "pooled", "given")


def fit_pair(z, y, w) -> tuple[float, float]:
    """(T, b) minimising sum w_i logloss(y_i, sigmoid((z_i - b)/T)) / sum w_i. Raises CalibError when not identifiable."""
    z = np.asarray(z, float)
    y = np.asarray(y)
    w = np.asarray(w, float)
    if z.ndim != 1 or y.shape != z.shape or w.shape != z.shape:
        raise CalibError("z, y and w must be one-dimensional and of one length")
    if y.dtype != bool:
        raise CalibError("y must be booleans")
    if not np.all(np.isfinite(z)) or not np.all(np.isfinite(w)) or np.any(w <= 0):
        raise CalibError("logits must be finite and weights finite and > 0")
    if y.all() or not y.any():
        raise CalibError("every span carries one label: T and b are not identifiable")
    if z[~y].max() <= z[y].min():
        raise CalibError("the labels are separated by the logit: the log-loss has no minimum (T -> 0)")
    if z[~y].min() >= z[y].max():
        raise CalibError("the labels are separated in reverse order: no temperature > 0 fits")
    yf = y.astype(float)
    W = w.sum()
    ybar = float((w * yf).sum() / W)

    def f(x):
        eta = x[0] * z + x[1]
        return float((w * (np.logaddexp(0.0, eta) - yf * eta)).sum() / W)

    def g(x):
        r = w * (expit(x[0] * z + x[1]) - yf)
        return np.array([(r * z).sum(), r.sum()]) / W

    def h(x):
        p = expit(x[0] * z + x[1])
        v = w * p * (1.0 - p)
        vz = (v * z).sum()
        return np.array([[(v * z * z).sum(), vz], [vz, v.sum()]]) / W

    res = minimize(f, np.array([0.0, math.log(ybar / (1.0 - ybar))]), jac=g, hess=h, method="trust-exact")
    if not res.success:
        raise CalibError(f"the fit of (T, b) did not converge: {res.message}")
    a, c = (float(v) for v in res.x)
    if not a > 0:
        raise CalibError(f"the fitted slope is {a:g} <= 0: the logits do not rank needed spans higher")
    return 1.0 / a, -c / a


@dataclasses.dataclass(frozen=True, kw_only=True)
class TempMap:
    """One map: per kind (T, b) and where the pair came from (own fit, pooled, or given)."""
    stage: str
    pairs: Mapping[str, tuple[float, float]]
    source: Mapping[str, str]

    def __post_init__(self):
        if self.stage not in STAGES:
            raise CalibError(f"stage must be one of {STAGES}, got {self.stage!r}")
        if set(self.pairs) != set(KINDS) or set(self.source) != set(KINDS):
            raise CalibError(f"a map gives a pair and its source for every kind {KINDS}")
        for k, (T, b) in self.pairs.items():
            if not (math.isfinite(T) and T > 0 and math.isfinite(b)):
                raise CalibError(f"{k}: T must be finite and > 0 and b finite, got T {T!r}, b {b!r}")
        if not set(self.source.values()) <= set(SOURCES):
            raise CalibError(f"sources must be among {SOURCES}")
        object.__setattr__(self, "pairs", {k: (float(self.pairs[k][0]), float(self.pairs[k][1])) for k in KINDS})
        object.__setattr__(self, "source", {k: self.source[k] for k in KINDS})

    def u(self, z, kind) -> np.ndarray:
        """The mapped logit (z - b)/T; `kind` is one kind name or an array of kind codes, one per logit."""
        z = np.asarray(z, float)
        if isinstance(kind, str):
            if kind not in KINDS:
                raise CalibError(f"kind {kind!r} is not one of {KINDS}")
            T, b = self.pairs[kind]
            return (z - b) / T
        k = np.asarray(kind)
        if k.shape != z.shape or k.dtype.kind not in "iu":
            raise CalibError("kind must be a name or one code per logit")
        Ts = np.array([self.pairs[n][0] for n in KINDS])
        bs = np.array([self.pairs[n][1] for n in KINDS])
        return (z - bs[k]) / Ts[k]

    def p(self, z, kind) -> np.ndarray:
        return expit(self.u(z, kind))

    def to_json(self) -> str:
        return json.dumps({"stage": self.stage, "pairs": {k: {"T": T, "b": b} for k, (T, b) in self.pairs.items()},
                           "source": dict(self.source)}, sort_keys=True)

    @classmethod
    def from_json(cls, text: str) -> "TempMap":
        d = json.loads(text)
        return cls(stage=d["stage"], pairs={k: (v["T"], v["b"]) for k, v in d["pairs"].items()}, source=d["source"])


def fit_map(cs: CalibSet, *, stage: str, span_weight, min_questions: int) -> TempMap:
    """Per kind its own pair when the kind has at least `min_questions` questions with a span read at this stage,
    else the pair fitted on all spans of half A read at this stage. Half A only; "pass1" only for the pipeline."""
    if not isinstance(cs, CalibSet):
        raise CalibError("fit_map takes a CalibSet")
    if cs.half != "A":
        raise CalibError(f"the map is fitted on half A only (M12 point 1), got half {cs.half}")
    if stage not in STAGES:
        raise CalibError(f"stage must be one of {STAGES}, got {stage!r}")
    if isinstance(min_questions, bool) or not isinstance(min_questions, int) or min_questions < 1:
        raise CalibError(f"min_questions must be an integer >= 1, got {min_questions!r}")
    if stage == "pass1":
        if cs.z1 is None:
            raise CalibError("the graph family has no pass 1 and so no pass-1 map (M4)")
        zz = cs.z1
    else:
        zz = cs.z
    w = np.asarray(span_weight, float)
    if w.shape != (cs.n_spans,):
        raise CalibError(f"span_weight must give one weight per span of half A ({cs.n_spans}), got {w.shape}")
    read = np.isfinite(zz)
    ks = cs.span_kind()
    pairs, source, pooled = {}, {}, None
    for code, name in enumerate(KINDS):
        m = read & (ks == code)
        if len(np.unique(cs.q[m])) >= min_questions:
            pairs[name] = fit_pair(zz[m], cs.y[m], w[m])
            source[name] = "own"
        else:
            if pooled is None:
                pooled = fit_pair(zz[read], cs.y[read], w[read])
            pairs[name] = pooled
            source[name] = "pooled"
    return TempMap(stage=stage, pairs=pairs, source=source)
