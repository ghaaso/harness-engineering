"""The gate at entry: its call and its result (piece 2.2a, unit ct-gate-iface). What 2.3b calls when a session files an
entry at a place boundary, and what the witness feed and a lens call. NOTES-2.2a.md has it on one page.

    gate = EntryGate(journal, scrubber)     # store.gate (unit ct-gate); FakeGate(journal) in tests: no map, no test
    v = gate.file(Claim(kind="finding", claim="beta returns one", job="job-1", session="s1", place="pkg/b.py"),
                  maps=(commit_map, worktree_map))        # open mb-STORES maps (sqlite3); a name resolves in either
    v.outcome == "filed"        # v.entry, unconfirmed (open for an open question) until a witness
    v.outcome == "repeat"       # v.entry is the held entry; one `repeated` record on it, never a witness
    v.outcome == "contradicts"  # v.conflicts: answer each (supersedes + because, or differs) and file again
    v.outcome == "refused"      # v.reasons, v.nearest: nothing was written; fix and file again
    gate.witness(eid, "check" | "use" | "owner", ref)    # D7 point 3
    gate.lens(eid, agrees, ref, because)                 # J5 (d): agreement adds nothing, disagreement is a mark against
    gate.against(eid, "check" | "correction", ref, because)

The writer's answer to a contradiction is the same claim with `supersedes` (and `because`) or `differs` naming the
conflicts: `dataclasses.replace(claim, differs=tuple(c.id for c in v.conflicts))`.
"""
from __future__ import annotations

import dataclasses
import re
from typing import Optional

from lookup import Trace
from lookup.scrub import Scrubber
from .journal_iface import Repeat
from .jsonl import StoreError

OUTCOMES = ("filed", "repeat", "contradicts", "refused", "recorded", "ignored")
TESTS = ("scrub", "form", "names", "witness")     # what a refusal names: the test at entry that refused, or a record's
_PLACEHOLDER = re.compile(r"<[a-z-]+>")


@dataclasses.dataclass(frozen=True)
class Claim:
    """One entry as a session files it (D7 point 1: filed as written): Journal.file's keywords. Raw: the gate scrubs
    every text in it first. place: where it was filed (the place boundary); places: its place keys (none given: the
    gate files it at `place`). trace: lookup.Trace items the program attached. supersedes + because, differs: the
    writer's answer to a contradiction (D7 point 2 iv)."""
    kind: str
    claim: str
    job: str
    session: str
    body: str = ""
    places: tuple = ()
    body_only: bool = False
    handles: tuple = ()
    trace: tuple = ()
    not_when: tuple = ()
    place: Optional[str] = None
    supersedes: tuple = ()
    differs: tuple = ()
    because: str = ""
    slug: Optional[str] = None
    t: Optional[str] = None


@dataclasses.dataclass(frozen=True)
class Verdict:
    """outcome: OUTCOMES. entry: the id filed, the held id a repeat repeats, or the id a witness call named.
    state: that entry's state after the call (lookup.STATES). reasons: (test, text) of a refusal, text scrubbed.
    nearest: (name, (nearest valid names, ...)) for each name that did not resolve (D5 point 4). conflicts: the held
    lookup.Entry items a contradiction puts in front of the writer. scrubbed: the placeholder kinds the scrubber put
    into the claim (`<secret>`, `<jwt>`, ...), never a value (KS 5.4)."""
    outcome: str
    entry: Optional[str] = None
    state: Optional[str] = None
    reasons: tuple = ()
    nearest: tuple = ()
    conflicts: tuple = ()
    scrubbed: tuple = ()

    def __post_init__(self):
        if self.outcome not in OUTCOMES:
            raise ValueError(f"a verdict's outcome is one of {OUTCOMES}, not {self.outcome!r}")


def _walk(v, scrub, kinds):
    if isinstance(v, str):
        out = scrub(v)
        if out != v:
            kinds.update(set(_PLACEHOLDER.findall(out)) - set(_PLACEHOLDER.findall(v)))
        return out
    if isinstance(v, (tuple, list)):
        return tuple(_walk(x, scrub, kinds) for x in v)
    if isinstance(v, Trace):
        return Trace(*(_walk(x, scrub, kinds) for x in (v.path, v.hash, v.span)))
    return v


