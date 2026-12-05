"""The latest-wins arm's gate (piece 2.3b, unit ct-place-store; JOB.md section 8 item 14, D7's alternative (a)): a filed
entry is settled at once, and a new entry on the same key replaces the older one. No test at entry beyond the form, no
witness, no invalidation, no mark against.

The key (JOB.md's suggestion): the same place (a place key both hold) and an overlapping `ident` handle. An entry with
no ident never replaces and is never replaced. The owner's entries (an owner witness) are never replaced by the key.
Settled at once means one `check` witness, ref "latest-wins"; a ruling or an open question is not settled by one (the
journal's rule: only the owner's word settles a ruling), so it stays a hint or an open question.
"""
from __future__ import annotations

from .gate import _form
from .gate_iface import Gate, Verdict, journal_fields, scrub_claim
from .journal_iface import Repeat
from .jsonl import StoreError

REF = "latest-wins"


def owner_settled(journal, eid) -> bool:
    return any(by == "owner" for by, _ in journal.marks(eid).witnesses)


class LatestGate(Gate):
    def file(self, claim, maps=()) -> Verdict:
        try:
            c, kinds = scrub_claim(claim, self.scrub)
        except Exception as x:    # fail closed, as the tested arm's gate does
            return Verdict("refused", reasons=(("scrub", type(x).__name__),))
        if not c.places and isinstance(c.places, tuple) and isinstance(c.place, str):
            c = type(c)(**{**journal_fields(c), "places": (c.place,)})
        why = _form(c)
        if why:
            return Verdict("refused", reasons=(("form", why),), scrubbed=kinds)
        j, mine = self.journal, {v for k, v in c.handles if k == "ident"}
        old = set(c.supersedes)
        if mine:
            for p in c.places:
                for i in j.at_place(p):
                    e = j.get(i)
                    if e.state != "superseded" and not owner_settled(j, i) and mine & {v for k, v in e.handles if k == "ident"}:
                        old.add(i)
        if old - set(c.supersedes):
            c = type(c)(**{**journal_fields(c), "supersedes": tuple(sorted(old)),
                           "because": c.because or "latest wins: the same place and an overlapping ident"})
        try:
            eid = j.file(**journal_fields(c))
        except Repeat as r:
            return Verdict("repeat", r.entry, j.marks(r.entry).state, scrubbed=kinds)
        except StoreError as x:
            return Verdict("refused", reasons=(("form", self.scrub(str(x))),), scrubbed=kinds)
        if c.kind not in ("ruling", "open_question"):
            j.record("witnessed", eid, by="check", ref=REF)
        return Verdict("filed", eid, j.marks(eid).state, scrubbed=kinds)

    def lens(self, entry, agrees, ref, because="", t=None) -> Verdict:
        """No marks against in this arm (JOB.md item 14): a lens's reading is ignored."""
        return Verdict("ignored", entry, self.journal.marks(entry).state)

    def against(self, entry, by, ref, because, t=None) -> Verdict:
        return Verdict("ignored", entry, self.journal.marks(entry).state)
