"""The question's view that every column is read from (plan rows C30, C31; spec M1 "Terms" and "Link kinds").

    s = start_sets(patch_paths, named, innermost="last")   # the three weighted start sets
    h = history(con, asked_at)                              # the events, as of the question's moment
    g = graph(con, h, candidates, extra)                    # the twelve link kinds as matrices over the nodes

Read as M1 writes them (the spec rules where the designs differ):
- an event is a commit of the store that is not a merge; its size n is its number of touch rows (a rename once);
- its age in days is `asked_at` minus its committer time, never below zero (changes.age_days); its age in events is
  the number of events after it in the store's event order (committer time, then sha);
- pace = events / days of history, days of history = the age in days of the oldest event; missing when either is 0;
- start sets: "change" the patch's files (weight 1), "named" a path named in the text (1) and every file of an
  identifier defined in m files (1/m each; contributions add), "trace" the files of in-repository frames (1) with the
  smallest frame depth, 1 the innermost frame. Which end of a trace is innermost is not recorded by the frames (handed
  back): the caller states it.
- link kinds: the ten directed kinds of the stored edges (weight 1 per stored pair), folder sibling (1) and joint
  change (the canonical kernel summed over the pair's events), over the nodes = the candidates (the tree's files, in
  path order) followed by the start files that are not in the tree (a file the patch deletes).
"""
from __future__ import annotations

import dataclasses
import posixpath
import re
from collections import defaultdict

import numpy as np
import scipy.sparse as sp

from filefind.stores import changes, links

START_KINDS = ("change", "named", "trace")
LINK_KINDS = links.KINDS            # 10 directed + folder_sibling + joint_change


class ColumnError(ValueError):
    """A missing input or an input the columns cannot be read from (no silent fallback)."""


@dataclasses.dataclass(frozen=True)
class StartSets:
    change: dict   # path -> weight
    named: dict
    trace: dict
    depth: dict    # trace path -> smallest frame depth (1 = innermost)

    def of(self, kind: str) -> dict:
        if kind not in START_KINDS:
            raise ColumnError(f"start kind {kind!r} is not one of {START_KINDS}")
        return getattr(self, kind)


_DIFF_GIT = re.compile(r"^diff --git a/(?P<a>.+?) b/(?P<b>.+)$", re.M)


def patch_paths(patch: str) -> tuple:
    """The patch's files: both sides of every `diff --git` header (a rename's old and new path, a deleted file)."""
    out = set()
    for m in _DIFF_GIT.finditer(patch or ""):
        out.update((m["a"], m["b"]))
    return tuple(sorted(out))


def start_sets(patch_files, named, *, innermost: str) -> StartSets:
    """`named`: the question record's Named entries (kinds path, symbol, frame), frames in text order.
    `innermost`: "first" or "last", which end of the trace the innermost frame is at (no default: not recorded)."""
    if innermost not in ("first", "last"):
        raise ColumnError("innermost must be 'first' or 'last' (the frames do not record the trace's direction)")
    change = {p: 1.0 for p in patch_files}
    nm, frames = defaultdict(float), []
    for n in named:
        if n.kind == "path":
            for p in n.paths:
                nm[p] += 1.0
        elif n.kind == "symbol":
            for p in n.paths:
                nm[p] += 1.0 / len(n.paths)
        elif n.kind == "frame":
            frames.append(n)
        else:
            raise ColumnError(f"unknown Named kind {n.kind!r}")
    trace, depth = {}, {}
    for d, f in enumerate(frames if innermost == "first" else frames[::-1], 1):
        for p in f.paths:
            trace[p] = 1.0
            depth.setdefault(p, d)
    return StartSets(change, dict(nm), trace, depth)


@dataclasses.dataclass(frozen=True)
class History:
    asked_at: str
    shas: tuple
    n: np.ndarray            # touch rows per event
    files: tuple             # per event: {path: git's change letter}
    secs: np.ndarray         # committer time, seconds since the epoch
    age_days: np.ndarray
    age_events: np.ndarray   # events after it
    kernel: np.ndarray       # (1/n) 0.5^(age/365); 0 for an event that touches nothing
    by_path: dict            # path -> np.ndarray of event indices, ascending
    days: float | None       # days of history
    pace: float | None       # events per day


