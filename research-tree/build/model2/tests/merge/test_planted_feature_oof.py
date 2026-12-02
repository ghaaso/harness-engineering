"""A planted feature a fit could memorise does not show in out-of-fold scores (spec M2 "Refuted if" and units; RK 6.1,
6.3, 7 mb-MERGE point 1: a later stage must never train on scores a fit gave to its own training examples).

The planted feature is a repository's private marker: every question of cluster c has its right file at the marker
value m_c, and its wrong files at markers drawn evenly from all clusters' values. Neither column alone says anything
(each marker value is right one time in twelve over the group, and every cluster has one right file per question);
only the pair (cluster, marker) does, and only for a cluster the fit has seen. So a fit can learn it in sample, and a
score on a question of a cluster the fit never saw cannot carry it. The learner is mb-GCOL's trees arm with ltr.py's
settings (100 trees, at least 20 rows a leaf), cross-fitted by this unit over the fold file.

The breaks these catch: a fold fit that sees the questions it scores; folds over questions instead of clusters (the
fit then sees the scored question's repository through its other questions). The control test makes the second break
on purpose and shows the planted feature then shows, so the measure can see it.
"""
import numpy as np
import pytest

from mergefx import all_rows, structure, table
from filefind.merge import crossfit as CF
from filefind.merge.folds import make_folds, question_folds

N_CAND = 12
TREES = {"params": {"num_leaves": 31, "learning_rate": 0.1}, "truncation_level": N_CAND}


def _planted(rng, qids, cluster_of, codes, markers, pool):
    tables = {}
    for q in qids:
        c = cluster_of[q]
        x = np.empty((N_CAND, 2))
        x[:, 0] = codes[c]
        x[:, 1] = rng.choice(pool, size=N_CAND)
        right = int(rng.integers(N_CAND))
        x[right, 1] = markers[c]
        cands = [f"f{i}" for i in range(N_CAND)]
        tables[q] = table(q, cands, x, {cands[right]})
    return tables


@pytest.fixture(scope="module")
def planted():
    rng = np.random.default_rng(20261202)
    repos, qids = structure({"s0": [16] * 6, "s1": [16] * 6})
    vrepos, vqids = structure({"s0": [4], "s1": [4]}, group="valid", prefix="v")
    cluster_of = {q: r.cluster_id for r in repos + vrepos for q in qids + vqids if q.split("/")[0] == r.repo_id}
    clusters = sorted({r.cluster_id for r in repos + vrepos})
    codes = {c: float(i) for i, c in enumerate(clusters)}
    markers = dict(zip(clusters, rng.permutation(len(clusters)).astype(float)))
    pool = np.array([markers[c] for c in clusters if not c.startswith("v")])
    tables = _planted(rng, qids, cluster_of, codes, markers, pool)
    valid = list(_planted(rng, vqids, cluster_of, codes, markers, pool).values())
    rows = {q: all_rows(t, 1.0) for q, t in tables.items()}
    fit, score = CF.first_stage(("trees", "trees", None, True), valid, [], linear={}, trees=TREES)
    return repos, qids, tables, rows, fit, score


def auc(tables, scores):
    """Mean over questions of the share of wrong files scored below the right file (a tie counts one half)."""
    vals = []
    for q, t in tables.items():
        s = np.asarray(scores[q])
        r = [i for i, c in enumerate(t.candidates) if c in t.right][0]
        w = np.delete(s, r)
        vals.append(((w < s[r]).sum() + 0.5 * (w == s[r]).sum()) / len(w))
    return float(np.mean(vals))


def test_planted_feature_does_not_show_out_of_fold(planted):
    repos, qids, tables, rows, fit, score = planted
    ff = make_folds(qids, repos, seed=1)
    fold, cluster = question_folds(ff, qids, repos)
    cf = CF.cross_fit("trees planted", fit, score, rows, tables, fold, cluster)
    in_sample, oof = auc(tables, cf.in_sample), auc(tables, cf.oof)
    # the feature can be memorised: the full fit ranks the right file of its own questions high
    assert in_sample > 0.85, in_sample
    # and it does not show out of fold: 192 questions of 11 wrong files each; with no signal the mean is 0.5 with a
    # standard error of about 0.29 / sqrt(192) = 0.02, so 0.6 is five standard errors above chance
    assert oof < 0.6, (oof, in_sample)
    print(f"planted feature: in sample {in_sample:.3f}, out of fold {oof:.3f}")


def test_control_folds_over_questions_let_it_show(planted):
    """The silent mistake made on purpose: folds over questions, the disjointness check switched off."""
    repos, qids, tables, rows, fit, score = planted
    fold = {q: i % 5 for i, q in enumerate(sorted(qids))}
    cluster = {q: q for q in qids}                      # each question its own "cluster": the check sees no overlap
    cf = CF.cross_fit("trees planted, folds over questions", fit, score, rows, tables, fold, cluster, full=False)
    leaked = auc(tables, cf.oof)
    assert leaked > 0.7, leaked
    print(f"folds over questions: out of fold {leaked:.3f}")
