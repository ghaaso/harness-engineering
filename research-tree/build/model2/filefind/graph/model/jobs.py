"""The hybrid's jobs: the two models on all the data, the reference and the card arms on one shared quarter
(spec M7, M3, M11; CP 196-199; plan rows C40, C42, C43). Names are mb-POD's plan names (`pod.constants`).

M7: "Card arms, each on the same quarter of the training clusters (one draw with known probability, shared by all),
each read against the reference"; the reference is "the hybrid, 3 layers, width 256, on the quarter". Model B is not
an arm: it trains on all the data beside the hybrid (M3). Each arm differs from the reference in exactly what M7's
table names: one switch, the list it reads (the bridge), or the size (the big form).
"""
from __future__ import annotations

import dataclasses

import numpy as np

from filefind.rows.draw import draw_uniform

from .config import BIG_FORM, SMALL_FORM, Dims, HybridConfig, ModelError, Switches
from .hybrid import Hybrid

ALL, QUARTER = "all", "quarter"
LINEAR_TOP200 = "linear_top200"            # M10, M11 point 1: the linear stage's top 200
PIPELINE_SHORTLIST = "pipeline_shortlist"  # the bridge: the pipeline's frozen shortlist, its first 200 files


@dataclasses.dataclass(frozen=True)
class Job:
    name: str
    switches: Switches
    layers: int
    width: int
    data: str        # ALL: the training group's clusters; QUARTER: the shared draw
    files: str       # which list gives the file tokens
    what: str        # M7's words for what it switches


_REF = dict(switches=Switches(), layers=SMALL_FORM[0], width=SMALL_FORM[1], files=LINEAR_TOP200)

JOBS = (
    Job("hybrid", data=ALL, what="the hybrid on all the data", **_REF),
    Job("model_b", data=ALL, what="the hybrid without attention between candidates (M3)",
        **{**_REF, "switches": Switches(candidate_attention=False)}),
    Job("reference", data=QUARTER, what="the hybrid, 3 layers, width 256, on the quarter", **_REF),
    Job("arm_no_marks", data=QUARTER, what="start marks and start weights set to zero",
        **{**_REF, "switches": Switches(marks=False)}),
    Job("arm_no_exact_columns", data=QUARTER, what="the map from the columns into the token removed",
        **{**_REF, "switches": Switches(exact_columns=False)}),
    Job("arm_no_gate", data=QUARTER, what="every gate fixed at 1", **{**_REF, "switches": Switches(gate=False)}),
    Job("arm_kinds_merged", data=QUARTER, what="one relation for all link kinds, the kind as a feature",
        **{**_REF, "switches": Switches(kinds_merged=True)}),
    Job("arm_bias_removed", data=QUARTER, what="attention by content only", **{**_REF, "switches": Switches(bias=False)}),
    Job("arm_bridge", data=QUARTER, what="the hybrid on the pipeline's frozen shortlist, its first 200 files",
        **{**_REF, "files": PIPELINE_SHORTLIST}),
    Job("big_hybrid", data=QUARTER, what="6 layers, width 512",
        **{**_REF, "layers": BIG_FORM[0], "width": BIG_FORM[1]}),
)
BY_NAME = {j.name: j for j in JOBS}


def job(name: str) -> Job:
    if name not in BY_NAME:
        raise ModelError(f"no job {name!r}; the jobs are {sorted(BY_NAME)}")
    return BY_NAME[name]


def config(j: Job, dims: Dims) -> HybridConfig:
    return HybridConfig(dims=dims, layers=j.layers, width=j.width, switches=j.switches)


def build(j: Job, dims: Dims) -> Hybrid:
    return Hybrid(config(j, dims))


@dataclasses.dataclass(frozen=True)
class Quarter:
    clusters: tuple      # the drawn training clusters, in the pool's order
    probability: float   # each cluster's inclusion probability, k / n
    k: int
    n: int
    seed: int


def draw_quarter(training_clusters, k: int, seed: int) -> Quarter:
    """One uniform draw of k of the n training clusters without replacement, each with probability k / n (mb-ROWS
    `draw_uniform`). k is the caller's: a quarter of n, rounded down or up when 4 does not divide n (handed back)."""
    pool = tuple(training_clusters)
    n = len(pool)
    if n < 4:
        raise ModelError(f"{n} training clusters hold no quarter")
    if k not in {n // 4, -(-n // 4)}:
        raise ModelError(f"k = {k} is not a quarter of {n} clusters (n // 4 or its ceiling)")
    drawn = draw_uniform(pool, k, np.random.default_rng(seed))
    return Quarter(tuple(c for c, _ in drawn), k / n, k, n, int(seed))


def clusters_of(j: Job, training_clusters, quarter: Quarter) -> tuple:
    """The clusters a job trains on: all of them, or the one shared quarter."""
    pool = tuple(training_clusters)
    if j.data == ALL:
        return pool
    if quarter.n != len(pool) or not set(quarter.clusters) <= set(pool):
        raise ModelError("the quarter was not drawn from these training clusters")
    return quarter.clusters
