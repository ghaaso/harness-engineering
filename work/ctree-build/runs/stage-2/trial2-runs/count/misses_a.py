"""Count 5: misses in successor sessions, by stage 0's reader (re-reads and repeated errors), split by entry footprints.
In ctree-counts:1, network off. Writes out/misses-<run>.json."""
import json, sys
from collections import Counter, defaultdict
from common import *
import count17 as C
from counts.reader import read_transcript
from hook.act import rel
from wrong_a import load_entries, footprint_paths, covers


def main():
    for run in sys.argv[1:] or RUNS:
        root = f"{R}/{run}/he"
        ents, sess = load_entries(run)
        fp = {e["entry"]: footprint_paths(e) for e in ents}
        origin = {e["entry"]: e["session"] for e in ents}     # 0 = the owner's, else the session that filed it
        sessions_meta, cbf, accts = {}, {}, {}
        for s in sess:
            meta, calls = read_transcript(f"/t/{run}/{s['sid']}.jsonl", f"{run}/{s['sid']}.jsonl", Counter())
            sessions_meta[meta["file"]] = meta
            cbf[meta["file"]] = calls
            accts[meta["file"]] = {a["id"]: a for c in calls for a in c["acts"]}
        nd = C.needs_of(cbf, sessions_meta, [root], "/t", "Traceback (most recent call last):")
        res = {"run": run, "arm": ARM[run], "sessions": {}}
        for s in sess:
            f = f"{run}/{s['sid']}.jsonl"
            sj = json.load(open(f"{OUT}/out/sess-{run}-{s['n']}.json"))
            delivered = {d["id"] for d in sj["deliveries"]}
            hand = {d["id"] for d in sj["deliveries"] if d["event"] == "SessionStart"}
            pred = {e for e, o in origin.items() if 0 < o < s["n"]}
            held = {e for e, o in origin.items() if o == 0}
            rows = []
            for n_ in nd.get(f, []):
                a = accts[f].get(n_["act"]) or {}
                files = {rel(k, root) for k in a.get("keys", []) if isinstance(k, str)} - {None}
                if n_["kind"] == "reread" and n_.get("item"):
                    files.add(n_["item"])
                def hit(ids):
                    return sorted(e for e in ids if any(covers(p, x) for p in fp.get(e, []) for x in files))
                rows.append({"kind": n_["kind"], "scope": n_["scope"], "changed": n_["changed"], "act": n_["act"], "call": n_["call"], "tok": n_["tok"],
                             "in_delivered": hit(delivered), "in_handover": hit(hand), "in_pred_filed": hit(pred), "in_owner_store": hit(held)})
            cross = [r for r in rows if r["scope"] not in ("window", "session")]
            def agg(rs):
                return {"n": len(rs), "tokens": sum(r["tok"] for r in rs),
                        "in_delivered_fp": sum(1 for r in rs if r["in_delivered"]), "in_handover_fp": sum(1 for r in rs if r["in_handover"]),
                        "in_pred_filed_fp": sum(1 for r in rs if r["in_pred_filed"]), "in_owner_store_fp": sum(1 for r in rs if r["in_owner_store"]),
                        "in_no_entry_fp": sum(1 for r in rs if not (r["in_delivered"] or r["in_handover"] or r["in_pred_filed"] or r["in_owner_store"]))}
            res["sessions"][str(s["n"])] = {"all_needs": len(rows), "by_scope": dict(Counter(r["scope"] for r in rows)),
                                            "cross_session": {k: agg([r for r in cross if r["kind"] == k]) for k in ("reread", "error-again")},
                                            "cross_session_changed_true": sum(1 for r in cross if r["changed"] is True),
                                            "window_scope": {k: agg([r for r in rows if r["scope"] == "window" and r["kind"] == k]) for k in ("reread", "error-again")},
                                            "rows": rows}
            print(run, s["n"], len(rows), len(cross), flush=True)
        json.dump(res, open(f"{OUT}/out/misses-{run}.json", "w"), indent=1, sort_keys=True)


if __name__ == "__main__":
    main()
