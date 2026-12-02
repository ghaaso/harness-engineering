"""Rows stored as 8-bit codes per column, bin edges fitted on the training group only (spec M1 "Forms"; F1.r1; D 6.4).

Code 0 is a value that does not exist (NaN in the table's forms: M1 says such a value is never a zero); codes 1 to 255
are bins. The edges of a column are the distinct quantiles of its finite training values at k / 255, k = 1 .. 254
(equal-frequency bins; the empirical quantile, numpy's "inverted_cdf", so every edge is a value seen in training): the rule is not given in M1 or F1.r1 and is handed back. A value
maps to 1 + the number of edges at or below it, so the code keeps the order of the values; a value beyond the training
range takes the end bin (the edges are fitted once and carried unchanged, D 6.4).
"""
from __future__ import annotations

import numpy as np

from .guard import RowsError

MISSING_CODE = 0
N_BINS = 255


def fit_edges(train_X, n_bins: int = N_BINS) -> tuple:
    """One array of edges per column, from the training group's rows only."""
    X = np.asarray(train_X, dtype=np.float64)
    if X.ndim != 2:
        raise RowsError("the training rows must be a 2-D array")
    if not 2 <= n_bins <= N_BINS:
        raise RowsError(f"n_bins must be in 2..{N_BINS}")
    qs = np.arange(1, n_bins) / n_bins
    out = []
    for j in range(X.shape[1]):
        x = X[:, j]
        x = x[np.isfinite(x)]
        out.append(np.unique(np.quantile(x, qs, method="inverted_cdf")) if x.size else np.empty(0))
    return tuple(out)


def encode(X, edges) -> np.ndarray:
    X = np.asarray(X, dtype=np.float64)
    if X.ndim != 2 or X.shape[1] != len(edges):
        raise RowsError(f"rows of shape {X.shape} against {len(edges)} columns of edges")
    if np.isinf(X).any():
        raise RowsError("an infinite value has no bin")
    out = np.zeros(X.shape, dtype=np.uint8)
    for j, e in enumerate(edges):
        x = X[:, j]
        ok = np.isfinite(x)
        c = 1 + np.searchsorted(e, x[ok], side="right")
        if c.size and c.max() > N_BINS:
            raise RowsError(f"column {j}: more than {N_BINS} bins")
        out[ok, j] = c
    return out
