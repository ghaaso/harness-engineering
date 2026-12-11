#!/usr/bin/python3
"""usage: runner.py <run>  -- one run of piece 3a.4 end to end (stdlib, Python 3.9). Detached by start_run.py.
stock/compact: one session. line: window/relay.py's chain of windows (cap RELAY_CAP). Resumable: a finished window's
w<k>/record.json is replayed, never rerun. Only this script writes <run>/job/state.json, and it works from its own copy
(w<k>/state.before.json), never from a file a session may have edited (2.5's fix). Progress: runner.log, w<k>/record.json.
An API error ends the run with API-ERROR (not data): rerun_from.py puts it back."""
import json, os, re, shutil, signal, subprocess, sys, time, uuid
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

RUN = os.path.basename(sys.argv[1].rstrip("/"))      # a path (a pre-flight folder) or a run id
JOB, W, NUM = parse_id(RUN)
WINDOW_ARM = WINDOW[W]
D = os.path.abspath(sys.argv[1]) if "/" in sys.argv[1] else ROOT + "/" + RUN
J = JOBS[JOB]
info = read_json(D + "/run.json")
DAEMON = info["daemon"]
CLONE = D + "/" + J["clone"]
LOG = D + "/hook/log"
BASE = J["base"]
RUNLINE = WINDOW_ARM == "line"
CTREE = "sh %s/ctree.sh" % HOOKDIR


def log(msg):
    with open(D + "/runner.log", "a") as f:
        f.write("%s %s\n" % (now(), msg))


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
    r = subprocess.run(daemon_cmd(D, RUN, JOB, DAEMON, info.get("daemon_mem", "5g")), capture_output=True, text=True)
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


def revive_daemon(tag):
    if daemon_running():
        return False
    st = docker("inspect", "-f", "{{.State.OOMKilled}} {{.State.ExitCode}}", DAEMON).stdout.strip()
    r = docker("start", DAEMON)
    log("DAEMON DIED (oomkilled exit: %s) during %s; docker start rc=%s" % (st, tag, r.returncode))
    open(D + "/daemon-deaths.log", "a").write("%s %s %s\n" % (now(), tag, st))
    return True


def free_mem_mb():
    r = docker("run", "--rm", "--network", "none", "--memory", "256m", IMAGE, "sh", "-c", "grep MemAvailable /proc/meminfo")
    m = re.search(r"(\d+) kB", r.stdout)
    return int(m[1]) // 1024 if m else 0


def ctree_wait(limit=1500):
    """2.8: the filing and the landing run on one background thread; block until it is idle. -> (seconds, ok)"""
    t = time.time()
    try:
        r = subprocess.run(["sh", HOOKDIR + "/ctree.sh", "wait"], capture_output=True, text=True, timeout=limit,
                           env=dict(env(), CTREE_HOOK_DAEMON=DAEMON))
        ok = r.returncode == 0
    except subprocess.TimeoutExpired:
        ok = False
    log("ctree wait %.0f s ok=%s" % (time.time() - t, ok))
    return round(time.time() - t, 1), ok


def mem_sample(wd):
    r = docker("stats", "--no-stream", "--format", "{{.MemUsage}}", DAEMON, timeout=30)
    open(D + "/memlog.txt", "a").write("%s %s %s\n" % (now(), os.path.basename(wd), r.stdout.strip()))


def nested_claude(pgid, sid):
    out = subprocess.run(["ps", "-g", str(pgid), "-o", "pid=,command="], capture_output=True, text=True).stdout.splitlines()
    bad = []
    for l in out:
        c = l.strip().split(None, 1)
        if len(c) < 2:
            continue
        cmd = c[1]
        if sid in cmd or cmd.startswith("caffeinate") or cmd.startswith("sh -c") or cmd.startswith("ps "):
            continue
        if os.path.basename(cmd.split()[0]) == "claude" and (" -p " in cmd or "--print" in cmd):
            bad.append(c[0])
    return bad


def named_places(subject):
    """JOBS.md section 4: '<job> P3:', 'P3, P4:', 'P3+P4:', 'P3-P5:' (a range)."""
    m = re.match(re.escape(J["prefix"]) + r" (P\d+(?:\s*[-,+&]\s*P?\d+)*):", subject)
    if not m:
        return []
    out = []
    for sep, n in re.findall(r"([-,+&]?)\s*P?(\d+)", m[1]):
        n = int(n)
        out += list(range(out[-1] + 1, n + 1)) if sep == "-" and out else [n]
    return ["P%d" % n for n in out]


def place_commits():
    out = {}
    for l in reversed(git(CLONE, "log", "--format=%H %s", "%s..HEAD" % BASE).splitlines()):   # oldest first, last wins
        h, _, subj = l.partition(" ")
        for p in named_places(subj):
            out[p] = h
    return out


