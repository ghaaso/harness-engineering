"""The first-20-minutes script (CP M6; spec M5 point 4, M6). Every number below is worked by hand in its comment.
MPS cannot be tried on this PC (Linux only, a card needed, CP 277-278): only its fallback runs here."""
import json
import os
import sys

import pytest

from conftest import toy_plan
from pod import constants as K
from pod import first20 as F
from pod import mps as MPS

HERE = os.path.dirname(os.path.abspath(__file__))
BENCH = os.path.join(HERE, "toybench.py")


def test_fill_floor():
    # 4 x 188 x 32,768 / 1,024 = 752 x 32 = 24,064 (CP 316: "about 24,000 at h = 1,024")
    assert F.fill_floor_tokens(1024) == 24064
    # 752 x 32,768 / 768 = 32,085.33..., up to 32,086 (CP 316: "about 32,000 at h = 768")
    assert F.fill_floor_tokens(768) == 32086


def r(m, tps, peak=1, oom=False):
    return {"multiple": m, "tokens_per_s": tps, "peak_allocated_bytes": peak, **({"oom": True} if oom else {})}


def test_choose_micro_batch():
    # tokens a second 10k, 19k, 30k, 30k: rising up to 4, flat at 8 (time per step doubled with the batch): 4
    assert F.choose_micro_batch([r(1, 10e3), r(2, 19e3), r(4, 30e3), r(8, 30e3)], 100)["multiple"] == 4
    # the same, with 4 over the memory share (peak 200 > 100): 2
    assert F.choose_micro_batch([r(1, 10e3), r(2, 19e3), r(4, 30e3, 200), r(8, 30e3)], 100)["multiple"] == 2
    # out of memory at 4: 2
    assert F.choose_micro_batch([r(1, 10e3), r(2, 19e3), r(4, 0, oom=True)], 100)["multiple"] == 2
    # still rising at 8: 8
    assert F.choose_micro_batch([r(1, 1), r(2, 2), r(4, 3), r(8, 4)], 100)["multiple"] == 8
    # a dip and a rise again: the first micro-batch where it stops rising decides (2), not the later 8
    assert F.choose_micro_batch([r(1, 10), r(2, 20), r(4, 19), r(8, 40)], 100)["multiple"] == 2
    with pytest.raises(ValueError):
        F.choose_micro_batch([r(1, 10, 500)], 100)


def test_examples_by_the_rule():
    # slot 4:20-7:30 = 190 min = 11,400 s; scoring 1,400 s; 120,000 tokens/s; 4,000 tokens an example:
    # (11,400 - 1,400) x 120,000 / 4,000 = 10,000 x 30 = 300,000 examples
    e = F.examples_for(11400, 1400, 120000, 4000, pass_examples=400000)
    assert e == {"count": 300000, "one_pass": False, "draw_per_repository": True}
    assert F.examples_for(11400, 1400, 120000, 4000, pass_examples=300000)["one_pass"] is True
    # floor: (100 - 0) x 7 / 3 = 233.33 -> 233
    assert F.examples_for(100, 0, 7, 3, 1)["count"] == 233
    for bad in [(100, 100, 7, 3, 1), (100, None, 7, 3, 1), (100, 0, 0, 3, 1), (100, 0, 7, None, 1)]:
        with pytest.raises(ValueError):
            F.examples_for(*bad)


def test_one_fifth_rule():
    assert F.fifth_rule(100.0, 80.0, False) == "keep"          # a fall of exactly a fifth is allowed ("more than")
    assert F.fifth_rule(100.0, 79.9, False) == "halve"
    assert F.fifth_rule(100.0, 79.9, True) == "move_to_queue"
    assert F.fifth_rule(100.0, 85.0, True) == "keep"


def test_speed_ratio_against_the_planning_speed():
    # planning = 4 x the PC's 1,000 = 4,000; measured 1,900: 0.475, under half
    assert F.speed_ratio(1900, 1000) == pytest.approx(0.475)
    assert F.speed_ratio(1900, 1000) < K.DROP_BELOW


