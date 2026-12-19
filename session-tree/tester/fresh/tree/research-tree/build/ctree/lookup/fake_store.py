"""A hand-made store for tests (the store's side of the interface; 1.4 builds the real one over 1.5's file)."""
from __future__ import annotations

import math
import re
from collections import defaultdict

from .iface import Entry

_WORD = re.compile(r"[a-z0-9_]{3,}")


def words(text: str) -> list:
    """The prose index's words: lowercase runs of letters, digits and '_' of three or more characters."""
    return _WORD.findall((text or "").lower())


class FakeStore:
    """In memory, built once from entries. Prose documents are an entry's claim and its 'prose' handles."""

    def __init__(self, entries):
        self._e = {}
        self._place = defaultdict(set)
        self._handle = defaultdict(set)
        self._docs = {}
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
            self._docs[e.id] = set(words(" ".join((e.claim,) + e.values("prose"))))
        self._df = defaultdict(int)
        for ws in self._docs.values():
            for w in ws:
                self._df[w] += 1

    def count(self) -> int:
        return len(self._e)

    def at_place(self, place: str) -> frozenset:
        return frozenset(self._place.get(place, ()))

    def with_handle(self, kind: str, value: str) -> frozenset:
        return frozenset(self._handle.get((kind, value), ()))

    def by_words(self, text: str, limit: int) -> list:
        q = set(words(text))
        n = len(self._e)
        if not q or not n:
            return []
        top = math.log(n + 1)  # the largest IDF: a word no entry holds
        idf = {w: (math.log((n + 1) / self._df[w]) if self._df.get(w) else top) for w in q}
        total = sum(idf.values())
        out = []
        for i, ws in self._docs.items():
            c = sum(idf[w] for w in q & ws) / total
            if c > 0:
                out.append((i, c))
        out.sort(key=lambda x: (-x[1], x[0]))
        return out[:limit]

    def get(self, entry_id: str) -> Entry:
        return self._e[entry_id]
