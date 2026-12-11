"""Shared loader for the 3a.5 counts (run in ctree-counts:1, network off). Ids, counts, times only; hand-over text only reaches fidelity.py."""
import json, os, re, subprocess
from counts.reader import error_template
H = "/Users/eash/ctree-build"; R = f"{H}/trial3-runs"; OUT = f"{R}/count"
RUNS = ["A-S1", "A-S2", "A-C1", "A-C2", "A-W1", "A-W2", "B-S1", "B-S2", "B-C1", "B-C2", "B-W1", "B-W2"]
ARM = {"S": "stock", "C": "compact", "W": "line"}
LINE = 133532
MUT = {"Edit", "Write", "NotebookEdit", "MultiEdit"}


def jl(p):
    return [json.loads(l) for l in open(p, encoding="utf-8") if l.strip()] if os.path.exists(p) else []


def clone(run):
    return f"{R}/{run}/" + ("he" if run[0] == "A" else "mt")


def text_of(c):
    if isinstance(c, str):
        return c
    if isinstance(c, list):
        return "\n".join(b.get("text", "") for b in c if isinstance(b, dict) and isinstance(b.get("text"), str))
    return ""


def parse(path):
    """One transcript -> calls (one per message id, file order), boundaries, summaries, hook deliveries."""
    msgs, order, results = {}, [], {}
    bounds, summ, deliv, prompts = [], [], [], []
    for pos, line in enumerate(open(path, encoding="utf-8", errors="replace")):
        if line.startswith(('{"type":"api-request', '{"type":"data-flow', '{"type":"file-history')):
            continue
        try:
            o = json.loads(line)
        except ValueError:
            continue
        t = o.get("type")
        if t == "assistant":
            m = o.get("message") or {}
            mid = m.get("id")
            if m.get("model") == "<synthetic>" or not mid or not isinstance(m.get("usage"), dict):
                continue
            if mid not in msgs:
                msgs[mid] = {"pos": pos, "ts": o.get("timestamp"), "side": bool(o.get("isSidechain")), "u": {}, "blocks": [], "uuid": []}
                order.append(mid)
            e = msgs[mid]
            for k in ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"):
                e["u"][k] = max(e["u"].get(k, 0), m["usage"].get(k) or 0)
            e["blocks"].extend(b for b in (m.get("content") or []) if isinstance(b, dict))
            e["uuid"].append(o.get("uuid"))
        elif t == "user":
            c = (o.get("message") or {}).get("content")
            if o.get("isCompactSummary"):
                summ.append({"pos": pos, "ts": o.get("timestamp"), "text": text_of(c)})
                continue
            tr = [b for b in c if isinstance(b, dict) and b.get("type") == "tool_result"] if isinstance(c, list) else []
            for b in tr:
                results[b.get("tool_use_id")] = b
            if not tr and not o.get("isMeta"):
                prompts.append({"pos": pos, "ts": o.get("timestamp"), "text": text_of(c)})
        elif t == "system" and o.get("subtype") == "compact_boundary":
            cm = o.get("compactMetadata") or {}
            bounds.append({"pos": pos, "ts": o.get("timestamp"), "trigger": cm.get("trigger"), "pre": cm.get("preTokens"),
                           "post": cm.get("postTokens"), "kept": (cm.get("preservedMessages") or {}).get("allUuids") or []})
        elif t == "attachment" and (o.get("attachment") or {}).get("type") == "hook_additional_context":
            deliv.append({"pos": pos, "ts": o.get("timestamp"), "event": o["attachment"].get("hookEvent"),
                          "text": "\n".join(x for x in (o["attachment"].get("content") or []) if isinstance(x, str))})
    calls = []
    for mid in order:
        e = msgs[mid]
        acts = []
        for b in e["blocks"]:
            if b.get("type") != "tool_use":
                continue
            inp = b.get("input") if isinstance(b.get("input"), dict) else {}
            r = results.get(b.get("id"))
            txt = text_of(r.get("content")) if r else ""
            bad = bool(r) and (r.get("is_error") is True or (b.get("name") == "Bash" and txt.startswith("Exit code")))
            acts.append({"id": b.get("id"), "tool": b.get("name"), "input": inp, "ok": None if r is None else not bad,
                         "err": error_template(txt[:2000]) if bad else None, "res_chars": len(txt)})
        u = e["u"]; i_, cw, cr = u.get("input_tokens", 0), u.get("cache_creation_input_tokens", 0), u.get("cache_read_input_tokens", 0)
        calls.append({"msg": mid, "pos": e["pos"], "ts": e["ts"], "side": e["side"], "in": i_, "cw": cw, "cr": cr, "window": i_ + cw + cr,
                      "acts": acts, "uuids": e["uuid"]})
    return {"calls": calls, "bounds": bounds, "summ": summ, "deliv": deliv, "prompts": prompts}


def load(run):
    D = f"{R}/{run}"
    ks = sorted(int(x[1:]) for x in os.listdir(D) if re.fullmatch(r"w\d+", x))
    wins = []
    for k in ks:
        rec = json.load(open(f"{D}/w{k}/record.json"))
        tr = parse(f"/t/{run}/{rec['sid']}.jsonl")
        sub = []
        sd = f"/t/{run}/{rec['sid']}/subagents"
        if os.path.isdir(sd):
            sub = [parse(f"{sd}/{f}") for f in sorted(os.listdir(sd)) if f.endswith(".jsonl")]
        results = [x for x in (json.loads(l) for l in open(f"{D}/w{k}/session.jsonl") if '"type":"result"' in l) if x.get("type") == "result"]
        wins.append({"k": k, "rec": rec, "tr": tr, "sub": sub, "results": results,
                     "prompt": open(f"{D}/w{k}/prompt.txt").read() if os.path.exists(f"{D}/w{k}/prompt.txt") else ""})
    return wins


def git(run, *a):
    p = subprocess.run(["git", "-C", clone(run), *a], capture_output=True)
    return p.stdout.decode("utf-8", "replace")
