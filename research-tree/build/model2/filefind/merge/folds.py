"""The fold file of the cross-fitted first stages (plan row C20; spec M2 point 3; RK 6.2, 6.3).

Five folds of whole clusters, every fold holding clusters of every stratum, by scikit-learn's grouped and stratified
splitter (`StratifiedGroupKFold`): the samples are the training group's questions, grouped by their repository's
cluster and stratified by its stratum (a question's cluster and stratum are its repository's, DC section 5). The
splitter balances question counts per stratum; that every fold holds a cluster of every stratum is asserted, and a
split that misses one raises (handed back). One fold file (cluster to fold) is written once and read by every
cross-fitted stage. A second split with another seed is made the same way; it is scored once for its recall at 200
and freezes nothing (`crossfit.cross_fit(..., full=False)`).

No order in time is imposed between folds (M2 point 4). The fit of a fold never sees a question of a cluster it
scores: `check_disjoint` asserts it in code, and the cross-fitting calls it before every fit.
"""
from __future__ import annotations

import dataclasses
import json
import os

import numpy as np

from filefind.labels.weights import repo_of

N_FOLDS = 5   # M2 point 3 (RK 6.2: a small round number; AH section 6)


class FoldError(ValueError):
    """A fold that cannot be made or read as the specification says (no silent fallback)."""


class FoldLeak(FoldError):
    """A fit that would see a cluster it scores."""


@dataclasses.dataclass(frozen=True)
class FoldFile:
    seed: int
    n_folds: int
    folds: dict      # cluster -> fold
    strata: dict     # cluster -> stratum


def question_clusters(question_ids, repos, group: str = "train") -> dict:
    """{question id: (cluster, stratum)} from the repositories' rows; every question must be of `group`."""
    by_repo = {r.repo_id: r for r in repos}
    out = {}
    for q in question_ids:
        r = by_repo.get(repo_of(q))
        if r is None:
            raise FoldError(f"{q}: no repository row, so its cluster is not known")
        if r.group != group:
            raise FoldError(f"{q}: its repository is in group {r.group!r}, not {group!r}")
        out[q] = (r.cluster_id, r.stratum)
    return out


def make_folds(question_ids, repos, seed: int, n_folds: int = N_FOLDS) -> FoldFile:
    from sklearn.model_selection import StratifiedGroupKFold
    if isinstance(seed, bool) or not isinstance(seed, int):
        raise FoldError(f"the seed must be an int, got {seed!r}")
    ids = list(question_ids)
    qs = sorted(set(ids))
    if len(qs) != len(ids):
        raise FoldError("a question is named twice")
    qc = question_clusters(qs, repos)
    strata = {}
    for c, s in qc.values():
        if strata.setdefault(c, s) != s:
            raise FoldError(f"cluster {c} holds repositories of two strata")
    groups = np.array([qc[q][0] for q in qs])
    y = np.array([qc[q][1] for q in qs])
    folds = {}
    split = StratifiedGroupKFold(n_splits=n_folds, shuffle=True, random_state=seed)
    for k, (_, test) in enumerate(split.split(np.zeros((len(qs), 1)), y, groups)):
        for c in set(groups[test]):
            if folds.setdefault(c, k) != k:
                raise FoldError(f"cluster {c} was split across folds")
    ff = FoldFile(seed, n_folds, dict(sorted(folds.items())), dict(sorted(strata.items())))
    check_folds(ff)
    return ff


def check_folds(ff: FoldFile) -> None:
    """Every cluster in one fold of 0..n-1; every fold holds clusters of every stratum (M2 point 3)."""
    if set(ff.folds) != set(ff.strata):
        raise FoldError("the fold map and the strata name different clusters")
    if set(ff.folds.values()) != set(range(ff.n_folds)):
        raise FoldError(f"the folds used are {sorted(set(ff.folds.values()))}, not 0..{ff.n_folds - 1}")
    all_strata = set(ff.strata.values())
    for k in range(ff.n_folds):
        have = {ff.strata[c] for c, f in ff.folds.items() if f == k}
        if have != all_strata:
            raise FoldError(f"fold {k} holds no cluster of stratum(s) {sorted(all_strata - have)} "
                            "(the splitter balances question counts; handed back)")


def write_folds(path: str, ff: FoldFile) -> None:
    """Written once: an existing file raises."""
    check_folds(ff)
    if os.path.exists(path):
        raise FoldError(f"{path} exists: the fold file is written once")
    import sklearn
    doc = {"splitter": "sklearn.model_selection.StratifiedGroupKFold(shuffle=True)", "sklearn": sklearn.__version__,
           "samples": "training questions, grouped by cluster, stratified by stratum", "seed": ff.seed,
           "n_folds": ff.n_folds, "folds": ff.folds, "strata": ff.strata}
    with open(path, "x", encoding="utf-8") as fh:
        json.dump(doc, fh, indent=1, sort_keys=True)


def read_folds(path: str) -> FoldFile:
    with open(path, encoding="utf-8") as fh:
        doc = json.load(fh)
    ff = FoldFile(int(doc["seed"]), int(doc["n_folds"]), {c: int(f) for c, f in doc["folds"].items()},
                  dict(doc["strata"]))
    check_folds(ff)
    return ff


def question_folds(ff: FoldFile, question_ids, repos) -> tuple:
    """({question id: fold}, {question id: cluster}) for training questions; a cluster with no fold raises."""
    qc = question_clusters(question_ids, repos)
    fold, cluster = {}, {}
    for q, (c, _) in qc.items():
        if c not in ff.folds:
            raise FoldError(f"{q}: its cluster {c} has no fold in the fold file")
        fold[q], cluster[q] = ff.folds[c], c
    return fold, cluster


def check_disjoint(fitting, scored, cluster_of) -> tuple:
    """Asserted before every fit: the cluster sets of the fitting part and of the scored part are disjoint (and so are
    their questions). Returns (fitting clusters, scored clusters), sorted."""
    fitting, scored = list(fitting), list(scored)
    both = set(fitting) & set(scored)
    if both:
        raise FoldLeak(f"questions both fitted and scored: {sorted(both)[:5]}")
    fc = {cluster_of[q] for q in fitting}
    sc = {cluster_of[q] for q in scored}
    if fc & sc:
        raise FoldLeak(f"clusters both fitted and scored: {sorted(fc & sc)[:5]}")
    return sorted(fc), sorted(sc)
