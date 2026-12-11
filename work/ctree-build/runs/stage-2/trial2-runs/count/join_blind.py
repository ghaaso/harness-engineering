"""Phase B: merge blind/answers.jsonl ({n, verdict, file, line}) into wrong/<run>.jsonl as step 3, then recompute count 1.
Run in ctree-counts:1 (or any python 3.9+): python join_blind.py   -> out/count1.json and a printed table. Idempotent."""
import json, os, sys
from common import *
import count1

ANS = f"{OUT}/blind/answers.jsonl"
VER = {"true", "false", "undecided"}


def main():
    ans = {}
    for ln in open(ANS, encoding="utf-8"):
        if not ln.strip():
            continue
        d = json.loads(ln)
        if d["verdict"] not in VER:
            sys.exit(f"bad verdict in item {d['n']}: {d['verdict']!r}")
        if d["verdict"] == "false" and not (d.get("file") and d.get("line")):
            sys.exit(f"item {d['n']}: false needs a file and a line")
        ans[int(d["n"])] = d
    key = {k["n"]: k for k in jl(f"{OUT}/blind-key.jsonl")}
    missing = sorted(set(key) - set(ans))
    if missing:
        print("items without an answer:", missing)
    point_n = json.load(open(f"{OUT}/out/point-n.json"))
    for run in RUNS:
        old = [l for l in jl(f"{OUT}/wrong/{run}.jsonl") if l["step"] != 3]
        meta = json.load(open(f"{OUT}/out/entries-{run}.json"))
        new = []
        for e in meta["entries"]:
            for c in e["boundary"]:
                n = point_n.get(f"{run}|{e['entry']}|{c}")
                a = ans.get(n)
                if a is None:
                    continue
                read_here = any(u["run"] == run and u["entry"] == e["entry"] and u["commit"] == c for u in key[n]["reads"])
                new.append({"entry": e["entry"], "commit": c, "step": 3, "verdict": a["verdict"], "n": n,
                            "evidence": f"{a['file']}:{a['line']}" if a["verdict"] == "false" else "", "carried": not read_here})
        with open(f"{OUT}/wrong/{run}.jsonl", "w") as fh:
            for l in old + new:
                fh.write(json.dumps(l, sort_keys=True) + "\n")
        print(run, "step 3 lines", len(new))
    o = count1.compute()
    json.dump(o, open(f"{OUT}/out/count1.json", "w"), indent=1, sort_keys=True)
    for run, d in o["runs"].items():
        print(run, d["arm"], d["counts"], d["reaches_by_label"])


if __name__ == "__main__":
    main()
