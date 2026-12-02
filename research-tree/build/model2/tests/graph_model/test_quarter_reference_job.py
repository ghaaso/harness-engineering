"""One code with switches; the quarter reference job held (spec M7: "Card arms, each on the same quarter of the
training clusters (one draw with known probability, shared by all), each read against the reference"; the reference
is "the hybrid, 3 layers, width 256, on the quarter"; M3: model B is not an arm, it trains on all the data).

Breaks caught: a reference that is not the hybrid (another size or a switch turned); an arm that differs from the
reference in more or other than M7's table names; an arm on all the data, or on a draw of its own; model B on the
quarter; a quarter that is not a quarter, or whose probability is not the draw's; job names that drift from the
pod's plan (its drop order and its never-dropped jobs). Review B2: a draw that follows the order the clusters come in
(a reversed list; a set, whose order follows each process's hash seed); a quarter job that draws again in its own
process instead of reading the one quarter written to its file (the reference and the arms run as separate processes,
M6 point 1; one file written once and read by every user, as M2 point 3's fold file); a quarter written twice; a job
handed other clusters than the quarter was drawn from, accepted.
"""
import dataclasses
import json
import os
import subprocess
import sys

import numpy as np
import pytest

import toy
from filefind.graph.model import jobs
from filefind.graph.model.config import ModelError, Switches
from filefind.graph.model.hybrid import Hybrid
from pod.constants import DROP_ORDER, NEVER_DROPPED_NAMED

# M7's table, written out: the fields of a job that each arm turns away from the reference.
NAMED = {
    "arm_no_marks": {"switches.marks"},
    "arm_no_exact_columns": {"switches.exact_columns"},
    "arm_no_gate": {"switches.gate"},
    "arm_kinds_merged": {"switches.kinds_merged"},
    "arm_bias_removed": {"switches.bias"},
    "arm_bridge": {"files"},
    "big_hybrid": {"layers", "width"},
}
CLUSTERS = tuple(f"cluster{i:02d}" for i in range(10))


def _fields(j):
    out = {f"switches.{k}": v for k, v in dataclasses.asdict(j.switches).items()}
    out.update(layers=j.layers, width=j.width, files=j.files)
    return out


def _diff(a, b):
    fa, fb = _fields(a), _fields(b)
    return {k for k in fa if fa[k] != fb[k]}


def test_the_reference_is_the_hybrid_on_the_quarter():
    ref, hyb = jobs.job("reference"), jobs.job("hybrid")
    assert (ref.switches, ref.layers, ref.width, ref.files) == (Switches(), 3, 256, jobs.LINEAR_TOP200)
    assert _diff(ref, hyb) == set()
    assert (ref.data, hyb.data) == (jobs.QUARTER, jobs.ALL)


@pytest.mark.parametrize("arm", sorted(NAMED))
def test_each_arm_differs_from_the_reference_in_what_m7_names_only(arm):
    assert _diff(jobs.job(arm), jobs.job("reference")) == NAMED[arm]
    assert jobs.job(arm).data == jobs.QUARTER


def test_model_b_is_the_hybrid_with_the_mask_on_all_the_data():
    assert _diff(jobs.job("model_b"), jobs.job("hybrid")) == {"switches.candidate_attention"}
    assert jobs.job("model_b").data == jobs.ALL


def test_the_jobs_are_the_pods_jobs():
    assert {j.name for j in jobs.JOBS} == set(DROP_ORDER) | {"hybrid", "model_b"}
    assert {"hybrid", "model_b"} <= set(NEVER_DROPPED_NAMED)


def test_one_code_with_switches():
    """Every job builds the one model class and runs on the toy."""
    b = toy.batch(toy.toy())
    for j in jobs.JOBS:
        m = jobs.build(j, toy.DIMS).double()
        assert type(m) is Hybrid
        assert m(b).shape == (1, 3)


def test_every_quarter_job_reads_the_one_draw(tmp_path):
    q = jobs.draw_quarter(CLUSTERS, 2, seed=17)          # 10 clusters: a quarter is 2 or 3
    assert len(q.clusters) == 2 and set(q.clusters) <= set(CLUSTERS) and q.probability == 2 / 10
    path = tmp_path / "quarter.json"
    jobs.write_quarter(path, q)
    seen = {jobs.clusters_of(j, CLUSTERS, path) for j in jobs.JOBS if j.data == jobs.QUARTER}
    assert seen == {q.clusters}
    for name in ("hybrid", "model_b"):
        assert jobs.clusters_of(jobs.job(name), CLUSTERS, path) == CLUSTERS
    assert jobs.draw_quarter(CLUSTERS, 2, seed=17) == q   # the draw is reproduced from its seed


def test_the_quarter_is_a_quarter_with_its_probability(tmp_path):
    for k in (2, 3):
        assert jobs.draw_quarter(CLUSTERS, k, seed=1).probability == k / 10
    for k in (1, 4, 5):
        with pytest.raises(ModelError):
            jobs.draw_quarter(CLUSTERS, k, seed=1)
    path = tmp_path / "quarter.json"
    jobs.write_quarter(path, jobs.draw_quarter(CLUSTERS, 3, seed=1))
    with pytest.raises(ModelError):
        jobs.clusters_of(jobs.job("reference"), CLUSTERS[:8], path)    # not the clusters it was drawn from


