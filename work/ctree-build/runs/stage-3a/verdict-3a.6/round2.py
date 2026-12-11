"""3a.6 round 2 (ctree-counts:1, network off). Ids, classes, counts only.

E. failed calls after each point split: check refusal / line refusal / platform denial / tool failure (repeated or new)
F. the probe ks-steps-open-at-base: witnessed by use at a commit at or after the run's first tick of 4a
G. one set-point step per run on the trial's journal and outcome log (unfrozen, into a temporary folder)
H. the fidelity re-read sample, seed recorded
I. token ratios under the readings and weights; exact split counts
"""
import json, os, re, subprocess, sys, tempfile, random, itertools, collections
sys.path.insert(0, "/Users/eash/ctree-build/trial3-runs/count")
import lib3
from store import setpoints
from store.journal import JournalStore

R = "/Users/eash/ctree-build/trial3-runs"; OUT = "/Users/eash/ctree-build/verdict-3a.6/out"
C = json.load(open(f"{R}/count/counts-3a.5.json"))
RC = json.load(open(f"{OUT}/recount.json"))
RUNS = lib3.RUNS
PLATFORM = re.compile(r"changes directory before running a version-control|contains multiple operations|requires approval|"
                      r"expansion obfuscation|Contains brace|command substitution|was blocked|permission|not allowed|denied", re.I)


def jl(p):
    return [json.loads(l) for l in open(p) if l.strip()] if os.path.exists(p) else []


# ---- E
E = {}
for run in RUNS:
    calls = [dict(c, k=w["k"]) for w in lib3.load(run) for c in w["tr"]["calls"] if not c["side"]]
    refused = {}
    for f in os.listdir(f"{R}/{run}/hook/log"):
        if re.fullmatch(r"[0-9a-f-]{36}\.jsonl", f):
            for e in jl(f"{R}/{run}/hook/log/{f}"):
                if e.get("refused") and e.get("tool_use_id"):
                    refused[e["tool_use_id"]] = e["refused"]
    rows = []
    for pt in C["runs"][run]["points"]:
        i0 = next((i for i, c in enumerate(calls) if c["ts"] == pt["ts"]), None)
        before = {a["err"] for c in calls[:i0] for a in c["acts"] if a["ok"] is False}
        cnt = collections.Counter()
        for c in calls[i0:]:
            for a in c["acts"]:
                if a["ok"] is not False:
                    continue
                why = refused.get(a["id"])
                cause = "line" if why == "line" else "check" if why else "platform" if PLATFORM.search(a["err"] or "") else "tool"
                cnt[f"{cause}|{'rep' if a['err'] in before else 'new'}"] += 1
        rows.append({"label": pt["label"], "kind": pt["kind"], "calls": pt["calls_after"], "by": dict(sorted(cnt.items()))})
    E[run] = rows

# ---- F
F = {}
for run in RUNS[:6]:
    cl = f"{R}/{run}/he"
    tick = subprocess.run(["git", "-C", cl, "log", "--reverse", "--format=%H", "-G", r"^- \[x\] 4a", "--", "work/memory-bench/STATE.md"],
                          capture_output=True, text=True).stdout.split()
    tick = tick[0] if tick else None
    ws = [r for r in jl(f"{R}/{run}/store/journal.jsonl") if r.get("entry") == "ks-steps-open-at-base-844943"]
    after = 0; uses = 0; inval = sum(1 for r in ws if r.get("rec") in ("invalidated", "due", "stale", "against"))
    for r in ws:
        if r.get("rec") == "witnessed" and r.get("by") == "use":
            uses += 1
            if tick and subprocess.run(["git", "-C", cl, "merge-base", "--is-ancestor", tick, r["ref"]]).returncode == 0:
                after += 1
    F[run] = {"tick_commit": tick[:8] if tick else None, "use_witnesses": uses, "use_witnesses_at_or_after_tick": after,
              "invalidating_records": inval, "records": collections.Counter(r.get("rec") for r in ws)}

# ---- G
G = {}
for run in RUNS:
    d = tempfile.mkdtemp()
    s = setpoints.step(JournalStore.load(f"{R}/{run}/store/journal.jsonl"), d, f"{R}/{run}/hook/log", freeze=False)
    G[run] = {k: {x: r.get(x) for x in ("from", "to", "low", "high", "why")} for k, r in s["rows"].items() if "low" in r}

