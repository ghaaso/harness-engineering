"""Test utilities for the calibration tests (not package code): builders and a brute-force miss share written with
plain loops, independent of shift.py's masses and grid indices."""
from __future__ import annotations

import numpy as np

from filefind.calib.costs import BODY, NONE
from filefind.calib.data import CalibSet


def brute_miss_share(cs: CalibSet, codes, sent: str, kind: str, weight: dict, within: dict | None) -> float:
    """sum_u w_u L_u / sum_u w_u, L_u = (sum_q a_q x missed_q / needed_q) / sum_q a_q over the unit's questions with
    a needed span; units without one are left out. Written loop by loop from M12 point 4's words."""
    codes = np.asarray(codes)
    per_q = {}
    for j in range(cs.n_spans):
        if not cs.y[j]:
            continue
        sent_j = codes[j] == BODY if sent == "body" else codes[j] != NONE
        need, miss = per_q.get(int(cs.q[j]), (0, 0))
        per_q[int(cs.q[j])] = (need + 1, miss + (0 if sent_j else 1))
    units = {}
    for qi, (need, miss) in per_q.items():
        if kind == "question":
            u, a = cs.question_ids[qi], 1.0
        else:
            u, a = cs.cluster_ids[qi], within[cs.question_ids[qi]]
        num, den = units.get(u, (0.0, 0.0))
        units[u] = (num + a * miss / need, den + a)
    num = sum(weight[u] * n / d for u, (n, d) in units.items())
    return num / sum(weight[u] for u in units)


def small_set(half, us, ts, ss, ys, qs, clusters, kinds=None):
    """A half from per-span lists; question i is in cluster clusters[i]; identity-map logits us."""
    nq = len(clusters)
    return CalibSet.build(half=half, family="graph", question_ids=[f"{clusters[i]}/q{i}" for i in range(nq)],
                          cluster_ids=list(clusters), kind=np.zeros(nq, np.int8) if kinds is None else kinds,
                          never_held=np.zeros(nq, np.int64), q=np.asarray(qs, np.int64), z=np.asarray(us, float),
                          z1=None, t=np.asarray(ts, float), s=np.asarray(ss, float), y=np.asarray(ys, bool))