def card_setup(tmp_path, n_small):
    state = str(tmp_path / "run")
    os.makedirs(state)
    MPS.write(state, {"mode": "mps", "how": "test: a written mode, no daemon", "pipe_dir": state + "/p",
                      "log_dir": state + "/l"}, thread_pct=25, mem_limit_gb=8, card_mem_gb=96)
    lanes = [{"card": "1", "kind": "main", "jobs": [{"name": "main1", "start_min": 20, "end_min": 450}]}]
    for i in range(n_small):
        lanes.append({"card": "1", "kind": "small", "jobs": [{"name": f"s{i}", "start_min": 20, "end_min": 450}]})
    plan = toy_plan(lanes, pod_end_min=480, jobs_from_min=20, cards=("1", "cpu"))
    cmds = {"main1": {"argv": ["true"], "bench": [sys.executable, BENCH, "main", "--micro-tokens", "{micro_tokens}",
                                                  "--steps", "{steps}"]}}
    for i in range(n_small):
        cmds[f"s{i}"] = {"argv": ["true"], "bench_beside": [sys.executable, BENCH, "beside"]}
    os.environ.update(BESIDE_DIR=str(tmp_path / "beside"), CAPACITY="100000", BASE_STEP_S="0.5",
                      BYTES_PER_TOKEN="1000", OOM_AT_BYTES="150000000")
    return state, plan, cmds


def test_bench_one_card_chooses_and_reads_again_beside(tmp_path):
    state, plan, cmds = card_setup(tmp_path, 1)
    out = F.bench_card(state, plan, cmds, "1", hidden=1024, memory_share_bytes=120e6, steps=30)
    # floor 24,064. m=1: step max(0.5, 0.24064) = 0.5 s, 48,128 tok/s; m=2: 0.5 s, 96,256; m=4: 96,256 tokens,
    # step 0.96256 s, 100,000 tok/s (rising); m=8: 192,512 tokens, peak 192.5 MB > 150 MB: oom, stop. Chosen: 4.
    assert [x["multiple"] for x in out["readings"]] == [1, 2, 4, 8] and out["readings"][-1]["oom"]
    assert out["chosen"]["multiple"] == 4 and out["chosen"]["tokens_per_s"] == pytest.approx(100000)
    # beside, one small job at 25 %: 100,000 x 0.75 = 75,000 < 80,000: halve; at 12.5 %: 87,500 >= 80,000: keep
    assert [(b["thread_pct"], b["action"]) for b in out["beside"]] == [(25, "halve"), (12.5, "keep")]
    assert out["beside"][0]["tokens_per_s"] == pytest.approx(75000)
    saved = json.load(open(os.path.join(state, "speed", "card-1.json")))
    assert saved["chosen"]["micro_tokens"] == 4 * 24064 and saved["thread_pct"] == 12.5
    assert not os.path.exists(os.path.join(state, "queue-added.json"))


def test_bench_moves_small_jobs_to_the_queue_when_halving_is_not_enough(tmp_path):
    state, plan, cmds = card_setup(tmp_path, 2)
    out = F.bench_card(state, plan, cmds, "1", hidden=1024, memory_share_bytes=120e6, steps=30)
    # two at 25 %: 100,000 x 0.5 = 50,000: halve; two at 12.5 %: 75,000 < 80,000: to the queue
    assert [b["action"] for b in out["beside"]] == ["halve", "move_to_queue"]
    assert json.load(open(os.path.join(state, "queue-added.json"))) == ["s0", "s1"]
    with pytest.raises(ValueError):
        F.bench_card(state, plan, cmds, "1", hidden=1024, memory_share_bytes=120e6, steps=None)


