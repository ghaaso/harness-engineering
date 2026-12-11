"""3a.6: hook events per run, and those where the session asked the store (field 'asked' set). Counts only."""
import json, os, re, collections
R = "/Users/eash/ctree-build/trial3-runs"
for run in ["A-S1", "A-S2", "A-C1", "A-C2", "A-W1", "A-W2", "B-S1", "B-S2", "B-C1", "B-C2", "B-W1", "B-W2"]:
    d = f"{R}/{run}/hook/log"; n = 0; asked = collections.Counter()
    for f in os.listdir(d):
        if re.fullmatch(r"[0-9a-f-]{36}\.jsonl", f):
            for l in open(f"{d}/{f}"):
                e = json.loads(l); n += 1
                if e.get("asked"):
                    asked[str(e.get("asked"))[:20]] += 1
    out = sum(1 for _ in open(f"{d}/outcome.jsonl")) if os.path.exists(f"{d}/outcome.jsonl") else 0
    print(run, "events", n, "asked", sum(asked.values()), dict(asked.most_common(3)), "outcome_lines", out)
