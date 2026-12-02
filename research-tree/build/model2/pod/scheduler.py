"""The per-card scheduler: one resumable command per card (CP 279).

    python -m pod.scheduler --plan PLAN --commands COMMANDS --card 1 --state /workspace/run

runs the card's lanes (plan.py) at the same moment, one thread per lane, each job under a Supervisor (watchdog.py).
Shared state lives in the state directory on the network volume, so the three card commands and the processor command
see each other's ends:

    t0.json              the pod's start (written once, by the first command that starts; minutes count from it)
    ended/<job>.json     a job's end state: done | hard_end | passed_on | skipped | dropped | not_wanted
    journal/<card>.jsonl every launch and end (fsynced)
    dropped.json         jobs dropped by the first 20 minutes (first20.py); they end `dropped` and never run
    mps.json             the sharing mode for the small lanes (mps.py, written in the first five minutes)
    queue/<item>.claim   a queue item taken by one card (created with O_EXCL: two cards never take the same item)
    status/<card>.txt    the card's status file, rewritten at every change
    logs/, ckpt/<job>/     ckpt/<job> is the job's output folder (POD_CKPT_DIR): its checkpoints and heartbeat.json

Started again after a crash, the command reads `ended/` (those jobs are not run again), counts each job's launches in its
journal (restarts are not given back), and kills a job's process group that the journal shows still alive (no second
copy of a job runs on the card); the job then resumes from its own checkpoint.

A job whose `after` job ended passed_on, skipped, dropped or not_wanted cannot run and ends `skipped`; one whose `after`
jobs have not ended by its own hard end ends `skipped` too. done and hard_end both leave a last checkpoint, so they
satisfy `after`."""
import argparse
import json
import os
import subprocess
import threading
import time

from . import constants as K
from . import plan as P
from .watchdog import Supervisor, append_journal, read_journal, kill_group

OK_STATES = ("done", "hard_end")


def _atomic_write(path, text):
    tmp = f"{path}.tmp{os.getpid()}.{threading.get_ident()}"
    with open(tmp, "w", encoding="utf-8") as f:
        f.write(text)
        f.flush()
        os.fsync(f.fileno())
    os.replace(tmp, path)


def pod_t0(state):
    """The pod's start, written once; every command started later (or again) reads the same value."""
    path = os.path.join(state, "t0.json")
    try:
        fd = os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
        with os.fdopen(fd, "w") as f:
            json.dump({"t0": time.time()}, f)
            f.flush()
            os.fsync(f.fileno())
    except FileExistsError:
        pass
    for _ in range(100):  # another command may be between its create and its write
        try:
            with open(path, encoding="utf-8") as f:
                return json.load(f)["t0"]
        except (json.JSONDecodeError, KeyError):
            time.sleep(0.01)
    raise RuntimeError(f"{path} cannot be read")


def ended(state, name):
    try:
        with open(os.path.join(state, "ended", f"{name}.json"), encoding="utf-8") as f:
            return json.load(f)
    except FileNotFoundError:
        return None


def mark_ended(state, name, rec):
    _atomic_write(os.path.join(state, "ended", f"{name}.json"), json.dumps(rec, sort_keys=True))


def _read_json(path, default):
    try:
        with open(path, encoding="utf-8") as f:
            return json.load(f)
    except FileNotFoundError:
        return default