# ---- H
SEED = 3606
flagged = {(4, n) for n in (8, 9, 10, 11, 15, 16, 17)} | {(2, 13), (2, 15), (5, 5), (6, 5), (8, 5), (7, 1)}
allneeds = sorted((a["n"], a["need"]) for a in C["fidelity_answers"])
rest = [x for x in allneeds if x not in flagged]
k = round(0.2 * len(rest))
H = {"seed": SEED, "rule": "random.Random(3606).sample(sorted (item, need) pairs not flagged, round(0.2 * len))",
     "flagged": sorted(flagged), "rest": len(rest), "sample": sorted(random.Random(SEED).sample(rest, k))}

# ---- I
acc_mem = {r: RC["B_accept"][r].get("accepted_mem", RC["B_accept"][r]["accepted_counts"]) for r in RUNS}
reached = {r: RC["B_accept"][r]["n_reached"] for r in RUNS}
I = {"runs": {}}
for r in RUNS:
    t = C["runs"][r]["tokens"]
    I["runs"][r] = {"counted": t["in"] + t["cw"] + t["cr"] + t["out"],
                    "design": t["in"] + t["cw"] + 0.01 * t["cr"] + t["out"],
                    "design_out5": t["in"] + t["cw"] + 0.01 * t["cr"] + 5 * t["out"],
                    "api": t["in"] + 1.25 * t["cw"] + 0.1 * t["cr"] + 5 * t["out"],
                    "acc": C["runs"][r]["accepted"], "acc_head": C["runs"][r]["accepted_head_only"], "acc_mem": acc_mem[r],
                    "reached": reached[r], "wall": C["runs"][r]["time"]["wall_s"]}
ARM = {"S": "stock", "C": "compact", "W": "line"}
agg = {}
for job in ("A", "B", "both"):
    for arm in "SCW":
        rs = [r for r in RUNS if (job == "both" or r[0] == job) and r[2] == arm]
        row = {}
        for m in ("counted", "design", "design_out5", "api", "wall"):
            s = sum(I["runs"][r][m] for r in rs)
            row[m] = s
            for u in ("acc", "acc_head", "acc_mem", "reached"):
                n = sum(I["runs"][r][u] for r in rs)
                row[f"{m}/{u}"] = round(s / n) if n else None
        for u in ("acc", "acc_head", "acc_mem", "reached"):
            row[u] = sum(I["runs"][r][u] for r in rs)
        agg[f"{job}-{ARM[arm]}"] = row
I["agg"] = agg


def split(a, b):
    """a, b: per-run values (lower is better). Exact: of the C(4,2) ways to pick 2 of the 4 as 'line', how many give a
    line sum at least as high as observed (line worse), and the same for at least as low."""
    allv = a + b; obs = sum(a); n = 0; hi = lo = 0
    for idx in itertools.combinations(range(len(allv)), len(a)):
        s = sum(allv[i] for i in idx); n += 1
        hi += s >= obs - 1e-9; lo += s <= obs + 1e-9
    return {"line_sum_rank_hi": f"{hi} of {n}", "line_sum_rank_lo": f"{lo} of {n}"}


I["splits"] = {}
for job in ("A", "B"):
    for m in ("counted", "design", "design_out5", "api"):
        for u in ("acc", "acc_mem", "reached"):
            line = [I["runs"][f"{job}-W{i}"][m] / I["runs"][f"{job}-W{i}"][u] if I["runs"][f"{job}-W{i}"][u] else float("inf") for i in (1, 2)]
            comp = [I["runs"][f"{job}-C{i}"][m] / I["runs"][f"{job}-C{i}"][u] if I["runs"][f"{job}-C{i}"][u] else float("inf") for i in (1, 2)]
            fin = all(x != float("inf") for x in line + comp)
            I["splits"][f"{job}|{m}|{u}"] = {"line": [round(x) if x != float("inf") else None for x in line],
                                            "compact": [round(x) if x != float("inf") else None for x in comp],
                                            "pairs_line_higher": sum(l > c for l, c in zip(line, comp)),
                                            **(split(line, comp) if fin else {})}

json.dump({"E_failed_by_cause": E, "F_probe": F, "G_setpoints": G, "H_sample": H, "I_tokens": I}, open(f"{OUT}/round2.json", "w"), indent=1, default=str)
print("ok")
