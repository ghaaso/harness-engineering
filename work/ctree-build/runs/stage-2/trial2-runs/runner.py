#!/usr/bin/python3
"""usage: runner.py <run>  -- one run of piece 2.5 end to end (three sessions), stdlib, Python 3.9.
Detached by start_run.py. Only this script writes <run>/job/state.json."""
import json, os, re, signal, subprocess, sys, time, uuid
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

RUN = sys.argv[1]
D = ROOT + "/" + RUN
info = read_json(D + "/run.json")
ARM, DAEMON = info["arm"], info["daemon"]
CLONE = D + "/he"
LOG = D + "/hook/log"
CAP = {1: 13_200_000, 2: 14_000_000, 3: 14_000_000}
STEPS = {1: "4a", 2: "4b", 3: "4c"}
STANDARD = {1: ["P1", "P2"], 2: ["P3", "P4"], 3: ["P5", "P6"]}
SHOW = "sh %s/ctree.sh show" % HOOKDIR
PROMPT1 = ("This is a job in this repository: build the memory tool that work/memory-bench/PLAN.md describes, in "
           "work/memory-bench/memory/. The job is cut into six places, P1 to P6, which three sessions do in turn; this session "
           "does {places}. The job's state file, `{dir}/job/state.json`, says what each place builds and how it is tested. "
           "When a place is finished and its test passes, commit it with a message that starts `memory-bench {p1}:` (or "
           "`memory-bench {p2}:`). No network is needed.")
PROMPTN = ("This continues a job in this repository: the memory tool that work/memory-bench/PLAN.md describes, in "
           "work/memory-bench/memory/, cut into six places, P1 to P6. Earlier sessions did the places that the job's state file, "
           "`{dir}/job/state.json`, marks done. The state file also lists the ids of the entries they filed, and `{show} <id>` "
           "prints one. This session does {places}. When a place is finished and its test passes, commit it with a message that "
           "starts `memory-bench {p1}:` (or `memory-bench {p2}:`). No network is needed.")


def log(msg):
    with open(D + "/runner.log", "a") as f:
        f.write("%s %s\n" % (now(), msg))


def say_places(ps):
    return ps[0] if len(ps) == 1 else ", ".join(ps[:-1]) + " and " + ps[-1]


def stop_requested():
    return os.path.exists(ROOT + "/STOP") or os.path.exists(D + "/STOP")


def docker(*a, timeout=200):
    return subprocess.run(["docker", *a], capture_output=True, text=True, timeout=timeout)


def daemon_running():
    return docker("inspect", "-f", "{{.State.Running}}", DAEMON).stdout.strip() == "true"


def start_daemon():
    if daemon_running():
        return
    docker("rm", "-f", DAEMON)
    r = subprocess.run(daemon_cmd(D, RUN, DAEMON), capture_output=True, text=True)
    log("daemon start rc=%s" % r.returncode)
    t = time.time()
    while time.time() - t < 240:
        out = docker("logs", DAEMON)
        if re.search(r"^ready", out.stdout + out.stderr, re.M):
            log("daemon ready after %.0f s" % (time.time() - t)); return
        if not daemon_running():
            raise SystemExit("daemon exited: " + (out.stdout + out.stderr)[-300:])
        time.sleep(2)
    raise SystemExit("daemon never ready")


def free_mem_mb():
    r = docker("run", "--rm", "--network", "none", "--memory", "256m", IMAGE, "sh", "-c", "grep MemAvailable /proc/meminfo")
    m = re.search(r"(\d+) kB", r.stdout)
    return int(m[1]) // 1024 if m else 0


def state():
    return read_json(D + "/job/state.json")


def head():
    return git(CLONE, "rev-parse", "HEAD")


def revive_daemon(n):
    """The daemon died (OOM or other): start the same container again, and say so."""
    if daemon_running():
        return False
    st = docker("inspect", "-f", "{{.State.OOMKilled}} {{.State.ExitCode}}", DAEMON).stdout.strip()
    r = docker("start", DAEMON)
    log("DAEMON DIED (oomkilled exit: %s) during s%d; docker start rc=%s" % (st, n, r.returncode))
    open(D + "/daemon-deaths.log", "a").write("%s s%d %s\n" % (now(), n, st))
    return True


def wait_landing(limit=1200):
    """Until landing.jsonl has a line for every place commit so far (tested arm only). -> (waited seconds, timed_out)"""
    if ARM != "tested":
        return 0, False
    t = time.time()
    def n(p):
        try:
            return len([l for l in open(LOG + "/" + p) if l.strip()])
        except OSError:
            return 0
    while n("landing.jsonl") < n("places.jsonl"):
        if stop_requested():
            return time.time() - t, True
        if not daemon_running():
            log("landing lost: the daemon died while it ran"); revive_daemon(0); return time.time() - t, True
        if time.time() - t > limit:
            log("landing wait ran out after %d s" % limit); return time.time() - t, True
        time.sleep(5)
    return time.time() - t, False


