"""Count (4): names used that did not exist (second design, section 6 step 0 (4); D5 point 4, the check of names).

A name is the path of an act that should name something that exists: a Read, Edit, MultiEdit or NotebookEdit path
(a file), a Grep or Glob path (a file or a folder). A Write is not counted (it makes a file). A Bash's first path-like
word is counted apart ("bash"): it may be an argument, not a name. For each such act, at the commit of its place:
  exists    in the map (file, or folder for Grep/Glob)
  made      not in the map, but an earlier act of the job changed it or used it successfully
  missing   under the repository, in neither: the check of names would flag it
  outside   under no repository (not counted: no map)
  nomap     the map could not be had (unknown, never "missing")
Beside the map, the transcript's own side: the act's result said the file or path does not exist (`notfound`). The cross
of the two shows how often the check would flag what really failed, what it would flag wrongly (untracked or generated
files), and what it would miss. The names the check would offer (`nearest`) and whether the next calls used one of them
(`corrected`) are counted too. The count is the rate of `missing` per 100 name acts and per 100 calls; the verdict
("rare") is 0.6's, against the plan's row (4).

Not covered: symbols named in an edit, and entries or rulings cited (the reader keeps no symbol of an edit's text); a
name that exists and is the wrong one; a name in a file that no map holds (a path outside the repository).
"""
from __future__ import annotations

from collections import Counter, defaultdict

from .names_map import FILE_TOOLS, PATH_TOOLS, WEAK_TOOLS, Views, Wiring, placed_job

CORRECT_WITHIN = 5   # calls after a flagged name in which its correction (one of the nearest names) may be used


def group_of(tool):
    if tool in FILE_TOOLS:
        return "file"
    if tool in PATH_TOOLS:
        return "path"
    if tool in WEAK_TOOLS:
        return "bash"
    return None


def status_of(p, group):
    if p.repo is None or p.rel is None:
        return "outside"
    if p.view is None:
        return "nomap"
    if p.view.exists(p.rel) or (group != "file" and p.view.is_dir(p.rel)):
        return "exists"
    if p.made:
        return "made"
    return "missing"


def count_names(jobs: dict, wiring: Wiring, one_commit: bool = False) -> dict:
    views = Views(wiring, one_commit)
    t = defaultdict(Counter)       # group -> counts
    jobs_missing, jobs_notfound, n_calls = set(), set(), 0
    for job, calls in jobs.items():
        n_calls += len(calls)
        acts = [p for p in placed_job(job, calls, views) if group_of(p.tool)]
        for i, p in enumerate(acts):
            g = group_of(p.tool)
            st = status_of(p, g)
            c = t[g]
            c["acts"] += 1
            c[st] += 1
            c["notfound_by_result"] += p.notfound
            c[f"{st}|notfound" if p.notfound else f"{st}|other"] += 1
            if p.notfound:
                jobs_notfound.add(job)
            if st == "missing":
                jobs_missing.add(job)
                near = p.view.nearest(p.rel)
                c["nearest_offered"] += bool(near)
                later = (q for q in acts[i + 1:] if q.n <= p.n + CORRECT_WITHIN and q.file == p.file)
                c["corrected"] += any(q.rel in near and q.ok is not False for q in later)
    out = {"calls_with_acts": n_calls, "jobs": len(jobs), "jobs_with_missing": len(jobs_missing),
           "jobs_with_notfound_result": len(jobs_notfound), "map_errors": dict(views.errors),
           "maps_opened": sum(1 for v in views.cache.values() if v is not None), "groups": {}}
    for g, c in sorted(t.items()):
        d = dict(c)
        known = c["exists"] + c["made"] + c["missing"]      # acts whose name could be checked against a map
        d["checked"] = known
        d["missing_per_100_checked"] = round(100 * c["missing"] / known, 3) if known else None
        d["missing_per_100_calls"] = round(100 * c["missing"] / n_calls, 3) if n_calls else None
        d["notfound_per_100_acts"] = round(100 * c["notfound_by_result"] / c["acts"], 3) if c["acts"] else None
        out["groups"][g] = d
    return out
