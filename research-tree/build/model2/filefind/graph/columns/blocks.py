"""The raw columns of spec M1's table, blocks A to R, for one question (plan rows C30, C31).

    raw = raw_columns(Inputs(...))     # raw.candidates (the tree's files, path order), raw.cols {name: array}

A value that does not exist is NaN here (forms.py gives it its own flag); a sum over nothing is 0. Every column is
computed from the store of the question's view as of `asked_at` (view.py), the question's text and named entries, and
the fitted lag prior. Readings of the text where it is silent are listed in the unit's NOTES.md ("Handed back").
"""
from __future__ import annotations

import dataclasses
import math
from collections import Counter

import numpy as np
import scipy.sparse as sp
from scipy.sparse.csgraph import shortest_path

from filefind.stores import text as T
from filefind.stores import words as W
from filefind.stores.links import STORED

from . import lagcurve
from .view import LINK_KINDS, START_KINDS, ColumnError, StartSets, graph, history, tree_degree

QUESTION_KINDS = ("change", "issue", "error")
WEIGHTS = ("one", "rsqrt", "inv", "le50")
HALF_LIVES = (7.0, 30.0, 90.0, 180.0, 365.0)
DECAYS = ("none",) + tuple(f"d{h:g}" for h in HALF_LIVES) + tuple(f"e{h:g}" for h in HALF_LIVES)
B_NAMES = ("max", "starts", "over_cand", "over_start", "age_days", "age_events", "multi", "mod", "add", "ren", "del",
           "order_fwd", "order_rev")
SPLIT = {"M": 7, "A": 8, "R": 9, "D": 10}        # B_NAMES positions of modified, added, renamed, deleted
PATH_TYPES = LINK_KINDS + tuple(f"{a}+{b}" for a in LINK_KINDS for b in LINK_KINDS)
GROUPS = ("code", "joint", "folder", "all")
RESTART, STEPS = 0.15, 30          # d4lib arm_ppr
ORDER_HALF_LIFE = 7.0              # the bank's shortest half-life (M1 "Why")
ECHO_K = 20
BM25_K1, BM25_B = 1.2, 0.75        # FTS5's bm25 (words.py)
RETURN_STEPS = (2, 3, 4, 5)


def canonical(kind: str) -> str:
    return f"A.{kind}.inv.d365"


@dataclasses.dataclass(frozen=True)
class Inputs:
    question_id: str
    kind: str                     # change | issue | error
    text: str                     # the question's text (the BM25 query)
    asked_at: str
    con: object                   # the store of the question's view (stores.open_store)
    files_text: dict              # path -> the file's text, None for a file that is not text (size in tokens)
    token_counter: object         # the parser's token counter
    start: StartSets
    named: tuple                  # the question record's Named entries (G: identifiers, paths)
    lag_prior: lagcurve.LagPrior
    q_vector: object              # the frozen encoder's vector of the question's first 512 tokens, or None
    span_vectors: object          # VectorStore keyed by span id, or None
    message_vectors: object       # VectorStore keyed by commit sha, or None


@dataclasses.dataclass(frozen=True)
class Raw:
    question_id: str
    kind: str
    candidates: tuple
    cols: dict


def raw_columns(inp: Inputs) -> Raw:
    if inp.kind not in QUESTION_KINDS:
        raise ColumnError(f"question kind {inp.kind!r} is not one of {QUESTION_KINDS}")
    if not callable(inp.token_counter) or not isinstance(inp.lag_prior, lagcurve.LagPrior):
        raise ColumnError("token_counter and lag_prior are required")
    con = inp.con
    cands = tuple(p for (p,) in con.execute("SELECT path FROM files ORDER BY path"))
    cix = {p: i for i, p in enumerate(cands)}
    h = history(con, inp.asked_at)
    starts = {k: {p: float(w) for p, w in sorted(inp.start.of(k).items()) if w > 0} for k in START_KINDS}
    g = graph(con, h, cands, set().union(*starts.values()))
    cols = {}
    _abc(cols, h, starts, cands, cix, inp.lag_prior)
    _d(cols, g, starts)
    _e(cols, g, starts)
    _f(cols, inp, h, cix, len(cands))
    _g(cols, inp, cands, cix)
    _h(cols, inp, h, g, cands)
    _r(cols, h, len(cands))
    return Raw(inp.question_id, inp.kind, cands, cols)


