"""The test at entry (piece 2.2a, unit ct-gate): filing by a program (D7 points 1 and 2; A S2 as tuned: no model review
on the path, a program run per entry). The call and its result are in gate_iface.py; the rules and the choices in
NOTES-2.2a.md.

    gate = EntryGate(journal, scrubber)
    v = gate.file(claim, maps=(commit_map, worktree_map))

The tests run in this order, each on what the one before let through; the first that refuses ends the call having
written nothing:
1. scrub: every text of the claim, by the lookup's scrubber (KS 5.4; one scrubber); an error refuses (fail closed).
2. form (D7 2 i): one claim on one line, a kind, a job and a session, what it rests on (a place or a trace item; with no
   places the entry is filed at its place), lists as lists, handles of HANDLE_KINDS, a reason with a supersession.
3. names (D7 2 ii; D5 point 4): every place, the filing place and every trace path and span resolves in one of the
   maps; every entry named in supersedes or differs is held. Refused, with the nearest valid names.
4. repeat (D7 2 iii): a held entry of the same kind on a common key with the same claim (`words`): one `repeated`
   record on it, nothing filed.
5. contradiction (D7 2 iv): held entries, not superseded, on a common key whose claim is `opposed` and that the claim
   does not answer (supersedes or differs): put in front of the writer, nothing filed.
6. filed: unconfirmed (open for an open question) until a witness.
"""
from __future__ import annotations

import dataclasses
import difflib
import posixpath
import re
import sqlite3

from lookup import ENTRY_KINDS, HANDLE_KINDS, Trace
from lookup.steps import _index, cached
from .gate_iface import Gate, Verdict, journal_fields, scrub_claim
from .journal_iface import Repeat
from .jsonl import StoreError

NEAREST = 3                       # nearest valid names shown per unresolved name (D5 point 4)
NEAR_CUTOFF = 0.6                 # difflib's own default
NEG = frozenset({"not", "no", "never", "nor", "neither", "without"})
AUX = frozenset({"do", "does", "did"})          # so "beta does not return one" meets "beta returns one"
CONTRACT = {"cannot": "can", "can't": "can", "won't": "will", "shan't": "shall"}
TEXTS = ("places", "not_when", "supersedes", "differs")
_WORD = re.compile(r"[a-z0-9_]+(?:['.][a-z0-9_]+)*")


def _stem(w):
    if len(w) > 4 and (w.endswith(("ches", "shes")) or (w.endswith("es") and w[-3] in "sxz")):
        return w[:-2]
    if len(w) > 3 and w.endswith("s") and not w.endswith(("ss", "us", "is")):
        return w[:-1]
    return w


def words(text) -> tuple:
    """(the claim's words, its polarity): lower case, punctuation and spacing ignored, a light plural/verb stem, the
    auxiliary 'do' dropped; negations ('not', 'never', "n't", ...) taken out of the words, polarity = their count mod 2."""
    core, neg = [], 0
    for w in _WORD.findall(text.lower().replace("’", "'")):
        if w in NEG:
            neg += 1
            continue
        if w in CONTRACT:
            w, neg = CONTRACT[w], neg + 1
        elif w.endswith("n't"):
            w, neg = w[:-3], neg + 1
        if w not in AUX:
            core.append(_stem(w))
    return tuple(core), neg % 2


def opposed(a, b) -> bool:
    """The program rule for an opposed claim: the same statement with its polarity turned ('beta returns one', 'beta
    does not return one') or with one word changed ('beta returns two'; 'docker has 4 cpus')."""
    (x, p), (y, q) = words(a), words(b)
    if p != q:
        return x == y
    return len(x) == len(y) and sum(s != t for s, t in zip(x, y)) == 1


def _tree(con):
    """(files, areas, {stable span id: content hash}) of a map, read once per map file: every path of its tree, parsed
    or not (maps.core's ctree_unparsed), and every folder holding one, as 'pkg/'."""
    def make(c):
        files = set(cached(c, "tree"))
        try:
            files.update(p for (p,) in c.execute("SELECT path FROM ctree_unparsed"))
        except sqlite3.OperationalError:
            pass                  # a map not written by maps.core has no such table
        areas = set()
        for p in files:
            d = posixpath.dirname(p)
            while d and d + "/" not in areas:
                areas.add(d + "/")
                d = posixpath.dirname(d)
        return frozenset(files), frozenset(areas)
    files, areas = _index(con, "gate_tree", make)
    return files, areas, cached(con, "stable_hash")


