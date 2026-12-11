"""Compares the fixed and landed digests of the equivalence check. Prints counts and event indices only."""
import json, sys
H = "/Users/eash/ctree-build/hook-1.2b/out"
new = {r["i"]: r for r in map(json.loads, open(f"{H}/equiv-new.jsonl"))}
old = {r["i"]: r for r in map(json.loads, open(f"{H}/equiv-old.jsonl"))}
per = {r["i"]: r for r in map(json.loads, open(f"{H}/equiv-old-perstart.jsonl"))}
evs = [json.loads(l) for l in open("/Users/eash/ctree-build/hook-1.2b/events.jsonl")]
looked = [i for i, r in new.items() if r["lookup"]]
same, diff = [], []
for i in looked:
    (same if old.get(i, {}).get("digest") == new[i]["digest"] else diff).append(i)
print("events", len(new), "with a lookup", len(looked), "landed run", len(old), "same", len(same), "differ", diff)
for i in diff:
    a, b = new[i]["digest"], old.get(i, {}).get("digest") or {}
    print(" ", i, [k for k in a if a[k] != b.get(k)])
print("per-start H check", {i: per[i]["digest"] == old[i]["digest"] for i in per})
n = [new[i]["digest"]["n"] for i in looked]
print("binding", sum(x[0] for x in n), "others", sum(x[1] for x in n), "dropped", sum(x[2] for x in n),
      "delivered items", sum(x[3] for x in n), "manifest ids held at some event", sum(1 for i in looked if new[i]["manifest"]["entries"] or new[i]["manifest"]["spans"]))
print("held entries+spans at the last event of each run", [len(new[i]["manifest"]["entries"]) + len(new[i]["manifest"]["spans"]) for i in (16, 38)])
by = {}
for i in looked:
    by.setdefault(evs[i]["kind"], []).append(i)
print("by kind", {k: len(v) for k, v in by.items()})