def _bank_factors(h) -> np.ndarray:
    f = np.zeros((len(h.n), len(WEIGHTS) * len(DECAYS)))
    for i, n in enumerate(h.n):
        if n == 0:
            continue
        wv = (1.0, n ** -0.5, 1.0 / n, 1.0 if n <= 50 else 0.0)
        dv = [1.0] + [0.5 ** (h.age_days[i] / x) for x in HALF_LIVES] + [
            (0.5 ** (h.age_events[i] / (x * h.pace))) if h.pace else 0.0 for x in HALF_LIVES]
        f[i] = np.outer(wv, dv).ravel()
    return f


def _abc(cols, h, starts, cands, cix, prior):
    n_c, n_ev = len(cands), len(h.n)
    fac = _bank_factors(h)
    event_clock = np.array([d.startswith("e") for _ in WEIGHTS for d in DECAYS])
    nr, dr = lagcurve.lag_counts(h.files)
    hr = lagcurve.h_curve(prior, nr, dr)
    hq = np.array([hr[lagcurve.bucket(n_ev - i)] for i in range(n_ev)])
    own = {p: float(h.kernel[ix].sum()) for p, ix in h.by_path.items()}
    for k in START_KINDS:
        s_set = starts[k]
        bank = np.zeros((n_c, fac.shape[1]))
        b = np.zeros((n_c, len(B_NAMES)))
        csum, total = np.zeros(n_c), np.zeros(n_c)
        best = np.full(n_c, -np.inf)
        lastj = np.full(n_c, -1)
        for s, w in s_set.items():
            pair = {}
            for i in h.by_path.get(s, ()):
                for c, letter in h.files[i].items():
                    if c == s or c not in cix:
                        continue
                    ci = cix[c]
                    bank[ci] += w * fac[i]
                    v = pair.setdefault(ci, [0.0, 0])
                    v[0] += h.kernel[i]
                    v[1] += 1
                    lastj[ci] = max(lastj[ci], i)
                    if letter in SPLIT:
                        b[ci, SPLIT[letter]] += w * h.kernel[i]
                    csum[ci] += w * hq[i]
            for ci, (kern, cnt) in pair.items():
                best[ci] = max(best[ci], w * kern)
                b[ci, 1] += w
                total[ci] += w * kern
                b[ci, 3] += w * kern / own[s]
        for ci, c in enumerate(cands):
            others = [s for s in s_set if s != c]
            b[ci, 0] = (max(best[ci], 0.0) if others else np.nan)
        own_c = np.array([own.get(c, 0.0) for c in cands])
        b[:, 2] = np.where(own_c > 0, total / np.where(own_c > 0, own_c, 1.0), np.nan)
        has = lastj >= 0
        b[:, 4] = np.where(has, h.age_days[np.maximum(lastj, 0)] if n_ev else 0.0, np.nan)
        b[:, 5] = np.where(has, h.age_events[np.maximum(lastj, 0)] if n_ev else 0.0, np.nan)
        clast = np.where(has, hq[np.maximum(lastj, 0)] if n_ev else 0.0, np.nan)
        touched = sorted({i for s in s_set for i in h.by_path.get(s, ())})
        for i in touched:
            m = sum(1 for s in s_set if s in h.files[i])
            for c in h.files[i]:
                if c in cix and m - (1 if c in s_set else 0) >= 2:
                    b[cix[c], 6] += 1
        _order(b, h, s_set, cands)
        if not h.pace:
            bank[:, event_clock] = np.nan
        for j, (wn, dn) in enumerate((wn, dn) for wn in WEIGHTS for dn in DECAYS):
            cols[f"A.{k}.{wn}.{dn}"] = bank[:, j]
        for j, name in enumerate(B_NAMES):
            cols[f"B.{k}.{name}"] = b[:, j]
        cols[f"C.{k}.sum"] = csum
        cols[f"C.{k}.last"] = clast


