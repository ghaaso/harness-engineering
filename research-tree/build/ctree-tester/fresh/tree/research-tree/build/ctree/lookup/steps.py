"""J9 steps 1 to 4 (piece 1.1a, unit ct-lookup-a): the question record with the scrubber, the candidates by reach,
keys and code channels, the check of each candidate, binding first. `iface.lookup` calls `run`.
Choices where the design is silent are in NOTES-1.1a.md, "Choices"; each is one constant or one function here.
"""
from __future__ import annotations

import dataclasses
import math
import os
import posixpath
import re
import sqlite3
from concurrent.futures import ThreadPoolExecutor

import sys

import maps.core  # noqa: F401  first: it makes filefind.stores importable without numpy
import filefind.stores.links as _links

# maps.core enters filefind.stores without its __init__ (no numpy in the image), so the two names channel G imports
# from the package are put on it here, unchanged, from their own module.
for _n in ("DIRECTED", "neighbors"):
    if not hasattr(sys.modules["filefind.stores"], _n):
        setattr(sys.modules["filefind.stores"], _n, getattr(_links, _n))

from filefind.channels import TOP, SpanHit, channel_e, channel_p, e_file_scores, file_scores
from filefind.channels import bm25_scores, top_files
from filefind.question.names import NameTable, NSpan
from filefind.question.record import parse_question
from filefind.stores.changes import age_days, kernel
from filefind.stores.links import STORED
from filefind.stores.words import query_terms
from maps import span_ids

from counts.reader import command_paths
from counts.replay import err_idents

from .iface import (REACH_KINDS, Candidate, Lookup, Manifest, Question, command_context, holds, stem, template)
from .scrub import Scrubber

PROSE_DEPTH = 20     # the prose route's internal depth (KS 4.1 step 4: "internal depth 20")
START_FILES = 5      # H and G start from the named files and the top five files of E and L fused (M1; mb-CHAN point 1)
BINDING_ROUTES = frozenset({"place", "area", "reach", "met_before"})  # reach holds the act's place, or met before
L_SPLIT_TERMS = 60   # a text with this many distinct words has channel L's word query split over L_THREADS threads
L_THREADS = 4        # Colima's processors here; FTS5's bm25 over 320 words and 67,000 rows takes 3.6 s on one
_TS = "%Y-%m-%dT%H:%M:%S.%fZ"


# ---------------------------------------------------------------- the map's index, read once per map file

_INDEX = {}       # (map file, inode, size, mtime) -> {name: value}; the map is read only while a session runs
_INDEX_MAPS = 4   # maps kept at once (the map and the work tree's, with room for a test's)


def _db_file(con):
    return next((r[2] for r in con.execute("PRAGMA database_list") if r[1] == "main"), "")


def _index(con, name, make):
    """`make(con)`, read once per map file and kept: the whole-table reads the lookup made at every call (the spans
    table holds the code itself, so each such read went through most of the trial map's 882 MB). An in-memory map is
    not kept. shortcut: a map changed in place within its mtime's resolution is not seen; maps are written once."""
    f = _db_file(con)
    if not f:
        return make(con)
    st = os.stat(f)
    key = (f, st.st_ino, st.st_size, st.st_mtime_ns)
    if key not in _INDEX:
        while len(_INDEX) >= _INDEX_MAPS:
            _INDEX.pop(next(iter(_INDEX)))
        _INDEX[key] = {}
    got = _INDEX[key]
    if name not in got:
        got[name] = make(con)
    return got[name]


def _read_names(con):
    files = [p for (p,) in con.execute("SELECT path FROM files")]
    spans = [NSpan(*r) for r in con.execute(
        "SELECT id, file, symbol, kind, start_line, end_line FROM spans WHERE kind != 'skeleton'")]
    return NameTable(files, spans)


def _read_refs(con):
    """{file: [(line, name)]}: the refs table by file (it has no index on file)."""
    out = {}
    for f, line, name in con.execute("SELECT file, line, name FROM refs"):
        out.setdefault(f, []).append((line, name))
    return out


