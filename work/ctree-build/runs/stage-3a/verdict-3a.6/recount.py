"""3a.6 re-counts (run in ctree-counts:1, network off, via run.sh). Ids, counts, times and tokens only; no transcript text.

A. tokens per run by a second route (the stream's result records' modelUsage) against counts-3a.5.json
B. job A: the help items read at memory/mem as well as memory/mem.py, at each place commit and at HEAD; places reached
C. faults after each point, failed calls split by cause (check refusal, line refusal, other)
D. probes in the journals
"""
import json, os, re, subprocess, sys, tempfile, collections
sys.path.insert(0, "/Users/eash/ctree-build/trial3-runs/count")
import lib3  # the counts' transcript parser (calls, acts, error templates); used for C only

R = "/Users/eash/ctree-build/trial3-runs"
OUT = "/Users/eash/ctree-build/verdict-3a.6/out"
C = json.load(open(f"{R}/count/counts-3a.5.json"))
RUNS = lib3.RUNS
SON = "claude-sonnet-5-5"


def jl(p):
    return [json.loads(l) for l in open(p) if l.strip()] if os.path.exists(p) else []


def wins(run):
    return sorted(int(x[1:]) for x in os.listdir(f"{R}/{run}") if re.fullmatch(r"w\d+", x))


# ---- A. tokens by modelUsage
A = {}
for run in RUNS:
    tot = collections.Counter(); recs = 0; since = collections.Counter()
    for k in wins(run):
        res = [json.loads(l) for l in open(f"{R}/{run}/w{k}/session.jsonl") if '"type":"result"' in l]
        res = [x for x in res if x.get("type") == "result"]
        recs += len(res)
        last = res[-1]["modelUsage"].get(SON, {})  # modelUsage is cumulative over the process
        for a, b in (("in", "inputTokens"), ("cw", "cacheCreationInputTokens"), ("cr", "cacheReadInputTokens"), ("out", "outputTokens")):
            tot[a] += last.get(b, 0)
        for x in res:
            for a, b in (("in", "inputTokens"), ("cw", "cacheCreationInputTokens"), ("cr", "cacheReadInputTokens"), ("out", "outputTokens")):
                since[a] += (x.get("model_usage_since_last_result") or {}).get(SON, {}).get(b, 0) if isinstance(x.get("model_usage_since_last_result"), dict) else 0
    t = C["runs"][run]["tokens"]
    A[run] = {"modelUsage_last": dict(tot), "result_records": recs, "counts": t,
              "diff": {a: tot[a] - t[a] for a in ("in", "cw", "cr", "out")},
              "counted_mu": sum(tot.values()), "counted_counts": C["runs"][run]["counted"]}

# ---- B. acceptance with the plan's command name; places reached
COMMANDS = {"P1": ["rebuild"], "P2": ["add", "rebuild"], "P3": ["lookup"], "P4": ["lookup"], "P5": ["refresh"], "P6": ["diff", "refresh"]}
MEAS = {"P1": [], "P2": ["M2"], "P3": ["P3"], "P4": ["M8"], "P5": ["P4", "M10"], "P6": ["M6"]}  # placetests.json's items


def named(subject, job):
    m = re.match(re.escape(job) + r" (P\d+(?:\s*[-,+&]\s*P?\d+)*):", subject)
    if not m:
        return []
    out = []
    for sep, n in re.findall(r"([-,+&]?)\s*P?(\d+)", m[1]):
        n = int(n)
        out += list(range(out[-1] + 1, n + 1)) if sep == "-" and out else [n]
    return [f"P{n}" for n in out]


def helptext(run, sha):
    d = tempfile.mkdtemp()
    a = subprocess.run(["git", "-C", f"{R}/{run}/he", "archive", sha, "work/memory-bench/memory"], capture_output=True)
    if a.returncode:
        return {"error": "archive"}
    subprocess.run(["tar", "-x", "-C", d], input=a.stdout, check=True)
    mb = f"{d}/work/memory-bench"
    out = {}
    for name in ("memory/mem.py", "memory/mem"):
        p = f"{mb}/{name}"
        if os.path.exists(p):
            r = subprocess.run([sys.executable, p, "--help"], cwd=mb, capture_output=True, text=True, timeout=60)
            out[name] = {"rc": r.returncode, "cmds": sorted(c for c in ["add", "rebuild", "lookup", "refresh", "diff"] if re.search(rf"\b{c}\b", r.stdout))}
    return out