def _order(b, h, s_set, cands):
    gap = ORDER_HALF_LIFE * 86400.0
    for s, w in s_set.items():
        si = h.by_path.get(s)
        if si is None:
            continue
        for ci, c in enumerate(cands):
            cj = h.by_path.get(c)
            if c == s or cj is None:
                continue
            j = np.searchsorted(si, cj, side="left") - 1
            ok = j >= 0
            b[ci, 11] += w * float(np.sum(0.5 ** ((h.secs[cj[ok]] - h.secs[si[j[ok]]]) / gap)))
            j = np.searchsorted(cj, si, side="left") - 1
            ok = j >= 0
            b[ci, 12] += w * float(np.sum(0.5 ** ((h.secs[si[ok]] - h.secs[cj[j[ok]]]) / gap)))


def _start_vector(g, s_set, size):
    v = np.zeros(size)
    for p, w in s_set.items():
        v[g.index[p]] = w
    return v


def _d(cols, g, starts):
    n = g.N
    a1 = {k: g.adj[k][:, :n].tocsr() for k in LINK_KINDS}
    a2 = {k: g.adj[k][:n, :n].tocsr() for k in LINK_KINDS}
    b1 = {k: (a1[k] > 0).astype(np.float64).tocsr() for k in LINK_KINDS}
    b2 = {k: (a2[k] > 0).astype(np.float64).tocsr() for k in LINK_KINDS}
    a2m = {}
    for k in LINK_KINDS:
        deg = tree_degree(g, k)
        a2m[k] = (sp.diags(1.0 / np.where(deg > 0, deg, 1.0)) @ a2[k]).tocsr()
    for kind in START_KINDS:
        s_set = starts[kind]
        sv = _start_vector(g, s_set, len(g.nodes))
        st = sv[:n]
        rows = [g.index[p] for p in s_set]
        sw = np.array([s_set[p] for p in s_set])
        for k1 in LINK_KINDS:
            v1 = a1[k1].T @ sv
            reach1 = b1[k1][rows].T @ sw if rows else np.zeros(n)
            for name, val in (("count", v1), ("mid", v1), ("starts", reach1)):
                cols[f"D.{kind}.{k1}.{name}"] = np.asarray(val, dtype=np.float64)
            for k2 in LINK_KINDS:
                diag = np.asarray(a2[k1].multiply(a2[k2].T).sum(axis=1)).ravel()
                diag_m = np.asarray(a2[k1].multiply(a2m[k2].T).sum(axis=1)).ravel()
                count = a2[k2].T @ v1 - st * diag
                mid = a2m[k2].T @ v1 - st * diag_m
                if rows:
                    r = (b1[k1][rows] @ b2[k2]).tolil()
                    for x, node in enumerate(rows):
                        if node < n:
                            r[x, node] = 0
                    reach = ((r.tocsr() > 0).astype(np.float64)).T @ sw
                else:
                    reach = np.zeros(n)
                t = f"{k1}+{k2}"
                cols[f"D.{kind}.{t}.count"] = np.asarray(count, dtype=np.float64)
                cols[f"D.{kind}.{t}.mid"] = np.asarray(mid, dtype=np.float64)
                cols[f"D.{kind}.{t}.starts"] = np.asarray(reach, dtype=np.float64)


def ppr(a, e):
    """d4lib's arm_ppr on adjacency `a` from start mass `e`: X = (1-a) P X + a E from X = E, 30 steps, P the
    column-stochastic transition of the degree-normalised adjacency (a degree of 0 is read as 1, as there)."""
    deg = np.asarray(a.sum(axis=1)).ravel()
    d = np.where(deg > 0, deg, 1.0)
    p = (sp.diags(1.0 / d) @ a).T.tocsr()
    x = e.copy()
    for _ in range(STEPS):
        x = (1 - RESTART) * (p @ x) + RESTART * e
    return x, deg


def walk_groups(g) -> dict:
    code = sum(g.adj[f"{b}_out"] for b in STORED)
    code = ((code + code.T) > 0).astype(np.float64).tocsr()
    total = g.folder_adj.shape[0]
    m = len(g.nodes)

    def pad(a):
        return sp.block_diag((a, sp.csr_matrix((total - m, total - m)))).tocsr()

    return {"code": code, "joint": g.adj["joint_change"], "folder": g.folder_adj,
            "all": (pad(code) + pad(g.adj["joint_change"]) + g.folder_adj).tocsr()}