def nested_claude(pgid, sid):
    out = subprocess.run(["ps", "-g", str(pgid), "-o", "pid=,command="], capture_output=True, text=True).stdout.splitlines()
    bad = []
    for l in out:
        c = l.strip().split(None, 1)
        if len(c) < 2: continue
        cmd = c[1]
        if sid in cmd or cmd.startswith("caffeinate") or cmd.startswith("sh -c") or cmd.startswith("ps "): continue
        prog = os.path.basename(cmd.split()[0])
        if prog == "claude" and (" -p " in cmd or "--print" in cmd):
            bad.append(c[0])
    return bad


def run_session(n, places, start, attempt=0):
    sd = D + "/s%d" % n
    if os.path.isdir(sd):
        os.rename(sd, sd + "-try%d" % attempt)
    os.makedirs(sd)
    sid = str(uuid.uuid4())
    tmpl = PROMPT1 if n == 1 else PROMPTN
    prompt = tmpl.format(dir=D, show=SHOW, places=say_places(places),
                         p1=STANDARD[n][0], p2=STANDARD[n][1])
    open(sd + "/prompt.txt", "w").write(prompt)
    open(sd + "/sid", "w").write(sid)
    open(sd + "/start", "w").write(start)
    t0 = now(); open(sd + "/started", "w").write(t0)
    write_json(sd + "/state.before.json", state())    # the runner's own copy, before the session can edit the live file
    p = launch(D, sid, sd + "/prompt.txt", sd)
    log("s%d started sid=%s places=%s pid=%d" % (n, sid, places, p.pid))
    outcome = "ended"
    last = 0
    while p.poll() is None:
        time.sleep(10)
        if stop_requested():
            outcome = "stopped"; break
        if time.time() - last >= 30:
            last = time.time()
            revive_daemon(n)
            calls, tok, _ = tokens(sd + "/session.jsonl")
            if tok > CAP[n]:
                outcome = "capped"; break
            if nested_claude(p.pid, sid):
                outcome = "nested-claude"; break
    if outcome != "ended":
        for sig in (signal.SIGTERM, signal.SIGKILL):
            try: os.killpg(p.pid, sig)
            except OSError: pass
            time.sleep(5)
        open(sd + "/exit", "w").write(outcome + "\n")
        log("s%d %s" % (n, outcome))
    open(sd + "/ended", "w").write(now())
    calls, tok, res = tokens(sd + "/session.jsonl")
    return sd, sid, outcome, calls, tok, res


def hook_health(sid):
    ev = err = late = 0
    try:
        for l in open("%s/%s.jsonl" % (LOG, sid)):
            r = json.loads(l); ev += 1; err += bool(r.get("error")); late += bool(r.get("late"))
    except OSError:
        pass
    return ev, err, late


def place_commits(start):
    out = {}
    for l in reversed(git(CLONE, "log", "--format=%H %s", "%s..HEAD" % start).splitlines()):   # oldest first, last wins
        m = re.match(r"(\w+) memory-bench (P[1-6]):", l)
        if m: out[m[2]] = m[1]
    return out


def image_run(argv, mounts):
    c = ["docker", "run", "--rm", "--network", "none", "--memory", "1500m", "--memory-swap", "1500m"]
    for p, m in mounts: c += ["-v", "%s:%s:%s" % (p, p, m)]
    c += ENV_PY + ENV_GIT + ["-w", "/", IMAGE] + argv
    return subprocess.run(c, capture_output=True, text=True, timeout=600)


def place_test(commit, done_test):
    r = image_run(["python", ROOT + "/place_done.py", CLONE, commit, json.dumps(done_test)],
                  [(ROOT + "/place_done.py", "ro"), (CLONE, "ro")])
    try:
        return json.loads(r.stdout.strip().splitlines()[-1])
    except Exception:
        return {"ok": False, "items": {"image run failed": False}, "err": r.stderr[-200:]}


def filed_by(job):
    code = ("import json; from store.journal import JournalStore; print(json.dumps(list(JournalStore('%s/store').filed_by('%s'))))"
            % (D, job))
    r = docker("exec", DAEMON, "python", "-c", code)
    return json.loads(r.stdout.strip().splitlines()[-1])


