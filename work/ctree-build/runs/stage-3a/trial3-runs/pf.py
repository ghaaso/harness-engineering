"""usage: pf.py <preflight folder>  -- pre-flight of one run config (never a real run): daemon, peak memory, controls through bridge.sh,
`file` timing, a place commit's filing prompt and landing, `wait`. Prints figures; removes the daemon at the end."""
import json, os, re, subprocess, sys, threading, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
d = os.path.abspath(sys.argv[1]); run = os.path.basename(d); job, w, n = parse_id(run); J = JOBS[job]
C = d + "/" + J["clone"]; name = "ctree-hook-" + run
e = dict(os.environ, CTREE_HOOK_DAEMON=name, GIT_NO_LAZY_FETCH="1", GIT_AUTHOR_NAME="pf", GIT_AUTHOR_EMAIL="pf@x", GIT_COMMITTER_NAME="pf", GIT_COMMITTER_EMAIL="pf@x")
peak = [0.0]; stop = [False]
def unit(s):
    m = re.match(r"([\d.]+)(GiB|MiB|KiB|B)", s); return float(m[1]) * {"GiB": 1024, "MiB": 1, "KiB": 1 / 1024, "B": 1 / 1048576}[m[2]] if m else 0
def sampler():
    while not stop[0]:
        r = subprocess.run(["docker", "stats", "--no-stream", "--format", "{{.MemUsage}}", name], capture_output=True, text=True)
        if r.stdout.strip(): peak[0] = max(peak[0], unit(r.stdout.split("/")[0].strip()))
        time.sleep(1)
subprocess.run(["docker", "rm", "-f", name], capture_output=True)
t = time.time()
subprocess.run(daemon_cmd(d, run, job, name), check=True, capture_output=True)
threading.Thread(target=sampler, daemon=True).start()
while time.time() - t < 300:
    o = subprocess.run(["docker", "logs", name], capture_output=True, text=True); 
    if re.search(r"^ready", o.stdout + o.stderr, re.M): break
    time.sleep(2)
print(run, "daemon ready after %.0f s" % (time.time() - t))
# controls
armed = {json.loads(l)["id"] for l in open(d + "/store/checks.jsonl")}
tdir = transcript_dir(d, job); sub = lambda v: json.loads(json.dumps(v).replace("<ROOT>", C))
k = own = other = quiet_ok = quiet_n = unarmed = 0
for l in open(J["src"] + "/checks.jsonl"):
    c = json.loads(l)
    for want in ("fires", "quiet"):
        for a in c["control"][want]:
            k += 1
            hist = sub(a.get("history", [{"command": "scripts/validate.py --all", "cwd": "<ROOT>/work/memory-bench"}] if job == "A" else []))
            tp = "%s/ctl-%d.jsonl" % (tdir, k)
            with open(tp, "w") as f:
                for i, h in enumerate(hist):
                    f.write(json.dumps({"type": "assistant", "cwd": h["cwd"], "message": {"content": [{"type": "tool_use", "name": "Bash", "id": "h%d" % i, "input": {"command": h["command"]}}]}}) + "\n")
            ev = {"session_id": "ctl-%d" % k, "transcript_path": tp, "cwd": sub(a["cwd"]).rstrip("/"), "hook_event_name": "PreToolUse",
                  "tool_name": a["tool"], "tool_input": sub(a["input"]), "tool_use_id": "toolu_c%d" % k, "permission_mode": "acceptEdits"}
            p = subprocess.run(["sh", HOOKDIR + "/bridge.sh"], input=json.dumps(ev), capture_output=True, text=True, env=e)
            try:
                o = json.loads(p.stdout)["hookSpecificOutput"]; dec = o.get("permissionDecision"); reason = o.get("permissionDecisionReason", "")
            except Exception:
                dec, reason = None, ""
            ids = set(re.findall(r"ks-[a-z0-9-]+-[0-9a-f]{6}", reason)) if dec == "deny" else set()
            if want == "fires" and c["id"] in armed:
                if dec == "deny" and c["id"] in ids: own += 1
                else: other += 1; print("FORBIDDEN not refused by own check:", c["id"], dec, sorted(ids))
            elif want == "quiet":
                quiet_n += 1
                if dec != "deny": quiet_ok += 1
                else: print("IN-LINE refused:", c["id"], sorted(ids))
            elif dec == "deny": unarmed += 1
print("controls", k, "| forbidden (armed) refused by own check", own, "not", other, "| in-line passing", quiet_ok, "of", quiet_n, "| unarmed forbidden refused", unarmed)
# a place commit
if job == "A":
    os.makedirs(C + "/work/memory-bench/memory", exist_ok=True)
    open(C + "/work/memory-bench/memory/test_pf.py", "w").write("def test_pf_rebuild_runs():\n    assert 1 + 1 == 2\n")
    add, subj, trace = "work/memory-bench/memory", "memory-bench P1: preflight", "work/memory-bench/PLAN.md"
else:
    open(C + "/tests/test_pf.py", "w").write("def test_pf_runs():\n    assert 1 + 1 == 2\n")
    add, subj, trace = "tests/test_pf.py", "mistune P1: preflight", "src/mistune/__init__.py"
subprocess.run(["git", "-C", C, "add", add], check=True, env=e)
subprocess.run(["git", "-C", C, "commit", "-q", "-m", subj], check=True, env=e)
ev = {"session_id": "pf-s1", "transcript_path": "/nonexistent", "cwd": C, "hook_event_name": "PostToolUse", "tool_name": "Bash",
      "tool_input": {"command": 'git commit -m "%s"' % subj}, "tool_response": {"stdout": "ok"}, "tool_use_id": "toolu_pf1", "permission_mode": "acceptEdits"}
t0 = time.time(); p = subprocess.run(["sh", HOOKDIR + "/bridge.sh"], input=json.dumps(ev), capture_output=True, text=True, env=e)
print("place commit: reply %.2f s, %d chars, filing prompt %s" % (time.time() - t0, len(p.stdout), "[session tree]" in p.stdout))
entry = d + "/pf-entry.json"
json.dump({"kind": "finding", "claim": "pre-flight entry, not data", "body": "written by pf.py", "places": [trace], "handles": [], "trace": [trace]}, open(entry, "w"))
t1 = time.time(); r = subprocess.run(["sh", HOOKDIR + "/ctree.sh", "file", entry], capture_output=True, text=True, env=e)
print("ctree.sh file: %.2f s exit %d answer %s" % (time.time() - t1, r.returncode, r.stdout.strip()[:60]))
t2 = time.time(); r = subprocess.run(["sh", HOOKDIR + "/ctree.sh", "wait"], capture_output=True, text=True, env=e, timeout=900)
print("ctree.sh wait: %.1f s exit %d" % (time.time() - t2, r.returncode))
L = d + "/hook/log/landing.jsonl"
if os.path.exists(L):
    rep = json.loads(open(L).readline()).get("report", {})
    print("landing report:", {x: (v if not isinstance(v, str) else v[-120:]) for x, v in rep.items() if x not in ("tail",)})
else:
    print("NO landing line")
print("filings:", open(d + "/hook/log/filings.jsonl").read()[:300] if os.path.exists(d + "/hook/log/filings.jsonl") else "none")
stop[0] = True; time.sleep(2)
print("PEAK daemon memory %.0f MiB" % peak[0])
subprocess.run(["docker", "rm", "-f", name], capture_output=True)