def _e(cols, g, starts):
    n = g.N
    groups = walk_groups(g)
    for kind in START_KINDS:
        s_set = starts[kind]
        for gname, a in groups.items():
            names = [f"E.{kind}.{gname}.{x}" for x in ("mass", "rel", "hops")]
            if not s_set:
                for nm in names:
                    cols[nm] = np.full(n, np.nan)
                continue
            e = _start_vector(g, s_set, a.shape[0])
            x, deg = ppr(a, e)
            vol = deg.sum()
            stat = deg[:n] / vol if vol > 0 else np.zeros(n)
            rel = np.where(stat > 0, x[:n] / np.where(stat > 0, stat, 1.0), np.nan)
            dist = shortest_path(a, unweighted=True, indices=[g.index[p] for p in s_set])
            hops = np.atleast_2d(dist).min(axis=0)[:n]
            cols[names[0]] = x[:n].copy()
            cols[names[1]] = rel
            cols[names[2]] = np.where(np.isfinite(hops), hops, np.nan)


def bm25(docs, terms) -> np.ndarray:
    """FTS5's bm25 (words.py), higher is better, over documents given as word lists."""
    out = np.zeros(len(docs))
    if not docs:
        return out
    counts = [Counter(d) for d in docs]
    lens = np.array([len(d) for d in docs], dtype=np.float64)
    avg = lens.mean()
    for t in terms:
        nt = sum(1 for c in counts if t in c)
        if nt == 0:
            continue
        idf = math.log((len(docs) - nt + 0.5) / (nt + 0.5))
        idf = idf if idf > 0 else 1e-6
        for j, c in enumerate(counts):
            f = c.get(t, 0)
            if f:
                out[j] += idf * f * (BM25_K1 + 1) / (f + BM25_K1 * (1 - BM25_B + BM25_B * lens[j] / avg))
    return out


def _cos(q, m):
    q = np.asarray(q, dtype=np.float64)
    m = np.asarray(m, dtype=np.float64)
    qn = np.linalg.norm(q)
    mn = np.linalg.norm(m, axis=1)
    if qn == 0:
        raise ColumnError("the question's vector is zero: it has no cosine")
    return np.where(mn > 0, (m @ q) / (qn * np.where(mn > 0, mn, 1.0)), np.nan)


def _f(cols, inp, h, cix, n):
    msgs = dict(inp.con.execute("SELECT sha, message FROM commits").fetchall())
    terms = W.query_terms(inp.text)
    sims = bm25([T.words(msgs[s]) for s in h.shas], terms)
    cols["F.bm25"] = _votes(h, cix, n, [(sims[i], h.shas[i], i) for i in range(len(h.shas)) if sims[i] > 0])
    if inp.q_vector is None or inp.message_vectors is None:
        cols["F.cos"] = np.full(n, np.nan)
        return
    row = {s: r for r, s in enumerate(inp.message_vectors.ids)}
    have = [i for i, s in enumerate(h.shas) if s in row]
    cos = _cos(inp.q_vector, inp.message_vectors.matrix[[row[h.shas[i]] for i in have]]) if have else []
    cols["F.cos"] = _votes(h, cix, n, [(c, h.shas[i], i) for c, i in zip(cos, have) if np.isfinite(c)])


def _votes(h, cix, n, scored):
    out = np.zeros(n)
    for sim, _, i in sorted(scored, key=lambda t: (-t[0], t[1]))[:ECHO_K]:
        for c in h.files[i]:
            if c in cix:
                out[cix[c]] += sim * h.kernel[i]
    return out