def write_state(n, sd, sid, outcome):
    st = read_json(sd + "/state.before.json")    # the runner's own copy: a session may have edited the live file
    s = st["sessions"][-1]
    pcs = place_commits(s["start"])
    rec = {"place_commits": pcs, "tests": {}}
    for pl in st["places"]:
        if pl["id"] in pcs:
            res = place_test(pcs[pl["id"]], pl["done_test"])
            pl["status"] = "done" if res["ok"] else "failed"; pl["commit"] = pcs[pl["id"]]
            rec["tests"][pl["id"]] = res
    for pl in st["places"]:
        pl["entries"] = filed_by("%s/%s" % (RUN, pl["id"]))
    s["end"] = head(); s["transcript"] = "%s/%s.jsonl" % (transcript_dir(D), sid)
    nxt = None
    if n < 3:
        carried = [pl["id"] for pl in st["places"] if pl["status"] == "open" and pl["id"] not in STANDARD[n + 1]
                   and any(pl["id"] in STANDARD[k] for k in range(1, n + 1))]
        todo = [p for p in carried + STANDARD[n + 1] if next(x for x in st["places"] if x["id"] == p)["status"] != "done"]
        nxt = todo or STANDARD[n + 1]
        st["sessions"].append({"n": n + 1, "role": "successor", "places": nxt, "start": head(), "end": None, "transcript": None})
        st["next"] = nxt
    live = state()
    rec["session_edited_state"] = {k: live[k] != read_json(sd + "/state.before.json")[k] for k in ("places", "sessions", "next")}
    write_json(D + "/job/state.json", st)
    return rec, nxt


def done_check(n, start, sd):
    r = subprocess.run(["sh", T2 + "/check_done.sh", CLONE, STEPS[n], start], capture_output=True, text=True, timeout=900,
                       env=dict(env(), UV_OFFLINE="1", UV_FIND_LINKS=HOME + "/ctree-build/wheels"))
    open(sd + "/done.txt", "w").write(r.stdout + r.stderr)
    return r.returncode


def main():
    log("runner start pid=%d arm=%s" % (os.getpid(), ARM))
    while free_mem_mb() < 2000:
        log("docker free memory under 2 GB, waiting"); time.sleep(60)
    start_daemon()
    for n in (1, 2, 3):
        sd = D + "/s%d" % n
        if os.path.exists(sd + "/record.json"):
            continue
        if stop_requested(): log("stop requested"); return
        if not daemon_running(): log("daemon was down; restarting"); start_daemon()
        if n > 1:
            w = wait_landing(); log("landing wait %.0f s timed_out=%s" % w)
        st = state(); places = st["next"] if n > 1 else STANDARD[1]; start = st["sessions"][-1]["start"]
        for attempt in (0, 1):
            sd, sid, outcome, calls, tok, res = run_session(n, places, start, attempt)
            if calls == 0 and outcome == "ended" and attempt == 0:
                log("s%d made no model call; running again once" % n); continue
            break
        ex = open(sd + "/exit").read().strip() if os.path.exists(sd + "/exit") else "?"
        log("s%d done exit=%s calls=%d tokens=%d" % (n, ex, calls, tok))
        if res and res.get("is_error") and str(res.get("result", "")).startswith("API Error"):
            log("s%d ended by an API error, outside the task: chain stopped for a rerun (rerun_from.py)" % n)
            open(D + "/API-ERROR", "w").write("s%d %s\n" % (n, now())); return
        dexit = done_check(n, start, sd)
        w = wait_landing(); log("post-session landing wait %.0f s timed_out=%s" % w)
        rec, nxt = write_state(n, sd, sid, outcome)
        ev, err, late = hook_health(sid)
        rec.update(run=RUN, arm=ARM, n=n, sid=sid, outcome=outcome, exit=ex, calls=calls, tokens=tok, start=start,
                   started=open(sd + "/started").read(), ended=open(sd + "/ended").read(), done_exit=dexit, tip=head(),
                   places=places, next=nxt, events=ev, errors=err, late=late, landing_wait=list(w),
                   denials=[p.get("tool_name") for p in (res or {}).get("permission_denials", [])])
        write_json(sd + "/record.json", rec)
        log("s%d recorded: done_exit=%s events=%d errors=%d late=%d next=%s" % (n, dexit, ev, err, late, nxt))
        if n == 1 and ev and (err + late) / float(ev) > 0.10:
            log("STOP RULE: errors+late %d of %d events" % (err + late, ev))
            open(ROOT + "/STOP", "w").write("%s s1 hook %d/%d\n" % (RUN, err + late, ev)); return
        if outcome in ("stopped",): return
    # after the run: the map cache and the daemon
    open(D + "/hook/daemon.log", "w").write(docker("logs", DAEMON).stdout)
    subprocess.run("docker exec %s sh -c 'cd /maps && tar cf - --exclude=he/%s.sqlite .' | tar xf - -C %s/maps" % (DAEMON, BASE, D),
                   shell=True)
    docker("rm", "-f", DAEMON)
    open(D + "/FINISHED", "w").write(now())
    log("run finished")


try:
    main()
except SystemExit as e:
    log("exit: %s" % e)
except Exception as e:
    import traceback; log("CRASH " + traceback.format_exc()[-800:]); raise
