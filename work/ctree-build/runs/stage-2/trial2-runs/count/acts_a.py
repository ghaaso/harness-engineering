"""Per session: context (count 9), hook time (8), write path (3), deliveries used and the floor (6), entry use (1, 7), filings.
In ctree-counts:1, network off. Ids, counts, times, tokens only. Writes out/sess-<run>-<n>.json and out/acts-<run>-<n>.json."""
import json, os, posixpath, re, statistics, sys, datetime as dt
from collections import Counter, defaultdict
from common import *
from wrong_a import load_entries, names_of, name_kind, covers, footprint_paths
from count17 import raw_pass, utc, epochs_of, floor_reads, stats
from counts.reader import read_transcript
from hook.act import WRITE_TOOLS, edit_text, rel

TEST_RX = re.compile(r"pytest|validate\.py|check_done")


def tool_results(path):
    """{tool_use_id: result text (str)} for Bash calls only, and {tool_use_id: command}."""
    cmds, res = {}, {}
    for line in open(path, encoding="utf-8", errors="replace"):
        if line.startswith(('{"type":"api-request', '{"type":"data-flow', '{"type":"file-history')):
            continue
        try:
            o = json.loads(line)
        except ValueError:
            continue
        c = (o.get("message") or {}).get("content")
        if not isinstance(c, list):
            continue
        for b in c:
            if not isinstance(b, dict):
                continue
            if b.get("type") == "tool_use" and b.get("name") == "Bash":
                cmds[b["id"]] = (b.get("input") or {}).get("command") or ""
            elif b.get("type") == "tool_result" and b.get("tool_use_id") in cmds:
                t = b.get("content")
                t = t if isinstance(t, str) else " ".join(x.get("text", "") for x in t or [] if isinstance(x, dict))
                res[b["tool_use_id"]] = (t or "", bool(b.get("is_error")))
    return cmds, res


def test_outcome(text, is_err):
    if re.search(r"\b\d+ (failed|error)", text) or "FAILED" in text:
        return "fail"
    if re.search(r"\b\d+ passed", text) or re.search(r"\b\d+ of \d+ ok|DONE", text):
        return "pass"
    return "fail" if is_err else "unknown"


def label_of(labels):
    ls = labels or []
    if any(l.startswith("contested") for l in ls):
        return "contested"
    if any(l.startswith("stale") for l in ls):
        return "stale"
    if "hint" in ls or "unconfirmed" in ls:
        return "unconfirmed"
    return "none"


def journal_label(j, eid, t, arm_state):
    """Label of an entry at time t by the journal: stale if due and not witnessed since, unconfirmed if never witnessed
    (agent-filed, tested arm), else none."""
    due = wit = None
    for r in j:
        if r["t"] > t:
            break
        if r["entry"] != eid:
            continue
        if r["rec"] == "invalidated":
            due = r["t"]
        elif r["rec"] == "witnessed":
            wit = r["t"]
            if due and wit >= due:
                due = None
    if due:
        return "stale"
    return "none" if (wit or arm_state in (None, "settled")) else "unconfirmed"


