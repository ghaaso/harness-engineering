"""Runs counts (4), (5) and (6) of piece 0.3b over 0.2's output folder (calls.jsonl, sessions.jsonl).

    python -m counts.names_run <reader-out> <out.json> [--no-maps] [--only names,reach,routing] [--prefix FOLDER] [--max-jobs N] [--max-calls N] [--one-commit]

Writes <out.json> (counts only: numbers and field names, no text of any transcript or repository) and prints it. Counts (4)
and (5) need the maps (ctree/maps: `resolve`, `map_at`; the image, the maps folder and the repositories mounted: see
NOTES-0.3b.md); with --no-maps they are skipped. Count (6) needs only the records.
"""
from __future__ import annotations

import json
import sys
import time

from .names_map import Wiring, load_cwds, load_jobs


def maps_wiring() -> Wiring:
    from maps import UNKNOWN, map_at, resolve

    def locate(path, cwd, ts):
        repo, commit = resolve(path, cwd, ts)
        return None if repo == UNKNOWN else (repo, None if commit == UNKNOWN else commit)

    return Wiring(locate, map_at)


def run(src, only=("names", "reach", "routing"), wiring=None, prefix="", max_jobs=None, max_calls=None, one_commit=False):
    t0 = time.time()
    out = {}
    if wiring is not None and ("names" in only or "reach" in only):
        from .names import count_names
        from .reach import count_reach
        jobs = {j: c for j, c in load_jobs(f"{src}/calls.jsonl", load_cwds(f"{src}/sessions.jsonl")).items()
                if j.startswith(prefix)}
        if max_jobs:
            jobs = dict(sorted(jobs.items())[:max_jobs])
        if max_calls:   # smoke only: the first calls of each job (fewer maps to build)
            jobs = {j: c[:max_calls] for j, c in jobs.items()}
        if "names" in only:
            out["names_4"] = count_names(jobs, wiring, one_commit)
        if "reach" in only:
            out["reach_5"] = count_reach(jobs, wiring, one_commit)
    if "routing" in only:
        from .routing import count_routing
        keep = None
        if prefix or max_jobs:
            keep = lambda r: r["job"].startswith(prefix)   # noqa: E731
        out["routing_6"] = count_routing(f"{src}/calls.jsonl", keep=keep)
    out["seconds"] = round(time.time() - t0, 1)
    return out


def main(argv):
    a = [x for x in argv if not x.startswith("--")]
    opt = {x.split("=")[0]: (x.split("=", 1)[1] if "=" in x else True) for x in argv if x.startswith("--")}
    only = tuple(opt.get("--only", "names,reach,routing").split(","))
    res = run(a[0], only, None if opt.get("--no-maps") else maps_wiring(), opt.get("--prefix", ""),
              int(opt["--max-jobs"]) if "--max-jobs" in opt else None,
              int(opt["--max-calls"]) if "--max-calls" in opt else None, bool(opt.get("--one-commit")))
    with open(a[1], "w") as f:
        json.dump(res, f, indent=1, sort_keys=True)
    print(json.dumps(res, indent=1, sort_keys=True))


if __name__ == "__main__":
    main(sys.argv[1:])
