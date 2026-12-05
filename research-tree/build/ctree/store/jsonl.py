"""JsonlStore: a `lookup.Store` read from a JSON-lines file, with the prose word index in SQLite FTS5 (KS 3.3, 4.1)."""
from __future__ import annotations

import collections
import json
import math
import sqlite3

from lookup import Entry, Trace
from lookup.fake_store import words   # the same tokeniser as the interface's reference store: the same coverage contract

# KS 4.2's starting values (owner parameters, coverage units). The caller applies them; they are not tuned here.
THETA_LEAD, THETA_CAND, MU = 0.5, 0.3, 0.2
# FORMAT.md / D5 point 1: delivered whole and never ranked away when settled and one of these kinds.
BINDING_KINDS = ("ruling", "decision", "convention", "do_not_apply", "trap")


class StoreError(ValueError):
    """A line of the file, or the file as a whole, is not a valid store. The store is refused, never half read."""


def is_binding(e: Entry) -> bool:
    return e.state == "settled" and e.kind in BINDING_KINDS


def _entry(d) -> Entry:
    if not isinstance(d, dict):
        raise StoreError("not a JSON object")
    for k, t in (("places", list), ("handles", list), ("trace", list), ("not_when", list)):
        if not isinstance(d.get(k, []), t):
            raise StoreError(f"{k} must be a list")
    if not isinstance(d.get("body_only", False), bool):
        raise StoreError("body_only must be true or false")
    for k in ("id", "kind", "state", "claim"):
        if not isinstance(d.get(k), str) or not d[k]:
            raise StoreError(f"{k} must be a non-empty string")
    try:
        e = Entry(d["id"], d["kind"], d["state"], d["claim"], d.get("body") or "", tuple(d.get("places", [])),
                  d.get("body_only", False), tuple(tuple(h) for h in d.get("handles", [])),
                  tuple(Trace(t["path"], t["hash"], t.get("span")) for t in d.get("trace", [])),
                  tuple(d.get("not_when", [])), d.get("superseded_by"))
    except (ValueError, TypeError, KeyError) as x:
        raise StoreError(f"{type(x).__name__}: {x}") from None
    if "binding" in d and d["binding"] is not is_binding(e):   # FORMAT: a stored mark that differs is refused
        raise StoreError(f"stored binding {d['binding']!r} differs from settled-and-a-binding-kind ({is_binding(e)})")
    return e


def load(path) -> list:
    """The entries of a JSON-lines file, in file order. Blank lines are skipped; any other bad line refuses the file."""
    out, seen = [], set()
    with open(path, encoding="utf-8") as f:
        for n, raw in enumerate(f, 1):
            if not raw.strip():
                continue
            try:
                e = _entry(json.loads(raw))
            except (json.JSONDecodeError, StoreError) as x:
                raise StoreError(f"{path} line {n}: {x}") from None
            if e.id in seen:
                raise StoreError(f"{path} line {n}: entry {e.id} twice")
            seen.add(e.id)
            out.append(e)
    _check_links(out, path)
    return out


def _check_links(es, path):
    ids = {e.id for e in es}
    for e in es:
        if e.superseded_by is not None and e.superseded_by not in ids:
            raise StoreError(f"{path}: {e.id} superseded_by {e.superseded_by}, which the file does not hold")


def abstain(hits, theta_lead=THETA_LEAD, theta_cand=THETA_CAND, mu=MU) -> str:
    """KS 4.1 step 4 on the score-free part (b and c): 'lead' when the top coverage >= theta_lead and its margin over the
    second >= mu; 'candidate' when it is >= theta_cand; else 'miss'. A lead also needs a strong exact hit and a validated
    status (a and d): the caller's (1.1b's), so this is the most the word index can give."""
    if not hits:
        return "miss"
    top = hits[0][1]
    margin = top - (hits[1][1] if len(hits) > 1 else 0.0)
    if top >= theta_lead and margin >= mu:
        return "lead"
    return "candidate" if top >= theta_cand else "miss"


class JsonlStore:
    """Built once from entries (`JsonlStore.load(path)` reads a file). Prose documents are an entry's claim and its
    'prose' handles (as FakeStore: KS 3.3 'prose'); identifiers and the other handles are exact keys, not words."""

    def __init__(self, entries):
        self._e, self._place, self._handle, self._docs = {}, collections.defaultdict(set), collections.defaultdict(set), {}
        self._db = sqlite3.connect(":memory:", check_same_thread=False)
        self._db.execute("CREATE VIRTUAL TABLE prose USING fts5(w, tokenize=\"unicode61 tokenchars '_'\")")
        self._db.execute("CREATE VIRTUAL TABLE prose_v USING fts5vocab(prose, row)")
        for e in entries:
            if not isinstance(e, Entry):
                raise TypeError("entries must be Entry")
            if e.id in self._e:
                raise ValueError(f"entry {e.id} given twice")
            self._e[e.id] = e
            for p in e.places:
                self._place[p].add(e.id)
            for k, v in e.handles:
                self._handle[(k, v)].add(e.id)
            ws = words(" ".join((e.claim,) + e.values("prose")))
            self._docs[e.id] = set(ws)
            # rowid = position; the words are already the contract's tokens, so FTS5 only has to split on spaces
            self._db.execute("INSERT INTO prose(rowid, w) VALUES (?, ?)", (len(self._docs), " ".join(ws)))
        self._ids = list(self._docs)

    @classmethod
    def load(cls, path):
        return cls(load(path))

    def count(self) -> int:
        return len(self._e)

    def at_place(self, place: str) -> frozenset:
        return frozenset(self._place.get(place, ()))

    def with_handle(self, kind: str, value: str) -> frozenset:
        return frozenset(self._handle.get((kind, value), ()))

    def get(self, entry_id: str) -> Entry:
        return self._e[entry_id]

    def by_words(self, text: str, limit: int) -> list:
        q = set(words(text))
        n = len(self._e)
        if not q or not n:
            return []
        df = dict(self._db.execute(f"SELECT term, doc FROM prose_v WHERE term IN ({','.join('?' * len(q))})", sorted(q)))
        top = math.log(n + 1)   # the largest IDF: a word no entry holds stays in the denominator (KS 4.1 b)
        idf = {w: (math.log((n + 1) / df[w]) if w in df else top) for w in q}
        total = sum(idf.values())
        match = " OR ".join(f'"{w}"' for w in sorted(q & set(df)))
        rows = self._db.execute("SELECT rowid FROM prose WHERE prose MATCH ?", (match,)).fetchall() if match else []
        out = []
        for (r,) in rows:
            i = self._ids[r - 1]
            c = sum(idf[w] for w in q & self._docs[i]) / total
            if c > 0:
                out.append((i, c))
        out.sort(key=lambda x: (-x[1], x[0]))
        return out[:limit]

    def binding_ids(self) -> frozenset:
        return frozenset(i for i, e in self._e.items() if is_binding(e))

    def counts(self) -> dict:
        """Numbers only, for reports: entries, binding, by state, by kind, handles by kind."""
        es = self._e.values()
        return {"entries": len(self._e), "binding": len(self.binding_ids()),
                "by_state": dict(collections.Counter(e.state for e in es)),
                "by_kind": dict(collections.Counter(e.kind for e in es)),
                "handles": dict(collections.Counter(k for e in es for k, _ in e.handles))}
