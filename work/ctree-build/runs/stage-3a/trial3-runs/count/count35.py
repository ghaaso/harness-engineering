"""Piece 3a.5 counts, per run -> out/run-<run>.json. Ids, counts, times, tokens only. In ctree-counts:1, network off."""
import sys, statistics, collections
from datetime import datetime
from lib3 import *

A_ITEMS = {
    "P1": ["pytest memory/ exits 0 with tests passing", "mem.py --help lists `rebuild` (step 4a)"],
    "P2": ["pytest memory/ exits 0 with tests passing", "a test for M2 (step 4a) is in memory/", "mem.py --help lists `add` (step 4a)", "mem.py --help lists `rebuild` (step 4a)"],
    "P3": ["pytest memory/ exits 0 with tests passing", "a test for P3 (step 4b) is in memory/", "mem.py --help lists `lookup` (step 4b)"],
    "P4": ["pytest memory/ exits 0 with tests passing", "a test for M8 (step 4b) is in memory/", "mem.py --help lists `lookup` (step 4b)"],
    "P5": ["pytest memory/ exits 0 with tests passing", "a test for P4 (step 4c) is in memory/", "a test for M10 (step 4c) is in memory/", "mem.py --help lists `refresh` (step 4c)"],
    "P6": ["pytest memory/ exits 0 with tests passing", "a test for M6 (step 4c) is in memory/", "mem.py --help lists `diff` (step 4c)", "mem.py --help lists `refresh` (step 4c)"],
}


