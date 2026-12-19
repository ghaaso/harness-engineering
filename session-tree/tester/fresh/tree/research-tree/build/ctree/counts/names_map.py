"""Shared by counts (4) and (5) of piece 0.3b: the slim per-call records of a job, the placement of an act in a repository
and a commit, and one map (an mb-STORES file) as a view. No count is computed here.

How a map is reached is the only thing that touches piece 0.3a (`ctree/maps/`): a `Wiring` holds two callables,
    locate(path, cwd, ts) -> (repo_root, commit) or None     # None: the path is under no repository
    map_at(repo_root, commit) -> path of an mb-STORES file, or None; may raise (a file the image cannot parse raises
                                 GrammarUnavailable): the act is then "nomap" (unknown), never counted as a name that is missing
Everything else is plain data, so tests give a Wiring over small hand-made stores.
"""
from __future__ import annotations

import bisect
import difflib
import json
import os
import re
from collections import Counter, defaultdict, namedtuple

import importlib.util
import sys
import types

import filefind

# filefind.stores' __init__ imports its vector store, which needs numpy; the image has none and nothing here needs a
# vector. So the package is entered without its __init__, as ctree/maps (0.3a) does it; the guard makes either order work.
if "filefind.stores" not in sys.modules and importlib.util.find_spec("numpy") is None:
    _stores = types.ModuleType("filefind.stores")
    _stores.__path__ = [os.path.join(os.path.dirname(filefind.__file__), "stores")]
    sys.modules["filefind.stores"] = _stores
from filefind.stores.build import open_store  # noqa: E402

FILE_TOOLS = ("Read", "Edit", "MultiEdit", "NotebookEdit")   # the path must name an existing file
PATH_TOOLS = ("Grep", "Glob")                                 # a file or a folder
WEAK_TOOLS = ("Bash",)                                        # the first path-like word: may be an argument, kept apart
# The transcript's own sign that a name did not exist (the error template has paths already replaced by <P>).
NOT_FOUND = re.compile(r"(file|path|directory) (does not|doesn't) exist|no such file or directory|enoent", re.I)

Wiring = namedtuple("Wiring", "locate map_at")
Act = namedtuple("Act", "tool path mut ok notfound keys")
Call = namedtuple("Call", "file n t ts cwd acts")
Placed = namedtuple("Placed", "job file n t ts tool path ok notfound mut repo commit rel view made")


def load_cwds(sessions_path) -> dict:
    out = {}
    with open(sessions_path) as f:
        for line in f:
            r = json.loads(line)
            out[r["file"]] = r.get("cwd")
    return out


def slim_call(r: dict, cwd) -> Call:
    acts = []
    for a in r.get("acts") or ():
        err = a.get("err") or ""
        acts.append(Act(a["tool"], a.get("path"), bool(a.get("mut")), a.get("ok"),
                        a.get("ok") is False and bool(NOT_FOUND.search(err)),
                        tuple(a.get("keys") or ()) if a.get("mut") else ()))
    return Call(r["file"], r["n"], r["t"], r["ts"], cwd, tuple(acts))


def load_jobs(calls_path, cwds: dict) -> dict:
    """job -> its calls in time order (a main session and its helpers together)."""
    jobs = defaultdict(list)
    with open(calls_path) as f:
        for line in f:
            r = json.loads(line)
            if r.get("acts"):
                jobs[r["job"]].append(slim_call(r, cwds.get(r["file"])))
    for calls in jobs.values():
        calls.sort(key=lambda c: (c.t, c.file, c.n))
    return jobs


def under(repo: str, path: str):
    """The path relative to the repository root, or None when it lies outside."""
    prefix = repo.rstrip("/") + "/"
    return path[len(prefix):] if path.startswith(prefix) else None


