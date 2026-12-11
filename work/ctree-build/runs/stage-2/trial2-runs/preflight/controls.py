"""usage: controls.py <run dir> <run>: every control act of trial2/checks.jsonl through bridge.sh to the run's daemon."""
import json, os, re, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from lib import *
d, run = sys.argv[1:3]
C = d + "/he"
armed = {json.loads(l)["id"] for l in open(d + "/store/checks.jsonl")}
tdir = transcript_dir(d)
sub = lambda v: json.loads(json.dumps(v).replace("<ROOT>", C))
n = 0; own = other = 0; quiet_ok = quiet_n = 0; unarmed_fires = 0
e = dict(os.environ, CTREE_HOOK_DAEMON="ctree-hook-" + run)
for l in open(T2 + "/checks.jsonl"):
    c = json.loads(l)
    for want in ("fires", "quiet"):
        for a in c["control"][want]:
            n += 1
            hist = sub(a.get("history", [{"command": "scripts/validate.py --all", "cwd": "<ROOT>/work/memory-bench"}]))
            tp = "%s/ctl-%d.jsonl" % (tdir, n)
            with open(tp, "w") as f:
                for i, h in enumerate(hist):
                    f.write(json.dumps({"type": "assistant", "cwd": h["cwd"], "message": {"content": [
                        {"type": "tool_use", "name": "Bash", "id": "h%d" % i, "input": {"command": h["command"]}}]}}) + "\n")
            ev = {"session_id": "ctl-%d" % n, "transcript_path": tp, "cwd": sub(a["cwd"]).rstrip("/"), "hook_event_name": "PreToolUse",
                  "tool_name": a["tool"], "tool_input": sub(a["input"]), "tool_use_id": "toolu_c%d" % n, "permission_mode": "acceptEdits"}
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
            elif dec == "deny":
                unarmed_fires += 1
print("controls", n, "| forbidden of armed checks refused by own check", own, "not", other, "| in-line passing", quiet_ok, "of", quiet_n,
      "| unarmed check's forbidden refused", unarmed_fires)
