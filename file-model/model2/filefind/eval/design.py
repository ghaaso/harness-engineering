"""The draw's design, the weights of a measure, and the table of cluster totals every reading is computed from.

Spec M9 points 1 to 4 (BUILD-SPEC-HYPOTHESIS-2026-12-02.md); data contract v0.3 sections 5, 6 and 9.

- A question weighs 1/`n_in_unit` over its draw probability (the checkpoint sample's, or 1 when every question of the
  repository is read).
- A repository weighs one over (`p_incl` x the share of its stratum's drawn clusters that went to its group x `p_depth`
  for tiers that need host records).
- A measure is computed per tier and never on a pooled sample (DC 139): the cells are (kind, tier). The one number a
  job's rule reads is the mean over the kinds of question of the mean over that kind's cells.
- Every average is the ratio of two weighted totals, so a reading needs, per cluster and cell, the weighted total of
  the values (Y) and of the weights (X). Clusters (forks together, DC 99) are the unit of every interval.

No silent fallback: a missing or malformed input raises EvalError.
"""
from __future__ import annotations

import dataclasses
import math
from collections import defaultdict
from typing import Iterable, Mapping, Sequence

import numpy as np

GROUPS = ("train", "valid", "merge_fit", "calib", "test")
KINDS = ("change", "issue", "error")
TIERS = ("C1", "C2", "I1", "I2", "I3", "E1", "E2", "E3", "E4", "E5")
# Tiers that need host records (contract section 6, the tier table; section 13: with no host only C1, C2 and I3
# exist; E4 is planted, E5 is an outside set). A reading of the contract, listed under "Handed back" in NOTES.md.
HOST_TIERS = frozenset({"I1", "I2", "E1", "E2", "E3"})


class EvalError(ValueError):
    """An input to the evaluation package is missing, malformed or outside what the design allows."""


@dataclasses.dataclass(frozen=True)
class Repo:
    repo_id: str
    cluster_id: str
    stratum: str
    p_incl: float
    group: str
    depth: str
    p_depth: float


def _prob(v, where):
    if isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v) or not (0.0 < v <= 1.0):
        raise EvalError(f"{where}: a probability must lie in (0, 1], got {v!r}")
    return float(v)


def repos_from_rows(rows: Iterable) -> dict[str, Repo]:
    """Repos from rows of `repos.parquet` (any object with the contract's attributes). Every group, not only the one
    read: the share of a stratum's clusters that went to a group needs the whole draw."""
    out: dict[str, Repo] = {}
    for r in rows:
        rid = getattr(r, "repo_id")
        if rid in out:
            raise EvalError(f"repo {rid}: listed twice")
        if r.group not in GROUPS:
            raise EvalError(f"repo {rid}: group {r.group!r} is not one of {GROUPS}")
        if not isinstance(r.stratum, str) or r.stratum == "" or not isinstance(r.cluster_id, str) or r.cluster_id == "":
            raise EvalError(f"repo {rid}: stratum and cluster_id must be non-empty strings")
        out[rid] = Repo(rid, r.cluster_id, r.stratum, _prob(r.p_incl, f"repo {rid} p_incl"), r.group, r.depth,
                        _prob(r.p_depth, f"repo {rid} p_depth"))
    if not out:
        raise EvalError("no repositories")
    by_cluster: dict[str, set] = defaultdict(set)
    for r in out.values():
        by_cluster[r.cluster_id].add((r.group, r.stratum))
    for c, gs in by_cluster.items():
        if len(gs) != 1:
            raise EvalError(f"cluster {c}: its repositories carry more than one (group, stratum): {sorted(gs)}")
    return out


def group_shares(repos: Mapping[str, Repo]) -> dict[tuple[str, str], float]:
    """(stratum, group) -> the share of the stratum's drawn clusters that went to the group (M9 point 3)."""
    clusters: dict[str, dict[str, str]] = defaultdict(dict)  # stratum -> cluster -> group
    for r in repos.values():
        clusters[r.stratum][r.cluster_id] = r.group
    shares = {}
    for s, cg in clusters.items():
        n = len(cg)
        counts: dict[str, int] = defaultdict(int)
        for g in cg.values():
            counts[g] += 1
        for g, k in counts.items():
            shares[(s, g)] = k / n
    return shares


