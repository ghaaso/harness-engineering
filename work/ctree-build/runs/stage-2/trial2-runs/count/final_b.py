"""Phase B: count 1 (two variants), rework after a wrong entry, harmful by rework; writes counts-2.6.json and COUNTS-2.6.md. In ctree-counts:1."""
import json, os, datetime
from collections import Counter, defaultdict
from common import *
import count1
from wrong_a import covers


def first_write(run, n, f):
    for i, a in enumerate(json.load(open(f"{OUT}/out/acts-{run}-{n}.json"))):
        if a["write"] == f:
            return i
    return None


def extend(o):
    for run, d in o["runs"].items():
        meta, lines, sess, rw, j = count1.load_run(run)
        v = count1.verdicts(lines)
        ent = {e["entry"]: e for e in meta["entries"]}
        starts = {s["n"]: s["start"] for s in sess}
        rwa = Counter()
        for n in (2, 3):
            for f, row in rw["sessions"][str(n)]["files"].items():
                if not row["rework_lines"]:
                    continue
                w0 = first_write(run, n, f)
                hit = False
                for e in meta["entries"]:
                    eid = e["entry"]
                    st, _ = count1.state_at(v, eid, starts[n], True)
                    dl = [x for x in sess[n - 1]["deliveries"] if x["id"] == eid]
                    fp = list(e["places"]) + list(e["trace"])
                    if st == "wrong" and dl and any(covers(p, f) for p in fp) and (w0 is None or min(x["ai"] for x in dl) < w0):
                        hit = True
                        break
                rwa["after_wrong_lines" if hit else "no_wrong_entry_lines"] += row["rework_lines"]
        d["rework_after_wrong"] = dict(rwa)
        harm = 0
        for r in d["rows"]:
            for x in r["delivered_successor"]:
                if x["wrong_at_start"] == "wrong" and (x["acted_names"] or x["acted_file"]):
                    later = [rw["sessions"][str(k)]["files"].get(w, {}).get("rework_by_origin_session", {}).get(str(x["session"]), 0)
                             for k in (2, 3) if k > x["session"] for w in x["writes"]]
                    x["rework_in_files_written"] = sum(later)
                    harm += bool(sum(later))
        d["counts"]["reaches_harmful_rework"] = harm
    return o


def main():
    out = {"count1_rule_exact": None, "count1_names_set_aside": None}
    count1.IGNORE_NAMES = False
    out["count1_rule_exact"] = extend(count1.compute())
    count1.IGNORE_NAMES = True
    out["count1_names_set_aside"] = extend(count1.compute())
    A = json.load(open(f"{OUT}/out/counts-A.json"))
    out["A"] = A
    ans = jl(f"{OUT}/blind/answers.jsonl")
    out["blind"] = {"items": len(ans), "by_verdict": dict(Counter(a["verdict"] for a in ans)),
                    "false_items": [a["n"] for a in ans if a["verdict"] == "false"], "undecided_items": [a["n"] for a in ans if a["verdict"] == "undecided"]}
    for k in ("count1_rule_exact", "count1_names_set_aside"):
        for d in out[k]["runs"].values():
            for r in d["rows"]:
                pass
    json.dump(out, open(f"{OUT}/counts-2.6.json", "w"), indent=1, sort_keys=True)
    json.dump(out, open(f"{OUT}/out/final.json", "w"))
    print("ok")


if __name__ == "__main__":
    main()
