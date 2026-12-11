"""3a.6: re-reads after each point (a Read after the point of a path Read, Edited or Written before it). Counts only."""
import json, sys
sys.path.insert(0, "/Users/eash/ctree-build/trial3-runs/count")
import lib3
C = json.load(open("/Users/eash/ctree-build/trial3-runs/count/counts-3a.5.json"))
out = {}
for run in lib3.RUNS:
    calls = [c for w in lib3.load(run) for c in w["tr"]["calls"] if not c["side"]]
    rows = []
    for pt in C["runs"][run]["points"]:
        i0 = next(i for i, c in enumerate(calls) if c["ts"] == pt["ts"])
        seen = {a["input"].get("file_path") for c in calls[:i0] for a in c["acts"] if a["tool"] in ("Read", "Edit", "Write", "MultiEdit")}
        rr = [a["input"].get("file_path") for c in calls[i0:] for a in c["acts"] if a["tool"] == "Read" and a["input"].get("file_path") in seen]
        rows.append({"label": pt["label"], "rereads": len(rr), "files": len(set(rr)), "counts": pt["rereads"]})
    out[run] = rows
json.dump(out, open("/Users/eash/ctree-build/verdict-3a.6/out/rereads.json", "w"), indent=1)
print(json.dumps(out))