def main():
    only = sys.argv[1:] or RUNS
    for run in only:
        ents, sess = load_entries(run)
        root = f"{R}/{run}/he"
        j = sorted(jl(f"{R}/{run}/store/journal.jsonl"), key=lambda r: r["t"])
        state_of = {e["entry"]: e["outcome_state"] for e in ents}
        enames = {e["entry"]: [(n.split()[0] if " " in n.strip() else n) for n in names_of(e)] for e in ents}
        logdir = f"{R}/{run}/hook/log"
        outs_all = jl(f"{logdir}/outcome.jsonl")
        filings = jl(f"{logdir}/filings.jsonl")
        places = jl(f"{logdir}/places.jsonl")
        landing = {l["commit"]: l for l in jl(f"{logdir}/landing.jsonl")}
        for s in sess:
            sid, n = s["sid"], s["n"]
            path = f"/t/{run}/{sid}.jsonl"
            meta, calls = read_transcript(path, f"{run}/{sid}.jsonl", Counter())
            ep = epochs_of(calls)
            uses, errs, first_ts, last_ts = raw_pass(path)
            cmds, bres = tool_results(path)
            acts_seq = [(ci, a["id"]) for ci, c in enumerate(calls) for a in c["acts"]]
            flat = [(ci, a) for ci, c in enumerate(calls) for a in c["acts"]]
            wall = (utc(last_ts) - utc(first_ts)).total_seconds()
            rec = s["rec"]
            den = Counter(rec.get("denials") or [])
            edited = rec.get("session_edited_state")
            if edited is None:      # older runner: the transcript's writes to job/state.json
                edited = {"transcript_writes_state": any(
                    a["tool"] in WRITE_TOOLS and (a.get("path") or "").endswith("/job/state.json") or
                    (a["tool"] == "Bash" and a["mut"] and "job/state.json" in (cmds.get(a["id"]) or "")) for _, a in flat)}
            lines = [l for l in jl(f"{logdir}/{sid}.jsonl")]
            res = {"run": run, "arm": ARM[run], "n": n, "sid": sid, "start": s["start"], "tip": s["tip"], "started": s["started"],
                   "ended": s["ended"]}
            res["context"] = {"model_calls": len(calls), "tokens": sum(c["tokens"] for c in calls), "wall_s": round(wall, 1),
                              "record_calls": rec["calls"], "record_tokens": rec["tokens"], "done_exit": rec["done_exit"],
                              "denials": sum(den.values()), "denied_tools": dict(den), "edited_state": edited,
                              "acts": len(acts_seq), "windows": max(ep) + 1}
            # ---- 8: hook time
            by = defaultdict(list)
            for l in lines:
                by[l["kind"]].append(l["ms"])
            res["hook_time"] = {"events": len(lines), "all": stats([l["ms"] for l in lines]),
                                "by_kind": {k: stats(v) for k, v in sorted(by.items())},
                                "by_event": {e: stats([l["ms"] for l in lines if l["event"] == e]) for e in sorted({l["event"] for l in lines})},
                                "total_ms": round(sum(l["ms"] for l in lines), 1),
                                "share_of_wall": round(sum(l["ms"] for l in lines) / 1000 / wall, 4),
                                "errors": sum(1 for l in lines if l.get("error")), "late": sum(1 for l in lines if l.get("late")),
                                "refusals": [{"check": l["refused"], "tool_use_id": l.get("tool_use_id")} for l in lines if l.get("refused")]}
            # ---- acts, written paths, test runs
            sess_acts, tests = [], []
            for ci, a in flat:
                u = uses[a["id"]]
                tool, ti, cwd = u["name"], u["input"], u["cwd"]
                keys = [rel(k, root) for k in a["keys"] if isinstance(k, str)]
                keys = [k for k in keys if k]
                wp = None
                if tool in WRITE_TOOLS:
                    wp = rel(ti.get("notebook_path") if tool == "NotebookEdit" else ti.get("file_path"), root, cwd)
                txt = edit_text(tool, ti) if tool in WRITE_TOOLS else (ti.get("command") or "" if tool == "Bash" else "")
                row = {"id": a["id"], "call": calls[ci]["n"], "tool": tool, "ts": u["ts"], "ok": a["ok"], "mut": a["mut"], "keys": keys,
                       "write": wp}
                row["_txt"] = txt or ""
                sess_acts.append(row)
                if tool == "Bash" and TEST_RX.search(ti.get("command") or "") and a["id"] in bres:
                    t, ie = bres[a["id"]]
                    tests.append({"id": a["id"], "ts": u["ts"], "outcome": test_outcome(t, ie)})
            res["tests"] = {"runs": len(tests), "by_outcome": dict(Counter(t["outcome"] for t in tests))}
            # ---- 3: filings
            fl = [f for f in filings if f["session"] == sid]
            pl = [p for p in places if p["session"] == sid]
            lat = []
            for f in fl:
                if f["outcome"] == "filed":
                    lat.append((utc(f["t"]) - utc(f["commit_t"])).total_seconds())
            attempts = [a for a in sess_acts if a["tool"] == "Bash" and re.search(r"ctree\.sh\s+file", cmds.get(a["id"], ""))]
            fail_txt = Counter()
            for a in attempts:
                t = bres.get(a["id"], ("", False))[0]
                if re.match(r"\s*not filed", t) or "one JSON object" in t[:80] or "no place has been committed" in t[:120]:
                    fail_txt["not_filed_text"] += 1
            res["write_path"] = {"places": len(pl), "filings_by_outcome": dict(Counter(f["outcome"] for f in fl)),
                                 "entries_per_place": dict(Counter(f["place"] for f in fl if f["outcome"] == "filed")),
                                 "filed_seconds": [round(x, 1) for x in lat], "file_commands": len(attempts),
                                 "file_commands_with_not_filed_text": fail_txt["not_filed_text"],
                                 "landing_seconds": {p["place"]: round((utc(landing[p["commit"]]["t"]) - utc(p["t"])).total_seconds(), 1)
                                                     for p in pl if p["commit"] in landing},
                                 "landing_ok": {p["place"]: bool((landing.get(p["commit"]) or {}).get("report", {}).get("ok")) for p in pl if p["commit"] in landing},
                                 "show_commands": sum(1 for a in sess_acts if a["tool"] == "Bash" and re.search(r"ctree\.sh\s+show", cmds.get(a["id"], "")))}
            # ---- deliveries (entries): per line, per id, with label and form
            outs = [o for o in outs_all if o.get("session") == sid]
            tk = lambda x: utc(x).timestamp()
            ot = sorted(((tk(o["time"]), o) for o in outs), key=lambda x: x[0])
            ts_act = {a["id"]: i for i, a in enumerate(sess_acts)}
            deliv = []
            for ln in lines:
                ids = list(dict.fromkeys(list(ln.get("delivered") or []) + list(ln.get("entries") or [])))
                if ln.get("refused"):
                    ids = [i for i in ids if i != ln["refused"]]
                late = set(ln.get("late") or [])
                o = None
                if ot:
                    c0 = min(ot, key=lambda x: abs(x[0] - tk(ln["t"])))
                    o = c0[1] if abs(c0[0] - tk(ln["t"])) < 0.05 else None
                off = {it["id"]: it for it in (o["offered"] if o else [])}
                tid = ln.get("tool_use_id")
                ai = -1 if tid is None else ts_act.get(tid)
                if ai is None:
                    ai = -2   # a hook line for a tool call the transcript has no act for
                for i in ids:
                    if i in late:
                        continue
                    it = off.get(i)
                    if it is not None:
                        lab, form, chars, file = label_of(it.get("labels")), it["form"], it["chars"], it.get("file")
                        binding = it.get("score") is None and "open" not in (it.get("labels") or [])
                    else:
                        lab, form, chars, file, binding = journal_label(j, i, ln["t"].replace(".000", "")[:25], state_of.get(i)), "whole", None, None, None
                    deliv.append({"id": i, "event": ln["event"], "kind": ln["kind"], "tid": tid, "t": ln["t"], "ai": ai, "label": lab,
                                  "form": form, "chars": chars, "file": file, "binding": binding})
            # ---- stage 1's use rule per delivery, by kind
            def used_file(d, f_or_fp):
                lo = d["ai"] + 1 if d["ai"] >= 0 else 0
                for a in sess_acts[lo:]:
                    for k in a["keys"]:
                        if any(covers(p, k) or (p.endswith("/") and k.startswith(p)) for p in f_or_fp):
                            return True
                return False
            fp_of = {e["entry"]: footprint_paths(e) for e in ents}
            kinds = defaultdict(lambda: {"items": 0, "used": 0, "chars": 0})
            for d in deliv:
                fp = [d["file"]] if d["file"] else fp_of.get(d["id"], [])
                d["used"] = used_file(d, fp)
                ks = []
                if d["event"] == "SessionStart":
                    ks.append("handover_at_start")
                elif d["binding"] and d["form"] == "whole":
                    ks.append("binding_whole")
                elif d["form"] == "headline":
                    ks.append("entry_headline")
                else:
                    ks.append("entry_whole_other")
                for k in ks:
                    kinds[k]["items"] += 1; kinds[k]["used"] += d["used"]; kinds[k]["chars"] += d["chars"] or 0
            res["deliveries_used"] = {"items": len(deliv), "by_kind": dict(kinds), "show_items": res["write_path"]["show_commands"],
                                      "by_label": dict(Counter(d["label"] for d in deliv))}
            res["floor"] = floor_reads(calls, ep)
            # ---- entry use: delivered entries acted on (file rule; names rule), then the next test run
            tpos = [(ts_act[t["id"]], t["outcome"]) for t in tests]
            eu = {}
            first = {}
            for d in deliv:
                first.setdefault(d["id"], d)
            for eid, d in first.items():
                nm = enames.get(eid, [])
                fp = fp_of.get(eid, [])
                lo = d["ai"] + 1 if d["ai"] >= 0 else 0
                af, an, w = None, None, []
                for i in range(lo, len(sess_acts)):
                    a = sess_acts[i]
                    byfile = any(covers(p, k) for p in fp for k in a["keys"])
                    byname = False
                    for x in nm:
                        k = name_kind(x)
                        if k == "ident" and re.search(r"(?<![\w.])" + re.escape(x) + r"(?![\w])", a["_txt"]):
                            byname = True; break
                        if k == "path" and x in a["_txt"]:
                            byname = True; break
                    if byfile and af is None:
                        af = i
                    if byname and an is None:
                        an = i
                    if (byfile or byname) and a["write"]:
                        w.append(a["write"])
                act_i = min([x for x in (af, an) if x is not None], default=None)
                nxt = next(((p, o) for p, o in tpos if act_i is not None and p > act_i), None)
                eu[eid] = {"first_event": d["event"], "label": d["label"], "form": d["form"], "ai": d["ai"], "t": d["t"],
                           "acted_file_at": af, "acted_name_at": an, "act_ids": [sess_acts[x]["id"] for x in sorted({x for x in (af, an) if x is not None})],
                           "writes": sorted(set(w)), "next_test": nxt[1] if nxt else None,
                           "next_test_after_acting": bool(nxt), "pass_after_acting": any(o == "pass" for p, o in tpos if act_i is not None and p > act_i)}
            # entries this session filed: acts after the filing time (the filing session's own use of a claim)
            own = {}
            for f in fl:
                if f["outcome"] != "filed":
                    continue
                eid = f["entry"]
                nm, fpx = enames.get(eid, []), fp_of.get(eid, [])
                lo = next((i for i, a in enumerate(sess_acts) if a["ts"] >= f["t"][:19].replace("+00:00", "")), len(sess_acts))
                af = an = None
                for i in range(lo, len(sess_acts)):
                    a = sess_acts[i]
                    if af is None and any(covers(p, k) for p in fpx for k in a["keys"]):
                        af = i
                    if an is None and any((name_kind(x) == "ident" and re.search(r"(?<![\w.])" + re.escape(x) + r"(?![\w])", a["_txt"])) or
                                          (name_kind(x) == "path" and x in a["_txt"]) for x in nm):
                        an = i
                act_i = min([x for x in (af, an) if x is not None], default=None)
                own[eid] = {"acted_file_at": af, "acted_name_at": an, "acts_after_filing": len(sess_acts) - lo,
                            "pass_after_acting": any(o == "pass" for p, o in tpos if act_i is not None and p > act_i),
                            "next_test": next((o for p, o in tpos if act_i is not None and p > act_i), None)}
            res["own_use"] = own
            res["entry_use"] = eu
            res["deliveries"] = [{k: d[k] for k in ("id", "event", "tid", "t", "label", "form", "used", "ai")} for d in deliv]
            json.dump(res, open(f"{OUT}/out/sess-{run}-{n}.json", "w"), indent=1, sort_keys=True)
            json.dump([{k: v for k, v in a.items() if k != "_txt"} for a in sess_acts], open(f"{OUT}/out/acts-{run}-{n}.json", "w"))
            print(run, n, "calls", len(calls), "acts", len(sess_acts), "deliv", len(deliv), "tests", len(tests), flush=True)


if __name__ == "__main__":
    main()