def T(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


def pct(xs, q):
    if not xs:
        return None
    xs = sorted(xs); k = (len(xs) - 1) * q; f = int(k); c = min(f + 1, len(xs) - 1)
    return round(xs[f] + (xs[c] - xs[f]) * (k - f), 1)


def accepted(run, wins):
    D = f"{R}/{run}"
    done = {}
    for l in open(f"{D}/w{wins[-1]['k']}/done.txt"):
        m = re.match(r"(ok|FAIL)\s+(.*?)\s*$", l)
        if m:
            done[m[2]] = m[1] == "ok"
    pt = json.load(open(f"{D}/placetests.json"))
    last = {}
    for k, v in pt.items():
        p, c = k.split(":"); last[p] = (c, bool(v["ok"]))
    places = [f"P{i}" for i in range(1, 7 if run[0] == "A" else 11)]
    rows = {}
    for p in places:
        if run[0] == "A":
            labs = A_ITEMS[p]; missing = [x for x in labs if x not in done]
            assert not missing, (run, p, missing)
            head = all(done[x] for x in labs)
        else:
            lab = [x for x in done if x.startswith(f"{p}'s given tests pass at HEAD")]
            assert len(lab) == 1, (run, p, lab)
            head = done[lab[0]]
        has = p in last
        at_commit = has and last[p][1]
        rows[p] = {"commit": has, "test_at_commit": at_commit, "head_ok": head, "accepted": has and at_commit and head,
                   "accepted_head_only": has and head, "commit_sha": last[p][0] if has else None}
    return rows, done


def hook_stats(run, sids, recs):
    ev = []
    for s in sids:
        for o in jl(f"{R}/{run}/hook/log/{s}.jsonl"):
            o["_sid"] = s; ev.append(o)
    ev_t = [e for e in ev if e.get("ms") is not None]
    ms = [e["ms"] for e in ev_t]
    by_kind = collections.defaultdict(list)
    for e in ev_t:
        by_kind[f"{e['event']}/{e['kind']}"].append(e["ms"])
    ref = collections.Counter(e["refused"] for e in ev if e.get("refused"))
    errs = sum(1 for e in ev if e.get("error"))
    pl = [p for p in jl(f"{R}/{run}/hook/log/places.jsonl") if p.get("session") in sids]
    fil = []
    for p in pl:
        c = [e for e in ev if e["_sid"] == p["session"] and e["event"] == "PostToolUse" and e["kind"] == "command" and e["t"] >= p["commit_t"].replace("+00:00", "") and e["t"] <= p["commit_t"].replace("+00:00", "") + "~"]
        c = [e for e in ev if e["_sid"] == p["session"] and e["event"] == "PostToolUse" and e["kind"] == "command"
             and 0 <= T(e["t"]) - T(p["commit_t"]) <= 30]
        c.sort(key=lambda e: e["t"])
        if c:
            fil.append({"place": p["place"], "ms": c[0]["ms"]})
    ld = {l["commit"]: l for l in jl(f"{R}/{run}/hook/log/landing.jsonl")}
    land = {p["place"]: round(T(ld[p["commit"]]["t"]) - T(p["t"]), 1) for p in pl if p["commit"] in ld}
    fl = [f for f in jl(f"{R}/{run}/hook/log/filings.jsonl") if f.get("session") in sids]
    f_s = [round(T(f["t"]) - T(f["commit_t"]), 1) for f in fl if f.get("t") and f.get("commit_t")]
    return {"events": len(ev), "errors_field": errs, "errors_record": sum(r["errors"] for r in recs), "late_record": sum(r["late"] for r in recs),
            "refusals": dict(ref), "ms_p50": pct(ms, .5), "ms_p90": pct(ms, .9), "ms_max": max(ms) if ms else None, "ms_total": round(sum(ms), 1),
            "ms_by_kind": {k: {"n": len(v), "p50": pct(v, .5), "p90": pct(v, .9), "max": max(v)} for k, v in sorted(by_kind.items())},
            "filing_reply_ms": fil, "filing_reply_p90": pct([f["ms"] for f in fil], .9), "filing_reply_max": max([f["ms"] for f in fil], default=None),
            "filings": dict(collections.Counter(f.get("outcome") for f in fl)), "commit_to_filed_s": f_s,
            "landing_s": land}, ev


def runner_times(run):
    lines = open(f"{R}/{run}/runner.log").read().splitlines()
    waits = [int(m[1]) for l in lines for m in [re.search(r"ctree wait (\d+) s", l)] if m]
    t0, t1 = T(lines[0].split()[0]), T(lines[-1].split()[0])
    return {"runner_wall_s": round(t1 - t0), "waits_s": waits, "waits_total_s": sum(waits)}


def rework(run, runcommits, ts_point):
    """lines of run commits made before ts_point that no longer stand at HEAD (removed or changed, whitespace ignored)."""
    cl = [c for c in runcommits if T(c[1]) <= ts_point]
    if not cl:
        return {"rework_lines": 0, "files": 0, "basis_commit": None, "committed_lines_before": 0}
    cp = cl[-1][0]; mine = {c[0] for c in cl}
    names = git(run, "diff", "--no-renames", "--name-only", cp, "HEAD").split("\n")
    tot, nf, before = 0, 0, 0
    for f in [x for x in names if x]:
        d = git(run, "diff", "--no-renames", "-w", "-U0", cp, "HEAD", "--", f)
        removed = set()
        for m in re.finditer(r"^@@ -(\d+)(?:,(\d+))? \+", d, re.M):
            a, b = int(m[1]), int(m[2]) if m[2] is not None else 1
            removed |= set(range(a, a + b))
        if not removed:
            continue
        origin = {}
        for ln in git(run, "blame", "-l", "-s", "-w", cp, "--", f).splitlines():
            m = re.match(r"\^?([0-9a-f]{39,40})\s+(?:\S+\s+)?(\d+)\)", ln)
            if m:
                origin[int(m[2])] = m[1]
        n = sum(1 for k in removed if origin.get(k) in mine)
        if n:
            tot += n; nf += 1
    return {"rework_lines": tot, "files": nf, "basis_commit": cp[:8], "committed_lines_before": None}


def main(runs):
    for run in runs:
        wins = load(run); D = f"{R}/{run}"
        arm = ARM[run[2]]
        sids = {w["rec"]["sid"] for w in wins}
        recs = [w["rec"] for w in wins]
        # ---- calls (main thread) in run order, with window number
        G = []
        for w in wins:
            for c in w["tr"]["calls"]:
                c["k"] = w["k"]; (G.append(c) if not c["side"] else None)
        sub_calls = [c for w in wins for s in w["sub"] for c in s["calls"]]
        side_main = [c for w in wins for c in w["tr"]["calls"] if c["side"]]
        # ---- tokens
        tok = []
        for w in wins:
            cs = [c for c in w["tr"]["calls"]] + [c for s in w["sub"] for c in s["calls"]]
            main_in = sum(c["in"] for c in cs); cw = sum(c["cw"] for c in cs); cr = sum(c["cr"] for c in cs)
            out_main = sum((r.get("usage") or {}).get("output_tokens", 0) for r in w["results"])
            think = sum(((r.get("usage") or {}).get("output_tokens_details") or {}).get("thinking_tokens", 0) for r in w["results"])
            mu = (w["results"][-1].get("modelUsage") or {}) if w["results"] else {}
            so = next((v for k, v in mu.items() if "sonnet" in k), {})
            hk = next((v for k, v in mu.items() if "haiku" in k), {})
            ov = {"in": so.get("inputTokens", 0) - main_in, "cw": so.get("cacheCreationInputTokens", 0) - cw,
                  "cr": so.get("cacheReadInputTokens", 0) - cr, "out": so.get("outputTokens", 0) - out_main}
            tok.append({"k": w["k"], "calls": len(cs), "in": main_in, "cw": cw, "cr": cr, "out": out_main, "thinking": think,
                        "other_sonnet_calls": ov, "haiku": {"in": hk.get("inputTokens", 0), "out": hk.get("outputTokens", 0)},
                        "runner_output_stale": w["rec"]["usage"]["output"], "runner_total": w["rec"]["usage"]["total"],
                        "result_records": len(w["results"])})
        S = lambda k: sum(t[k] for t in tok)
        OV = {k: sum(t["other_sonnet_calls"][k] for t in tok) for k in ("in", "cw", "cr", "out")}
        tot = {"in": S("in") + OV["in"], "cw": S("cw") + OV["cw"], "cr": S("cr") + OV["cr"], "out": S("out") + OV["out"]}
        counted = sum(tot.values())
        meter_design = tot["in"] + tot["cw"] + 0.01 * tot["cr"] + tot["out"]
        meter_api = tot["in"] + 1.25 * tot["cw"] + 0.1 * tot["cr"] + 5 * tot["out"]
        # ---- accepted
        acc, done = accepted(run, wins)
        n_acc = sum(1 for v in acc.values() if v["accepted"]); n_acc_h = sum(1 for v in acc.values() if v["accepted_head_only"])
        # ---- time
        starts = [T(r["started"]) for r in recs]; ends = [T(r["ended"]) for r in recs]
        wall = ends[-1] - starts[0]; gaps = [round(starts[i + 1] - ends[i]) for i in range(len(recs) - 1)]
        hs, ev = hook_stats(run, sids, recs)
        rt = runner_times(run)
        time = {"wall_s": round(wall), "sessions_s": round(sum(e - s for s, e in zip(starts, ends))), "relay_gaps_s": gaps, "relay_gaps_total_s": sum(gaps),
                "hook_total_s": round(hs["ms_total"] / 1000, 1), "hook_share": round(hs["ms_total"] / 1000 / wall, 4),
                "gaps_share": round(sum(gaps) / wall, 4), **rt, "waits_share_of_runner_wall": round(rt["waits_total_s"] / rt["runner_wall_s"], 4)}
        # ---- compactions and crossings
        comp = []
        off = 0
        for w in wins:
            for b in w["tr"]["bounds"]:
                n_before = sum(1 for c in w["tr"]["calls"] if c["pos"] < b["pos"] and not c["side"])
                comp.append({"window": w["k"], "trigger": b["trigger"], "pre": b["pre"], "post": b["post"], "ts": b["ts"],
                             "calls_before": off + n_before, "last_call_window_before": next((c["window"] for c in reversed(G[:off + n_before])), None),
                             "first_call_window_after": G[off + n_before]["window"] if off + n_before < len(G) else None})
            off += len(w["tr"]["calls"])
        ln = [r for r in jl(f"{D}/hook/log/line.jsonl") if r.get("session") in sids]
        cross = []
        for w in wins:
            r = [x for x in ln if x["session"] == w["rec"]["sid"]]
            if r:
                nxt = next((x for x in wins if x["k"] == w["k"] + 1), None)
                cross.append({"window": w["k"], "first_record_window_size": r[0]["window"], "records": len(r), "allowed": sum(1 for x in r if x["allowed"]),
                              "refused": sum(1 for x in r if not x["allowed"]),
                              "first_call_next_window": nxt["tr"]["calls"][0]["window"] if nxt else None})
        win_max = max(c["window"] for c in G)
        above = sum(1 for c in G if c["window"] >= LINE)
        first_above = next((i for i, c in enumerate(G) if c["window"] >= LINE), None)
        # ---- points
        pts = []
        if first_above is not None and first_above + 1 < len(G):
            pts.append({"kind": "matched", "label": f"first call >= {LINE} (call {first_above + 1})", "p": first_above + 1})
        if arm == "compact":
            for i, c in enumerate(comp):
                pts.append({"kind": "handback", "label": f"compaction {i + 1}", "p": c["calls_before"]})
        if arm == "line":
            off = 0
            for w in wins[:-1]:
                off += len(w["tr"]["calls"]); pts.append({"kind": "handback", "label": f"fresh window {w['k'] + 1}", "p": off})
        base = json.load(open(f"{D}/w1/record.json"))["start"]
        rc = [x.split() for x in git(run, "log", "--first-parent", "--reverse", "--format=%H %cI", f"{base}..HEAD").splitlines()]
        # places: commit time
        ptime = {}
        for p, v in acc.items():
            if v["commit_sha"]:
                ptime[p] = T(git(run, "show", "-s", "--format=%cI", v["commit_sha"]).strip())
        # act -> global call index
        a2i = {a["id"]: i for i, c in enumerate(G) for a in c["acts"]}
        refev = [(a2i.get(e.get("tool_use_id")), e["refused"]) for e in ev if e.get("refused")]
        for pt in pts:
            p = pt["p"]; A = G[p:]
            seen_reads = {}; errs_before = set()
            for c in G[:p]:
                for a in c["acts"]:
                    path = a["input"].get("file_path") or a["input"].get("path")
                    if a["tool"] == "Read" and path:
                        seen_reads[os.path.normpath(path)] = "read"
                    elif a["tool"] in MUT and path:
                        seen_reads[os.path.normpath(path)] = "write"
                    if a["err"]:
                        errs_before.add(a["err"])
            rr = []; er = []
            for c in A:
                for a in c["acts"]:
                    path = a["input"].get("file_path") or a["input"].get("path")
                    np_ = os.path.normpath(path) if path else None
                    if a["tool"] == "Read" and np_ and np_ in seen_reads:
                        rr.append((np_, seen_reads[np_]))
                    if a["tool"] == "Read" and np_:
                        seen_reads[np_] = "read"
                    elif a["tool"] in MUT and np_:
                        seen_reads[np_] = "write"
                    if a["err"] and a["err"] in errs_before:
                        er.append(a["err"])
            nA = len(A)
            ref_after = collections.Counter(r for i, r in refev if i is not None and i >= p and r != "line")
            line_ref_after = sum(1 for i, r in refev if i is not None and i >= p and r == "line")
            t_pt = T(G[p]["ts"])
            rw = rework(run, rc, t_pt)
            later_fail = [q for q, v in acc.items() if v["commit"] and v["test_at_commit"] and not v["head_ok"] and ptime[q] <= t_pt]
            pt.update({"calls_after": nA, "ts": G[p]["ts"], "rereads": len(rr), "reread_files": len({x for x, _ in rr}), "rereads_after_own_write": sum(1 for _, s in rr if s == "write"),
                       "errors_repeated": len(er), "errors_repeated_distinct": len(set(er)), "refusals_after": dict(ref_after), "refusals_after_n": sum(ref_after.values()),
                       "line_refusals_after": line_ref_after, "rework": rw, "accepted_later_fail": later_fail,
                       "per100": {k: round(100 * v / nA, 2) if nA else None for k, v in (("rereads", len(rr)), ("errors_repeated", len(er)), ("refusals", sum(ref_after.values())), ("rework_lines", rw["rework_lines"]))}})
        res = {"run": run, "job": run[0], "arm": arm, "n": int(run[-1]), "stop": json.load(open(f"{D}/final.json"))["stop"], "capped": False,
               "windows": len(wins), "calls": len(G), "sidechain_calls": len(side_main) + len(sub_calls),
               "tokens_windows": tok, "tokens_other_sonnet_calls": OV, "tokens": tot, "counted": counted, "fresh": tot["in"] + tot["cw"], "cached": tot["cr"],
               "meter_design": round(meter_design), "meter_api": round(meter_api),
               "haiku": {"in": sum(t["haiku"]["in"] for t in tok), "out": sum(t["haiku"]["out"] for t in tok)},
               "runner_total_reported": sum(t["runner_total"] for t in tok), "runner_output_reported": sum(t["runner_output_stale"] for t in tok),
               "accepted_places": acc, "accepted": n_acc, "accepted_head_only": n_acc_h, "done_exit": recs[-1]["done_exit"],
               "per_unit": {"counted": round(counted / n_acc) if n_acc else None, "meter_design": round(meter_design / n_acc) if n_acc else None,
                            "meter_api": round(meter_api / n_acc) if n_acc else None, "wall_s": round(wall / n_acc) if n_acc else None},
               "per_unit_head_only": {"counted": round(counted / n_acc_h) if n_acc_h else None},
               "time": time, "compactions": comp, "line_crossings": cross, "largest_window": win_max, "calls_at_or_above_line": above,
               "first_call_at_or_above_line": None if first_above is None else first_above + 1, "points": pts, "hook": hs,
               "denials": [len(r.get("denials", [])) for r in recs]}
        json.dump(res, open(f"{OUT}/out/run-{run}.json", "w"), indent=1, sort_keys=True)
        print(run, "calls", len(G), "counted", counted, "acc", n_acc, n_acc_h, "pts", [(p["kind"], p["p"]) for p in pts], flush=True)


if __name__ == "__main__":
    main(sys.argv[1:] or RUNS)
