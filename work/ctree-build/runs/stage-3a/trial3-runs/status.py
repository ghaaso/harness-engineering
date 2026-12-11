import os, sys, re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
for r in sorted(x for x in os.listdir(ROOT) if re.fullmatch(r"[AB]-[SCW][12]", x)):
    D = ROOT + "/" + r; ws = sorted(x for x in os.listdir(D) if re.fullmatch(r"w\d+", x)) if os.path.isdir(D) else []
    if not ws: continue
    w = ws[-1]; sid = open(D + "/" + w + "/sid").read().strip() if os.path.exists(D + "/" + w + "/sid") else ""
    u, _ = usage(D + "/" + w + "/session.jsonl", "%s/%s/subagents/*.jsonl" % (transcript_dir(D, r[0]), sid))
    fl = [f for f in ("FINISHED", "API-ERROR") if os.path.exists(D + "/" + f)]
    nc = sum(1 for l in open(D + "/" + w + "/session.jsonl") if "compact_boundary" in l) if os.path.exists(D + "/" + w + "/session.jsonl") else 0
    commits = git(D + "/" + JOBS[r[0]]["clone"], "log", "--oneline", "%s..HEAD" % JOBS[r[0]]["base"]).count("\n") + (1 if git(D + "/" + JOBS[r[0]]["clone"], "log", "--oneline", "-1", "%s..HEAD" % JOBS[r[0]]["base"]) else 0)
    print(r, w, "calls", u["calls"], "tokens %.2fM" % (u["total"] / 1e6), "compactions", nc, "commits", commits, fl)