def image_run(argv, mounts, mem="1500m"):
    c = ["docker", "run", "--rm", "--network", "none", "--memory", mem, "--memory-swap", mem]
    for p, m in mounts:
        c += ["-v", "%s:%s:%s" % (p, p, m)]
    c += ENV_PY + ENV_GIT + ["-w", "/", IMAGE] + argv
    return subprocess.run(c, capture_output=True, text=True, timeout=600)


def place_test(pid, commit, pl):
    """The place's done test at its place commit, in the image, network off."""
    try:
        if JOB == "A":
            r = image_run(["python", ROOT + "/place_done.py", CLONE, commit, json.dumps(pl["done_test"])],
                          [(ROOT + "/place_done.py", "ro"), (CLONE, "ro")])
            res = json.loads(r.stdout.strip().splitlines()[-1])
        else:
            r = subprocess.run(["sh", J["src"] + "/check_done.sh", CLONE, BASE, pid, commit], capture_output=True, text=True,
                               timeout=400)
            res = {"ok": r.returncode == 0, "exit": r.returncode, "tail": r.stdout[-300:]}
        return res
    except Exception as e:
        return {"ok": False, "items": {"image run failed": False}, "err": str(e)[-200:]}


def filed_by(job):
    code = ("import json; from store.journal import JournalStore; print(json.dumps(list(JournalStore('%s/store').filed_by('%s'))))"
            % (D, job))
    r = docker("exec", DAEMON, "python", "-c", code)
    return json.loads(r.stdout.strip().splitlines()[-1])


def done_check(wd):
    try:
        if JOB == "A":
            r = subprocess.run(["sh", J["src"] + "/check_done.sh", CLONE, "4c", BASE], capture_output=True, text=True, timeout=900,
                               env=dict(env(), UV_OFFLINE="1", UV_FIND_LINKS=HOME + "/ctree-build/wheels"))
        else:
            r = subprocess.run(["sh", J["src"] + "/check_done.sh", CLONE, BASE], capture_output=True, text=True, timeout=900)
        open(wd + "/done.txt", "w").write(r.stdout + r.stderr)
        return r.returncode
    except subprocess.TimeoutExpired:
        open(wd + "/done.txt", "w").write("done check timed out\n")
        return 124


def write_state(wd):
    """From the runner's own copy w<k>/state.before.json: place statuses by the place tests, entries from the journal."""
    st = read_json(wd + "/state.before.json")
    cache_p = D + "/placetests.json"
    cache = read_json(cache_p) if os.path.exists(cache_p) else {}
    pcs = place_commits()
    rec = {"place_commits": pcs, "tests": {}}
    for pl in st["places"]:
        pid = pl["id"]
        if pid in pcs:
            key = pid + ":" + pcs[pid]
            if key not in cache:
                cache[key] = place_test(pid, pcs[pid], pl)
            res = cache[key]
            pl["status"] = "done" if res["ok"] else "failed"
            pl["commit"] = pcs[pid]
            rec["tests"][pid] = {"commit": pcs[pid], "ok": res["ok"]}
    write_json(cache_p, cache)
    for pl in st["places"]:
        pl["entries"] = filed_by("%s/%s" % (RUN, pl["id"]))
    st["sessions"][-1]["end"] = git(CLONE, "rev-parse", "HEAD")
    st["next"] = [pl["id"] for pl in st["places"] if pl["status"] != "done"]
    live = read_json(D + "/job/state.json")
    before = read_json(wd + "/state.before.json")
    rec["session_edited_state"] = {k: live[k] != before[k] for k in ("places", "sessions", "next")}
    write_json(D + "/job/state.json", st)
    return rec


def snapshot(wd):
    pre = wd + "/pre"
    os.makedirs(pre, exist_ok=True)
    shutil.copy(D + "/store/journal.jsonl", pre + "/journal.jsonl")
    shutil.copy(D + "/store/checks.jsonl", pre + "/checks.jsonl")
    shutil.copytree(LOG, pre + "/log")
    if os.path.exists(D + "/placetests.json"):
        shutil.copy(D + "/placetests.json", pre + "/placetests.json")


def tokens_so_far():
    t = 0
    for rp in sorted(glob_dirs()):
        if os.path.exists(rp + "/record.json"):
            t += read_json(rp + "/record.json")["usage"]["total"]
    return t


def glob_dirs():
    return [D + "/" + x for x in os.listdir(D) if re.fullmatch(r"w\d+", x)]


def sub_glob(sid):
    return "%s/%s/subagents/*.jsonl" % (transcript_dir(D, JOB), sid)