def _read_touches(con):
    """Channel H's history: events {path: [(sha, committer time, n)]} in changes.file_events' order and with its n;
    the files of the map that commits touch, in classes of equal history (members [[path]]; class_of {path: class};
    by_sha {sha: [(class, touch rows of one member in that commit)]}). Files with the same history get the same weight
    from every start file but themselves, so H sums each class once."""
    n = dict(con.execute("SELECT c.sha, (SELECT count(*) FROM touches u WHERE u.sha = c.sha) FROM commits c "
                         "WHERE c.n_parents <= 1"))
    events = {}
    for path, sha, ctime in con.execute(
            "SELECT t.path, c.sha, c.committer_time FROM touches t JOIN commits c ON c.sha = t.sha "
            "WHERE c.n_parents <= 1 ORDER BY t.path, c.committer_time, c.sha"):
        events.setdefault(path, []).append((sha, ctime, n[sha]))
    tree = _index(con, "tree", _read_tree)
    rows = {}
    for sha, path in con.execute("SELECT sha, path FROM touches"):
        if path in tree:
            d = rows.setdefault(path, {})
            d[sha] = d.get(sha, 0) + 1
    classes = {}
    for path in sorted(rows):
        classes.setdefault(tuple(sorted(rows[path].items())), []).append(path)
    members, class_of, by_sha = list(classes.values()), {}, {}
    for x, (hist, paths) in enumerate(classes.items()):
        class_of.update((p, x) for p in paths)
        for sha, m in hist:
            by_sha.setdefault(sha, []).append((x, m))
    return events, members, class_of, by_sha


def _read_tree(con):
    return frozenset(p for (p,) in con.execute("SELECT path FROM files"))


def _read_file_spans(con):
    """{file: [(id, symbol, kind, start line, end line)]} by start line: the read cut's spans of a file."""
    out = {}
    for f, *r in con.execute("SELECT file, id, symbol, kind, start_line, end_line FROM spans ORDER BY file, start_line"):
        out.setdefault(f, []).append(tuple(r))
    return out


def _read_links(con):
    """{file: {linked file: largest n}} over channel G's ten kinds (the five stored link kinds, out and in)."""
    names, out = {}, {}
    for src, dst, n in con.execute(f"SELECT src, dst, n FROM edges WHERE kind IN ({','.join('?' * len(STORED))})",
                                   STORED):
        src, dst = names.setdefault(src, src), names.setdefault(dst, dst)
        for a, b in ((src, dst), (dst, src)):
            d = out.setdefault(a, {})
            if b not in d or n > d[b]:
                d[b] = n
    return out


_READERS = {
    "names": _read_names,
    "refs": _read_refs,
    "tree": _read_tree,
    "touches": _read_touches,
    "links": _read_links,
    "file_spans": _read_file_spans,
    "skel": lambda con: dict(con.execute("SELECT file, id FROM spans WHERE kind = 'skeleton'")),
    "span_file": lambda con: dict(con.execute("SELECT id, file FROM spans")),
    "span_n": lambda con: dict(con.execute("SELECT n, id FROM spans")),
    "word_rows": lambda con: con.execute("SELECT min(rowid), max(rowid) FROM words").fetchone(),
    "blobs": lambda con: dict(con.execute("SELECT path, blob FROM files")),
    "span_ids": span_ids,
    "stable_hash": lambda con: dict(_index(con, "span_ids", span_ids).values()),
}


def cached(con, name):
    """One of the map's index items (_READERS), read once per map file."""
    return _index(con, name, _READERS[name])


STORE_SIDE = ("names", "refs", "tree", "blobs", "span_ids", "stable_hash", "file_spans")   # what the cheap path reads


def warm(con, store_side=False):
    """Reads the map's index items now (the resident hook does this before its first event). store_side: only what
    the cheap path reads, not the code channels' history, links, word index and spans' ids (hook.core.Config.code_channels)."""
    for name in (STORE_SIDE if store_side else _READERS):
        cached(con, name)


