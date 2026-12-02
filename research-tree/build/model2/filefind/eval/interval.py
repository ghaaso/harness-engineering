"""The interval of a weighted measure: delete one cluster at a time within its stratum (spec M9 point 4).

For every cluster j of stratum h: drop j, multiply the weights of h's other clusters by n_h/(n_h - 1), keep every other
stratum, and recompute the whole statistic (both totals and their ratio; for a gain, both checkpoints on the same
replicate). The variance is sum over strata of (n_h - 1)/n_h times the squared deviations of the replicates from the
full estimate; the interval's ends come from the t distribution with (clusters - strata) degrees of freedom. A stratum
with one cluster in the group is joined to its neighbour in the draw's order. Learning entries: I 2.1, 2.5, 2.8, 3.1,
4.4 (docs/program/learning/MECHANISMS-INTERVALS.md).

Every reading says what the interval lacks: without the draw's first-phase figures in `meta.json` it holds the
within-stratum term only, not the between-stratum term of the two-phase draw (I 2.9; spec M9, "count first").
"""
from __future__ import annotations

import dataclasses
import functools
from typing import Callable, Mapping, Sequence

import numpy as np
from scipy import stats

from .design import ClusterTable, Design, EvalError, Obs, build_table

LEVEL = 0.95
WITHIN_ONLY = ("within-stratum only: the draw's first-phase figures are not in meta.json, so the between-stratum "
               "term of the two-phase draw (I 2.9) is not in this interval")


class TooFewClusters(EvalError):
    """A statistic cannot be recomputed on a replicate (a cell held by one cluster), or no degrees of freedom are left."""


def join_strata(strata: Sequence[str], order: Sequence[str]) -> tuple[str, ...]:
    """Each cluster's stratum after joining: a stratum with one cluster is joined to the next stratum in the draw's
    order, or to the one before it when it is the last. `order` must name every stratum present (no silent order)."""
    present = list(dict.fromkeys(strata))
    if len(order) != len(set(order)):
        raise EvalError("the stratum order names a stratum twice")
    missing = [s for s in present if s not in order]
    if missing:
        raise EvalError(f"the stratum order does not name {missing}: the draw's order is needed to join strata")
    groups: list[list] = [[[s], sum(1 for x in strata if x == s)] for s in order if s in present]
    while True:
        single = next((i for i, g in enumerate(groups) if g[1] == 1), None)
        if single is None:
            break
        if len(groups) == 1:
            raise TooFewClusters("one cluster in all: no interval")
        j = single + 1 if single + 1 < len(groups) else single - 1
        a, b = sorted((single, j))
        groups[a] = [groups[a][0] + groups[b][0], groups[a][1] + groups[b][1]]
        del groups[b]
    label = {}
    for names, _ in groups:
        for s in names:
            label[s] = "+".join(names)
    return tuple(label[s] for s in strata)


def replicate_factors(joined: Sequence[str]) -> np.ndarray:
    """(clusters x clusters): row j is replicate j's factor on each cluster's weights."""
    return _factors(tuple(joined)).copy()


@functools.lru_cache(maxsize=64)
def _factors(joined: tuple) -> np.ndarray:
    lab = np.array(joined, dtype=object)
    same = lab[:, None] == lab[None, :]
    size = same.sum(axis=1).astype(float)
    if np.any(size < 2):
        raise TooFewClusters("a stratum holds one cluster after joining")
    A = np.where(same, (size / (size - 1))[:, None], 1.0)
    np.fill_diagonal(A, 0.0)
    return A


def combined_stat(cells: Sequence[tuple[str, str]], Ysum: np.ndarray, Xsum: np.ndarray) -> np.ndarray:
    """The one number: the mean over kinds of the mean over that kind's cells of Ysum/Xsum. Works on rows of
    replicates (R x cells) or one row. A cell with no weight on a replicate cannot be recomputed: TooFewClusters."""
    Ysum = np.atleast_2d(Ysum)
    Xsum = np.atleast_2d(Xsum)
    if np.any(Xsum <= 0):
        bad = sorted({cells[k] for k in np.argwhere(Xsum <= 0)[:, 1]})
        raise TooFewClusters(f"cells {bad} have no weight on a replicate: each rests on one cluster")
    r = Ysum / Xsum
    kinds = sorted({k for k, _ in cells})
    km = np.stack([r[:, [i for i, c in enumerate(cells) if c[0] == k]].mean(axis=1) for k in kinds], axis=1)
    return km.mean(axis=1)