def test_each_cluster_is_drawn_with_the_stated_probability():
    """Over 4000 seeds each of 8 clusters falls in the quarter of 2 about 1 time in 4 (binomial sd 0.007)."""
    clusters = tuple(f"c{i}" for i in range(8))
    hits = dict.fromkeys(clusters, 0)
    for s in range(4000):
        for c in jobs.draw_quarter(clusters, 2, seed=s).clusters:
            hits[c] += 1
    assert all(abs(h / 4000 - 0.25) < 0.03 for h in hits.values())


POOL40 = tuple(f"cluster{i:02d}" for i in range(40))   # review B2's run: 40 clusters, k 10, seed 17


def _in_a_process_of_its_own(code, hash_seed, *args):
    """Runs `code` in a new interpreter whose set order follows `hash_seed`; returns its last line of output, read as
    JSON."""
    env = dict(os.environ, PYTHONHASHSEED=str(hash_seed))
    r = subprocess.run([sys.executable, "-c", code, *map(str, args)], env=env, capture_output=True, text=True,
                       timeout=180)
    assert r.returncode == 0, r.stderr[-3000:]
    return json.loads(r.stdout.strip().splitlines()[-1])


def test_the_draw_does_not_follow_the_order_the_clusters_come_in():
    """Review B2: the same 40 clusters reversed drew, with the same seed, a quarter sharing 0 of its 10 clusters."""
    q = jobs.draw_quarter(POOL40, 10, seed=17)
    shuffled = tuple(POOL40[i] for i in np.random.default_rng(5).permutation(40))
    for order in (POOL40[::-1], shuffled, tuple(sorted(POOL40, key=lambda c: c[::-1]))):
        assert set(jobs.draw_quarter(order, 10, seed=17).clusters) == set(q.clusters)
        assert jobs.draw_quarter(order, 10, seed=17) == q


_DRAW_FROM_A_SET = """
import json
from filefind.graph.model import jobs
pool = {f"cluster{i:02d}" for i in range(40)}
print(json.dumps(sorted(jobs.draw_quarter(pool, 10, seed=17).clusters)))
"""


def test_a_pool_built_as_a_set_gives_one_quarter_in_every_process():
    """Review B2: a set of the 40 clusters, drawn with seed 17 in three processes (hash seeds 1, 2, 3), gave three
    different quarters."""
    want = sorted(jobs.draw_quarter(POOL40, 10, seed=17).clusters)
    assert [_in_a_process_of_its_own(_DRAW_FROM_A_SET, h) for h in (1, 2, 3)] == [want, want, want]


def test_the_quarter_is_written_once_and_read_back_whole(tmp_path):
    q = jobs.draw_quarter(POOL40, 10, seed=17)
    path = tmp_path / "quarter.json"
    jobs.write_quarter(path, q)
    assert jobs.read_quarter(path) == q
    with pytest.raises(ModelError):
        jobs.write_quarter(path, jobs.draw_quarter(POOL40, 10, seed=18))     # one draw: never replaced
    assert jobs.read_quarter(path) == q


_QUARTER_JOBS_FROM_THE_FILE = """
import json, sys
from filefind.graph.model import jobs
pool = {f"cluster{i:02d}" for i in range(40)}
print(json.dumps({j.name: list(jobs.clusters_of(j, pool, sys.argv[1])) for j in jobs.JOBS if j.data == jobs.QUARTER}))
"""


def test_every_quarter_job_in_a_process_of_its_own_trains_on_the_written_quarter(tmp_path):
    """The file holds a quarter that is not the draw of its seed (the first ten clusters): every quarter job, in a
    process of its own and handed the clusters as a set, returns what the file says, so none draws again."""
    first_ten = POOL40[:10]
    assert set(jobs.draw_quarter(POOL40, 10, seed=17).clusters) != set(first_ten)
    path = tmp_path / "quarter.json"
    jobs.write_quarter(path, jobs.Quarter(clusters=first_ten, pool=POOL40, probability=10 / 40, k=10, n=40, seed=17))
    quarter_jobs = sorted(j.name for j in jobs.JOBS if j.data == jobs.QUARTER)
    assert len(quarter_jobs) == 8
    for h in (1, 2):
        got = _in_a_process_of_its_own(_QUARTER_JOBS_FROM_THE_FILE, h, path)
        assert got == {name: list(first_ten) for name in quarter_jobs}


def test_a_quarter_job_handed_other_clusters_or_no_file_raises(tmp_path):
    q = jobs.draw_quarter(POOL40, 10, seed=17)
    path = tmp_path / "quarter.json"
    jobs.write_quarter(path, q)
    ref = jobs.job("reference")
    assert jobs.clusters_of(ref, set(POOL40), path) == q.clusters                    # the same clusters, any order
    outside = next(c for c in POOL40 if c not in q.clusters)
    other = tuple(c for c in POOL40 if c != outside) + ("cluster99",)                # 40 again, the quarter inside
    with pytest.raises(ModelError):
        jobs.clusters_of(ref, other, path)
    with pytest.raises(ModelError):
        jobs.clusters_of(ref, POOL40, None)
    with pytest.raises(ModelError):
        jobs.clusters_of(ref, POOL40 + POOL40[:1], path)                             # a cluster listed twice
