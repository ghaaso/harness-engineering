"""python -m counts run <transcript root> <out dir>   read every *.jsonl under the root, write records and counts
python -m counts recount <out dir>                  rebuild counts.json from calls.jsonl and sessions.jsonl
Prints totals only."""
import json
import os
import sys
import time
from collections import Counter

from counts.counts import Tally
from counts.reader import read_transcript


def find(root):
    for d, _dirs, files in os.walk(root):
        for f in sorted(files):
            if f.endswith(".jsonl"):
                yield os.path.join(d, f)


def run(root, out):
    t0 = time.time()
    os.makedirs(out, exist_ok=True)
    fail, tally, nrec, nfiles = Counter(), Tally(), 0, 0
    with open(os.path.join(out, "calls.jsonl"), "w") as cf, open(os.path.join(out, "sessions.jsonl"), "w") as sf:
        for p in find(root):
            nfiles += 1
            rel = os.path.relpath(p, root)
            try:
                meta, calls = read_transcript(p, rel, fail)
            except OSError:
                fail["unreadable-file"] += 1
                continue
            sf.write(json.dumps(meta, separators=(",", ":")) + "\n")
            for c in calls:
                cf.write(json.dumps(c, separators=(",", ":")) + "\n")
            nrec += len(calls)
            tally.add(meta, calls)
    res = tally.result()
    json.dump(res, open(os.path.join(out, "counts.json"), "w"), indent=1)
    print(json.dumps({"files_read": nfiles, "files_with_calls": res["files"], "calls": nrec, "records": nrec,
                      "parse_failures": dict(fail), "seconds": round(time.time() - t0, 1)}))


def recount(out):
    tally = Tally()
    cur, buf = None, []
    metas = {}
    for line in open(os.path.join(out, "sessions.jsonl")):
        m = json.loads(line)
        metas[m["file"]] = m
    for line in open(os.path.join(out, "calls.jsonl")):
        c = json.loads(line)
        if c["file"] != cur and buf:
            tally.add(metas[cur], buf)
            buf = []
        cur = c["file"]
        buf.append(c)
    if buf:
        tally.add(metas[cur], buf)
    json.dump(tally.result(), open(os.path.join(out, "counts.json"), "w"), indent=1)


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "run":
        run(sys.argv[2], sys.argv[3])
    elif len(sys.argv) == 3 and sys.argv[1] == "recount":
        recount(sys.argv[2])
    else:
        sys.exit(__doc__)