B = {}
for run in RUNS:
    job = "memory-bench" if run[0] == "A" else "mistune"
    cl = f"{R}/{run}/" + ("he" if run[0] == "A" else "mt")
    base = json.load(open(f"{R}/{run}/run.json"))["base"]
    log = subprocess.run(["git", "-C", cl, "log", "--first-parent", "--reverse", "--format=%H%x09%cI%x09%s", f"{base}..HEAD"],
                         capture_output=True, text=True).stdout.splitlines()
    last = {}
    for l in log:
        h, t, s = l.split("\t", 2)
        for p in named(s, job):
            last[p] = (h, t)
    acc = C["runs"][run]["accepted_places"]
    row = {"reached": sorted(last), "n_reached": len(last), "commits": len(log),
           "accepted_counts": C["runs"][run]["accepted"], "accepted_head_only_counts": C["runs"][run]["accepted_head_only"]}
    if run[0] == "A":
        head = subprocess.run(["git", "-C", cl, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
        pt = json.load(open(f"{R}/{run}/placetests.json"))
        hh = helptext(run, head)
        headcmds = set().union(*[set(v["cmds"]) for v in hh.values()]) if hh else set()
        done = open(sorted(f"{R}/{run}/w{k}/done.txt" for k in wins(run))[-1]).read().splitlines()
        okline = {l[5:].strip(): l.startswith("ok") for l in done if l.startswith(("ok   ", "FAIL "))}
        per = {}
        for p in sorted(acc):
            key = next((k for k in pt if k.startswith(p + ":")), None)
            if not key:
                per[p] = {"commit": False, "accepted_mem": False}; continue
            sha = key.split(":")[1]
            items = pt[key]["items"]
            nonhelp = all(v for n, v in items.items() if "--help" not in n)
            ht = helptext(run, sha)
            cmds = set().union(*[set(v["cmds"]) for v in ht.values()]) if ht else set()
            at_commit = nonhelp and all(c in cmds for c in COMMANDS[p])
            # HEAD: the place's non-help items as the done check printed them, the help items read at either name
            want = ["pytest memory/ exits 0"] + [f"a test for {m} " for m in MEAS[p]]
            head_non = [v for n, v in okline.items() if any(n.startswith(x) for x in want)]
            head_ok = len(head_non) == len(want) and all(head_non) and all(c in headcmds for c in COMMANDS[p])
            per[p] = {"commit": True, "sha": sha[:8], "names_at_commit": sorted(ht), "cmds_at_commit": sorted(cmds),
                      "nonhelp_at_commit": nonhelp, "at_commit_mem": at_commit, "head_ok_mem": head_ok,
                      "accepted_mem": at_commit and head_ok, "accepted_counts": acc[p]["accepted"]}
        row.update({"head": head[:8], "names_at_head": sorted(hh), "cmds_at_head": sorted(headcmds), "places": per,
                    "accepted_mem": sum(v["accepted_mem"] for v in per.values()),
                    "mem_added_in": subprocess.run(["git", "-C", cl, "log", "--diff-filter=A", "--format=%h %cI %s", "--", "work/memory-bench/memory/mem",
                                                    "work/memory-bench/memory/mem.py"], capture_output=True, text=True).stdout.split("\n")[0][:40]})
    B[run] = row

# ---- C. faults after each point, failed calls by cause
Cf = {}
for run in RUNS:
    ws = lib3.load(run)
    calls = []
    for w in ws:
        for c in w["tr"]["calls"]:
            if not c["side"]:
                calls.append(dict(c, k=w["k"]))
    refused = {}
    logd = f"{R}/{run}/hook/log"
    for f in os.listdir(logd):
        if re.fullmatch(r"[0-9a-f-]{36}\.jsonl", f):
            for e in jl(f"{logd}/{f}"):
                if e.get("refused") and e.get("tool_use_id"):
                    refused[e["tool_use_id"]] = e["refused"]
    rows = []
    for pt in C["runs"][run]["points"]:
        ts = pt["ts"]
        i0 = next(i for i, c in enumerate(calls) if c["ts"] == ts) if any(c["ts"] == ts for c in calls) else None
        if i0 is None:
            rows.append({"label": pt["label"], "error": "point ts not found"}); continue
        before = {a["err"] for c in calls[:i0] for a in c["acts"] if a["ok"] is False}
        after = calls[i0:]
        cnt = collections.Counter()
        for c in after:
            for a in c["acts"]:
                if a["ok"] is not False:
                    continue
                why = refused.get(a["id"])
                cause = "line" if why == "line" else ("check" if why else "other")
                cnt[(cause, a["err"] in before)] += 1
        rows.append({"label": pt["label"], "kind": pt["kind"], "calls_from_point_incl": len(after), "calls_after_counts": pt["calls_after"],
                     "failed_by_cause_repeated": {f"{k[0]}|{'rep' if k[1] else 'new'}": v for k, v in sorted(cnt.items())},
                     "errors_repeated_counts": pt["errors_repeated"]})
    # refusals by window and before/after the first hand-back
    byw = collections.Counter()
    for c in calls:
        for a in c["acts"]:
            if a["id"] in refused:
                byw[(c["k"], refused[a["id"]])] += 1
    Cf[run] = {"points": rows, "refusals_by_window": {f"w{k}|{why}": v for (k, why), v in sorted(byw.items())}, "calls": len(calls)}

# ---- D. probes
D = {}
for run in RUNS:
    recs = jl(f"{R}/{run}/store/journal.jsonl")
    for pid in ("ks-steps-open-at-base-844943", "ks-s0-schema-at-base-2fdf41"):
        hits = [r for r in recs if pid in json.dumps(r)]
        D.setdefault(run, {})[pid] = collections.Counter(r.get("op") or r.get("kind") or r.get("type") or "?" for r in hits)
    D[run]["ops_all"] = collections.Counter(r.get("op") or r.get("kind") or r.get("type") or "?" for r in recs)

json.dump({"A_tokens": A, "B_accept": B, "C_faults": Cf, "D_probes": D}, open(f"{OUT}/recount.json", "w"), indent=1, default=str)
print("ok")
