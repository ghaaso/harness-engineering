"""One job to its end: the watchdog, the restarts and the hard end (CP 279-281).

A job is one process group. Its heartbeat is a file the job rewrites while it works (the path is in POD_HEARTBEAT; the
training runtime, mb-TRAIN, writes it). The watchdog takes any change of that file (its modification time, size or first
4 KB) as a beat; before the first beat it counts from the launch. No beat for `heartbeat_timeout_s` (CP: ten minutes):
the job is killed and started again with the same command, which resumes from its last checkpoint (the job's own
POD_CKPT_DIR). Any end other than exit 0 (a crash, a kill from outside, a hang) is a failure and is restarted the same
way. After `max_restarts` restarts (CP: two) a further failure passes the slot on: the job ends `passed_on`. At the hard
end the job's process group is killed and the job ends `hard_end`, not restarted; its last checkpoint stands.

End states: done | hard_end | passed_on. Every launch and end is appended to the journal (fsynced) so that a card
command started again knows each job's tries (scheduler.py)."""
import json
import os
import signal
import subprocess
import time


def now_wall():
    return time.time()


def append_journal(path, rec):
    rec = dict(rec, t=round(now_wall(), 3))
    with open(path, "a", encoding="utf-8") as f:
        f.write(json.dumps(rec, sort_keys=True) + "\n")
        f.flush()
        os.fsync(f.fileno())


def read_journal(path):
    if not os.path.exists(path):
        return []
    out = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line:
                try:
                    out.append(json.loads(line))
                except json.JSONDecodeError:
                    pass  # a line cut by a crash mid-write; the records before it stand
    return out


def heartbeat_sig(path):
    try:
        st = os.stat(path)
        with open(path, "rb") as f:
            head = f.read(4096)
        return (st.st_mtime_ns, st.st_size, head)
    except OSError:
        return None


def kill_group(pgid):
    try:
        os.killpg(pgid, signal.SIGKILL)
    except (ProcessLookupError, PermissionError):
        pass


class Supervisor:
    def __init__(self, name, argv, *, env, log_dir, ckpt_dir, heartbeat_path, hard_end_wall, journal_path,
                 heartbeat_timeout_s, max_restarts, poll_s, tries_before=0, cwd=None, nice=0, stop_event=None):
        if heartbeat_timeout_s is None or heartbeat_timeout_s <= 0:
            raise ValueError("heartbeat_timeout_s must be set and positive")
        if max_restarts is None or max_restarts < 0:
            raise ValueError("max_restarts must be set")
        self.name, self.argv, self.env = name, list(argv), dict(env)
        self.log_dir, self.ckpt_dir, self.hb = log_dir, ckpt_dir, heartbeat_path
        self.hard_end, self.journal = hard_end_wall, journal_path
        self.timeout, self.max_restarts, self.poll_s = heartbeat_timeout_s, max_restarts, poll_s
        self.tries = tries_before
        self.cwd, self.nice = cwd, nice
        self.stop_event = stop_event
        self.proc = None
        os.makedirs(log_dir, exist_ok=True)
        os.makedirs(ckpt_dir, exist_ok=True)

    def _launch(self):
        self.tries += 1
        try:
            os.remove(self.hb)  # a beat left by an earlier try must not count for this one
        except FileNotFoundError:
            pass
        env = dict(os.environ, **self.env, POD_JOB=self.name, POD_HEARTBEAT=self.hb, POD_CKPT_DIR=self.ckpt_dir,
                   POD_TRY=str(self.tries), POD_HARD_END=f"{self.hard_end:.3f}")
        log = open(os.path.join(self.log_dir, f"{self.name}.log"), "ab")
        log.write(f"== {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())} try {self.tries}: "
                  f"{' '.join(self.argv)}\n".encode())
        log.flush()
        nice = self.nice

        def pre():
            if nice:
                os.nice(nice)

        self.proc = subprocess.Popen(self.argv, cwd=self.cwd, env=env, stdout=log, stderr=subprocess.STDOUT,
                                     start_new_session=True, preexec_fn=pre if nice else None)
        log.close()
        append_journal(self.journal, dict(ev="start", job=self.name, try_=self.tries, pid=self.proc.pid))

    def _watch(self):
        """-> ('exit', rc) | ('hang', None) | ('hard_end', None) | ('stopped', None)"""
        last_sig = heartbeat_sig(self.hb)
        last_beat = time.monotonic()
        while True:
            rc = self.proc.poll()
            if rc is not None:
                return "exit", rc
            if now_wall() >= self.hard_end:
                kill_group(self.proc.pid)
                self.proc.wait()
                return "hard_end", None
            if self.stop_event is not None and self.stop_event.is_set():
                kill_group(self.proc.pid)
                self.proc.wait()
                return "stopped", None
            sig = heartbeat_sig(self.hb)
            if sig != last_sig:
                last_sig, last_beat = sig, time.monotonic()
            elif time.monotonic() - last_beat >= self.timeout:
                kill_group(self.proc.pid)
                self.proc.wait()
                return "hang", None
            time.sleep(self.poll_s)

    def run(self):
        """Runs the job to one of its end states. Returns {'state', 'tries', 'ends': [...]}."""
        ends = []
        while True:
            if now_wall() >= self.hard_end:
                return self._end("hard_end", ends)
            # launches so far = 1 + restarts; one more launch would be restart number `self.tries`. This also holds for
            # a card command started again, whose `tries_before` counts the launches its journal recorded.
            if self.tries > self.max_restarts:
                return self._end("passed_on", ends)
            self._launch()
            what, rc = self._watch()
            ends.append({"try": self.tries, "end": what, "rc": rc})
            append_journal(self.journal, dict(ev="end", job=self.name, try_=self.tries, end=what, rc=rc))
            if what == "exit" and rc == 0:
                return self._end("done", ends)
            if what == "hard_end":
                return self._end("hard_end", ends)
            if what == "stopped":
                return self._end("stopped", ends)
            # a failure (a crash, a kill from outside, or no heartbeat for the timeout): loop, restart if one is left

    def _end(self, state, ends):
        return {"state": state, "tries": self.tries, "ends": ends}
