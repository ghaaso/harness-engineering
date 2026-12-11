import os, bisect, json
from collections import Counter, defaultdict
import maps.core as mc
from counts.names_map import load_cwds, load_jobs
cache = {}; orig = mc._git
def fast(git_dir, *args):
    if args[:3] == ("rev-list", "-1", "--all"):
        t = int(args[3].split("=")[1])
        if git_dir not in cache:
            out = orig(git_dir, "log", "--all", "--format=%ct %H")
            rows = sorted((int(l.split()[0]), l.split()[1]) for l in out.splitlines() if l.strip())
            cache[git_dir] = ([r[0] for r in rows], [r[1] for r in rows])
        ts, hs = cache[git_dir]; i = bisect.bisect_right(ts, t)
        return hs[i-1] if i else ""
    return orig(git_dir, *args)
mc._git = fast
def store(root):
    r = mc.BUILD_FROM.get(root, root)
    return mc._repo_name(mc._common_dir(r))
jobs = load_jobs("/reader/calls.jsonl", load_cwds("/reader/sessions.jsonl"))
fol = defaultdict(Counter); pairs = defaultdict(set); fpairs = defaultdict(set); fcalls = Counter()
for j, calls in jobs.items():
    f = j.split("/")[0]; fcalls[f] += len(calls)
    for c in calls:
        for a in c.acts:
            if a.path is None: continue
            r, cm = mc.resolve(a.path, c.cwd, c.t)
            if r == mc.UNKNOWN or cm == mc.UNKNOWN: continue
            s = store(r); fol[f][s] += 1; pairs[s].add(cm); fpairs[f].add((s, cm))
out = {"folders": {f: {"dominant": (c.most_common(1)[0][0] if c else None), "stores": dict(c), "calls": fcalls[f], "pairs": len(fpairs[f])} for f, c in ((f, fol[f]) for f in fcalls)},
       "pairs_per_store": {s: len(v) for s, v in pairs.items()}}
json.dump(out, open("/o/plan.json", "w"), indent=1)
print({s: len(v) for s, v in pairs.items()}, "folders", len(fcalls))
