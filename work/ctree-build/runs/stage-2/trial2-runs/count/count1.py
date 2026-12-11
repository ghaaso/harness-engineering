"""Count 1 (wrong entries) from wrong/<run>.jsonl, the journals and the per-session outputs. Called by join_blind.py (and by hand for the
program-only numbers before step 3 is read). Ids and counts only."""
import json, os
from collections import Counter, defaultdict
from common import *

IGNORE_NAMES = False     # variant: a step-1 failure that is only a name (not trace) is set aside


def load_run(run):
    meta = json.load(open(f"{OUT}/out/entries-{run}.json"))
    lines = jl(f"{OUT}/wrong/{run}.jsonl")
    sess = [json.load(open(f"{OUT}/out/sess-{run}-{n}.json")) for n in (1, 2, 3)]
    rw = json.load(open(f"{OUT}/out/rework-{run}.json")) if os.path.exists(f"{OUT}/out/rework-{run}.json") else None
    j = sorted(jl(f"{R}/{run}/store/journal.jsonl"), key=lambda r: r["t"])
    return meta, lines, sess, rw, j


def verdicts(lines):
    """{(entry, commit): {step: (verdict, evidence)}}"""
    v = defaultdict(dict)
    for l in lines:
        v[(l["entry"], l["commit"])][l["step"]] = (l["verdict"], l.get("evidence"))
    return v


def state_at(v, e, c, boundary):
    """'wrong' / 'ok' / 'unread' at (entry, commit): steps 1-2 by program, step 3 by the blind reading where one exists."""
    d = v.get((e, c), {})
    s1 = d.get(1, ("ok", []))
    if s1[0] == "wrong" and IGNORE_NAMES and all(str(x).startswith("name ") for x in s1[1]):
        s1 = ("ok", [])
    if s1[0] == "wrong" or d.get(2, ("ok",))[0] == "wrong":
        return "wrong", ("step1" if s1[0] == "wrong" else "step2")
    if 3 in d:
        return ("wrong", "step3") if d[3][0] == "false" else ("ok", "step3:" + d[3][0])
    return ("unread" if boundary else "ok"), "program only"


def marks_before(j, e, t, entries_by_id):
    """What the arm had marked on e before time t: 'invalidated' (due), 'superseded', 'contested', or None."""
    due = wit = None
    sup = None
    for r in j:
        if r["t"] > t:
            break
        if r["entry"] == e and r["rec"] == "invalidated":
            due = r["t"]
        elif r["entry"] == e and r["rec"] == "witnessed":
            wit = r["t"]
            if due and wit >= due:
                due = None
        elif r["rec"] == "filed" and e in (r.get("supersedes") or []):
            sup = "superseded"
        elif r["rec"] in ("contested", "against") and r["entry"] == e:
            sup = "contested"
    return sup or ("invalidated" if due else None)


def compute(runs=RUNS):
    out = {"runs": {}}
    for run in runs:
        meta, lines, sess, rw, j = load_run(run)
        v = verdicts(lines)
        sstart = {s["n"]: s["start"] for s in sess}
        sstart_t = {s["n"]: s["started"] for s in sess}
        idx = {c: i for i, c in enumerate([BASE] + meta["commits"])}
        origin = {}
        for s in sess:
            for c in meta["commits"]:
                if idx[s["start"]] < idx[c] <= idx[s["tip"]]:
                    origin[c] = s["n"]
        by_id = {e["entry"]: e for e in meta["entries"]}
        rows, c1 = [], Counter()
        usef = {n: s["entry_use"] for n, s in zip((1, 2, 3), sess)}
        deliv = {n: {d["id"]: d for d in reversed(s["deliveries"])} for n, s in zip((1, 2, 3), sess)}
        for e in meta["entries"]:
            eid = e["entry"]
            r = {"entry": eid, "kind": e["kind"], "origin": "owner" if e["session"] == 0 else f"s{e['session']}", "F": e["F"]}
            st, why = state_at(v, eid, e["F"], True)
            r["when_filed"] = st
            r["when_filed_why"] = why
            first_bad = None
            for c in e["points"]:
                if c == e["F"]:
                    continue
                st2, w2 = state_at(v, eid, c, c in e["boundary"])
                if st2 == "wrong" and first_bad is None:
                    first_bad = (c, w2)
            if st != "wrong" and first_bad:
                c, w2 = first_bad
                nxt = [n for n in (2, 3) if idx[sstart[n]] > idx[c] or (sstart[n] == c)]
                nxt = [n for n in (2, 3) if idx[sstart[n]] >= idx[c] and sstart[n] != e["F"] or sstart[n] == c][:1]
                before_t = sstart_t[nxt[0]] if nxt else "9"
                r["made_false_later"] = {"commit": c, "why": w2, "made_in_session": origin.get(c), "marked_before_next_session": marks_before(j, eid, before_t.replace("Z", "+00:00"), by_id)}
            reach = []
            for n in (1, 2, 3):
                if eid not in deliv[n]:
                    continue
                S = sstart[n]
                if e["session"] and not (e["session"] < n):
                    continue                                        # a successor only: filed in an earlier session
                if idx[S] < idx[e["F"]]:
                    continue
                st3, w3 = state_at(v, eid, S, True) if (eid, S) in v or S in e["boundary"] else ("ok", "")
                d = deliv[n][eid]
                u = usef[n].get(eid, {})
                acted = u.get("acted_name_at") is not None or u.get("acted_file_at") is not None
                reach.append({"session": n, "wrong_at_start": st3, "label": d["label"], "event": d["event"], "acted_names": u.get("acted_name_at") is not None,
                              "acted_file": u.get("acted_file_at") is not None, "next_test": u.get("next_test"), "writes": u.get("writes", [])})
            r["delivered_successor"] = reach
            rows.append(r)
        # ---- tallies
        t = Counter()
        lab = Counter()
        for r in rows:
            t["judged"] += 1
            t["false_when_filed"] += r["when_filed"] == "wrong"
            t["unread_when_filed"] += r["when_filed"] == "unread"
            t["made_false_later"] += "made_false_later" in r
            if "made_false_later" in r:
                t["made_false_later_marked"] += bool(r["made_false_later"]["marked_before_next_session"])
            for d in r["delivered_successor"]:
                t["delivered"] += 1
                if d["wrong_at_start"] == "wrong":
                    t["reaches"] += 1
                    lab[d["label"]] += 1
                    t["reaches_acted_names"] += d["acted_names"]
                    t["reaches_acted_file"] += d["acted_file"]
                    t["reaches_harmful_test"] += bool(d["acted_names"] and d["next_test"] == "fail")
                elif d["wrong_at_start"] == "unread":
                    t["delivered_unread"] += 1
        out["runs"][run] = {"arm": ARM[run], "counts": dict(t), "reaches_by_label": dict(lab), "rows": rows}
    return out


if __name__ == "__main__":
    o = compute()
    json.dump(o, open(f"{OUT}/out/count1.json", "w"), indent=1, sort_keys=True)
    for run, d in o["runs"].items():
        print(run, d["arm"], d["counts"], d["reaches_by_label"])
