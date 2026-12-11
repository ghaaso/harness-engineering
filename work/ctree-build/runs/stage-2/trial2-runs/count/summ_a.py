"""Phase A summary: every count a program can do, per session, run and arm -> out/counts-A.json. In ctree-counts:1."""
import json, os, statistics, sys
from collections import Counter, defaultdict
from common import *
from count17 import stats
from wrong_a import load_entries


def pooled(vals):
    return stats(vals) if vals else {"n": 0}


def main():
    out = {"runs": {}, "arms": {}}
    arm_ms = defaultdict(lambda: defaultdict(list))
    arm_ms_all = defaultdict(list)
    arm7 = defaultdict(Counter)
    for run in RUNS:
        ents, sess = load_entries(run)
        j = jl(f"{R}/{run}/store/journal.jsonl")
        bind = json.load(open(f"{OUT}/out/bind-{run}.json")) if os.path.exists(f"{OUT}/out/bind-{run}.json") else None
        mis = json.load(open(f"{OUT}/out/misses-{run}.json")) if os.path.exists(f"{OUT}/out/misses-{run}.json") else None
        rw = json.load(open(f"{OUT}/out/rework-{run}.json")) if os.path.exists(f"{OUT}/out/rework-{run}.json") else None
        r = {"arm": ARM[run], "sessions": {}}
        filed_agent = [e for e in ents if e["session"] > 0]
        for s in sess:
            n = s["n"]
            sj = json.load(open(f"{OUT}/out/sess-{run}-{n}.json"))
            lines = jl(f"{R}/{run}/hook/log/{s['sid']}.jsonl")
            for l in lines:
                arm_ms[ARM[run]][l["kind"]].append(l["ms"])
                arm_ms_all[ARM[run]].append(l["ms"])
            d = {k: sj[k] for k in ("context", "hook_time", "write_path", "deliveries_used", "floor", "tests")}
            d["hook_time"] = {k: v for k, v in sj["hook_time"].items()}
            d["landing_wait_s"] = s["rec"].get("landing_wait")
            if bind:
                b = bind["sessions"][str(n)]
                d["binding"] = {"judged_acts": b["judged_acts"], "acts_with_binding": b["acts_with_binding"], "lookup_errors": b["lookup_errors"],
                                "owner": b["acts"]["owner"], "armed": b["acts"]["armed"], "differs": b["differs"], "fired_unbound": b["fired_unbound"],
                                "end_tests_against": b["end_tests_against"], "diff_against": b["diff_against"], "refusals": b["refusals"]}
            if mis and str(n) in mis["sessions"]:
                m = mis["sessions"][str(n)]
                d["misses"] = {k: m[k] for k in ("all_needs", "by_scope", "cross_session", "cross_session_changed_true", "window_scope")}
            if rw and str(n) in rw["sessions"]:
                fs = rw["sessions"][str(n)]["files"]
                code = [f for f in fs.values() if not f["test"]]; test = [f for f in fs.values() if f["test"]]
                d["rework"] = {"rework_lines": sum(f["rework_lines"] for f in fs.values()),
                               "standing_added_lines": sum(f["standing_added_lines"] for f in fs.values()),
                               "code": {"rework": sum(f["rework_lines"] for f in code), "standing": sum(f["standing_added_lines"] for f in code)},
                               "tests": {"rework": sum(f["rework_lines"] for f in test), "standing": sum(f["standing_added_lines"] for f in test)}}
            r["sessions"][str(n)] = d
        # count 7: agent-filed entries acted on, then a pass
        wit = defaultdict(set)
        for x in j:
            if x["rec"] == "witnessed":
                wit[x["entry"]].add(x.get("by"))
        c7 = Counter()
        for e in filed_agent:
            eid, fs_ = e["entry"], e["session"]
            c7["filed"] += 1
            later = [json.load(open(f"{OUT}/out/sess-{run}-{n}.json"))["entry_use"].get(eid) for n in (1, 2, 3) if n > fs_]
            later = [u for u in later if u]
            own = json.load(open(f"{OUT}/out/sess-{run}-{fs_}.json"))["own_use"].get(eid, {})
            def acted(u, rule):
                return u.get("acted_name_at") is not None if rule == "names" else u.get("acted_file_at") is not None
            for rule in ("names", "file"):
                a_later = [u for u in later if acted(u, rule)]
                c7[f"acted_later_{rule}"] += bool(a_later)
                c7[f"acted_later_{rule}_then_pass"] += any(u["pass_after_acting"] for u in a_later)
                a_own = acted(own, rule)
                c7[f"acted_own_{rule}"] += a_own
                c7[f"acted_own_{rule}_then_pass"] += bool(a_own and own.get("pass_after_acting"))
                anyu = bool(a_later) or a_own
                c7[f"acted_any_{rule}"] += anyu
                c7[f"acted_any_{rule}_then_pass"] += (any(u["pass_after_acting"] for u in a_later) or bool(a_own and own.get("pass_after_acting")))
            if ARM[run] == "tested":
                c7["witnessed_by_use_or_check"] += bool(wit[eid] & {"use", "check"})
                c7["witnessed_and_acted_names"] += bool(wit[eid] & {"use", "check"}) and (any(acted(u, "names") for u in later) or acted(own, "names"))
        r["count7"] = dict(c7)
        out["runs"][run] = r
        for k, v in c7.items():
            arm7[ARM[run]][k] += v
    for arm in ("tested", "latest"):
        out["arms"][arm] = {"hook_ms_all": pooled(arm_ms_all[arm]), "hook_ms_by_kind": {k: pooled(v) for k, v in sorted(arm_ms[arm].items())},
                            "count7": dict(arm7[arm])}
    json.dump(out, open(f"{OUT}/out/counts-A.json", "w"), indent=1, sort_keys=True)
    print("ok")


if __name__ == "__main__":
    main()