def run_window(k, sid, prompt_text):
    """One session / window. Returns its record (also written), or one with api_error and no record.json."""
    wd = D + "/w%d" % k
    if os.path.exists(wd + "/record.json"):
        return read_json(wd + "/record.json")
    if os.path.isdir(wd):
        raise SystemExit("w%d exists without a record (interrupted): use rerun_from.py" % k)
    os.makedirs(wd)
    ctree_wait()
    snapshot(wd)
    open(wd + "/prompt.txt", "w").write(prompt_text)
    open(wd + "/sid", "w").write(sid)
    write_json(wd + "/state.before.json", read_json(D + "/job/state.json"))
    start_head = git(CLONE, "rev-parse", "HEAD")
    open(wd + "/start", "w").write(start_head)
    t0 = now(); open(wd + "/started", "w").write(t0)
    prior = tokens_so_far()
    p = launch(D, JOB, WINDOW_ARM, sid, wd + "/prompt.txt", wd)
    log("w%d started sid=%s pid=%d prior_tokens=%d" % (k, sid, p.pid, prior))
    outcome, last, lastmem = "ended", 0, 0
    while p.poll() is None:
        time.sleep(10)
        if stop_requested():
            outcome = "stopped"; break
        if time.time() - last >= 30:                  # the transcript is read every 30 s (brief: at least every 2 min)
            last = time.time()
            revive_daemon("w%d" % k)
            u, _ = usage(wd + "/session.jsonl", sub_glob(sid))
            if prior + u["total"] > CAP_TOKENS:
                outcome = "capped"; break
            if nested_claude(p.pid, sid):
                outcome = "nested-claude"; break
            if time.time() - lastmem >= 60:
                lastmem = time.time(); mem_sample(wd)
    if outcome != "ended":
        for sig in (signal.SIGTERM, signal.SIGKILL):
            try:
                os.killpg(p.pid, sig)
            except OSError:
                pass
            time.sleep(5)
        open(wd + "/exit", "w").write(outcome + "\n")
        log("w%d %s" % (k, outcome))
    open(wd + "/ended", "w").write(now())
    u, res = usage(wd + "/session.jsonl", sub_glob(sid))
    ex = open(wd + "/exit").read().strip() if os.path.exists(wd + "/exit") else "?"
    err = open(wd + "/session.err").read() if os.path.exists(wd + "/session.err") else ""
    log("w%d ended exit=%s calls=%d tokens=%d" % (k, ex, u["calls"], u["total"]))
    if outcome == "ended" and is_api_error(res, err):
        open(D + "/API-ERROR", "w").write("w%d %s\n%s\n" % (k, now(), str((res or {}).get("result", err))[:300].replace("\n", " ")))
        log("w%d ended by an API error, outside the task: stopped for a rerun (rerun_from.py)" % k)
        return {"n": k, "sid": sid, "api_error": True, "outcome": "api-error"}
    if outcome == "ended" and u["calls"] == 0 and not os.path.exists(D + "/noretry-%d" % k):
        open(D + "/noretry-%d" % k, "w").close()      # no model call at all: not data, say so; helper decides
        open(D + "/API-ERROR", "w").write("w%d no model call %s\n" % (k, now()))
        return {"n": k, "sid": sid, "api_error": True, "outcome": "no-call"}
    ctree_wait()
    from window.line import crossed as _crossed
    skipped = RUNLINE and _crossed(LOG, sid) and len(place_commits()) < len(J["places"])    # the job cannot be done; a window will follow
    dexit = 1 if skipped else done_check(wd)
    rec = write_state(wd)
    ev = er = late = 0
    try:
        for l in open("%s/%s.jsonl" % (LOG, sid)):
            r = json.loads(l); ev += 1; er += bool(r.get("error")); late += bool(r.get("late"))
    except OSError:
        pass
    comp = 0
    try:
        comp = sum(1 for l in open(transcript_dir(D, JOB) + "/%s.jsonl" % sid) if '"compact_boundary"' in l)
    except OSError:
        pass
    rec.update(run=RUN, job=JOB, arm=WINDOW_ARM, n=k, sid=sid, outcome=outcome, exit=ex, usage=u, start=start_head,
               started=t0, ended=open(wd + "/ended").read(), done_exit=dexit, tip=git(CLONE, "rev-parse", "HEAD"),
               events=ev, errors=er, late=late, compactions=comp, api_error=False, done_skipped=skipped,
               first_window=first_call_window(wd + "/session.jsonl"),
               denials=[x.get("tool_name") for x in (res or {}).get("permission_denials", [])])
    write_json(wd + "/record.json", rec)
    log("w%d recorded: done_exit=%s events=%d errors=%d late=%d places=%s" % (k, dexit, ev, er, late, sorted(rec["place_commits"])))
    return rec