class CardRunner:
    def __init__(self, plan, commands, card, state, *, minute_s=60.0, poll_s=1.0,
                 heartbeat_timeout_s=K.HEARTBEAT_TIMEOUT_S, max_restarts=K.MAX_RESTARTS, cwd=None):
        if card not in plan["cards"]:
            raise P.PlanError(f"unknown card {card!r}")
        self.plan, self.card, self.state = plan, card, state
        self.minute_s, self.poll_s = minute_s, poll_s
        self.timeout, self.max_restarts, self.cwd = heartbeat_timeout_s, max_restarts, cwd
        self.lanes = P.lane_jobs(plan, card)
        mine = [n for _, names in self.lanes for n in names]
        self.commands = P.load_commands(plan, commands, names=mine)
        self.all_commands = commands if isinstance(commands, dict) else P.load_commands(plan, commands, names=[])
        for d in ("ended", "journal", "logs", "ckpt", "status", "queue"):
            os.makedirs(os.path.join(state, d), exist_ok=True)
        self.journal = os.path.join(state, "journal", f"card-{card}.jsonl")
        self.t0 = pod_t0(state)
        self.lock = threading.Lock()
        self.rows = {}

    # -- time
    def wall(self, minute):
        return self.t0 + minute * self.minute_s

    # -- status
    def _status(self, name, **kw):
        with self.lock:
            self.rows[name] = dict(self.rows.get(name, {}), **kw)
            lines = [f"# card {self.card} status at {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}"]
            for n, r in self.rows.items():
                lines.append(n + "\t" + "\t".join(f"{k}={v}" for k, v in sorted(r.items())))
            _atomic_write(os.path.join(self.state, "status", f"card-{self.card}.txt"), "\n".join(lines) + "\n")

    def _end(self, name, state, **kw):
        rec = dict(kw, state=state, card=self.card)
        mark_ended(self.state, name, rec)
        append_journal(self.journal, dict(ev="ended", job=name, state=state))
        self._status(name, state=state)
        return rec

    # -- resume
    def _resume_facts(self, names):
        """tries per job from the journal; kills a job's process group the journal shows launched and not ended."""
        tries, last_pid, closed = {}, {}, set()
        for r in read_journal(self.journal):
            if r.get("ev") == "start":
                tries[r["job"]] = tries.get(r["job"], 0) + 1
                last_pid[r["job"]] = r["pid"]
                closed.discard((r["job"], r["try_"]))
            elif r.get("ev") == "end":
                closed.add((r["job"], r["try_"]))
        for n in names:
            if n in last_pid and (n, tries[n]) not in closed and ended(self.state, n) is None:
                kill_group(last_pid[n])
                append_journal(self.journal, dict(ev="end", job=n, try_=tries[n], end="orphan_killed", rc=None))
        return tries

    # -- one job
    def _env(self, name, lane_kind):
        gpu = self.plan["cards"][self.card]["gpu"]
        env = {"CUDA_VISIBLE_DEVICES": "" if gpu is None else str(gpu)}
        if lane_kind in ("small", "main"):
            mps = _read_json(os.path.join(self.state, "mps.json"), None)
            if mps is None:
                raise RuntimeError("mps.json is missing: the first five minutes (first20.py facts) did not run")
            env.update(mps["client_env"] if lane_kind == "small" else mps["main_env"])
        env.update(self.all_commands.get(name, {}).get("env", {}))
        return env

    def _wait_after(self, name, hard_end):
        job = self.plan["jobs"][name]
        while True:
            states = {a: (ended(self.state, a) or {}).get("state") for a in job["after"]}
            bad = {a: s for a, s in states.items() if s is not None and s not in OK_STATES}
            if bad:
                return f"after-job ended {bad}"
            if all(s in OK_STATES for s in states.values()) and time.time() >= self.wall(self.plan["jobs_from_min"]):
                return None
            if time.time() >= hard_end:
                return f"after-jobs not ended by the hard end: {sorted(a for a, s in states.items() if s is None)}"
            time.sleep(self.poll_s)

    def run_job(self, name, lane_kind, tries, argv=None):
        if ended(self.state, name) is not None:
            return ended(self.state, name)
        dropped = _read_json(os.path.join(self.state, "dropped.json"), [])
        if name in dropped:
            return self._end(name, "dropped")
        hard_end = self.wall(self.plan["jobs"][name]["end_min"])
        why = self._wait_after(name, hard_end)
        if why:
            return self._end(name, "skipped", why=why)
        self._status(name, state="running")
        sup = Supervisor(name, argv or self.commands[name]["argv"], env=self._env(name, lane_kind),
                         log_dir=os.path.join(self.state, "logs"), ckpt_dir=os.path.join(self.state, "ckpt", name),
                         hard_end_wall=hard_end,
                         journal_path=self.journal, heartbeat_timeout_s=self.timeout, max_restarts=self.max_restarts,
                         poll_s=self.poll_s, tries_before=tries.get(name, 0), cwd=self.cwd,
                         nice=10 if lane_kind == "cpu" else 0)
        r = sup.run()
        return self._end(name, r["state"], tries=r["tries"], ends=r["ends"])

    # -- the queue (CP M8): a card whose main lane is done takes the next item no other card has taken
    def _queue_items(self):
        added = _read_json(os.path.join(self.state, "queue-added.json"), [])
        return [q["name"] for q in self.plan["queue"]] + [a for a in added if a in self.plan["jobs"]]

    def _claim(self, item):
        try:
            fd = os.open(os.path.join(self.state, "queue", f"{item}.claim"), os.O_CREAT | os.O_EXCL | os.O_WRONLY)
        except FileExistsError:
            return False
        with os.fdopen(fd, "w") as f:
            f.write(self.card)
        return True

    def run_queue(self, tries):
        for item in self._queue_items():
            if time.time() >= self.wall(self.plan["pod_end_min"]):
                return
            if not self._claim(item):
                with open(os.path.join(self.state, "queue", f"{item}.claim"), encoding="utf-8") as f:
                    claimed_by = f.read()
                if claimed_by != self.card or ended(self.state, item) is not None:
                    continue  # another card's, or this card's and already ended
            entry = self.all_commands.get(item)
            if not entry or not entry.get("argv"):
                raise P.PlanError(f"no command for queue item {item!r}")
            when = entry.get("when")
            if when:
                rc = subprocess.run(when, cwd=self.cwd).returncode
                if rc != 0:
                    self._end(item, "not_wanted" if rc == 1 else "skipped", why=f"'when' exit {rc}")
                    continue
            kind = "small" if self.plan["jobs"][item]["lane_kind"] == "small" else "main"
            self.run_job(item, kind, tries, argv=entry["argv"])

    # -- the card
    def run(self):
        names = [n for _, ns in self.lanes for n in ns]
        tries = self._resume_facts(names + self._queue_items())
        errors = []

        def lane(kind, ns):
            try:
                for n in ns:
                    self.run_job(n, kind, tries)
                if kind == "main":
                    self.run_queue(tries)
            except BaseException as e:  # a fault in one lane is not hidden: it is raised after the others end
                errors.append((kind, ns, e))

        threads = [threading.Thread(target=lane, args=(k, ns), daemon=True) for k, ns in self.lanes]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        if errors:
            raise RuntimeError(f"card {self.card}: lane faults {errors}")
        return {n: ended(self.state, n) for n in names}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--plan", required=True)
    ap.add_argument("--commands", required=True)
    ap.add_argument("--card", required=True)
    ap.add_argument("--state", required=True)
    ap.add_argument("--minute-s", type=float, default=60.0)
    ap.add_argument("--poll-s", type=float, default=1.0)
    ap.add_argument("--heartbeat-timeout-s", type=float, default=K.HEARTBEAT_TIMEOUT_S)
    a = ap.parse_args(argv)
    plan = P.load(a.plan)
    with open(a.commands, encoding="utf-8") as f:
        commands = json.load(f)
    r = CardRunner(plan, commands, a.card, a.state, minute_s=a.minute_s, poll_s=a.poll_s,
                   heartbeat_timeout_s=a.heartbeat_timeout_s).run()
    print(json.dumps(r, sort_keys=True))


if __name__ == "__main__":
    main()
