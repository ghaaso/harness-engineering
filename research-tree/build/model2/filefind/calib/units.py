"""Spec M9's weights for the calibration units, for the case the specification settles only (NOTES.md points 4 to 6).

`m9_question_weights`: per question read in full (draw probability 1), mb-LABEL's measure weight: the repository's
weight 1/(p_incl x its stratum's share of drawn clusters in its group [x p_depth for host tiers]) times 1/n_in_unit.
`m9_cluster_weights`: one weight per cluster, the repository weight of its questions; when a cluster's questions give
more than one value (host tiers with p_depth, or repositories of the cluster that differ) the weight is not stated
and NotStated is raised: handed back, never chosen here.
"""
from __future__ import annotations

from ..labels.weights import measure_weights, repo_measure_weight, repo_of, stratum_group_shares
from .costs import CalibError, NotStated


def _check_ids(questions):
    for q in questions:
        if repo_of(q.question_id) != q.repo_id:
            raise CalibError(f"{q.question_id}: a question id begins with its repository id {q.repo_id}")


def m9_question_weights(repos, questions, host_tiers) -> dict:
    _check_ids(questions)
    return measure_weights(repos, questions, {q.question_id: 1.0 for q in questions}, host_tiers)


def m9_cluster_weights(repos, questions, host_tiers) -> dict:
    _check_ids(questions)
    host_tiers = frozenset(host_tiers)
    shares = stratum_group_shares(repos)
    by_id = {r.repo_id: r for r in repos}
    out = {}
    for q in questions:
        r = by_id.get(q.repo_id)
        if r is None:
            raise CalibError(f"{q.question_id}: repository {q.repo_id} is not among the repositories")
        if r.cluster_id != q.cluster_id:
            raise CalibError(f"{q.question_id}: cluster {q.cluster_id} differs from its repository's {r.cluster_id}")
        w = repo_measure_weight(r, q.tier, shares, host_tiers)
        if out.setdefault(q.cluster_id, w) != w:
            raise NotStated(f"cluster {q.cluster_id}: its questions give weights {out[q.cluster_id]!r} and {w!r}; "
                            f"one weight per cluster is not stated (NOTES.md point 4)")
    return out
