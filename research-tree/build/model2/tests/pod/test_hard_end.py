"""The hard end fires (CP 280: a hard end per slot; row check 3). On processors, with the toy job."""
import os
import time

from conftest import Run, toy, toy_plan, plain_mps
from pod.scheduler import CardRunner


def test_hard_end_stops_a_job_that_would_run_for_ever(tmp_path):
    t0 = time.time()
    r = Run(tmp_path, "f", toy("--forever", "--step-s", 0.02), hard_end_in_s=1.5, timeout_s=5).start()
    res = r.join(15)
    took = time.time() - t0
    assert res["state"] == "hard_end"
    assert res["tries"] == 1 and len(r.starts()) == 1          # not restarted after its hard end
    assert 1.5 <= took < 3.5, took                              # stopped at the hard end, not long after
    assert res["ends"] == [{"try": 1, "end": "hard_end", "rc": None}]


def test_hard_end_cuts_through_restarts(tmp_path):
    # each try hangs, the heartbeat timeout (0.6 s) would allow three tries in about 1.8 s; the hard end at 1.0 s comes
    # first, during the second try
    r = Run(tmp_path, "h", toy("--hang-always"), hard_end_in_s=1.0, timeout_s=0.6).start()
    res = r.join(15)
    assert res["state"] == "hard_end"
    assert [e["end"] for e in res["ends"]] == ["hang", "hard_end"]


def test_no_launch_after_the_hard_end(tmp_path):
    r = Run(tmp_path, "late", toy("--steps", 3), hard_end_in_s=-1).start()
    res = r.join(10)
    assert res == {"state": "hard_end", "tries": 0, "ends": []}
    assert r.starts() == []


def test_a_hard_ended_job_still_lets_its_dependents_run(tmp_path):
    """A hard end leaves the job's last checkpoint, so the next stage runs on it (scheduler: done and hard_end both
    satisfy 'after'). One plan minute = 0.5 s here: j1's hard end at minute 2 is 1 s after the pod's start."""
    state = str(tmp_path / "run")
    plain_mps(state)
    plan = toy_plan([{"card": "1", "kind": "main", "jobs": [
        {"name": "j1", "start_min": 0, "end_min": 2},
        {"name": "j2", "start_min": 2, "end_min": 100, "after": ["j1"]}]}])
    cmds = {"j1": {"argv": toy("--forever", "--step-s", 0.02)}, "j2": {"argv": toy("--steps", 3, "--step-s", 0.01)}}
    t0 = time.time()
    res = CardRunner(plan, cmds, "1", state, minute_s=0.5, poll_s=0.05, heartbeat_timeout_s=5).run()
    assert res["j1"]["state"] == "hard_end" and res["j2"]["state"] == "done"
    assert time.time() - t0 < 10