def cell_stat(k: int) -> Callable:
    def f(cells, Ysum, Xsum):
        Ysum = np.atleast_2d(Ysum)
        Xsum = np.atleast_2d(Xsum)
        if np.any(Xsum[:, k] <= 0):
            raise TooFewClusters(f"cell {cells[k]} has no weight on a replicate: it rests on one cluster")
        return Ysum[:, k] / Xsum[:, k]
    return f


@dataclasses.dataclass(frozen=True)
class Interval:
    estimate: float
    low: float
    high: float
    se: float
    level: float
    df: int
    clusters: int
    strata: int                      # after joining
    replicates: tuple[float, ...]    # leave-one-cluster-out values, in the table's cluster order
    note: str = WITHIN_ONLY
    cluster_names: tuple[str, ...] = ()   # the cluster each replicate leaves out, in the same order

    @property
    def half_width(self) -> float:
        return (self.high - self.low) / 2


def _interval(table: ClusterTable, stat: Callable, order: Sequence[str], level: float,
              series: tuple[int, ...]) -> Interval:
    if not (0.0 < level < 1.0):
        raise EvalError(f"level must lie in (0, 1), got {level}")
    joined = join_strata(table.strata, order)
    nstr = len(set(joined))
    df = len(table.clusters) - nstr
    if df < 1:
        raise TooFewClusters(f"{len(table.clusters)} clusters in {nstr} strata: no degrees of freedom")
    A = replicate_factors(joined)

    def value(rows):  # rows: factors (R x clusters) -> statistic per row
        Xs = rows @ table.X
        out = None
        for sign, j in zip((-1.0, 1.0) if len(series) == 2 else (1.0,), series):
            v = stat(table.cells, rows @ table.Y[j], Xs)
            out = sign * v if out is None else out + sign * v
        return out

    full = float(value(np.ones((1, len(table.clusters))))[0])
    reps = value(A)
    size = {s: sum(1 for x in joined if x == s) for s in set(joined)}
    var = float(sum((size[joined[j]] - 1) / size[joined[j]] * (reps[j] - full) ** 2 for j in range(len(reps))))
    se = var ** 0.5
    t = float(stats.t.ppf(1 - (1 - level) / 2, df))
    return Interval(full, full - t * se, full + t * se, se, level, df, len(table.clusters), nstr,
                    tuple(float(x) for x in reps), cluster_names=tuple(table.clusters))


def deciding_clusters(iv: Interval) -> tuple[str, ...]:
    """For a gain: the clusters whose removal changes the estimate's sign (their leave-one-out value has the other sign,
    or is zero; M9 "Refuted if", I 4.2). The rule's statement names them at every look. Needs the leave-one-out values
    with their clusters: without them it raises (no silent fallback)."""
    if not iv.replicates or len(iv.cluster_names) != len(iv.replicates):
        raise EvalError("the interval carries no leave-one-out values with their clusters: whether one cluster decides "
                        "the gain's sign cannot be read")
    if iv.estimate == 0:
        return ()
    s = np.sign(iv.estimate)
    return tuple(c for c, r in zip(iv.cluster_names, iv.replicates) if np.sign(r) != s)


@dataclasses.dataclass(frozen=True)
class Reading:
    """A measure on one group: the one number and each cell, each with its interval."""
    combined: Interval
    cells: Mapping[tuple[str, str], Interval | None]   # None: the cell rests on one cluster (no interval)
    cell_estimates: Mapping[tuple[str, str], float]
    kind_estimates: Mapping[str, float]
    questions: int
    clusters: int
    question_ids: tuple[str, ...] = ()   # sorted: two readings compared side by side must hold the same questions


