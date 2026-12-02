"""A killed job restarts from its checkpoint (CP 279-281; row check 1). On processors, with the toy job.

Worked by hand for all cases: 20 steps, step s adds s, so an unbroken run ends with acc = 0 + 1 + ... + 19 = 190. The
checkpoint is written after every 2nd step, so a resumed try starts from an even step, and still ends at 190 only if it
started from the checkpoint's acc (a try that started from 0 would also give 190, so each test also asserts the
resume point read from the job's own output: 'resumed from step S' with S > 0)."""
import json
import os
import signal
import subprocess
import sys
import time

from conftest import Run, toy, wait_for, toy_plan, plain_mps
from pod.watchdog import read_journal
from pod.scheduler import CardRunner


def test_killed_job_resumes_from_its_checkpoint(tmp_path):
    r = Run(tmp_path, "j", toy("--steps", 20, "--step-s", 0.05, "--ckpt-every", 2)).start()
    wait_for(lambda: (r.ckpt("j") or {}).get("step", 0) >= 6, 20, "a checkpoint at step 6 or later")
    pid = r.starts()[0]["pid"]
    os.killpg(pid, signal.SIGKILL)  # a kill from outside, as a fault on the pod would
    res = r.join(30)
    assert res["state"] == "done"
    assert res["tries"] == 2
    assert res["ends"][0]["end"] == "exit" and res["ends"][0]["rc"] == -signal.SIGKILL
    out = r.result_file("j")
    assert out["acc"] == 190
    assert out["try"] == 2
    assert out["resumed_from"] >= 6 and out["resumed_from"] % 2 == 0
    log = open(os.path.join(str(tmp_path), "logs", "j.log")).read()
    assert f"resumed from step {out['resumed_from']}" in log


def test_hung_job_is_restarted_from_its_checkpoint(tmp_path):
    # try 1 stops beating before step 8; the last checkpoint then holds steps 0..7 (step = 8, acc = 0+...+7 = 28).
    r = Run(tmp_path, "j", toy("--steps", 20, "--step-s", 0.02, "--ckpt-every", 2, "--hang-at", 8),
            timeout_s=0.8).start()
    res = r.join(30)
    assert res["state"] == "done"
    assert [e["end"] for e in res["ends"]] == ["hang", "exit"]
    out = r.result_file("j")
    assert out["resumed_from"] == 8
    assert out["acc"] == 190


def test_crashed_job_is_restarted_from_its_checkpoint(tmp_path):
    # try 1 exits 3 before step 11; checkpoint after step 9 holds step 10.
    r = Run(tmp_path, "j", toy("--steps", 20, "--step-s", 0.01, "--ckpt-every", 2, "--crash-at", 11)).start()
    res = r.join(30)
    assert res["state"] == "done" and res["tries"] == 2
    assert res["ends"][0] == {"try": 1, "end": "exit", "rc": 3}
    out = r.result_file("j")
    assert out["resumed_from"] == 10 and out["acc"] == 190


DRIVER = """
import json, sys
from pod import plan as P
from pod.scheduler import CardRunner
spec = json.load(open(sys.argv[1]))
plan = P.load(spec["plan"], full=False)
r = CardRunner(plan, spec["commands"], "1", spec["state"], minute_s=1.0, poll_s=0.05, heartbeat_timeout_s=5.0).run()
print(json.dumps(r))
"""


