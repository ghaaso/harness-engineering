"""The hybrid's jobs: the two models on all the data, the reference and the card arms on one shared quarter
(spec M7, M3, M11; CP 196-199; plan rows C40, C42, C43). Names are mb-POD's plan names (`pod.constants`).

M7: "Card arms, each on the same quarter of the training clusters (one draw with known probability, shared by all),
each read against the reference"; the reference is "the hybrid, 3 layers, width 256, on the quarter". Model B is not
an arm: it trains on all the data beside the hybrid (M3). Each arm differs from the reference in exactly what M7's
table names: one switch, the list it reads (the bridge), or the size (the big form).
"""
from __future__ import annotations

import dataclasses
import json
import os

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
    clusters: tuple      # the drawn training clusters, sorted by id
    pool: tuple          # every training cluster it was drawn from, sorted by id
    probability: float   # each cluster's inclusion probability, k / n
    k: int
    n: int
    seed: int


QUARTER_DRAW = ("numpy.random.default_rng(seed).choice(n, size=k, replace=False) over the training clusters sorted by "
                "id (filefind.rows.draw.draw_uniform)")


def _pool(training_clusters) -> tuple:
    """The training clusters in their one canonical order, sorted by id (review B2: a draw that follows the order they
    come in gives another quarter for a reversed list, or for a set in another process, whose order follows the hash
    seed). Cluster ids are the contract's non-empty strings."""
    items = list(training_clusters)
    bad = [c for c in items if not isinstance(c, str) or not c]
    if bad:
        raise ModelError(f"cluster ids are non-empty strings (the contract's cluster_id), not {bad[:3]!r}")
    if len(set(items)) != len(items):
        raise ModelError("a training cluster is listed twice")
    return tuple(sorted(items))


def _check_quarter(q: Quarter) -> None:
    if isinstance(q.seed, bool) or not isinstance(q.seed, int):
        raise ModelError(f"the quarter's seed must be an int, not {q.seed!r}")
    pool = _pool(q.pool)
    n = len(pool)
    if tuple(q.pool) != pool or q.n != n:
        raise ModelError("the quarter's pool is not its n training clusters sorted by id")
    if n < 4 or q.k not in {n // 4, -(-n // 4)}:
        raise ModelError(f"k = {q.k} is not a quarter of {n} clusters (n // 4 or its ceiling)")
    drawn = tuple(q.clusters)
    if drawn != tuple(sorted(set(drawn))) or len(drawn) != q.k or not set(drawn) <= set(pool):
        raise ModelError("the quarter's clusters are not k distinct clusters of its pool, sorted by id")
    if q.probability != q.k / q.n:
        raise ModelError(f"the quarter's probability {q.probability!r} is not k / n = {q.k / q.n!r}")


def draw_quarter(training_clusters, k: int, seed: int) -> Quarter:
    """One uniform draw of k of the n training clusters without replacement, each with probability k / n (mb-ROWS
    `draw_uniform`), from the clusters sorted by id, so the same clusters and seed give the same quarter whatever order
    they come in. k is the caller's: a quarter of n, rounded down or up when 4 does not divide n (handed back). Drawn
    once and written with `write_quarter`; the quarter jobs read the file (`clusters_of`), they do not draw again."""
    pool = _pool(training_clusters)
    n = len(pool)
    if n < 4:
        raise ModelError(f"{n} training clusters hold no quarter")
    if k not in {n // 4, -(-n // 4)}:
        raise ModelError(f"k = {k} is not a quarter of {n} clusters (n // 4 or its ceiling)")
    if isinstance(seed, bool) or not isinstance(seed, int):
        raise ModelError(f"the seed must be an int (the draw is reproduced from it), not {seed!r}")
    drawn = draw_uniform(pool, k, np.random.default_rng(seed))
    return Quarter(tuple(c for c, _ in drawn), pool, k / n, k, n, seed)


def write_quarter(path, q: Quarter) -> None:
    """The quarter file, written once before the reference and the arms start (M7: one draw, shared by all; as M2
    point 3's fold file): an existing file raises."""
    _check_quarter(q)
    if os.path.exists(path):
        raise ModelError(f"{path} exists: the quarter is drawn and written once")
    doc = {"what": "the training clusters every quarter job trains on (spec M7)", "draw": QUARTER_DRAW,
           "numpy": np.__version__, "seed": q.seed, "k": q.k, "n": q.n, "probability": q.probability,
           "pool": list(q.pool), "clusters": list(q.clusters)}
    with open(path, "x", encoding="utf-8") as fh:
        json.dump(doc, fh, indent=1, sort_keys=True)


def read_quarter(path) -> Quarter:
    with open(path, encoding="utf-8") as fh:
        doc = json.load(fh)
    q = Quarter(tuple(doc["clusters"]), tuple(doc["pool"]), doc["probability"], doc["k"], doc["n"], doc["seed"])
    _check_quarter(q)
    return q


def clusters_of(j: Job, training_clusters, quarter_file=None) -> tuple:
    """The clusters a job trains on, sorted by id: all of them, or the one shared quarter, read from the file
    `write_quarter` wrote; a quarter job never draws in its own process. The clusters handed in must be the quarter's
    pool, in any order."""
    pool = _pool(training_clusters)
    if j.data == ALL:
        return pool
    if quarter_file is None:
        raise ModelError(f"{j.name} trains on the quarter: it reads the quarter file, written once")
    q = read_quarter(quarter_file)
    if q.pool != pool:
        raise ModelError("the quarter was not drawn from these training clusters")
    return q.clusters