# ---------------------------------------------------------------- step 1: the question record

def _names(con) -> NameTable:
    return cached(con, "names")


def _rel(path, root, files):
    """The repository-relative file of an act's path, or None when it is outside root or not a file of the map."""
    if not path:
        return None
    p = posixpath.normpath(path if path.startswith("/") else posixpath.join(root, path))
    rel = posixpath.relpath(p, root)
    return rel if not rel.startswith("..") and rel in files else None


def _symbols(con, rel, rng):
    """Names defined in spans that meet the range, and names referenced in it (as replayed: counts.replay View.idents)."""
    lo, hi = rng or (1, 10 ** 9)
    d = con.execute("SELECT s.name FROM symbols s JOIN spans p ON p.id = s.span_id WHERE s.file = ? "
                    "AND p.start_line <= ? AND p.end_line >= ?", (rel, hi, lo))
    r = cached(con, "refs").get(rel, ())
    return frozenset(x for (x,) in d) | frozenset(name for line, name in r if lo <= line <= hi)


def question(act, con, scrub, manifest=Manifest()) -> Question:
    """J9 step 1. The act is scrubbed field by field before anything reads it (KS 4.1 step 1, KS 5.4)."""
    root = scrub(act.root)
    text, command = scrub(act.text or ""), scrub(act.command) if act.command else None
    path = scrub(act.path) if act.path else None
    names = _names(con)
    rel = _rel(path, root, names.files)
    asked = "\n".join(x for x in (command, text) if x)
    rec = parse_question(asked, names, time=act.time, kind="error" if act.kind == "error" else None)
    places = (rel,) if rel else tuple(dict.fromkeys(p for n in rec.named if n.kind in ("path", "frame")
                                                    for p in n.paths))
    if command:   # a path the command names is read from the folder it runs in, as BINDING's rule does (VERDICT-1.8 2.3)
        found = (_rel(p, root, names.files) for p in command_paths(command, act.cwd))
        places = tuple(dict.fromkeys(places + tuple(p for p in found if p)))
    symbols = frozenset().union(*(_symbols(con, p, act.range if p == rel else None) for p in places))
    handles = []
    tmpl = template(text) if act.kind == "error" else ""
    if tmpl:
        handles.append(("tmpl", tmpl))
    ctx = command_context(command) if command else ""
    if ctx:
        handles.append(("ctx", ctx))
    idents = (set(symbols) | {stem(p) for p in places} | set(ctx.split()) | err_idents(tmpl)
              | {n.token for n in rec.named if n.kind == "symbol"})
    return Question(kind=act.kind, text=text, time=act.time, path=rel or path, range=act.range, places=places,
                    symbols=symbols, idents=frozenset(idents), handles=tuple(handles), named=rec.named,
                    command=command, manifest=manifest), rec


# ---------------------------------------------------------------- step 2: candidates

def _areas(rel):
    d, out = posixpath.dirname(rel), []
    while d:
        out.append(d + "/")
        d = posixpath.dirname(d)
    return out + ["."]


def _out(con, rel):
    """Files `rel` uses by the five link kinds, one hop: an entry placed at one of them has `rel` in its reach."""
    q = ",".join("?" * len(REACH_KINDS))
    return sorted(x for (x,) in con.execute(
        f"SELECT DISTINCT dst FROM edges WHERE src = ? AND dst != ? AND kind IN ({q})", (rel, rel, *REACH_KINDS)))


def _linked(con, rel):
    """Files joined to `rel` by a stored link either way: the map's neighbours (D4 point 5)."""
    return {x for (x,) in con.execute("SELECT dst FROM edges WHERE src = ? UNION SELECT src FROM edges WHERE dst = ?",
                                      (rel, rel))} - {rel}


class _Bag:
    """Candidates being gathered: id -> [file, routes, distance rank, features]."""
    RANK = {"place": 0, "neighbour": 1, "beyond": 2}

    def __init__(self):
        self.c = {}

    def add(self, i, route, file, distance, **features):
        c = self.c.setdefault(i, [file, set(), distance, {}])
        c[1].add(route)
        if self.RANK[distance] < self.RANK[c[2]]:
            c[0], c[2] = file, distance
        c[3].update(features)


