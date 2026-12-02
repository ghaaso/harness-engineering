"""Folds hold whole clusters; the cluster sets of each fold's fitting part and scored part are disjoint, asserted in
code (spec M2 point 3; RK 6.3, 7 mb-MERGE point 2: the silent mistake is folds over rows or questions, which put a
scored question's repository, its forks or the question itself into the fit).

The breaks these catch: a fold map over questions or repositories (a cluster with forks split across folds); a fold
with no cluster of some stratum; a fold file written twice or read back changed; a cross-fitting loop whose fit sees a
scored cluster, or whose disjointness check is not run before the fit.
"""
import numpy as np
import pytest
from hypothesis import given, settings, strategies as st

from mergefx import structure, table
from filefind.merge import crossfit as CF
from filefind.merge.folds import (N_FOLDS, FoldError, FoldLeak, check_disjoint, make_folds, question_folds, read_folds,
                                  write_folds)

# Three strata with 5, 6 and 7 clusters; clusters of 1 to 6 questions; every cluster has two repositories (forks).
STRATA = {"s0": [3, 1, 4, 2, 5], "s1": [2, 2, 6, 1, 3, 4], "s2": [1, 5, 2, 3, 2, 4, 6]}


def test_folds_are_whole_clusters_with_every_stratum():
    repos, qids = structure(STRATA, forks=2)
    ff = make_folds(qids, repos, seed=11)
    assert ff.n_folds == N_FOLDS == 5 and set(ff.folds.values()) == set(range(5))
    assert len(ff.folds) == 18                                         # 5 + 6 + 7 clusters, each in one fold
    for k in range(5):
        assert {ff.strata[c] for c, f in ff.folds.items() if f == k} == {"s0", "s1", "s2"}
    fold, cluster = question_folds(ff, qids, repos)
    for q in qids:                                                      # both forks' questions with their cluster
        assert fold[q] == ff.folds[q.split("r")[0]]
    # the same seed gives the same map whatever the order of the questions; another seed gives another split
    assert make_folds(list(reversed(qids)), repos, seed=11) == ff
    assert make_folds(qids, repos, seed=12).folds != ff.folds


def test_fold_file_written_once_and_read_back(tmp_path):
    repos, qids = structure(STRATA)
    ff = make_folds(qids, repos, seed=3)
    p = str(tmp_path / "folds.json")
    write_folds(p, ff)
    assert read_folds(p) == ff
    with pytest.raises(FoldError):
        write_folds(p, ff)


def test_impossible_or_foreign_inputs_raise():
    repos, qids = structure({"s0": [2, 2, 2, 2], "s1": [1, 1, 1, 1, 1]})   # s0 has 4 clusters for 5 folds
    with pytest.raises(FoldError):
        make_folds(qids, repos, seed=1)
    repos, qids = structure(STRATA)
    vrepos, vq = structure({"s0": [2]}, group="valid", prefix="v")
    with pytest.raises(FoldError):
        make_folds(qids + vq, repos + vrepos, seed=1)                  # a validation question is not cross-fitted


def test_check_disjoint_names_the_leak():
    cluster_of = {"a/1": "A", "a/2": "A", "b/1": "B"}
    assert check_disjoint(["b/1"], ["a/1", "a/2"], cluster_of) == (["B"], ["A"])
    with pytest.raises(FoldLeak):
        check_disjoint(["a/1", "b/1"], ["a/2"], cluster_of)            # one cluster on both sides
    with pytest.raises(FoldLeak):
        check_disjoint(["a/1"], ["a/1"], cluster_of)


def _toy(qids):
    """A table per question (one right file of three) and a stand-in for its rows."""
    return {q: table(q, ["x", "y", "z"], [[0.0], [1.0], [2.0]], {"y"}) for q in qids}, {q: q for q in qids}


def test_cross_fit_never_fits_on_a_scored_cluster():
    repos, qids = structure(STRATA, forks=2)
    ff = make_folds(qids, repos, seed=5)
    fold, cluster = question_folds(ff, qids, repos)
    tables, rows = _toy(qids)
    seen = []

    def fit(train_rows):            # the rows stand in as their question ids: record what each fit saw
        seen.append(set(train_rows))
        return len(seen) - 1

    cf = CF.cross_fit("toy", fit, lambda m, t: np.zeros(len(t.candidates)), rows, tables, fold, cluster)
    assert len(seen) == 6                                               # five fold fits and the full fit
    scored_all = []
    for k, rec in sorted(cf.folds.items()):
        scored = [q for q in qids if cf.oof_fold[q] == k]
        assert not {cluster[q] for q in seen[k]} & {cluster[q] for q in scored}
        assert set(rec["scored_clusters"]) == {cluster[q] for q in scored}
        assert set(rec["fit_clusters"]) == {cluster[q] for q in seen[k]}
        assert seen[k] | set(scored) == set(qids)                       # the fit sees every other fold
        scored_all += rec["scored_clusters"]
    assert sorted(scored_all) == sorted(ff.folds)                       # every cluster scored once, out of fold
    assert seen[5] == set(qids)                                         # the full fit: all training questions


def test_cross_fit_checks_before_it_fits(monkeypatch):
    repos, qids = structure(STRATA)
    ff = make_folds(qids, repos, seed=5)
    fold, cluster = question_folds(ff, qids, repos)
    tables, rows = _toy(qids)
    honest = CF.split_fold

    leaked = []

    def leaky(k, qf):              # one question of a scored cluster moved to the fit; its cluster-mates still scored
        fitting, scored = honest(k, qf)
        multi = [q for q in scored if sum(cluster[p] == cluster[q] for p in scored) > 1]
        if not multi:
            return fitting, scored
        leaked.append(k)
        return fitting + multi[:1], [p for p in scored if p != multi[0]]

    monkeypatch.setattr(CF, "split_fold", leaky)
    fits = []

    def fit(train_rows):
        fits.append(len(leaked))
        return None

    with pytest.raises(FoldLeak):
        CF.cross_fit("toy", fit, lambda m, t: np.zeros(len(t.candidates)), rows, tables, fold, cluster)
    assert leaked and all(n == 0 for n in fits)   # it raised in the first leaky fold, before any fit of it


@settings(max_examples=60, deadline=None)
@given(st.lists(st.lists(st.integers(1, 6), min_size=5, max_size=8), min_size=1, max_size=3),
       st.integers(0, 2**31 - 1), st.integers(1, 3))
def test_any_structure_whole_clusters(sizes, seed, forks):
    repos, qids = structure({f"s{i}": s for i, s in enumerate(sizes)}, forks=forks)
    ff = make_folds(qids, repos, seed=seed)
    fold, cluster = question_folds(ff, qids, repos)
    by_cluster = {}
    for q in qids:
        by_cluster.setdefault(cluster[q], set()).add(fold[q])
    assert all(len(v) == 1 for v in by_cluster.values())             # whole clusters
    for k in range(N_FOLDS):
        fitting, scored = CF.split_fold(k, fold)
        check_disjoint(fitting, scored, cluster)
        assert {ff.strata[cluster[q]] for q in scored} == set(ff.strata.values())
