"""J9 steps 1 to 4 (piece 1.1a, unit ct-lookup-a): the question record with the scrubber, the candidates by reach,
keys and code channels, the check of each candidate, binding first. `iface.lookup` calls `run`.
Choices where the design is silent are in NOTES-1.1a.md, "Choices"; each is one constant or one function here.
"""
from __future__ import annotations

import dataclasses
import math
import posixpath
import re

import sys

import maps.core  # noqa: F401  first: it makes filefind.stores importable without numpy
import filefind.stores.links as _links

# maps.core enters filefind.stores without its __init__ (no numpy in the image), so the two names channel G imports
# from the package are put on it here, unchanged, from their own module.
for _n in ("DIRECTED", "neighbors"):
    if not hasattr(sys.modules["filefind.stores"], _n):
        setattr(sys.modules["filefind.stores"], _n, getattr(_links, _n))

from filefind.channels import TOP, channel_e, channel_g, channel_h, channel_l, channel_p, e_file_scores, file_scores
from filefind.channels import bm25_scores, top_files
from filefind.question.names import NameTable, NSpan
from filefind.question.record import parse_question
from maps import span_ids

from counts.replay import err_idents

from .iface import (REACH_KINDS, Candidate, Lookup, Manifest, Question, command_context, holds, stem, template)
from .scrub import Scrubber

PROSE_DEPTH = 20     # the prose route's internal depth (KS 4.1 step 4: "internal depth 20")
START_FILES = 5      # H and G start from the named files and the top five files of E and L fused (M1; mb-CHAN point 1)
BINDING_ROUTES = frozenset({"place", "area", "reach", "met_before"})  # reach holds the act's place, or met before
_TS = "%Y-%m-%dT%H:%M:%S.%fZ"


# ---------------------------------------------------------------- step 1: the question record

def _names(con) -> NameTable:
    # shortcut: the name table is read from the whole map at every call; cache it per map if 1.7's time per act asks.
    files = [p for (p,) in con.execute("SELECT path FROM files")]
    spans = [NSpan(*r) for r in con.execute(
        "SELECT id, file, symbol, kind, start_line, end_line FROM spans WHERE kind != 'skeleton'")]
    return NameTable(files, spans)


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
    r = con.execute("SELECT name FROM refs WHERE file = ? AND line BETWEEN ? AND ?", (rel, lo, hi))
    return frozenset(x for (x,) in d) | frozenset(x for (x,) in r)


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


def span_candidates(q, rec, con, time):
    """Code by mb-CHAN's untrained channels E, L, H, G and P (P in word form, by BM25 over messages). A file-level hit
    (H, G, P, a named path) stands as the file's skeleton span."""
    innermost = "last" if "most recent call last" in rec.text else "first"
    e = channel_e(con, rec, innermost)
    l_ = channel_l(con, rec) if rec.text.strip() else []
    starts = {p: 1.0 for p in q.places}
    for n in rec.named:
        for p in n.paths:
            w = 1.0 / len(n.paths) if n.kind == "symbol" else 1.0
            starts[p] = max(starts.get(p, 0.0), w)
    for p in top_files([e_file_scores(e), file_scores(l_)], START_FILES) if (e or l_) else []:
        starts.setdefault(p, 1.0)
    asked = time.strftime(_TS)
    h = channel_h(con, starts, asked) if starts else {}
    g = channel_g(con, list(starts)) if starts else []
    sims = bm25_scores(con, rec.text) if rec.text.strip() else {}
    p = channel_p(con, sims, asked) if sims else {}

    skel = dict(con.execute("SELECT file, id FROM spans WHERE kind = 'skeleton'"))
    files = dict(con.execute("SELECT id, file FROM spans"))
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
    for x in g:
        add(skel.get(x.neighbor), "G", float(x.n))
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

def run(act, store, con, *, tree=None, manifest=Manifest(), rarity, score_floor, scrubber=None):
    scrub = scrubber if scrubber is not None else Scrubber.from_env(root=act.root)
    q, rec = question(act, con, scrub, manifest)
    ents = entry_candidates(q, store, con, rarity, score_floor)
    spans = span_candidates(q, rec, con, act.time)

    tree = tree if tree is not None else con
    tree_blobs = dict(tree.execute("SELECT path, blob FROM files"))
    stable = span_ids(con)
    tree_spans = dict(span_ids(tree).values())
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