def entry_candidates(q, store, con, rarity, score_floor):
    bag = _Bag()
    for rel in q.places:
        for i in store.at_place(rel):
            bag.add(i, "place", rel, "place")
        for a in _areas(rel):
            for i in store.at_place(a):
                bag.add(i, "area", rel, "place")
        for d in _out(con, rel):
            for i in store.at_place(d):
                if not store.get(i).body_only:   # a claim that stays inside a body reaches only its place
                    bag.add(i, "reach", d, "neighbour")
    for kind, value in q.handles:
        hits = store.with_handle(kind, value)
        for i in hits:
            # "met before": the one settled entry for this very error (an ambiguous template, several entries, is not)
            met = kind == "tmpl" and len(hits) == 1 and store.get(i).state == "settled"
            bag.add(i, "met_before" if met else kind, None, "beyond")
    n = store.count()
    if n:
        cap = max(1, rarity * n)
        score, shared = {}, {}
        for x in sorted(q.idents):
            ids = store.with_handle("ident", x)
            if 0 < len(ids) <= cap:
                for i in ids:
                    score[i] = score.get(i, 0.0) + math.log(n / len(ids))
                    shared[i] = shared.get(i, 0) + 1
        for i, s in score.items():
            if score_floor is None or s >= score_floor:
                bag.add(i, "ident", None, "beyond", ident_score=s, ident_shared=shared[i])
    if q.text:
        for i, cov in store.by_words(q.text, PROSE_DEPTH):
            bag.add(i, "prose", None, "beyond", coverage=cov)
    return bag


def channel_h_fast(con, starts, asked_at) -> dict:
    """filefind's channel_h(con, starts, asked_at), the same floats summed in the same order, from the map's history
    read once (channel_h's joint_pairs runs a query per start file and event and keeps every pair: 5 to 30 s a call on
    the trial map). Per start file s in sorted order: a partner's kernel summed over s's events in file_events' order,
    once per touch row, then weighted by s and added to the partner's total; partners of one history class share
    these sums, and a start file that is a partner itself gets its own total (s is never its own partner)."""
    tree = cached(con, "tree")
    for s, w in starts.items():
        if s not in tree:
            raise KeyError(f"start file {s} is not a file of this store")
        if not (isinstance(w, (int, float)) and math.isfinite(w) and w > 0):
            raise ValueError(f"weight of {s} must be a positive finite number, got {w!r}")
    if asked_at is None:
        raise ValueError("asked_at is required: every count is a view at the question's moment")
    events, members, class_of, by_sha = cached(con, "touches")
    ss = sorted(set(starts))
    in_class = {}
    for s in ss:
        if s in class_of:
            in_class.setdefault(class_of[s], []).append(s)
    total, own = {}, {}
    for s in ss:
        acc = {}
        for sha, ctime, n in events.get(s, ()):
            k = kernel(n, age_days(asked_at, ctime))
            for x, m in by_sha.get(sha, ()):
                a = acc.get(x, 0.0)
                for _ in range(m):
                    a += k
                acc[x] = a
        w = starts[s]
        for x, a in acc.items():
            wa = w * a
            total[x] = total.get(x, 0.0) + wa
            for p in in_class.get(x, ()):
                if p != s:
                    own[p] = own.get(p, 0.0) + wa
    out = {p: v for x, v in total.items() for p in members[x] if p not in starts}
    out.update(own)
    return dict(sorted(out.items()))


def channel_l_fast(con, record, limit=TOP) -> list:
    """filefind's channel_l(con, record): the spans best by FTS5's bm25 for the OR of the text's words, ties by span
    id, the same scores. The word index is asked for its scores alone and the span ids come from the map read once:
    words.search's join read the spans table (which holds the code) for every matching row, 1 to 6 s a call."""
    terms = query_terms(record.text)
    if not terms:
        return []
    ids, files = cached(con, "span_n"), cached(con, "span_file")
    rows = _word_scores(con, " OR ".join(f'"{t}"' for t in terms), len(terms) >= L_SPLIT_TERMS)
    best = sorted((score, ids[r]) for r, score in rows if r in ids)[:limit]
    return [SpanHit(i, files[i], -score) for score, i in best]


