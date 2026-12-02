"""Shared helpers for the pod tests: toy jobs on processors, a supervisor in a thread with a time limit, toy plans."""
import json
import os
import sys
import threading
import time

import pytest

from pod import mps as MPS
from pod import plan as P
from pod.watchdog import Supervisor, read_journal, kill_group

HERE = os.path.dirname(os.path.abspath(__file__))
TOY = os.path.join(HERE, "toyjob.py")


def toy(*args):
    return [sys.executable, TOY, *[str(a) for a in args]]


class Run:
    """Runs a Supervisor in a thread; `join` fails the test (instead of hanging it) if the job never ends."""

    def __init__(self, tmp, name, argv, *, hard_end_in_s=60.0, timeout_s=1.0, max_restarts=2, tries_before=0):
        self.dir = str(tmp)
        self.journal = os.path.join(self.dir, "journal.jsonl")
        self.sup = Supervisor(name, argv, env={}, log_dir=os.path.join(self.dir, "logs"),
                              ckpt_dir=os.path.join(self.dir, "ckpt", name), heartbeat_path=os.path.join(self.dir, f"hb-{name}"),
                              hard_end_wall=time.time() + hard_end_in_s, journal_path=self.journal,
                              heartbeat_timeout_s=timeout_s, max_restarts=max_restarts, poll_s=0.05,
                              tries_before=tries_before)
        self.result = None
        self.t = threading.Thread(target=self._go, daemon=True)

    def _go(self):
        self.result = self.sup.run()

    def start(self):
        self.t.start()
        return self

    def join(self, limit_s):
        self.t.join(limit_s)
        if self.t.is_alive():
            if self.sup.proc is not None:
                kill_group(self.sup.proc.pid)
            pytest.fail(f"the job did not end within {limit_s} s (watchdog or hard end broken)")
        return self.result

    def starts(self):
        return [r for r in read_journal(self.journal) if r["ev"] == "start"]

    def ckpt(self, name):
        p = os.path.join(self.dir, "ckpt", name, "ckpt.json")
        try:
            with open(p) as f:
                return json.load(f)
        except (OSError, ValueError):
            return None

    def result_file(self, name):
        with open(os.path.join(self.dir, "ckpt", name, "result.json")) as f:
            return json.load(f)


def wait_for(cond, limit_s, what):
    t = time.time() + limit_s
    while time.time() < t:
        v = cond()
        if v:
            return v
        time.sleep(0.02)
    pytest.fail(f"timed out waiting for {what}")


def toy_plan(lanes, queue=(), pod_end_min=100, jobs_from_min=0, cards=("1", "2", "cpu")):
    return P.load({"pod_end_min": pod_end_min, "jobs_from_min": jobs_from_min,
                   "cards": {c: {"gpu": None if c == "cpu" else i} for i, c in enumerate(cards)},
                   "lanes": lanes, "queue": list(queue)}, full=False)


def plain_mps(state):
    os.makedirs(state, exist_ok=True)
    return MPS.write(state, {"mode": "plain", "how": "test: plain processes"}, thread_pct=25, mem_limit_gb=8,
                     card_mem_gb=96)