def test_card_command_started_again_resumes(tmp_path):
    """The card command itself is resumable (CP 279: one resumable command per card). It is killed while its second
    job runs; started again it does not run the first job again, kills the orphan of the second (no second copy on the
    card), and the second job resumes from its checkpoint."""
    state = str(tmp_path / "run")
    plain_mps(state)
    plan = {"pod_end_min": 600, "jobs_from_min": 0, "cards": {"1": {"gpu": 0}},
            "lanes": [{"card": "1", "kind": "main", "jobs": [
                {"name": "j1", "start_min": 0, "end_min": 600},
                {"name": "j2", "start_min": 0, "end_min": 600}]}], "queue": []}
    cmds = {"j1": {"argv": toy("--steps", 3, "--step-s", 0.01)},
            "j2": {"argv": toy("--steps", 30, "--step-s", 0.05, "--ckpt-every", 2)}}
    spec = tmp_path / "spec.json"
    spec.write_text(json.dumps({"plan": plan, "commands": cmds, "state": state}))
    drv = tmp_path / "drv.py"
    drv.write_text(DRIVER)
    env = dict(os.environ)
    p1 = subprocess.Popen([sys.executable, str(drv), str(spec)], env=env, start_new_session=True)
    ck = os.path.join(state, "ckpt", "j2", "ckpt.json")
    wait_for(lambda: os.path.exists(ck) and json.load(open(ck))["step"] >= 4, 30, "j2's checkpoint at step 4")
    os.killpg(p1.pid, signal.SIGKILL)  # the card command dies; j2 lives on in its own session
    p1.wait()
    j2_pid = [r for r in read_journal(os.path.join(state, "journal", "card-1.jsonl"))
              if r["ev"] == "start" and r["job"] == "j2"][-1]["pid"]
    p2 = subprocess.run([sys.executable, str(drv), str(spec)], env=env, capture_output=True, text=True, timeout=60)
    assert p2.returncode == 0, p2.stderr
    res = json.loads(p2.stdout.strip().splitlines()[-1])
    assert res["j1"]["state"] == "done" and res["j2"]["state"] == "done"
    jr = read_journal(os.path.join(state, "journal", "card-1.jsonl"))
    assert [r["job"] for r in jr if r["ev"] == "start"].count("j1") == 1
    assert [r["job"] for r in jr if r["ev"] == "start"].count("j2") == 2
    assert any(r["ev"] == "end" and r["job"] == "j2" and r["end"] == "orphan_killed" for r in jr)
    try:
        os.kill(j2_pid, 0)
        alive = open(f"/proc/{j2_pid}/stat").read().split()[2] != "Z"
    except (ProcessLookupError, FileNotFoundError):
        alive = False
    assert not alive, "the first copy of j2 still runs beside the second"
    out = json.load(open(os.path.join(state, "ckpt", "j2", "result.json")))
    assert out["acc"] == sum(range(30))  # 435, worked by hand: 29 * 30 / 2
    assert out["resumed_from"] >= 4


# ---- the seam with the training code (review entry B1): the real runtime's loop under the watchdog
REAL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "realjob.py")


def real_card(tmp_path, *args, timeout_s):
    """One main job, the landed runtime's loop (realjob.py), through the card command; its output folder is the pod's
    POD_CKPT_DIR = <state>/ckpt/real."""
    state = str(tmp_path / "run")
    plain_mps(state)
    plan = toy_plan([{"card": "1", "kind": "main", "jobs": [{"name": "real", "start_min": 0, "end_min": 100}]}])
    cmds = {"real": {"argv": [sys.executable, REAL, str(tmp_path / "shards"), *[str(x) for x in args]]}}
    res = CardRunner(plan, cmds, "1", state, minute_s=60.0, poll_s=0.05, heartbeat_timeout_s=timeout_s).run()
    return os.path.join(state, "ckpt", "real"), res["real"]


def test_the_real_training_loop_beats_and_is_never_killed_as_hung(tmp_path):
    # 24 steps, 0.5 s each: about 12 s of steps, twice the watchdog's 6 s, after the start-up (imports) of a few seconds.
    out, res = real_card(tmp_path, 24, "--step-s", 0.5, timeout_s=6.0)
    assert res["state"] == "done", res
    assert res["ends"] == [{"try": 1, "end": "exit", "rc": 0}]
    hb = json.load(open(os.path.join(out, "heartbeat.json")))
    assert (hb["step"], hb["examples_seen"]) == (24, 24 * 8)      # 8 examples a step, worked in realjob.py
    assert json.load(open(os.path.join(out, "status.json")))["state"] == "finished"


def test_a_real_job_that_stops_beating_is_killed_and_restarted_from_its_checkpoint(tmp_path):
    # try 1 checkpoints at steps 4, 8 and 12 and stops beating after step 12 (about 6 s of steps, as long as the
    # watchdog's period); it is killed as hung and try 2 resumes from step-000000012 and runs to step 16.
    out, res = real_card(tmp_path, 16, "--step-s", 0.5, "--every-steps", 4, "--hang-at-step", 12, timeout_s=6.0)
    assert res["state"] == "done", res
    assert [(e["try"], e["end"], e["rc"]) for e in res["ends"]] == [(1, "hang", None), (2, "exit", 0)]
    hist = [json.loads(x) for x in open(os.path.join(out, "history.jsonl"))]
    starts = [h for h in hist if h["state"] == "running" and h["step"] in (0, 12) and "resumed_from" in h]
    assert [(h["resumed_from"], h["restarts"]) for h in starts] == [(None, 0), ("step-000000012", 1)]
    st = json.load(open(os.path.join(out, "status.json")))
    assert (st["state"], st["step"], st["examples_seen"], st["restarts"]) == ("finished", 16, 128, 1)