def _word_scores(con, match, split):
    """[(rowid, bm25)] of the word index's rows that match. split: in L_THREADS rowid ranges at once, each on its own
    connection; bm25's counts (rows, rows per word, mean length) are the whole table's, so the rows and the scores are
    the same (test_steps.py; on the trial map, NOTES-1.2.md)."""
    sql = "SELECT rowid, bm25(words) FROM words WHERE words MATCH ?"
    f = _db_file(con)
    lo, hi = cached(con, "word_rows") if f else (None, None)
    if not split or lo is None:
        return con.execute(sql, (match,)).fetchall()
    step = (hi - lo) // L_THREADS + 1

    def part(i):
        c = sqlite3.connect(f"file:{f}?mode=ro", uri=True)
        try:
            return c.execute(sql + " AND rowid BETWEEN ? AND ?", (match, lo + i * step, lo + (i + 1) * step - 1)
                             ).fetchall()
        finally:
            c.close()

    with ThreadPoolExecutor(L_THREADS) as ex:
        return [r for rows in ex.map(part, range(L_THREADS)) for r in rows]


def channel_g_best(con, starts) -> dict:
    """{neighbour file: its largest n} over filefind's channel_g(con, starts) hits: all span_candidates keeps of
    them (a span's G is the largest n of its file's hits), from the map's links read once instead of ten queries per
    start file."""
    tree, links = cached(con, "tree"), cached(con, "links")
    best = {}
    for s in sorted(set(starts)):
        if s not in tree:
            raise KeyError(f"start file {s} is not a file of this store")
        for nb, n in links.get(s, {}).items():
            if nb not in best or n > best[nb]:
                best[nb] = n
    return best


def span_candidates(q, rec, con, time):
    """Code by mb-CHAN's untrained channels E, L, H, G and P (P in word form, by BM25 over messages). A file-level hit
    (H, G, P, a named path) stands as the file's skeleton span."""
    innermost = "last" if "most recent call last" in rec.text else "first"
    e = channel_e(con, rec, innermost)
    l_ = channel_l_fast(con, rec) if rec.text.strip() else []
    starts = {p: 1.0 for p in q.places}
    for n in rec.named:
        for p in n.paths:
            w = 1.0 / len(n.paths) if n.kind == "symbol" else 1.0
            starts[p] = max(starts.get(p, 0.0), w)
    for p in top_files([e_file_scores(e), file_scores(l_)], START_FILES) if (e or l_) else []:
        starts.setdefault(p, 1.0)
    asked = time.strftime(_TS)
    h = channel_h_fast(con, starts, asked) if starts else {}
    g = channel_g_best(con, starts) if starts else {}
    sims = bm25_scores(con, rec.text) if rec.text.strip() else {}
    p = channel_p(con, sims, asked) if sims else {}

    skel = cached(con, "skel")
    files = cached(con, "span_file")
    near = set().union(*(_linked(con, x) for x in q.places)) if q.places else set()
    bag = _Bag()

    def add(span, route, value):
        if span is None:
            return
        f = files[span]
        dist = "place" if f in q.places else "neighbour" if f in near else "beyond"
        old = bag.c.get(span, [None, None, None, {}])[3].get(route, 0.0)
        bag.add(span, route, f, dist, **{route: max(old, value)})

    for x in e:
        add(x.span_id or skel.get(x.file), "E", x.weight)
    for x in l_:
        add(x.span_id, "L", x.score)
    for f, w in h.items():
        add(skel.get(f), "H", w)
    for f, n in g.items():
        add(skel.get(f), "G", float(n))
    for f, v in p.items():
        if v > 0:
            add(skel.get(f), "P", v)
    return bag