def _g(cols, inp, cands, cix):
    n, con = len(cands), inp.con
    span_file = dict(con.execute("SELECT id, file FROM spans").fetchall())
    best = np.zeros(n)
    if span_file and W.query_terms(inp.text):
        for sid, score in W.search(con, inp.text, limit=len(span_file)):
            ci = cix[span_file[sid]]
            best[ci] = max(best[ci], score)
    cols["G.span_bm25"] = best
    cols["G.path_bm25"] = bm25([T.words(p) for p in cands], W.query_terms(inp.text))
    idents, paths = np.zeros(n), np.zeros(n)
    for nm in inp.named:
        if nm.kind == "symbol":
            for p in set(nm.paths):
                if p in cix:
                    idents[cix[p]] += 1
        elif nm.kind == "path":
            for p in set(nm.paths):
                if p in cix:
                    paths[cix[p]] += 1
    cols["G.idents"], cols["G.paths"] = idents, paths
    cols["G.named_w"] = np.array([inp.start.named.get(c, 0.0) for c in cands])
    cols["G.trace"] = np.array([1.0 if inp.start.trace.get(c, 0) > 0 else 0.0 for c in cands])
    cols["G.depth"] = np.array([float(inp.start.depth[c]) if c in inp.start.depth else np.nan for c in cands])
    cmax, ctop = np.full(n, np.nan), np.full(n, np.nan)
    if inp.q_vector is not None and inp.span_vectors is not None:
        row = {s: r for r, s in enumerate(inp.span_vectors.ids)}
        per = {}
        for sid, f in span_file.items():
            if sid in row and f in cix:
                per.setdefault(cix[f], []).append(row[sid])
        for ci, rows in per.items():
            c = np.sort(_cos(inp.q_vector, inp.span_vectors.matrix[sorted(rows)]))[::-1]
            c = c[np.isfinite(c)]
            if len(c):
                cmax[ci], ctop[ci] = c[0], c[:3].mean()
    cols["G.cos_max"], cols["G.cos_top3"] = cmax, ctop


def _h(cols, inp, h, g, cands):
    n, con = len(cands), inp.con
    for k in LINK_KINDS:
        cols[f"H.deg.{k}"] = tree_degree(g, k)
    own_sum, own_cnt = np.zeros(n), np.zeros(n)
    ages = {x: np.full(n, np.nan) for x in ("created_days", "created_events", "last_days", "last_events")}
    for ci, c in enumerate(cands):
        ix = h.by_path.get(c)
        if ix is None:
            continue
        own_sum[ci], own_cnt[ci] = h.kernel[ix].sum(), len(ix)
        ages["created_days"][ci], ages["created_events"][ci] = h.age_days[ix[0]], h.age_events[ix[0]]
        ages["last_days"][ci], ages["last_events"][ci] = h.age_days[ix[-1]], h.age_events[ix[-1]]
    cols["H.own_sum"], cols["H.own_count"] = own_sum, own_cnt
    for x, v in ages.items():
        cols[f"H.{x}"] = v
    if set(inp.files_text) != set(cands):
        raise ColumnError("files_text must hold every file of the tree (None for a file that is not text)")
    cols["H.tokens"] = np.array([float(inp.token_counter(inp.files_text[c])) if inp.files_text[c] is not None
                                 else np.nan for c in cands])
    cols["H.test"] = np.array([1.0 if T.is_test(c) else 0.0 for c in cands])
    cols["H.folder_depth"] = np.array([float(c.count("/")) for c in cands])
    lang = dict(con.execute("SELECT path, language FROM files").fetchall())
    tally = Counter(v for v in lang.values() if v is not None)
    top = max(tally.values()) if tally else 0
    main = {k for k, v in tally.items() if v == top}
    cols["H.main_lang"] = np.array([1.0 if lang.get(c) in main else 0.0 for c in cands])
    defs = {f for (f,) in con.execute("SELECT DISTINCT file FROM symbols")}
    cols["H.has_defs"] = np.array([1.0 if c in defs else 0.0 for c in cands])
    code = walk_groups(g)["code"][:n, :n].tocsr()
    deg = np.asarray(code.sum(axis=1)).ravel()
    p = (sp.diags(1.0 / np.where(deg > 0, deg, 1.0)) @ code).tocsr()
    pk = p
    for k in range(2, max(RETURN_STEPS) + 1):
        pk = (pk @ p).tocsr()
        if k in RETURN_STEPS:
            cols[f"H.ret{k}"] = np.where(deg > 0, pk.diagonal(), np.nan)


def _r(cols, h, n):
    e = len(h.n)
    vals = {"files": float(n), "events": float(e), "pace": h.pace if h.pace else np.nan,
            "median_n": float(np.median(h.n)) if e else np.nan, "days": h.days if e else np.nan}
    for k, v in vals.items():
        cols[f"R.{k}"] = np.full(n, v, dtype=np.float64)
