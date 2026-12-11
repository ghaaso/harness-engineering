"""Phase A of 3a.5: build count/fidelity/items/<n>/ (handover.txt + needs.jsonl) and the key outside it. In ctree-counts:1, network off."""
import random, shutil
from lib3 import *
from counts.reader import command_words

SEED = 20261210
NEXT = 30


def scrub(s, run):
    c = clone(run)
    for a, b in ((c, "<repo>"), (f"{R}/{run}/job", "<job>"), (f"{R}/{run}", "<rundir>"), (R, "<runs>"), (H + "/trial3", "<T3>"), (H, "<home>")):
        s = s.replace(a, b)
    s = re.sub(r"/private/tmp/claude-501/\S*?(?=/|\s|$)", "<tmp>", s)
    s = re.sub(r"-Users-eash-ctree-build-trial3-runs-[A-Za-z0-9_-]*?-(he|mt)\b", "<projdir>", s)
    s = s.replace("/Users/eash", "<home>")
    s = re.sub(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", "<id>", s)
    s = re.sub(r"\b[AB]-[SCW][12]\b", "<run>", s)
    return s


def numbered(sections):
    out, rng, n = [], {}, 0
    for name, text in sections:
        out.append(f"=== {name} ==="); n += 1
        start = n + 1
        for l in text.splitlines():
            n += 1; out.append(f"{n:4d}: {l}")
        rng[name] = [start, n]
        out.append(""); n += 1
    return "\n".join(out) + "\n", rng


def needs_for(run, G, p, kept_calls):
    rel = lambda x: scrub(x, run) if isinstance(x, str) else x
    before_r, before_e = {}, set()
    for c in G[:p]:
        for a in c["acts"]:
            path = a["input"].get("file_path") or a["input"].get("path")
            if a["tool"] == "Read" and path:
                before_r[os.path.normpath(path)] = "read"
            elif a["tool"] in MUT and path:
                before_r[os.path.normpath(path)] = "written"
            if a["err"]:
                before_e.add(a["err"])
    kept_paths = set()
    for c in kept_calls:
        for a in c["acts"]:
            path = a["input"].get("file_path") or a["input"].get("path")
            if path:
                kept_paths.add(os.path.normpath(path))
    needs, excl = [], 0
    for off, c in enumerate(G[p:p + NEXT], 1):
        for a in c["acts"]:
            i = a["input"]; path = i.get("file_path") or i.get("path"); np_ = os.path.normpath(path) if path else None
            if a["tool"] == "Read" and np_ in before_r:
                if np_ in kept_paths:
                    excl += 1
                else:
                    needs.append({"kind": "reread", "file": rel(np_), "range": [i.get("offset"), i.get("limit")] if ("offset" in i or "limit" in i) else None,
                                  "prior": before_r[np_], "call": off})
            if a["tool"] in ("Grep", "Glob"):
                needs.append({"kind": "search", "name": rel(i.get("pattern")), "where": rel(path), "tool": a["tool"], "call": off})
            elif a["tool"] == "Bash" and isinstance(i.get("command"), str):
                cmd = i["command"]; w = command_words(cmd)
                if any(x in ("grep", "rg", "find") for x in w):
                    needs.append({"kind": "search", "name": rel(cmd[:240]), "tool": "Bash", "call": off})
                if re.search(r"ctree\.sh\s+(?!file\b)\w+", cmd):
                    needs.append({"kind": "store", "name": rel(cmd[:240]), "call": off})
            if a["err"]:
                needs.append({"kind": "error", "error": rel(a["err"]), "tool": a["tool"], "repeat_of_before": a["err"] in before_e, "call": off})
    for k, n in enumerate(needs, 1):
        n["need"] = k
    return needs, excl


def main():
    items = []
    for run in RUNS:
        if run[2] == "S":
            continue
        wins = load(run)
        G = []
        for w in wins:
            for c in w["tr"]["calls"]:
                c["k"] = w["k"]
                if not c["side"]:
                    G.append(c)
        if run[2] == "C":
            w = wins[0]; off = 0
            for i, (b, s) in enumerate(zip(w["tr"]["bounds"], w["tr"]["summ"])):
                p = sum(1 for c in G if c["pos"] < b["pos"])
                kept = set(b["kept"])
                kc = [c for c in G[:p] if kept & set(c["uuids"])]
                nd, ex = needs_for(run, G, p, kc)
                items.append({"run": run, "arm": "compact", "idx": i + 1, "p": p, "form": "summary",
                              "sections": [("SUMMARY WRITTEN WHEN THE WINDOW WAS COMPACTED", scrub(s["text"], run))], "needs": nd, "excluded_kept_tail": ex,
                              "pre": b["pre"], "post": b["post"]})
        else:
            off = 0
            for w, nw in zip(wins[:-1], wins[1:]):
                off += len(w["tr"]["calls"])
                tr = nw["tr"]
                first = tr["calls"][0]["pos"]
                pr = [x for x in tr["prompts"] if x["pos"] < first][0]["text"]
                k = pr.find("[session tree] Hand-over")
                task, pack = (pr[:k], pr[k:]) if k >= 0 else (pr, "")
                dv = [d for d in tr["deliv"] if d["pos"] < first and d["event"] == "UserPromptSubmit"]
                secs = [("TASK PROMPT (every window gets it; not part of the hand-over)", scrub(task, run)),
                        ("HAND-OVER PACKET", scrub(pack, run))]
                if dv:
                    secs.append(("HOOK DELIVERY AT THE FIRST PROMPT (the next window also had this)", scrub(dv[0]["text"], run)))
                nd, ex = needs_for(run, G, off, [])
                items.append({"run": run, "arm": "line", "idx": nw["k"] - 1, "p": off, "form": "packet", "sections": secs, "needs": nd, "excluded_kept_tail": 0,
                              "pre": None, "post": None})
    rnd = random.Random(SEED)
    order = list(range(len(items))); rnd.shuffle(order)
    F = f"{OUT}/fidelity"
    if os.path.exists(F):
        shutil.rmtree(F)
    os.makedirs(F + "/items")
    key = []
    for n, j in enumerate(order, 1):
        it = items[j]
        os.makedirs(f"{F}/items/{n}")
        txt, rng = numbered(it["sections"])
        open(f"{F}/items/{n}/handover.txt", "w").write(txt)
        with open(f"{F}/items/{n}/needs.jsonl", "w") as f:
            for nd in it["needs"]:
                f.write(json.dumps({k: v for k, v in nd.items() if v is not None and k != "tool" or k == "tool" and False}, ensure_ascii=False) + "\n")
        key.append({"n": n, "run": it["run"], "arm": it["arm"], "handback": it["idx"], "point_call": it["p"], "form": it["form"], "needs": len(it["needs"]),
                    "excluded_kept_tail": it["excluded_kept_tail"], "section_lines": rng, "lines": txt.count("\n")})
    with open(f"{OUT}/fidelity-key.jsonl", "w") as f:
        for k in key:
            f.write(json.dumps(k) + "\n")
    open(f"{OUT}/fidelity-seed.txt", "w").write(f"random.Random({SEED}).shuffle(list(range({len(items)}))) over items ordered by RUNS (A-C1, A-C2, A-W1, A-W2, B-C1, B-C2, B-W1, B-W2), hand-back 1, 2, ...\nitem n = order[n-1]; order = {order}\n")
    print(len(items), "items", sum(len(i["needs"]) for i in items), "needs")


main()