def test_decide_counts_and_drops(tmp_path):
    state, plan, cmds = card_setup(tmp_path, 1)
    F.bench_card(state, plan, cmds, "1", hidden=1024, memory_share_bytes=120e6, steps=30)
    # main1's slot 0:20-7:30 = 430 min = 25,800 s; scoring 1,800 s; measured 100,000 tok/s; 4,000 tokens an example:
    # 24,000 x 25 = 600,000 examples, one pass of 500,000 fits. Planning speed 4 x 25,000 = 100,000: ratio 1.0, no drop.
    facts = {"main1": {"pc_tokens_per_s": 25000, "tokens_per_example": 4000, "scoring_s": 1800,
                       "pass_examples": 500000}, "s0": {"duration_min": 100}}
    d = F.decide(state, plan, facts)
    assert d["counts"]["main1"] == {"count": 600000, "one_pass": True, "draw_per_repository": False}
    assert d["speed_ratio_pod"] == pytest.approx(1.0) and d["dropped"] == []
    assert json.load(open(os.path.join(state, "dropped.json"))) == []


def test_facts_on_processors_say_what_is_unknown(tmp_path):
    state = str(tmp_path / "run")
    os.makedirs(state)
    f = F.facts(state, mem_limit_gb=8, card_mem_gb=96)
    for k, v in f.items():
        items = v if isinstance(v, list) else [v]
        for it in items:
            assert set(it) == {"value", "how"}, k
            if it["value"] is None:
                assert it["how"].startswith("unknown: "), (k, it)
    assert f["processors"]["value"] >= 1 and f["ram_bytes"]["value"] > 0
    assert isinstance(f["dev_shm_bytes"]["value"], int)
    # no card here: the card's facts are unknown, with the reason, never a value
    for k in ("cards", "sm_count", "bf16_fp32sum_tflops", "memory_rate_gbs", "p2p_matrix", "allreduce_busbw_gbs"):
        assert f[k]["value"] is None and f[k]["how"].startswith("unknown")
    assert f["profiling_counters"]["value"] is None
    # MPS: its program is absent, so the fallback: plain processes, and the reason
    assert f["mps"]["value"] == "plain" and "not on the path" in f["mps"]["how"]
    assert json.load(open(os.path.join(state, "mps.json")))["mode"] == "plain"


def test_mps_fallback_and_client_settings(tmp_path):
    assert MPS.start(str(tmp_path), which=lambda n: None)["mode"] == "plain"
    # the daemon's program is there but will not start: plain, and the exit code is said
    res = MPS.start(str(tmp_path), which=lambda n: "/x/ctl", run=lambda argv, **kw: (1, "cannot start"))
    assert res["mode"] == "plain" and "exit 1" in res["how"]
    env = MPS.client_env("mps", thread_pct=25, mem_limit_gb=8, card_mem_gb=96)
    # 8 / 96 = 0.083333...
    assert env == {"CUDA_MPS_ACTIVE_THREAD_PERCENTAGE": "25", "CUDA_MPS_PINNED_DEVICE_MEM_LIMIT": "0=8G",
                   "CUDA_MPS_CLIENT_PRIORITY": "1", "POD_MEM_FRACTION": "0.083333"}
    assert MPS.client_env("plain", thread_pct=25, mem_limit_gb=8, card_mem_gb=96) == {"POD_MEM_FRACTION": "0.083333"}
    with pytest.raises(ValueError):
        MPS.client_env("mps", thread_pct=25, mem_limit_gb=None, card_mem_gb=96)
    rec = MPS.write(str(tmp_path), {"mode": "mps", "how": "t", "pipe_dir": "/p", "log_dir": "/l"}, thread_pct=25,
                    mem_limit_gb=8, card_mem_gb=96)
    # the main job is a client of the same server, with no thread cap (else the card takes turns, G 8.1)
    assert rec["main_env"] == {"CUDA_MPS_PIPE_DIRECTORY": "/p", "CUDA_MPS_LOG_DIRECTORY": "/l"}


def test_allreduce_bus_bandwidth_on_processors():
    # three processes, gloo: the pod runs the same code with nccl, one process per card
    bw = F.allreduce_busbw(3, 1 << 20, 5, "gloo")
    assert bw > 0