def _form(c):
    """The reason the claim's form is refused, or None (D7 point 2 i)."""
    for k in ("places", "handles", "trace", "not_when", "supersedes", "differs"):
        if not isinstance(getattr(c, k), tuple):
            return f"{k} must be a list"
    if c.kind not in ENTRY_KINDS:
        return f"the kind is one of {ENTRY_KINDS}, not {c.kind!r}"
    if not isinstance(c.claim, str) or not c.claim.strip() or "\n" in c.claim or "\r" in c.claim:
        return "one claim per entry: the claim is one line of text (the body holds the rest)"
    for k in ("job", "session"):
        if not isinstance(getattr(c, k), str) or not getattr(c, k).strip():
            return f"{k} must be non-empty text"
    if not all(isinstance(x, str) and x for k in TEXTS for x in getattr(c, k)) or \
            not (c.place is None or isinstance(c.place, str)):
        return f"{', '.join(TEXTS)} and place are texts"
    if not all(isinstance(t, Trace) for t in c.trace):
        return "trace items are lookup.Trace"
    for h in c.handles:
        if len(h) != 2 or h[0] not in HANDLE_KINDS or not isinstance(h[1], str) or not h[1]:
            return f"a handle is (kind in {HANDLE_KINDS}, value), not {h!r}"
    if not c.places and not c.trace:
        return "what it rests on: a place or a trace item"
    if c.supersedes and not (isinstance(c.because, str) and c.because.strip()):
        return "a supersession says why (because)"
    return None


class EntryGate(Gate):
    """The test at entry over a journal (2.1), with the lookup's scrubber. See the module's text for the order."""

    def file(self, claim, maps=()) -> Verdict:
        try:
            c, kinds = scrub_claim(claim, self.scrub)
        except Exception as x:    # fail closed; the message is not shown, it may hold the value
            return Verdict("refused", reasons=(("scrub", type(x).__name__),))
        if not c.places and isinstance(c.places, tuple) and isinstance(c.place, str):
            c = dataclasses.replace(c, places=(c.place,))
        why = _form(c)
        if why:
            return Verdict("refused", reasons=(("form", why),), scrubbed=kinds)
        why, near = self._names(c, maps)
        if why:
            return Verdict("refused", reasons=tuple(("names", w) for w in why), nearest=near, scrubbed=kinds)
        held, mine = self._held(c), words(c.claim)
        for e in held:
            if e.kind == c.kind and words(e.claim) == mine:
                return self._repeat(e.id, c, kinds)
        answered = set(c.supersedes) | set(c.differs)
        conflicts = tuple(e for e in held
                          if e.state != "superseded" and e.id not in answered and opposed(e.claim, c.claim))
        if conflicts:
            return Verdict("contradicts", conflicts=conflicts, scrubbed=kinds)
        try:
            eid = self.journal.file(**journal_fields(c))
        except Repeat as r:
            return self._repeat(r.entry, c, kinds)
        except StoreError as x:
            return Verdict("refused", reasons=(("form", self.scrub(str(x))),), scrubbed=kinds)
        return Verdict("filed", eid, self.journal.marks(eid).state, scrubbed=kinds)

    def _repeat(self, eid, c, kinds):
        self.journal.record("repeated", eid, job=c.job, session=c.session, t=c.t)
        return Verdict("repeat", eid, self.journal.marks(eid).state, scrubbed=kinds)

    def _names(self, c, maps):
        """([why, ...], ((name, nearest), ...)) for the names that do not resolve; ([], ()) when all do."""
        if not maps:
            return ["no map to resolve the names on (the commit's map or the work tree's)"], ()
        trees = [_tree(m) for m in maps]
        bad = []
        for p in dict.fromkeys(c.places + ((c.place,) if c.place is not None else ())):
            part = 1 if p.endswith("/") else 0
            if p != "." and not any(p in t[part] for t in trees):
                bad.append(("place", p, part))
        for t in c.trace:
            if not any(t.path in x[0] for x in trees):
                bad.append(("trace path", t.path, 0))
            elif t.span is not None and not any(t.span in x[2] for x in trees):
                bad.append(("trace span", t.span, 2))
        why, near = [], []
        for what, name, part in bad:
            if part == 2:     # spans of the same file only: a map holds a great many spans
                pool = {s for x in trees for s in x[2] if s.startswith(name.split("#", 1)[0] + "#")}
            else:
                pool = set().union(*(x[part] for x in trees), *(x[1] for x in trees if what == "place"))
            why.append(f"{what} {name!r} is in neither map (the commit's, the work tree's)")
            near.append((name, tuple(difflib.get_close_matches(name, pool, NEAREST, NEAR_CUTOFF))))
        for x in dict.fromkeys(c.supersedes + c.differs):
            try:
                self.journal.marks(x)
            except KeyError:
                why.append(f"entry {x!r} is not held")
                held = self.journal._fold().recs        # the ids, for the nearest only
                near.append((x, tuple(difflib.get_close_matches(x, held, NEAREST, NEAR_CUTOFF))))
        return why, tuple(near)

    def _held(self, c):
        """The held entries on a key of the claim (its places; its handles but prose, which is matched by words),
        scrubbed as the lookup returns them (KS 5.4: scrub on return)."""
        j, s = self.journal, self.scrub
        ids = set().union(*(j.at_place(p) for p in c.places), *(j.with_handle(k, v) for k, v in c.handles if k != "prose"))
        return [dataclasses.replace(e, claim=s(e.claim), body=s(e.body), not_when=tuple(s(x) for x in e.not_when))
                for e in (j.get(i) for i in sorted(ids))]
