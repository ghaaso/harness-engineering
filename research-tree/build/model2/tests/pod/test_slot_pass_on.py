"""Two restarts pass the slot on (CP 279-280; row check 2). On processors, with the toy job.

Worked by hand: one launch plus two restarts is three launches; a fourth is never made. The job then ends `passed_on`
and the next job of its lane starts."""
import os
import time

from conftest import Run, toy, toy_plan, plain_mps
from pod.scheduler import CardRunner
from pod.watchdog import read_journal


def test_a_job_that_always_fails_gets_two_restarts_then_passes_on(tmp_path):
    r = Run(tmp_path, "bad", toy("--fail-always")).start()
    res = r.join(30)
    assert res["state"] == "passed_on"
    assert res["tries"] == 3
    assert len(r.starts()) == 3
    assert [e["rc"] for e in res["ends"]] == [3, 3, 3]


def test_a_job_that_always_hangs_gets_two_restarts_then_passes_on(tmp_path):
    r = Run(tmp_path, "hung", toy("--hang-always"), timeout_s=0.4).start()
    res = r.join(30)
    assert res["state"] == "passed_on"
    assert [e["end"] for e in res["ends"]] == ["hang", "hang", "hang"]


def test_restarts_are_not_given_back_when_the_card_command_starts_again(tmp_path):
    # the journal already counts two launches: one more is the second restart, and after it the slot passes on
    r = Run(tmp_path, "bad", toy("--fail-always"), tries_before=2).start()
    res = r.join(30)
    assert res["state"] == "passed_on" and res["tries"] == 3 and len(r.starts()) == 1


def test_the_slot_passes_to_the_next_job_and_dependents_are_skipped(tmp_path):
    state = str(tmp_path / "run")
    plain_mps(state)
    plan = toy_plan([
        {"card": "1", "kind": "main", "jobs": [{"name": "bad", "start_min": 0, "end_min": 100},
                                               {"name": "next", "start_min": 0, "end_min": 100}]},
        {"card": "1", "kind": "small", "jobs": [{"name": "needs_bad", "start_min": 0, "end_min": 100, "after": ["bad"]}]},
    ])
    cmds = {"bad": {"argv": toy("--fail-always")}, "next": {"argv": toy("--steps", 3, "--step-s", 0.01)},
            "needs_bad": {"argv": toy("--steps", 3)}}
    res = CardRunner(plan, cmds, "1", state, minute_s=1.0, poll_s=0.05, heartbeat_timeout_s=5).run()
    assert res["bad"]["state"] == "passed_on" and res["bad"]["tries"] == 3
    assert res["next"]["state"] == "done"
    assert res["needs_bad"]["state"] == "skipped" and "passed_on" in res["needs_bad"]["why"]
    jr = read_journal(os.path.join(state, "journal", "card-1.jsonl"))
    last_bad_end = max(r["t"] for r in jr if r["ev"] == "end" and r["job"] == "bad")
    next_start = min(r["t"] for r in jr if r["ev"] == "start" and r["job"] == "next")
    assert next_start >= last_bad_end
    status = open(os.path.join(state, "status", "card-1.txt")).read()
    assert "bad\tstate=passed_on" in status
