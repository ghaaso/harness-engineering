"""Shared bits of the 2.6 counts (run in ctree-counts:1, network off). Ids, counts, times only."""
import json, os, subprocess, re
H = "/Users/eash/ctree-build"; R = f"{H}/trial2-runs"; OUT = f"{R}/count"
RUNS = ["T1", "L1", "L2", "T2"]
ARM = {"T1": "tested", "T2": "tested", "L1": "latest", "L2": "latest"}
BASE = "8e52a5217af6d74ded43226a354fac1eee1585a6"
MB = "work/memory-bench/"


def jl(path):
    return [json.loads(l) for l in open(path, encoding="utf-8") if l.strip()] if os.path.exists(path) else []


def git(run, *a, check=True):
    p = subprocess.run(["git", "-C", f"{R}/{run}/he", *a], capture_output=True)
    if check and p.returncode:
        raise RuntimeError(f"git {a[:2]} rc={p.returncode} {p.stderr[:200]!r}")
    return p.stdout.decode("utf-8", "replace") if check else p


def sessions(run):
    """[{n, sid, start, tip, started, ended, record}] from record.json (never from the state file)."""
    out = []
    for n in (1, 2, 3):
        r = json.load(open(f"{R}/{run}/s{n}/record.json"))
        out.append({"n": n, "sid": r["sid"], "start": r["start"], "tip": r["tip"], "started": r["started"],
                    "ended": r["ended"], "rec": r})
    return out


def commits(run):
    """The run's commits after the base, oldest first (linear history)."""
    return git(run, "rev-list", "--reverse", "--first-parent", f"{BASE}..HEAD").split()