# ---------------------------------------------------------------- step 3: the check of each candidate

def _not_when(e, text):
    t = " ".join(text.lower().split())
    return [d for d in e.not_when if " ".join(d.lower().split()) in t]


def check_entry(e, tree_blobs, tree_spans, text):
    """(labels, drop reason or None). Against the map of the work tree: every trace item's blob or span hash."""
    if e.state == "superseded":
        return (), f"superseded by {e.superseded_by}" if e.superseded_by else "superseded"
    labels = []
    for t in e.trace:
        now = tree_blobs.get(t.path) if t.span is None else tree_spans.get(t.span)
        if now != t.hash:
            labels.append(f"stale:{t.span or t.path}")
    if e.state == "stale" and not labels:
        labels.append("stale:marked")
    if e.state == "unconfirmed":
        labels.append("hint")
    if e.state in ("contested", "open", "cold"):
        labels.append(e.state)
    labels += [f"not_when:{d}" for d in _not_when(e, text)]
    return tuple(labels), None


def _binds(e, routes, labels):
    """J9 step 4: settled, its reach holds the act's place (or met before), and nothing in the check caps it. A ruling
    whose code changed still binds, labelled: a ruling is not about code state, and a miss lets a forbidden act
    through (KS 1.3, recall first)."""
    if e.state != "settled" or not routes & BINDING_ROUTES:
        return False
    caps = [x for x in labels if not (x.startswith("stale:") and e.kind == "ruling")]
    return not caps


# ---------------------------------------------------------------- the five steps' first four

def run(act, store, con, *, tree=None, manifest=Manifest(), rarity, score_floor, scrubber=None, code_channels=True):
    """code_channels False is the cheap path: the code channels E, L, H, G, P are not run, so there are no span
    candidates (their code stays in this module, for stage 4's ranker slot)."""
    scrub = scrubber if scrubber is not None else Scrubber.from_env(root=act.root)
    q, rec = question(act, con, scrub, manifest)
    ents = entry_candidates(q, store, con, rarity, score_floor)
    spans = span_candidates(q, rec, con, act.time) if code_channels else _Bag()

    tree = tree if tree is not None else con
    tree_blobs = cached(tree, "blobs")
    stable = cached(con, "span_ids")
    tree_spans = cached(tree, "stable_hash")
    binding, others, dropped = [], [], []

    for i, (file, routes, dist, feats) in sorted(ents.c.items()):
        if i in manifest.entries:
            dropped.append((i, "held"))
            continue
        e = store.get(i)
        labels, why = check_entry(e, tree_blobs, tree_spans, q.text)
        if why:
            dropped.append((i, why))
            continue
        if routes <= {"ident"} and "hint" not in labels:
            labels = ("hint",) + labels   # identifier candidates go as labelled hints (V section 3; D5 point 1)
        e = dataclasses.replace(e, claim=scrub(e.claim), body=scrub(e.body),
                                not_when=tuple(scrub(x) for x in e.not_when))   # return-time scrub (KS 5.4)
        c = Candidate("entry", i, file or (e.places[0] if e.places else None), frozenset(routes), dist, dict(feats),
                      labels, e)
        (binding if _binds(e, c.routes, labels) else others).append(c)

    for sid, (file, routes, dist, feats) in spans.c.items():
        sid_stable, h = stable[sid]
        if sid_stable in manifest.spans:
            dropped.append((sid_stable, "held"))
        elif tree_spans.get(sid_stable) != h:
            dropped.append((sid_stable, "changed in the work tree" if sid_stable in tree_spans else "gone"))
        else:
            others.append(Candidate("span", sid_stable, file, frozenset(routes), dist, dict(feats), (), None, h))

    rank = _Bag.RANK
    binding.sort(key=lambda c: (c.entry.kind != "ruling", rank[c.distance], c.id))
    others.sort(key=lambda c: (c.what, rank[c.distance], c.id))
    return Lookup(q, tuple(binding), tuple(others), tuple(sorted(dropped)))
