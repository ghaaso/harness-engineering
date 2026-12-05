"""Invalidation by events (piece 2.2b, unit ct-invalidate; J7, D9 point 6, KS 5.1-5.2). NOTES-2.2b.md has the rules
on one page and the choices.

    from store.invalidate import on_landing
    on_landing(journal, repo, commit)      # after a commit lands on the line; base: its first parent (KS-P5)
    -> [(entry id, cause, ref)]            # the `invalidated` records written, cause "trace" or "escape"

A landing marks an entry due (2.1's `invalidated` record) for one of two reasons, both read from the maps before and
after it, never from a clock:
  trace   the landing changed an item the entry rests on (a span by its stable id and hash, or a file by its blob)
          and the item now differs from the entry's trace;
  escape  the landing changed a file in a way that reaches outside its bodies (a signature, a definition added or
          removed, an import, code outside every definition, a file added or removed), and the entry's reach holds a
          user of a changed name (J7). Reach is the lookup's own: the entry's places and areas, and, unless
          body_only, the files that use one of its places by the map's links, one hop.
What clears due is 2.1's: the next witness. A clock only orders re-checks (J7); none is read here.
"""
from __future__ import annotations

import os
import re
import sqlite3
import subprocess
from types import SimpleNamespace

from maps import map_at, refresh_at, span_ids
from filefind.stores.build import DEFINITION_KINDS
from lookup.iface import REACH_KINDS
from lookup.steps import _areas, _out

ALL = "all"   # the names a change reached cannot be told: every user of the file is a user of the change


def _git(repo, *args) -> bytes:
    return subprocess.run(["git", "-C", repo, *args], check=True, capture_output=True,
                          env={**os.environ, "GIT_OPTIONAL_LOCKS": "0"}).stdout


def _read(path):
    """What invalidation reads from one map, read once."""
    con = sqlite3.connect(f"file:{path}?mode=ro", uri=True)
    stable = span_ids(con)
    m = SimpleNamespace(con=con, blobs=dict(con.execute("SELECT path, blob FROM files")), items={}, defs={},
                        skel={}, imports={}, names={}, users={})
    for sid, file, kind, symbol, a, b in con.execute("SELECT id, file, kind, symbol, start_line, end_line FROM spans"):
        st, h = stable[sid]
        m.items[st] = h
        if kind == "skeleton":
            m.skel[file] = h
        elif kind in DEFINITION_KINDS:
            m.defs.setdefault(file, {})[st] = (symbol, a, b, h)
    for file, text in con.execute("SELECT file, text FROM imports ORDER BY file, line"):
        m.imports.setdefault(file, []).append(text)
        m.names.setdefault(file, set()).update(re.findall(r"\w+", text))
    for file, name in con.execute("SELECT file, name FROM refs"):
        m.names.setdefault(file, set()).add(name)
    q = ",".join("?" * len(REACH_KINDS))
    for src, dst in con.execute(f"SELECT DISTINCT src, dst FROM edges WHERE src != dst AND kind IN ({q})",
                                REACH_KINDS):
        m.users.setdefault(dst, set()).add(src)
    return m


def _outside(text, defs):
    """The file's lines that lie in no definition span: module-level code, which no body holds."""
    inside = {n for _, a, b, _ in defs.values() for n in range(a, b + 1)}
    return [x for n, x in enumerate(text.split("\n"), 1) if n not in inside]


def escape(b, a, path, text):
    """How a landed change of `path` reaches out (kit v2's classing, by the map): None when it stays inside its
    bodies; else the names it changed, or ALL when they cannot be told."""
    if path not in b.skel or path not in a.skel:
        return ALL                                  # added, removed, or not parsed: no bodies to stay inside
    bd, ad = b.defs.get(path, {}), a.defs.get(path, {})
    if b.imports.get(path) != a.imports.get(path) or \
            _outside(text(b.blobs[path]), bd) != _outside(text(a.blobs[path]), ad):
        return ALL
    if b.skel[path] == a.skel[path]:
        return None                                 # path, imports and every signature as they were: bodies only
    gone = (None,) * 4
    changed = {k for k in bd.keys() | ad.keys() if bd.get(k, gone)[3] != ad.get(k, gone)[3]}
    return frozenset(n for k in changed for s in [(bd.get(k) or ad[k])[0]] for n in (s, s.rsplit(".", 1)[-1]))


def _users(b, a, path, names):
    """Other files linked to `path` that name a changed name (any, for ALL), in the map before or after."""
    return {u for m in (b, a) for u in m.users.get(path, ())
            if names is ALL or m.names.get(u, set()) & names}


def _reaching(journal, m, u):
    """Entries whose reach holds file `u`: as the lookup brings entries to an act at `u` by place, area and reach."""
    ids = set(journal.at_place(u))
    for x in _areas(u):
        ids |= journal.at_place(x)
    for g in _out(m.con, u):
        ids |= {i for i in journal.at_place(g) if not journal.get(i).body_only}
    return ids


def invalidate(journal, b, a, tag, text):
    """Write `invalidated` for every entry the change from map b to map a touches or escapes to; -> the records."""
    f = journal._fold()
    hit = {}
    for eid in sorted(f.recs):
        if f.m[eid]["superseded_by"]:
            continue
        for t in f.recs[eid]["trace"]:
            key, kind = (t["span"], "items") if t["span"] else (t["path"], "blobs")
            before, after = getattr(b, kind).get(key), getattr(a, kind).get(key)
            if before != after and after != t["hash"]:
                hit[eid] = ("trace", f"{tag} changed {key}")
                break
    for path in sorted(p for p in b.blobs.keys() | a.blobs.keys() if b.blobs.get(p) != a.blobs.get(p)):
        names = escape(b, a, path, text)
        if names is not None:
            for u in sorted(_users(b, a, path, names)):
                said = "code outside its definitions" if names is ALL else ", ".join(sorted(names))
                for eid in sorted(_reaching(journal, a if u in a.blobs else b, u)):
                    if eid not in hit and not f.m[eid]["superseded_by"]:
                        hit[eid] = ("escape", f"{tag} {path} escapes ({said}) to its user {u}")
    out = []
    for eid in sorted(hit):
        cause, ref = hit[eid]
        if journal.marks(eid).due != (cause, ref):     # the same landing read again writes nothing
            journal.record("invalidated", eid, cause=cause, ref=ref)
            out.append((eid, cause, ref))
    return out


def on_landing(journal, repo, commit, base=None):
    """Mark due what the landed `commit` changes, against `base` (default its first parent, KS-P5: never the
    merge base). -> [(entry id, cause, ref)] written. A root commit has nothing before it: nothing is marked."""
    commit = _git(repo, "rev-parse", "--verify", commit).decode().strip()
    if base is None:
        try:
            base = _git(repo, "rev-parse", "--verify", "-q", f"{commit}^1").decode().strip()
        except subprocess.CalledProcessError:
            return []
    b, a = _read(map_at(repo, base)), _read(refresh_at(repo, commit, base))
    seen = {}

    def text(oid):
        if oid not in seen:
            seen[oid] = _git(repo, "cat-file", "blob", oid).decode("utf-8", "replace")
        return seen[oid]
    try:
        return invalidate(journal, b, a, commit[:12], text)
    finally:
        b.con.close(), a.con.close()
