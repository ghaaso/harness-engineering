"""Piece 1.8's recount (analysis only). Runs in ctree-counts:1, network off; everything read-only except /v/out.
Ids, counts, times and tokens only: no transcript text, code or commands is written.

1. Replays each outcome record of run 2's hook sessions at smaller budgets, with deliver()'s own order and cut rule
   (binding whole first, then one headline each in the logged order, skip-not-stop, room kept for the last line), and
   applies 1.7's "used" rule (a strictly later act of the same window names the item's file) to every item delivered.
2. Per hook event: time, kind, candidates offered, the act's input size (characters), for "which acts are slow".
3. Place-key deliveries: what triggered them and which later act named the file.
4. Assistant text/thinking blocks of every trial session that name a delivered entry id (counts only).
"""
import json
import os
import posixpath
import sys
from collections import Counter, defaultdict

sys.path.insert(0, "/w")
import count17 as C  # 1.7's own helpers (raw_pass, epochs_of, load_hook, route_class, utc)
from counts.reader import read_transcript

STORE = "/Users/eash/ctree-build/trial/store.jsonl"
H2 = "/Users/eash/ctree-build/trial-runs-2"
SPECS = [("r2-h1", f"{H2}/h1/kit", "-Users-eash-ctree-build-trial-runs-2-h1-kit"),
         ("r2-h2", f"{H2}/h2/kit", "-Users-eash-ctree-build-trial-runs-2-h2-kit")]
ALL_T = [t[2] for t in SPECS] + ["-Users-eash-ctree-build-trial-runs-2-n1-kit", "-Users-eash-ctree-build-trial-runs-2-n2-kit",
                                 "-Users-eash-ctree-build-trial-runs-n1-kit", "-Users-eash-ctree-build-trial-runs-n2-kit"]
BUDGETS = [9000, 6000, 4000, 2000, 1000, 500, 250, 0]
DIST = {"place": 0, "neighbour": 1, "beyond": 2}

ENT = {json.loads(l)["id"]: json.loads(l) for l in open(STORE) if l.strip()}


def labels(row):
    return f" [{', '.join(row['labels'])}]" if row.get("labels") else ""


def one(s):
    return " ".join((s or "").split())


def headline_len(row):
    """1 + len(headline line) as deliver() builds it (deliver.py lines 142-147)."""
    if row["what"] == "entry":
        e = ENT[row["id"]]
        where = f" ({row['file']})" if row.get("file") else ""
        line = f"- {e['kind']} {row['id']}: {one(e['claim'])}{labels(row)}{where}"
    else:
        line = f"- code {row['id']}{labels(row)}"
    return 1 + len(line)


def whole_len(row):
    """1 + len(whole block) as deliver() builds it (deliver.py lines 132-139)."""
    e = ENT[row["id"]]
    out = [f"## {e['kind']} {row['id']}: {one(e['claim'])}{labels(row)}"]
    if e["body"].strip():
        out.append(e["body"].strip())
    out += [f"not when: {one(d)}" for d in e["not_when"]]
    return 1 + len("\n".join(out))


def left_line_len(n):
    return 1 + len(f"+ {n} more not shown (place {n}, neighbour {n}, beyond {n}); ask the store by place or id")


def over_line_len(n):
    return 1 + len(f"+ {n} binding entries continue in the next delivery")


def replay(rec, budget):
    """Ids delivered by deliver() at `budget` for this record; (binding ids, headline ids, blocked by overflow)."""
    rows = rec["offered"]
    binding = [r for r in rows if r["form"] in ("whole", "overflow")]
    others = [r for r in rows if r["form"] not in ("whole", "overflow")]   # logged in deliver's own order
    used = len(f"[session tree] {rec['kind']} at {rec['path'] or '-'}")
    tail = left_line_len(len(others)) if others else 0
    reserve = max(over_line_len(len(binding)), tail) if binding else 0
    b_ids, overflow = [], False
    for r in binding:
        L = whole_len(r)
        if used + L + reserve <= budget:
            used += L
        else:
            overflow = True       # goes whole to the next delivery (hook choice 6/7); counted as delivered here
        b_ids.append(r["id"])
    h_ids = []
    if not overflow:
        for r in others:
            L = headline_len(r)
            if used + L + tail <= budget:
                used += L
                h_ids.append(r["id"])
    return b_ids, h_ids, overflow


