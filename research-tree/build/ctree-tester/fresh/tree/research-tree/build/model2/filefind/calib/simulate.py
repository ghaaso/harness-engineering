"""Made-up worlds for M12's checks (the tests): the identity map, repositories with an effect on every logit of their
spans, and the true miss share of a new repository computed exactly.

A needed span of a unit with mean mu and effect e ~ N(0, sd^2) has logit z = mu + e + N(0, 1); under the identity map
it is sent at lambda when z >= cut(t) - lambda. Over a new unit its miss probability is
Phi((cut(t) - lambda - mu) / sqrt(1 + sd^2)); with t drawn evenly from `t_values` the true risk is the mean of that
over `t_values` (`true_risk`). Unneeded spans (logit mu_unneeded + e + N(0, 1)) only fill the set sizes printed.
"""
from __future__ import annotations

import functools

import numpy as np
from scipy.stats import norm

from .costs import CalibError, CostRule
from .data import KINDS, CalibSet
from .shift import Units, check_sent
from .tempmap import TempMap


def identity_map() -> TempMap:
    return TempMap(stage="final", pairs={k: (1.0, 0.0) for k in KINDS}, source={k: "given" for k in KINDS})


@functools.lru_cache(maxsize=16)
def _ids(n_units: int, q_per_unit: int):
    qids = tuple(f"k{u}/q{i}" for u in range(n_units) for i in range(q_per_unit))
    cids = tuple(f"k{u}" for u in range(n_units) for _ in range(q_per_unit))
    return qids, cids


def world(rng, *, mu_unit, q_per_unit: int, needed_per_q: int, sd_repo: float, t_values, s: int, half: str,
          unneeded_per_q: int = 0, mu_unneeded: float = -4.0) -> CalibSet:
    """One half: unit u (cluster k<u>) has mean logit mu_unit[u] for its needed spans and one effect for all its
    spans. Kinds cycle over the questions. Graph family (no pass 1)."""
    mu_unit = np.asarray(mu_unit, float)
    U = len(mu_unit)
    eff = rng.normal(0.0, sd_repo, U) if sd_repo > 0 else np.zeros(U)
    Q = U * q_per_unit
    per_q = needed_per_q + unneeded_per_q
    q = np.repeat(np.arange(Q), per_q)
    unit_of_span = q // q_per_unit
    y = np.tile(np.r_[np.ones(needed_per_q, bool), np.zeros(unneeded_per_q, bool)], Q)
    z = np.where(y, mu_unit[unit_of_span], mu_unneeded) + eff[unit_of_span] + rng.standard_normal(len(q))
    t = rng.choice(np.asarray(t_values, float), size=len(q))
    qids, cids = _ids(U, q_per_unit)
    return CalibSet.build(half=half, family="graph", question_ids=qids, cluster_ids=cids,
                          kind=np.arange(Q) % len(KINDS), never_held=np.zeros(Q, np.int64), q=q, z=z, z1=None,
                          t=t, s=np.full(len(q), float(s)), y=y)


def repository_units(n_units: int, q_per_unit: int, weights=None) -> Units:
    qids, _ = _ids(n_units, q_per_unit)
    w = np.ones(n_units) if weights is None else np.asarray(weights, float)
    return Units(kind="repository", weight={f"k{u}": float(w[u]) for u in range(n_units)},
                 within={x: 1.0 for x in qids})


def question_units(n_units: int, q_per_unit: int) -> Units:
    qids, _ = _ids(n_units, q_per_unit)
    return Units(kind="question", weight={x: 1.0 for x in qids}, within=None)


def true_risk(lam: float, rule: CostRule, *, mu: float, sd_repo: float, t_values, s: int, sent: str) -> float:
    """The miss share expected on a new unit at shift lam (identity map)."""
    if lam < 0:
        raise CalibError("lambda >= 0")
    t = np.asarray(t_values, float)
    send, body = rule.cut_logits(t, np.full_like(t, float(s)))
    cut = body if check_sent(sent) == "body" else send
    return float(np.mean(norm.cdf((cut - lam - mu) / np.sqrt(1.0 + sd_repo ** 2))))
