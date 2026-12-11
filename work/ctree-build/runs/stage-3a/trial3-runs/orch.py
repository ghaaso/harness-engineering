#!/usr/bin/python3
"""usage: orch.py  -- the twelve runs in waves of 3 (A1, B1, B2, A2), detached and resumable (start_orch.py). For each wave: start the
three runners together if docker's free memory allows 3 x PEAK_MB + 1 GB (else two at once, else one, the arm order rotated by wave),
wait for them, handle API errors (rerun_from.py; the whole wave when two or more arms were hit), then the next wave. Log: orch.log."""
import glob, os, re, socket, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

PEAK_MB = int(os.environ.get("PEAK_MB", "1700"))
WAVES = [["A-S1", "A-C1", "A-W1"], ["B-C1", "B-W1", "B-S1"], ["B-W2", "B-S2", "B-C2"], ["A-C2", "A-W2", "A-S2"]]   # rotated arm order
MAXSTART = 40


def log(m):
    open(ROOT + "/orch.log", "a").write("%s %s\n" % (now(), m))


def alive(run):
    return subprocess.run(["pgrep", "-f", "runner.py %s/%s$" % (ROOT, run)], capture_output=True).returncode == 0


def free_mb():
    r = subprocess.run(["docker", "run", "--rm", "--network", "none", "--memory", "256m", IMAGE, "sh", "-c", "grep MemAvailable /proc/meminfo"],
                       capture_output=True, text=True, timeout=200)
    m = re.search(r"(\d+) kB", r.stdout)
    return int(m[1]) // 1024 if m else 0


def status(run):
    D = ROOT + "/" + run
    if os.path.exists(D + "/FINISHED"):
        return "finished"
    if os.path.exists(D + "/API-ERROR"):
        return "api-error"
    return "running" if alive(run) else "idle"


def online():
    try:
        socket.create_connection(("api.anthropic.com", 443), timeout=8).close(); return True
    except OSError:
        return False


def reset_time(texts):
    """Latest reset time named in the limit messages ('resets 2:40am (Asia/Karachi)', the Mac's zone) -> epoch seconds, or None."""
    best = None
    for t in texts:
        m = re.search(r"resets\s+(\d{1,2})(?::(\d\d))?\s*([ap]m)", t, re.I)
        if not m:
            continue
        h = int(m[1]) % 12 + (12 if m[3].lower() == "pm" else 0); mi = int(m[2] or 0)
        n = time.localtime(); c = time.mktime((n.tm_year, n.tm_mon, n.tm_mday, h, mi, 0, 0, 0, -1))
        if c < time.time() - 600:
            c += 86400
        best = max(best or 0, c)
    return best


def wait_limit(hit):
    """A usage limit is in force: sleep until reset + 3 min (retry every 15 min if the time cannot be parsed). True if it was a limit."""
    texts = []
    for r in hit:
        try:
            texts.append(open(ROOT + "/%s/API-ERROR" % r).read())
        except OSError:
            pass
    if not any(re.search(r"hit your .{0,40}limit|usage_limit|rate_limit", t, re.I) for t in texts):
        return False
    while True:
        t = reset_time(texts)
        until = t + 180 if t else time.time() + 900
        if until <= time.time():
            return True
        log("usage limit in force (%s): waiting until %s (%s)" % (",".join(hit), time.strftime("%H:%M:%S local", time.localtime(until)),
                                                                 "reset+3min" if t else "unparsed, 15 min"))
        time.sleep(max(5, min(until - time.time(), 600)))
        if until - time.time() <= 0:
            return True


def compress_maps():
    """zstd every finished run's maps (exact bytes, kept as .zst; never deleted). Not the three wave-1 runs (compressed by the coordinator)."""
    for run in sorted(glob.glob(ROOT + "/[AB]-[SCW][12]")):
        n = os.path.basename(run)
        if n in ("A-S1", "A-C1", "A-W1") or not os.path.exists(run + "/FINISHED"):
            continue
        for f in glob.glob(run + "/maps/**/*.sqlite", recursive=True):
            r = subprocess.run(["zstd", "-q", "-T0", "--rm", f], capture_output=True, text=True)
            log("%s: zstd %s rc=%d" % (n, os.path.relpath(f, run), r.returncode))


def start(run):
    n = int(open(ROOT + "/%s/starts" % run).read()) if os.path.exists(ROOT + "/%s/starts" % run) else 0
    open(ROOT + "/%s/starts" % run, "w").write(str(n + 1))
    if n >= MAXSTART:
        log("%s: too many starts, not starting" % run); return False
    subprocess.run(["python3", ROOT + "/start_run.py", run], capture_output=True, text=True)
    log("%s: runner started (start %d)" % (run, n + 1)); return True


def rerun(run, k):
    D = ROOT + "/" + run
    nets = [int(m[1]) for x in os.listdir(D) for m in [re.search(r"-net(\d+)$", x)] if m]
    tag = "net%d" % (max(nets or [0]) + 1)
    r = subprocess.run(["python3", ROOT + "/rerun_from.py", run, str(k), tag], capture_output=True, text=True)
    log("%s: rerun_from w%d %s: %s %s" % (run, k, tag, r.stdout.strip(), r.stderr.strip()[-200:]))


def wave(runs, idx):
    log("wave %d: %s" % (idx + 1, runs))
    pending = [r for r in runs if status(r) != "finished"]
    first_pass = True
    while True:
        compress_maps()
        st = {r: status(r) for r in runs}
        if all(s == "finished" for s in st.values()):
            log("wave %d finished" % (idx + 1)); return
        hit = [r for r, s in st.items() if s == "api-error"]
        if hit and not any(s == "running" for s in st.values()):
            if wait_limit(hit):
                log("usage limit over, rerunning " + ",".join(hit))
            while not online():
                log("offline, waiting"); time.sleep(60)
            for r in hit:
                k = int(re.match(r"w(\d+)", open(ROOT + "/%s/API-ERROR" % r).read())[1])
                if os.path.exists(ROOT + "/%s/w%d/state.before.json" % (r, k)):
                    rerun(r, k)
            continue
        idle = [r for r in runs if st[r] == "idle"]
        running = sum(1 for s in st.values() if s == "running")
        if idle and not hit:
            f = free_mb()
            allowed = 3 if f >= 3 * PEAK_MB + 1024 else 2 if f >= 2 * PEAK_MB + 1024 else 1
            log("free %d MB, running %d, allowed %d, idle %s" % (f, running, allowed, idle)) if first_pass or running < allowed else None
            while idle and running < allowed:
                if start(idle[0]):
                    running += 1
                idle.pop(0); time.sleep(20)
            first_pass = False
        time.sleep(30)


log("orchestrator start pid=%d" % os.getpid())
for i, w in enumerate(WAVES):
    wave(w, i)
open(ROOT + "/ALL-DONE", "w").write(now())
log("all waves finished")