def _reading(table: ClusterTable, order, level, series) -> Reading:
    comb = _interval(table, combined_stat, order, level, series)
    cells, est = {}, {}
    ones = np.ones(len(table.clusters))
    for k, c in enumerate(table.cells):
        e = None
        for sign, j in zip((-1.0, 1.0) if len(series) == 2 else (1.0,), series):
            v = (ones @ table.Y[j])[k] / (ones @ table.X)[k]
            e = sign * v if e is None else e + sign * v
        est[c] = float(e)
        try:
            cells[c] = _interval(table, cell_stat(k), order, level, series)
        except TooFewClusters:
            cells[c] = None
    kinds = sorted({k for k, _ in table.cells})
    kind_est = {k: float(np.mean([est[c] for c in table.cells if c[0] == k])) for k in kinds}
    return Reading(comb, cells, est, kind_est, len(table.question_ids), len(table.clusters),
                   question_ids=tuple(table.question_ids))


def reading(obs: Sequence[Obs], design: Design, *, stratum_order: Sequence[str], level: float = LEVEL) -> Reading:
    """The weighted measure of one series, with its interval."""
    return _reading(build_table([obs], design), stratum_order, level, (0,))


def paired_gain(obs_then: Sequence[Obs], obs_now: Sequence[Obs], design: Design, *, stratum_order: Sequence[str],
                level: float = LEVEL) -> Reading:
    """now - then on the same questions, both ends recomputed on the same replicate (I 3.1)."""
    return _reading(build_table([obs_then, obs_now], design), stratum_order, level, (0, 1))


def table_interval(table: ClusterTable, *, stratum_order: Sequence[str], level: float = LEVEL,
                   gain: bool = False) -> Interval:
    """The combined number's interval straight from a table (used by the simulations; the same code path)."""
    return _interval(table, combined_stat, stratum_order, level, (0, 1) if gain else (0,))


# ---------------------------------------------------------------------------------------------------------------------
# The leave-one-out report (M9 refutation; I 4.2, 4.4): one cluster that decides a result is named.


@dataclasses.dataclass(frozen=True)
class ClusterRow:
    cluster: str
    stratum: str           # after joining
    questions: int
    weight: float          # the cluster's total weight in the reading
    pull: float            # its share of the total weight (size times weight)
    without: float         # the statistic with this cluster left out (its replicate)
    flips_sign: bool       # for a gain: leaving it out changes the sign of the estimate


@dataclasses.dataclass(frozen=True)
class LeaveOneOut:
    estimate: float
    rows: tuple[ClusterRow, ...]
    G: int
    questions_min: int
    questions_median: float
    questions_max: int
    effective_clusters: float      # 1 / sum(pull^2)
    deciding: tuple[str, ...]      # clusters whose removal changes the sign (gains only)

    def text(self) -> str:
        lines = [f"G {self.G}; questions per cluster min {self.questions_min} median {self.questions_median:g} "
                 f"max {self.questions_max}; effective clusters {self.effective_clusters:.1f}; estimate "
                 f"{self.estimate:.6f}"]
        for r in sorted(self.rows, key=lambda r: -r.pull):
            lines.append(f"  {r.cluster:<24} {r.stratum:<16} q {r.questions:>5} pull {r.pull:.4f} without "
                         f"{r.without:.6f}{'  FLIPS SIGN' if r.flips_sign else ''}")
        if self.deciding:
            lines.append("deciding clusters (the result's sign rests on each): " + ", ".join(self.deciding))
        return "\n".join(lines)


def leave_one_out(table: ClusterTable, *, stratum_order: Sequence[str], gain: bool) -> LeaveOneOut:
    iv = table_interval(table, stratum_order=stratum_order, gain=gain)
    joined = join_strata(table.strata, stratum_order)
    wt = table.X.sum(axis=1)
    pull = wt / wt.sum()
    dec = set(deciding_clusters(iv)) if gain else set()
    rows = []
    for j, c in enumerate(table.clusters):
        rows.append(ClusterRow(c, joined[j], int(table.n_questions[j]), float(wt[j]), float(pull[j]),
                               iv.replicates[j], c in dec))
    nq = table.n_questions
    return LeaveOneOut(iv.estimate, tuple(rows), len(rows), int(nq.min()), float(np.median(nq)), int(nq.max()),
                       float(1.0 / np.sum(pull ** 2)), tuple(r.cluster for r in rows if r.flips_sign))