def history(con, asked_at) -> History:
    if asked_at is None:
        raise ColumnError("asked_at is required: every column is a view at the question's moment")
    ev = changes.events(con)
    files, by_path = [], defaultdict(list)
    for i, (sha, _, _) in enumerate(ev):
        fs = dict(con.execute("SELECT path, change FROM touches WHERE sha = ?", (sha,)).fetchall())
        files.append(fs)
        for p in fs:
            by_path[p].append(i)
    n = np.array([r[2] for r in ev], dtype=np.int64)
    age = np.array([changes.age_days(asked_at, r[1]) for r in ev], dtype=np.float64)
    secs = np.array([changes.parse_time(r[1]).timestamp() for r in ev], dtype=np.float64)
    kern = np.array([changes.kernel(k, a) if k > 0 else 0.0 for k, a in zip(n, age)], dtype=np.float64)
    days = float(age[0]) if len(ev) else None
    pace = (len(ev) / days) if days else None
    return History(asked_at, tuple(r[0] for r in ev), n, tuple(files), secs, age,
                   np.arange(len(ev) - 1, -1, -1, dtype=np.float64), kern,
                   {p: np.array(v, dtype=np.int64) for p, v in by_path.items()}, days, pace)


@dataclasses.dataclass(frozen=True)
class Graph:
    nodes: tuple       # candidates first, then the start files outside the tree
    N: int             # number of candidates
    index: dict
    adj: dict          # kind -> csr (M x M)
    folders: tuple     # folder nodes of the folder tree, in order
    folder_adj: object  # csr ((M + F) x (M + F)): file-in-folder and folder-parent, both ways (d4lib structural_graph)


def _csr(rows, cols, data, m):
    return sp.csr_matrix((np.asarray(data, dtype=np.float64), (np.asarray(rows, dtype=np.int64),
                                                              np.asarray(cols, dtype=np.int64))), shape=(m, m))


def graph(con, hist: History, candidates, extra=()) -> Graph:
    nodes = tuple(candidates) + tuple(sorted(set(extra) - set(candidates)))
    ix = {p: i for i, p in enumerate(nodes)}
    m = len(nodes)
    adj = {}
    for base in links.STORED:
        rows = con.execute("SELECT src, dst FROM edges WHERE kind = ?", (base,)).fetchall()
        a = _csr([ix[s] for s, _ in rows], [ix[d] for _, d in rows], np.ones(len(rows)), m)
        adj[f"{base}_out"], adj[f"{base}_in"] = a, a.T.tocsr()
    by_folder = defaultdict(list)
    for i, p in enumerate(nodes):
        by_folder[posixpath.dirname(p)].append(i)
    r, c = [], []
    for group in by_folder.values():
        for a in group:
            for b in group:
                if a != b:
                    r.append(a)
                    c.append(b)
    adj["folder_sibling"] = _csr(r, c, np.ones(len(r)), m)
    er, ec = [], []
    for e, fs in enumerate(hist.files):
        for p in fs:
            if p in ix:
                er.append(e)
                ec.append(ix[p])
    inc = sp.csr_matrix((np.ones(len(er)), (er, ec)), shape=(len(hist.files), m))
    j = (inc.T @ sp.diags(hist.kernel) @ inc).tolil()
    j.setdiag(0)
    j = j.tocsr()
    j.eliminate_zeros()
    adj["joint_change"] = j
    dirs, fr, fc = {}, [], []
    for i, p in enumerate(nodes):
        d, chain = posixpath.dirname(p), []
        while True:
            if d not in dirs:
                dirs[d] = m + len(dirs)
            chain.append(d)
            if not d:
                break
            d = posixpath.dirname(d)
        fr.append(i)
        fc.append(dirs[chain[0]])
        for x, y in zip(chain, chain[1:]):
            fr.append(dirs[x])
            fc.append(dirs[y])
    pairs = sorted(set(zip(fr, fc)))
    t = m + len(dirs)
    f = _csr([a for a, _ in pairs], [b for _, b in pairs], np.ones(len(pairs)), t)
    f = ((f + f.T) > 0).astype(np.float64).tocsr()
    return Graph(nodes, len(candidates), ix, adj, tuple(sorted(dirs, key=dirs.get)), f)


def tree_degree(g: Graph, kind: str) -> np.ndarray:
    """Number of candidate neighbours per candidate in one kind (the neighbours `links.neighbors` gives)."""
    a = g.adj[kind][: g.N, : g.N]
    return np.diff(a.tocsr().indptr).astype(np.float64)

