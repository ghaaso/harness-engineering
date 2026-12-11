# pair count: same resolve logic, but rev-list answered from one cached listing per repository (estimate only)
import os, subprocess, bisect
from collections import Counter, defaultdict
import maps.core as mc
from counts.names_map import load_cwds, load_jobs
cache = {}
orig = mc._git
def fast(git_dir, *args):
    if args[:3] == ("rev-list", "-1", "--all"):
        t = int(args[3].split("=")[1])
        if git_dir not in cache:
            out = orig(git_dir, "log", "--all", "--format=%ct %H")
            rows = sorted((int(l.split()[0]), l.split()[1]) for l in out.splitlines() if l.strip())
            cache[git_dir] = ([r[0] for r in rows], [r[1] for r in rows])
        ts, hs = cache[git_dir]
        i = bisect.bisect_right(ts, t)
        return hs[i-1] if i else ""
    return orig(git_dir, *args)
mc._git = fast
jobs = load_jobs("/reader/calls.jsonl", load_cwds("/reader/sessions.jsonl"))
pairs = defaultdict(set); unk = Counter(); first = defaultdict(set); acts = 0
for j, calls in jobs.items():
    seenroot = set()  # keyed per transcript file (the option pins per file and repo)
    for c in calls:
        for a in c.acts:
            if a.path is None: continue
            acts += 1
            r, cm = mc.resolve(a.path, c.cwd, c.t)
            if r == mc.UNKNOWN: unk["no-repo"] += 1; continue
            if cm == mc.UNKNOWN: unk["no-commit"] += 1; continue
            pairs[r].add(cm)
            if (c.file, r) not in seenroot: seenroot.add((c.file, r)); first[r].add(cm)
import json
json.dump({r: sorted(v) for r, v in first.items()}, open("/out/pairs-onecommit.json", "w"))
print("acts with path", acts, dict(unk))
for r, s in sorted(pairs.items()):
    print(os.path.basename(r), "all-act commits", len(s), "first-act-per-transcript commits", len(first[r]))