class MapView:
    """One store read as sets: files (with language), folders, the order of paths, nearest names."""

    def __init__(self, con):
        self.con = con
        self.files = dict(con.execute("SELECT path, language FROM files"))
        try:   # 0.3a leaves files the image cannot parse out of `files` and lists them here: they exist, language unknown
            self.files.update({p: None for (p,) in con.execute("SELECT path FROM ctree_unparsed")})
        except Exception:
            pass
        self.order = sorted(self.files)
        self.rank = {p: i for i, p in enumerate(self.order)}
        self.dirs = {""}
        self.by_base = defaultdict(list)
        self.by_dir = defaultdict(list)
        for p in self.order:
            d, base = os.path.split(p)
            self.by_base[base].append(p)
            self.by_dir[d].append(p)
            while d and d not in self.dirs:
                self.dirs.add(d)
                d = os.path.dirname(d)
        self._names = None

    def exists(self, rel: str) -> bool:
        return rel in self.files

    def is_dir(self, rel: str) -> bool:
        return rel.rstrip("/") in self.dirs

    def nearest(self, rel: str, k: int = 3) -> list:
        """Valid names to offer for a name that matches nothing: the same file name elsewhere; else the closest names in
        the same folder; else the closest folder's files that share the file name or are closest to it."""
        d, base = os.path.split(rel)
        if self.by_base.get(base):
            return sorted(self.by_base[base])[:k]
        if d in self.dirs:
            pool = self.by_dir.get(d, [])
        else:
            near = difflib.get_close_matches(d, sorted(self.dirs), n=1)
            pool = self.by_dir.get(near[0], []) if near else []
        close = difflib.get_close_matches(rel, pool, n=k)
        return close

    def names(self):
        """(defined: name -> files defining it, used: name -> files referring to it, by_file: file -> names it defines,
        only_in: file -> number of names it alone defines), over the map's symbols and refs."""
        if self._names is None:
            defined = defaultdict(set)
            for name, file in self.con.execute("SELECT DISTINCT name, file FROM symbols"):
                defined[name].add(file)
            used = defaultdict(set)
            for name, file in self.con.execute("SELECT DISTINCT name, file FROM refs"):
                if name in defined:
                    used[name].add(file)
            by_file, only_in = defaultdict(list), Counter()
            for n, fs in defined.items():
                for f in fs:
                    by_file[f].append(n)
                if len(fs) == 1:
                    only_in[next(iter(fs))] += 1
            self._names = (defined, used, by_file, only_in)
        return self._names


class Views:
    """Opens each (repo, commit) map once; keeps what went wrong, by exception class."""

    def __init__(self, wiring: Wiring, one_commit: bool = False):
        self.wiring = wiring
        self.one_commit = one_commit   # 4 Dec: every act of a transcript file uses the commit of its first act in that repo
        self.pinned = {}
        self.cache = {}
        self.errors = Counter()

    def get(self, repo, commit):
        key = (repo, commit)
        if key not in self.cache:
            view = None
            try:
                p = self.wiring.map_at(repo, commit)
                if p:
                    view = MapView(open_store(p))
            except Exception as e:   # shortcut: any failure is "unknown", named in the tally; none is a missing name
                self.errors[type(e).__name__] += 1
            self.cache[key] = view
        return self.cache[key]


def placed_job(job, calls, views: Views):
    """The acts of one job in order, each with its place. `made`: the same path was changed or used successfully by an
    earlier act of the job (so a file that is not in the map at the commit but was made in the session exists)."""
    made = set()
    for c in calls:
        for a in c.acts:
            if a.path is None:
                continue
            place = views.wiring.locate(a.path, c.cwd, c.t)
            repo = commit = rel = view = None
            if place:
                repo, commit = place
                if views.one_commit:
                    commit = views.pinned.setdefault((c.file, repo), commit)
                rel = under(repo, a.path)
                if rel is not None:
                    view = views.get(repo, commit)
            yield Placed(job, c.file, c.n, c.t, c.ts, a.tool, a.path, a.ok, a.notfound, a.mut, repo, commit, rel,
                         view, a.path in made)
            if a.mut:
                made.update(a.keys)
                made.add(a.path)
            elif a.ok:
                made.add(a.path)


def percentile(sorted_vals, q):
    if not sorted_vals:
        return None
    i = min(len(sorted_vals) - 1, int(q * len(sorted_vals)))
    return sorted_vals[i]


def dist(vals, thresholds=()):
    """n, p50, p90, p99, max and, per threshold, the number of values at or above it."""
    v = sorted(vals)
    out = {"n": len(v), "p50": percentile(v, 0.5), "p90": percentile(v, 0.9), "p99": percentile(v, 0.99),
           "max": v[-1] if v else None}
    for t in thresholds:
        out[f"ge_{t}"] = len(v) - bisect.bisect_left(v, t)
    return out
