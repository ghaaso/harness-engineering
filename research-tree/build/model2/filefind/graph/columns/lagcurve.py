"""Block C's lag curve (spec M1 block C; thought A5.c.3), counted at asking.

For every event u of the repository before the question, every file s in u, and every partner c that had a joint event
with s before u, b is the bucket of the lag (in events) since their last joint event:
    N_R(b) = such (u, s, c) with c in u;   D_R(b) = all such (u, s, c);
    h_R(b) = (N_R(b) + alpha h0(b)) / (D_R(b) + alpha).
Buckets double: 1, 2-3, 4-7, ..., 512-1023, 1024 and over (11). At the question the lag of an event is the number of
events after it plus one (the question stands where the next event would).

h0 and alpha are fitted state, set on the training group only: h0(b) is the pooled curve (sum of N over sum of D),
alpha its maximum-likelihood strength there under the beta-binomial (the plain reading; which moments are pooled is the
caller's and is handed back). A bucket the training group never saw has no h0: its h_R is missing, never a number.
"""
from __future__ import annotations

import dataclasses
import math
from collections import defaultdict

import numpy as np

from .view import ColumnError

N_BUCKETS = 11


def bucket(lag: int) -> int:
    if lag < 1:
        raise ColumnError(f"a lag is at least 1 event, got {lag}")
    return min(int(lag).bit_length() - 1, N_BUCKETS - 1)


def lag_counts(files_per_event) -> tuple:
    """(N, D), two int arrays of 11, from the events in order (each a collection of paths)."""
    n = np.zeros(N_BUCKETS, dtype=np.int64)
    d = np.zeros(N_BUCKETS, dtype=np.int64)
    last, partners = {}, defaultdict(set)
    for i, fs in enumerate(files_per_event):
        fs = set(fs)
        for s in fs:
            for c in partners[s]:
                b = bucket(i - last[(s, c)])
                d[b] += 1
                if c in fs:
                    n[b] += 1
        for s in fs:
            for c in fs:
                if c != s:
                    last[(s, c)] = i
                    partners[s].add(c)
    return n, d


@dataclasses.dataclass(frozen=True)
class LagPrior:
    h0: tuple      # 11 values, NaN where the training group has no observation
    alpha: float


def fit_lag_prior(counts) -> LagPrior:
    """`counts`: [(N, D)] of the training group's repositories at their moments (one pair per repository and moment)."""
    from scipy.optimize import minimize_scalar
    from scipy.stats import betabinom
    counts = [(np.asarray(a, dtype=np.int64), np.asarray(b, dtype=np.int64)) for a, b in counts]
    if not counts:
        raise ColumnError("no training counts handed in: h0 and alpha are fitted on the training group")
    tn = sum(a for a, _ in counts)
    td = sum(b for _, b in counts)
    h0 = np.where(td > 0, tn / np.maximum(td, 1), np.nan)
    usable = [(a, b) for a, b in counts]
    informative = [k for k in range(N_BUCKETS) if td[k] > 0 and 0.0 < h0[k] < 1.0]
    if not informative:
        raise ColumnError("no bucket with 0 < h0 < 1: alpha has no likelihood to be fitted on")

    def nll(log_alpha):
        al = math.exp(log_alpha)
        tot = 0.0
        for a, b in usable:
            for k in informative:
                if b[k] > 0:
                    tot -= betabinom.logpmf(a[k], b[k], al * h0[k], al * (1.0 - h0[k]))
        return tot

    res = minimize_scalar(nll, bounds=(-10.0, 15.0), method="bounded", options={"xatol": 1e-6})
    return LagPrior(tuple(float(x) for x in h0), float(math.exp(res.x)))


def h_curve(prior: LagPrior, n, d) -> np.ndarray:
    h0 = np.asarray(prior.h0, dtype=np.float64)
    if h0.shape != (N_BUCKETS,) or not prior.alpha > 0:
        raise ColumnError("a lag prior needs 11 values of h0 and alpha > 0")
    return (np.asarray(n, dtype=np.float64) + prior.alpha * h0) / (np.asarray(d, dtype=np.float64) + prior.alpha)