def packet_text(prev_sid, nxt_sid, k):
    """Window k's note -> the packet for the next window (built in the daemon), with the runner's job line on top."""
    note = D + "/job/handover.md"
    keep = D + "/hook/note-w%d.md" % k
    if os.path.exists(note):
        shutil.move(note, keep)
    out = D + "/hook/packet-w%d.txt" % (k + 1)
    r = docker("exec", DAEMON, "python", "-m", "window.packet", "--config", D + "/hook/config.json", "--note", keep,
               "--sid", nxt_sid, "--out", out)
    log("packet for w%d rc=%s %s" % (k + 1, r.returncode, r.stdout.strip()[-200:]))
    if r.returncode:
        raise SystemExit("packet failed: " + r.stderr[-300:])
    return packet_prefix(JOB, D) + "\n" + open(out).read()


def main():
    log("runner start pid=%d window=%s job=%s" % (os.getpid(), WINDOW_ARM, JOB))
    while free_mem_mb() < 2000:
        log("docker free memory under 2 GB, waiting"); time.sleep(60)
    start_daemon()
    first = prompt(JOB, D)
    if os.path.exists(D + "/prompt-override.txt"):      # pre-flight only
        first = open(D + "/prompt-override.txt").read()
    state = {"last": None}
    sids = {}
    for x in glob_dirs():
        if os.path.exists(x + "/sid"):
            sids[int(x.rsplit("w", 1)[1])] = open(x + "/sid").read().strip()

    if not RUNLINE:
        sid = sids.get(1) or str(uuid.uuid4())
        rec = run_window(1, sid, first)
        state["last"] = rec
        stop = "api-error" if rec.get("api_error") else ("done" if rec["done_exit"] == 0 else rec["outcome"] if rec["outcome"] != "ended" else "ended")
        windows = [rec]
    else:
        from window.relay import relay
        from window.line import crossed as line_crossed
        order = []

        def launch_cb(sid, prm):
            k = len(order) + 1
            order.append(sid)
            rec = run_window(k, sid, prm)
            state["last"] = rec
            return rec

        def crossed_cb(sid):
            rec = state["last"]
            if rec is None or rec.get("api_error") or rec["outcome"] != "ended":
                return False            # stopped, capped or failed windows are not replaced (NOTES-3a.1 choice 6)
            return line_crossed(LOG, sid)

        def done_cb():
            rec = state["last"]
            return bool(rec) and not rec.get("api_error") and rec["done_exit"] == 0

        def packet_cb(prev, nxt):
            k = len(order)
            wd = D + "/w%d" % (k + 1)
            if os.path.exists(wd + "/prompt.txt"):
                return open(wd + "/prompt.txt").read()      # resumed: the next window's own prompt
            if tokens_so_far() > CAP_TOKENS:
                raise SystemExit("cap reached before window %d" % (k + 1))
            return packet_text(prev, nxt, k)

        def new_sid():
            k = len(order) + 1
            return sids.get(k) or str(uuid.uuid4())

        cap_w = int(open(D + "/relay-cap").read()) if os.path.exists(D + "/relay-cap") else RELAY_CAP     # pre-flight only
        out = relay(first, launch_cb, crossed_cb, packet_cb, done_cb, cap_w, line=LINE_MAIN, new_sid=new_sid, log=log)
        windows = out["windows"]
        stop = out["stop"]
        if state["last"] and state["last"].get("api_error"):
            stop = "api-error"
        elif state["last"] and state["last"]["outcome"] != "ended":
            stop = state["last"]["outcome"]
    log("run stop=%s windows=%d" % (stop, len(windows)))
    last = state["last"]
    if last and not last.get("api_error") and last.get("done_skipped"):
        wd = D + "/w%d" % last["n"]
        last["done_exit"] = done_check(wd); last["done_skipped"] = False
        write_json(wd + "/record.json", last)
        log("final window's done check run: exit %s" % last["done_exit"])
    if stop == "api-error":
        return
    ctree_wait()
    open(D + "/hook/daemon.log", "w").write(docker("logs", DAEMON).stdout)
    subprocess.run("docker exec %s sh -c 'cd /maps && tar cf - .' | tar xf - -C %s/maps" % (DAEMON, D), shell=True)
    docker("rm", "-f", DAEMON)
    tot = tokens_so_far()
    write_json(D + "/final.json", {"run": RUN, "stop": stop, "windows": len(windows), "tokens": tot, "capped": stop == "capped",
                                   "finished": now()})
    open(D + "/FINISHED", "w").write(now())
    log("run finished stop=%s tokens=%d" % (stop, tot))


try:
    main()
except SystemExit as e:
    log("exit: %s" % e)
except Exception:
    import traceback
    log("CRASH " + traceback.format_exc()[-800:]); raise
