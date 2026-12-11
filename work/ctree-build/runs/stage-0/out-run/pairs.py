import json, sys, os
from collections import Counter, defaultdict
from maps import resolve, UNKNOWN
from counts.names_map import load_cwds, load_jobs
src = "/reader"
jobs = load_jobs(f"{src}/calls.jsonl", load_cwds(f"{src}/sessions.jsonl"))
pairs = defaultdict(set); first = defaultdict(set); unk = Counter(); seen = set()
for j, calls in jobs.items():
    for c in calls:
        for a in c.acts:
            if a.path is None: continue
            k = (a.path, c.cwd, c.t)
            r, cm = resolve(a.path, c.cwd, c.t)
            if r == UNKNOWN: unk["no-repo"] += 1; continue
            if cm == UNKNOWN: unk["no-commit"] += 1; pairs[r].add(None); continue
            pairs[r].add(cm)
for r, s in sorted(pairs.items()):
    print(os.path.basename(r), "commits", len({x for x in s if x}), "nocommit-seen", None in s)
print(dict(unk))