@dataclasses.dataclass(frozen=True)
class Design:
    """The draw as one group sees it. Built by `Design.for_group`; the test group only through `testonce`."""
    group: str
    repos: Mapping[str, Repo]            # every repository of the draw
    shares: Mapping[tuple[str, str], float]

    @staticmethod
    def for_group(repos: Mapping[str, Repo], group: str) -> "Design":
        if group == "test":
            raise EvalError("the test group is scored once, on the PC, through testonce.score_test_once (C63); "
                            "no other reading may touch it")
        return Design._make(repos, group)

    @staticmethod
    def _make(repos, group):
        if group not in GROUPS:
            raise EvalError(f"group {group!r} is not one of {GROUPS}")
        if not any(r.group == group for r in repos.values()):
            raise EvalError(f"no repository of the draw is in group {group!r}")
        return Design(group, dict(repos), group_shares(repos))

    def repo(self, repo_id: str) -> Repo:
        r = self.repos.get(repo_id)
        if r is None:
            raise EvalError(f"repo {repo_id}: not in the draw")
        if r.group != self.group:
            raise EvalError(f"repo {repo_id}: in group {r.group!r}, this reading is of group {self.group!r}")
        return r

    def repo_weight(self, repo_id: str, tier: str) -> float:
        r = self.repo(repo_id)
        if tier not in TIERS:
            raise EvalError(f"tier {tier!r} is not one of {TIERS}")
        p = r.p_incl * self.shares[(r.stratum, r.group)]
        if tier in HOST_TIERS:
            p *= r.p_depth
        return 1.0 / p


@dataclasses.dataclass(frozen=True)
class Obs:
    """One question's value in one reading. `p_draw` is its probability in the sample read (1 if all were read)."""
    question_id: str
    repo_id: str
    kind: str
    tier: str
    n_in_unit: int
    p_draw: float
    value: float


def question_weight(o: Obs) -> float:
    if isinstance(o.n_in_unit, bool) or not isinstance(o.n_in_unit, int) or o.n_in_unit < 1:
        raise EvalError(f"{o.question_id}: n_in_unit must be an integer >= 1, got {o.n_in_unit!r}")
    return 1.0 / (o.n_in_unit * _prob(o.p_draw, f"{o.question_id} p_draw"))


@dataclasses.dataclass(frozen=True)
class ClusterTable:
    """Per cluster and cell, the weighted totals. `Y` holds one (clusters x cells) array per series (a checkpoint, a
    model, a reading); every series covers the same questions with the same weights, so `X` is shared and two series
    are paired by construction."""
    clusters: tuple[str, ...]
    strata: tuple[str, ...]           # the draw's stratum of each cluster, before any joining
    cells: tuple[tuple[str, str], ...]  # (kind, tier)
    X: np.ndarray                     # clusters x cells
    Y: tuple[np.ndarray, ...]         # series of clusters x cells
    n_questions: np.ndarray           # clusters: questions read
    question_ids: tuple[str, ...]     # sorted, the questions the table holds


def build_table(series: Sequence[Sequence[Obs]], design: Design) -> ClusterTable:
    """The cluster totals of one or more series of observations over the same questions."""
    if not series:
        raise EvalError("no series")
    first = {}
    for o in series[0]:
        if o.question_id in first:
            raise EvalError(f"{o.question_id}: twice in one series")
        first[o.question_id] = o
    if not first:
        raise EvalError("a reading needs at least one question")
    for j, s in enumerate(series[1:], 1):
        ids = [o.question_id for o in s]
        if len(ids) != len(set(ids)) or set(ids) != set(first):
            raise EvalError(f"series {j} does not hold exactly the questions of series 0: a paired reading needs the "
                            "same questions at both ends")
        for o in s:
            f = first[o.question_id]
            if (o.repo_id, o.kind, o.tier, o.n_in_unit, o.p_draw) != (f.repo_id, f.kind, f.tier, f.n_in_unit, f.p_draw):
                raise EvalError(f"{o.question_id}: its design fields differ between series 0 and {j}")
    for o in first.values():
        if o.kind not in KINDS:
            raise EvalError(f"{o.question_id}: kind {o.kind!r} is not one of {KINDS}")
    clusters = sorted({design.repo(o.repo_id).cluster_id for o in first.values()})
    cells = sorted({(o.kind, o.tier) for o in first.values()})
    ci = {c: i for i, c in enumerate(clusters)}
    ki = {k: i for i, k in enumerate(cells)}
    X = np.zeros((len(clusters), len(cells)))
    nq = np.zeros(len(clusters), dtype=np.int64)
    w = {}
    for q, o in first.items():
        wt = design.repo_weight(o.repo_id, o.tier) * question_weight(o)
        c = ci[design.repo(o.repo_id).cluster_id]
        X[c, ki[(o.kind, o.tier)]] += wt
        nq[c] += 1
        w[q] = (c, ki[(o.kind, o.tier)], wt)
    Ys = []
    for s in series:
        Y = np.zeros_like(X)
        for o in s:
            v = o.value
            if isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v):
                raise EvalError(f"{o.question_id}: value must be a finite number, got {v!r}")
            c, k, wt = w[o.question_id]
            Y[c, k] += wt * float(v)
        Ys.append(Y)
    strata = []
    for c in clusters:
        ss = {r.stratum for r in design.repos.values() if r.cluster_id == c}
        strata.append(ss.pop())
    return ClusterTable(tuple(clusters), tuple(strata), tuple(cells), X, tuple(Ys), nq, tuple(sorted(first)))