def main():
    out = {"sessions": {}, "replay": {}, "check_9000": {}, "len_check": Counter()}
    rows_all = defaultdict(list)       # budget -> rows of delivered items with used flag
    for tag, root, folder in SPECS:
        tdir = f"/t/{folder}"
        fn = [f for f in os.listdir(tdir) if f.endswith(".jsonl")][0]
        path, sid = os.path.join(tdir, fn), fn[:-6]
        meta, calls = read_transcript(path, f"{folder}/{fn}", Counter())
        ep = C.epochs_of(calls)
        uses, results, first_ts, last_ts = C.raw_pass(path)
        acts_seq = [(ci, a["id"]) for ci, c in enumerate(calls) for a in c["acts"]]
        pos = {aid: i for i, (ci, aid) in enumerate(acts_seq)}
        callof = {aid: ci for ci, aid in acts_seq}
        flat = [(ci, a) for ci, c in enumerate(calls) for a in c["acts"]]
        lines, outs = C.load_hook(f"/w/in/{tag}/log", sid)

        def tk(s):
            return C.utc(s).timestamp()

        def is_used(f, ai, e):
            if not f:
                return False, None
            full = posixpath.join(root, f)
            for j in range(ai + 1, len(flat)):
                ci, a = flat[j]
                if ep[ci] != e:
                    continue
                if any(k == full or (f.endswith("/") and k.startswith(full)) or (f == "." and k.startswith(root + "/"))
                       for k in a["keys"] if isinstance(k, str)):
                    return True, a["tool"]
            return False, None

        # each outcome record -> its log line (nearest in time, within 50 ms) -> act index
        events = []
        for o in sorted(outs, key=lambda o: tk(o["time"])):
            ln = min(lines, key=lambda l: abs(tk(l["t"]) - tk(o["time"])))
            if abs(tk(ln["t"]) - tk(o["time"])) >= 0.05:
                out["len_check"]["record_without_line"] += 1
                continue
            tid = ln.get("tool_use_id")
            ai, ci = (-1, 0) if tid is None else (pos.get(tid), callof.get(tid))
            if ai is None:
                out["len_check"]["line_without_act"] += 1
                continue
            e = ep[ci] if tid is not None else 0
            events.append((o, ln, ai, e))
        # length reconstruction checked on what was really delivered
        for o, ln, ai, e in events:
            for r in o["offered"]:
                if r["form"] == "headline":
                    out["len_check"]["headline_ok" if headline_len(r) == r["chars"] else "headline_bad"] += 1
                elif r["form"] == "whole":
                    out["len_check"]["whole_ok" if whole_len(r) == r["chars"] else "whole_bad"] += 1
        # the replay
        held_not_replayed = Counter()
        for B in BUDGETS:
            got = set()
            for k, (o, ln, ai, e) in enumerate(events):
                b_ids, h_ids, ovf = replay(o, B)
                byid = {r["id"]: r for r in o["offered"]}
                if B == 9000:
                    real = {r["id"] for r in o["offered"] if r["form"] in ("whole", "headline")}
                    mine = set(b_ids) | set(h_ids)
                    out["check_9000"][f"{tag}#{k}"] = (real == mine)
                for i in b_ids + h_ids:
                    r = byid[i]
                    f = r["file"] if r["file"] else (i.split("#")[0] if "#" in i else None)
                    u, _ = is_used(f, ai, e)
                    binding = i in b_ids
                    item = {"id": i, "what": r["what"], "routes": r["routes"], "binding": binding}
                    rows_all[B].append({"tag": tag, "kind": o["kind"], "binding": binding, "what": r["what"],
                                        "class": C.route_class(item), "tok": (whole_len(r) if binding else headline_len(r)) // 4,
                                        "used": u, "distance": r["distance"]})
                    got.add(i)
                # held items the real run dropped here that this budget never delivered: not re-offered (a bound)
                for i, why in o.get("dropped") or []:
                    if why == "held" and i not in got:
                        held_not_replayed[B] += 1
        # counted cost of the hook's added text: its tokens (chars // 4) times the model calls that read it after
        resid = 0
        for ln in lines:
            if not ln.get("chars"):
                continue
            tid = ln.get("tool_use_id")
            ci = -1 if tid is None else callof.get(tid, len(calls))
            resid += (ln["chars"] // 4) * (len(calls) - 1 - ci)
        out.setdefault("residence", {})[tag] = {"counted_tokens": resid, "session_summed_tokens": sum(c["tokens"] for c in calls),
                                                "model_calls": len(calls)}
        out["sessions"][tag] = {"events": len(events), "held_not_replayed": dict(held_not_replayed),
                                # characters of the binding entries delivered whole, per event that had any
                                "binding_chars_per_event": [sum(r["chars"] for r in o["offered"] if r["form"] == "whole")
                                                            for o, ln, ai, e in events
                                                            if any(r["form"] == "whole" for r in o["offered"])]}

        # 2. per hook event: time and size (numbers only)
        ev = []
        for ln in lines:
            o = min(outs, key=lambda o: abs(tk(o["time"]) - tk(ln["t"]))) if outs else None
            o = o if o and abs(tk(o["time"]) - tk(ln["t"])) < 0.05 else None
            tid = ln.get("tool_use_id")
            u = uses.get(tid) if tid else None
            ti = (u or {}).get("input") or {}
            size = len(ti.get("command") or ti.get("content") or ti.get("new_string") or "") if u else None
            ev.append({"kind": ln["kind"], "ms": round(ln["ms"]), "offered": len(o["offered"]) if o else 0,
                       "places": len(o["places"]) if o else 0, "lookup": o is not None, "input_chars": size,
                       "chars_added": ln.get("chars") or 0})
        out["sessions"][tag]["events_time"] = ev

        # 3. place-key deliveries (binding or place route): trigger and the act that later named the file
        pk = []
        for o, ln, ai, e in events:
            for r in o["offered"]:
                cls = C.route_class({"routes": r["routes"], "binding": r["form"] == "whole"})
                if r["form"] in ("whole", "headline") and cls in ("binding", "place"):
                    f = r["file"]
                    u, tool = is_used(f, ai, e)
                    trig_keys = flat[ai][1]["keys"] if ai >= 0 else []
                    pk.append({"id": r["id"], "class": cls, "trigger": o["kind"], "used": u, "by_tool": tool,
                               "trigger_names_file": bool(f) and posixpath.join(root, f) in trig_keys})
        out["sessions"][tag]["place_key"] = pk

    # 4. assistant text / thinking naming a delivered entry id, every session
    ids = list(ENT)
    for folder in ALL_T:
        tdir = f"/t/{folder}"
        if not os.path.isdir(tdir):
            continue
        fn = [f for f in os.listdir(tdir) if f.endswith(".jsonl")][0]
        n_text = n_name = 0
        named = Counter()
        for line in open(os.path.join(tdir, fn), encoding="utf-8", errors="replace"):
            try:
                o = json.loads(line)
            except ValueError:
                continue
            if o.get("type") != "assistant":
                continue
            for b in (o.get("message") or {}).get("content") or []:
                if isinstance(b, dict) and b.get("type") in ("text", "thinking"):
                    s = b.get("text") or b.get("thinking") or ""
                    n_text += 1
                    hit = [i for i in ids if i in s or i.rsplit("-", 1)[0] in s]
                    if hit:
                        n_name += 1
                        named.update(hit)
        out["sessions"].setdefault(folder, {})["text_blocks"] = {"blocks": n_text, "naming_an_entry": n_name,
                                                                 "entries_named": dict(named)}

    # summaries per budget
    def agg(rows):
        n, t = len(rows), sum(r["tok"] for r in rows)
        u = [r for r in rows if r["used"]]
        tu = sum(r["tok"] for r in u)
        return {"items": n, "used": len(u), "unused_share": round(1 - len(u) / n, 4) if n else None,
                "tok": t, "tok_used": tu, "unused_share_tok": round(1 - tu / t, 4) if t else None}
    for B in BUDGETS:
        rows = rows_all[B]
        nb = [r for r in rows if not r["binding"]]
        out["replay"][B] = {
            "all": agg(rows), "binding": agg([r for r in rows if r["binding"]]), "non_binding": agg(nb),
            "non_binding_by_class": {k: agg([r for r in nb if r["class"] == k]) for k in sorted({r["class"] for r in nb})},
            "non_binding_by_what": {k: agg([r for r in nb if r["what"] == k]) for k in ("entry", "span")},
            "non_binding_by_event": {k: agg([r for r in nb if r["kind"] == k]) for k in sorted({r["kind"] for r in nb})},
            "non_binding_by_distance": {k: agg([r for r in nb if r["distance"] == k]) for k in DIST},
            "non_binding_entry_by_class_distance": {f"{c}/{d}": agg([r for r in nb if r["what"] == "entry" and
                                                                     r["class"] == c and r["distance"] == d])
                                                    for c, d in sorted({(r["class"], r["distance"]) for r in nb
                                                                        if r["what"] == "entry"})},
            "non_binding_span_by_distance": {k: agg([r for r in nb if r["what"] == "span" and r["distance"] == k])
                                             for k in DIST},
        }
    out["len_check"] = dict(out["len_check"])
    os.makedirs("/v/out", exist_ok=True)
    with open("/v/out/replay18.json", "w") as fh:
        json.dump(out, fh, indent=1, sort_keys=True)
    print("ok", out["len_check"], sum(out["check_9000"].values()), "of", len(out["check_9000"]))


if __name__ == "__main__":
    main()
