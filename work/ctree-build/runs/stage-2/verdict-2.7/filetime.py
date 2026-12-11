"""Q2: wall time of each `ctree.sh file` call (tool_use to tool_result), by run and session; ids, times and outcome class only."""
import json, datetime as dt
from refusal import S
def T(s): return dt.datetime.fromisoformat(s.replace("Z", "+00:00"))
out = []
for run, sids in S.items():
    for n, sid in enumerate(sids, 1):
        rows = [json.loads(l) for l in open("/t/%s/%s.jsonl" % (run, sid))]
        use = {}
        for d in rows:
            if d.get("type") == "assistant" and not d.get("isSidechain"):
                for b in d["message"].get("content", []):
                    if b.get("type") == "tool_use" and b["name"] == "Bash" and "ctree.sh" in b["input"].get("command", "") \
                            and " file" in b["input"]["command"]:
                        use[b["id"]] = T(d["timestamp"])
            if d.get("type") == "user" and isinstance(d.get("message", {}).get("content"), list):
                for b in d["message"]["content"]:
                    if b.get("type") == "tool_result" and b.get("tool_use_id") in use:
                        c = b.get("content"); c = c if isinstance(c, str) else json.dumps(c)
                        cls = "filed" if "filed " in c else "repeat" if "already holds" in c else "not filed" if "not filed" in c else "denied" if b.get("is_error") else "other"
                        out.append({"head": c[:110], "run": run, "s": n, "tool_use": b["tool_use_id"], "s_wall": round((T(d["timestamp"]) - use[b["tool_use_id"]]).total_seconds(), 1), "class": cls})
json.dump(out, open("out/filetime.json", "w"), indent=1)
for o in out: print(o["run"], o["s"], o["s_wall"], o["class"], "|", o["head"] if o["class"] in ("other", "denied") else "")
for o in out: o.pop("head")
json.dump(out, open("out/filetime.json", "w"), indent=1)