def scrub_claim(claim: Claim, scrub) -> tuple:
    """(the claim with every text in it scrubbed, the placeholder kinds put in). One scrub step for every field, so no
    field is forgotten; `scrub` is the lookup's Scrubber, so a text is scrubbed the same way on both paths. An error in
    the scrubber is raised, never caught: nothing unscrubbed is filed (KS 5.4: fail closed on write)."""
    kinds = set()
    out = dataclasses.replace(claim, **{f.name: _walk(getattr(claim, f.name), scrub, kinds)
                                        for f in dataclasses.fields(claim)})
    return out, tuple(sorted(kinds))


def journal_fields(claim: Claim) -> dict:
    return {f.name: getattr(claim, f.name) for f in dataclasses.fields(claim)}


class Gate:
    """The gate's calls over a journal (store.journal_iface.Journal). file() is the test at entry (store.gate); the
    witness calls are shared: each scrubs its text and appends one record, or refuses having appended nothing."""

    def __init__(self, journal, scrubber):
        self.journal, self.scrub = journal, scrubber

    def file(self, claim: Claim, maps=()) -> Verdict:
        raise NotImplementedError

    def witness(self, entry, by, ref, t=None) -> Verdict:
        """A witness (D7 point 3): a check that passed citing the entry, a use followed by a passing check, the owner's
        word. Never a lens (J5): the journal refuses one (WITNESS_BY); a lens's reading goes through lens()."""
        return self._record("witnessed", entry, t, by=by, ref=ref)

    def lens(self, entry, agrees, ref, because="", t=None) -> Verdict:
        """A lens's reading (J5 d): agreement adds nothing; disagreement is a mark against, by 'lens'."""
        if agrees:
            try:
                return Verdict("ignored", entry, self.journal.marks(entry).state)
            except KeyError:
                return Verdict("refused", entry, reasons=(("witness", f"no entry {entry}"),))
        return self.against(entry, "lens", ref, because, t)

    def against(self, entry, by, ref, because, t=None) -> Verdict:
        """A mark against (D7 point 4): a delivered, used entry followed by a failed check or a correction; a lens."""
        return self._record("against", entry, t, by=by, ref=ref, because=because)

    def _record(self, rec, entry, t, **fields):
        fields = {k: self.scrub(v) for k, v in fields.items()}
        try:
            self.journal.record(rec, entry, t=t, **fields)
        except StoreError as x:
            return Verdict("refused", entry, reasons=(("witness", self.scrub(str(x))),))
        return Verdict("recorded", entry, self.journal.marks(entry).state)


class FakeGate(Gate):
    """For 2.3b's tests: no map and no test at entry. Each file() call is kept in `calls` as (claim, maps); scripted
    verdicts are returned in order; with none left, the claim is scrubbed and filed as given, or is a repeat of the same
    content held, or is refused for its form by the journal."""

    def __init__(self, journal, verdicts=(), scrubber=None):
        super().__init__(journal, scrubber or Scrubber(()))
        self.calls, self.verdicts = [], list(verdicts)

    def file(self, claim: Claim, maps=()) -> Verdict:
        self.calls.append((claim, tuple(maps)))
        if self.verdicts:
            return self.verdicts.pop(0)
        c, kinds = scrub_claim(claim, self.scrub)
        try:
            eid = self.journal.file(**journal_fields(c))
        except Repeat as r:
            self.journal.record("repeated", r.entry, job=c.job, session=c.session, t=c.t)
            return Verdict("repeat", r.entry, self.journal.marks(r.entry).state, scrubbed=kinds)
        except StoreError as x:
            return Verdict("refused", reasons=(("form", str(x)),), scrubbed=kinds)
        return Verdict("filed", eid, self.journal.marks(eid).state, scrubbed=kinds)
