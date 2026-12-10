"""Count (5): reach widths; co-use not adjacent in the map's order; repeats across jobs (second design, section 6 step 0
(5); D4 points 2 and 4; D3 point 5).

Places are the files that Read, Edit, MultiEdit and NotebookEdit acts name and the map holds at the act's commit.

(a) Reach widths. For each distinct (repo, commit, file) visited, from the map:
  users   distinct other files with an edge into it of a kind in REACH_KINDS (D4: "for a claim about a name it is the
          name's users, as the map lists them")
  widest  the widest name defined in it: files (other than it) whose refs name it (a name defined in several files
          counts for each; `ambiguous` says how many names are)
  exposed the share of the names defined elsewhere in the map that this file refers to: the share of possible entries
          (one per name) whose reach holds this place, i.e. how many entries an act here would be "within reach" of
Each reported as a number and as a share of the map's other files, against the shares in WIDE_SHARES. A file in a
language the image cannot parse (language null) is "unknown", never zero.

(b) Co-use. Two files named by acts of one transcript file within CO_WINDOW consecutive calls (the same call included)
form a pair (once per job). A pair is adjacent in the map's order when the two files are in one folder or their places
in the sorted path list are at most ORDER_WINDOW apart; it is adjacent by the map's links when, in addition, an edge
joins them (either direction, any stored kind) or a change event touched both (M1's event: a commit that is not a merge).
Headline: pairs NOT adjacent in the order; strict: pairs adjacent by neither the order nor the links.

(c) Repeats. A pair keyed by (repo, path, path). Jobs in order of their first call: an occurrence is repeated when an
earlier job had the pair. Reported over all pairs and over the pairs not adjacent in the order.
"""
from __future__ import annotations

import os
from collections import Counter, defaultdict

from .names_map import FILE_TOOLS, Views, Wiring, dist, placed_job

REACH_KINDS = ("use", "import", "name_unresolved", "test_import", "test_name")
WIDE_SHARES = (0.05, 0.10, 0.25, 0.50)   # of the map's other files; a reach is "wide" at these (0.6 reads the table)
CO_WINDOW = 5            # calls: the unit of "read together"
ORDER_WINDOW = 5         # places apart in the sorted path list that still count as adjacent in the map's order


def _in_clause(kinds):
    return "(" + ",".join("'%s'" % k for k in kinds) + ")"


def widths_of(view, rel):
    """(users, widest name, exposed share) of one file in one map; None when the file is not parsed (unknown)."""
    if view.files.get(rel) is None:
        return None
    users = view.con.execute(
        f"SELECT count(DISTINCT src) FROM edges WHERE dst = ? AND src != ? AND kind IN {_in_clause(REACH_KINDS)}",
        (rel, rel)).fetchone()[0]
    defined, used, by_file, only_in = view.names()
    widest = max((len(used.get(n, set()) - {rel}) for n in by_file.get(rel, ())), default=0)
    elsewhere = len(defined) - only_in.get(rel, 0)         # names defined in some other file than this one
    refd = {n for (n,) in view.con.execute("SELECT DISTINCT name FROM refs WHERE file = ?", (rel,))}
    exposed = sum(1 for n in refd if n in defined and defined[n] - {rel}) / elsewhere if elsewhere else 0.0
    return users, widest, exposed


def adjacent(view, a, b):
    """(in the map's order, by the map's links) for two files of one map; None for a file the map does not hold."""
    if a not in view.files or b not in view.files:
        return None
    order = os.path.dirname(a) == os.path.dirname(b) or abs(view.rank[a] - view.rank[b]) <= ORDER_WINDOW
    linked = view.con.execute(
        "SELECT 1 FROM edges WHERE (src = ? AND dst = ?) OR (src = ? AND dst = ?) LIMIT 1", (a, b, b, a)).fetchone()
    if not linked:
        linked = view.con.execute(
            "SELECT 1 FROM touches x JOIN touches y ON x.sha = y.sha JOIN commits c ON c.sha = x.sha "
            "WHERE x.path = ? AND y.path = ? AND c.n_parents <= 1 LIMIT 1", (a, b)).fetchone()
    return order, bool(linked)


def count_reach(jobs: dict, wiring: Wiring, one_commit: bool = False) -> dict:
    views = Views(wiring, one_commit)
    visited = {}                     # (repo, commit, rel) -> widths or None
    pairs_by_job = {}                # job -> {(repo, a, b): (order, linked) or None}
    job_start = {}
    for job, calls in jobs.items():
        job_start[job] = calls[0].t
        recent = defaultdict(list)   # transcript file -> [(n, repo, rel, view)]
        pairs = {}
        for p in placed_job(job, calls, views):
            if p.tool not in FILE_TOOLS or p.rel is None or p.view is None:
                continue
            key = (p.repo, p.commit, p.rel)
            if key not in visited:
                visited[key] = widths_of(p.view, p.rel) if p.view.exists(p.rel) else "absent"
            if not p.view.exists(p.rel):
                continue
            for n, repo, rel, _ in recent[p.file]:
                if repo == p.repo and rel != p.rel and p.n - n < CO_WINDOW:
                    a, b = sorted((rel, p.rel))
                    pairs.setdefault((p.repo, a, b), adjacent(p.view, a, b))
            recent[p.file] = [x for x in recent[p.file] if p.n - x[0] < CO_WINDOW] + [(p.n, p.repo, p.rel, p.view)]
        pairs_by_job[job] = pairs

    # (a)
    absent = sum(1 for w in visited.values() if w == "absent")
    unknown = sum(1 for w in visited.values() if w is None)
    known = [(k, w) for k, w in visited.items() if isinstance(w, tuple)]
    res = {"jobs": len(jobs), "map_errors": dict(views.errors),
           "maps_opened": sum(1 for v in views.cache.values() if v is not None),
           "places": {"distinct": len(visited), "absent_from_map": absent, "unknown_language": unknown,
                      "known": len(known)}}
    share = lambda w, k: w / max(1, len(views.cache[(k[0], k[1])].files) - 1)
    res["users"] = dist([w[0] for _, w in known])
    res["widest_name"] = dist([w[1] for _, w in known])
    res["users_share"] = dist([share(w[0], k) for k, w in known], WIDE_SHARES)
    res["widest_name_share"] = dist([share(w[1], k) for k, w in known], WIDE_SHARES)
    res["exposed_share"] = dist([w[2] for _, w in known], WIDE_SHARES)
    # (b), (c)
    order_ = sorted(pairs_by_job, key=lambda j: job_start[j])
    seen = set()
    t = Counter()
    distinct = defaultdict(set)      # pair -> jobs
    for job in order_:
        for key, adj in pairs_by_job[job].items():
            cls = "unknown" if adj is None else ("near_order" if adj[0] else ("linked_only" if adj[1] else "far"))
            rep = key in seen
            t["occurrences"] += 1
            t[cls] += 1
            t["repeated"] += rep
            t[f"{cls}|repeated"] += rep
            distinct[key].add(job)
        seen.update(pairs_by_job[job])
    res["co_use"] = dict(t)
    res["co_use"]["distinct_pairs"] = len(distinct)
    res["co_use"]["pairs_in_2plus_jobs"] = sum(1 for js in distinct.values() if len(js) >= 2)
    res["co_use"]["not_adjacent_in_order"] = t["linked_only"] + t["far"]
    res["co_use"]["not_adjacent_in_order_or_links"] = t["far"]
    return res
