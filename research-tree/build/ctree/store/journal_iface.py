"""The store's journal and index: the interface (piece 2.1, unit ct-journal-iface). What 2.2a (filing, the test at
entry, the witness states), 2.2b (invalidation, the refusal class) and 2.3 (the entry at the place boundary, the witness
feed) call and get. NOTES-2.1.md has it on one page, with the marks, who sets each, and the choices.

    j = FakeJournal()             # in memory; store.journal.JournalStore is the same over the home's journal file
    eid = j.file(kind="finding", claim="beta returns one", places=("pkg/b.py",), job="job-1", session="s1")
    j.record("witnessed", eid, by="check", ref="pytest pkg/test_b.py@abc123")
    j.get(eid).state == "settled"     # j is a lookup.Store: count, at_place, with_handle, by_words, get
    j.marks(eid); j.filed_by("job-1"); j.checks()

The journal is a list of records, each appended once and never changed. The index is the fold of the records in
journal order and of nothing else (KS 3.1): `Fold.apply` checks a record whole before it changes anything, so a refused
record leaves no trace, and a journal that holds a bad record is refused.
"""
from __future__ import annotations

import dataclasses
import datetime as dt
import hashlib
import json
import re
from typing import Optional

from lookup import ENTRY_KINDS, Entry, Trace
from lookup.iface import _rel
from .jsonl import JsonlStore, StoreError

# ---- set points (D10; S9: a comparison test freezes them for its own duration)
WITNESSES = {k: 1 for k in ENTRY_KINDS}  # distinct witnesses by check or use that settle an entry of a kind (D7 point 3)
WITNESSES["ruling"] = None               # a ruling is settled by the owner's word only (D7 point 3; J4)
CONTEST_AT = 1                           # distinct marks against that make an entry contested (D7 point 4; J5)

# ---- vocabularies
WITNESS_BY = ("check", "use", "owner")          # D7 point 3; never a lens (J5)
AGAINST_BY = ("lens", "check", "correction")    # J5 (d); D7 point 4: used, then a failed check or a correction
CAUSES = ("trace", "escape")                    # J7: a footprint item differs from its trace; a change escapes its body
CHECK_TESTS = ("control_pair", "mutants", "self_match", "selectivity")   # J4; KS 3.3, 3.4: all four pass to refuse
CONTENT = ("kind", "claim", "body", "places", "body_only", "handles", "trace", "not_when")
RECORDS = {   # record kind -> its fields, beside rec, entry and t, which every record has; no other field is taken
    "filed": CONTENT + ("job", "session", "place", "supersedes", "differs", "because"),
    "witnessed": ("by", "ref"),
    "repeated": ("job", "session"),
    "against": ("by", "ref", "because"),
    "invalidated": ("cause", "ref"),
    "check_proposed": ("check",),
    "check_passed": ("check", "tests"),
    "check_failed": ("because",),
    "cold": ("ref",),          # 3a.2 (D9 point 5): upkeep's mark on an unconfirmed entry whose marks of worth ran out
}


class Repeat(StoreError):
    """The same content is held already (D7 point 2 iii): not filed as new. `entry` is the id that holds it."""

    def __init__(self, entry):
        super().__init__(f"the same content is held as {entry}")
        self.entry = entry


@dataclasses.dataclass(frozen=True)
class Marks:
    """An entry's marks, folded from its records. state: what the Store gives as Entry.state (lookup.STATES).
    witnesses: (by, ref) distinct, in journal order. repeats: repeats filed of it (never witnesses). against:
    (by, ref, because) distinct by (by, ref). due: (cause, ref) of an invalidation no witness has followed, or ().
    check: the refusal class, None, 'proposed', 'armed' or 'disarmed'; act_check: the latest proposed check.
    job, session, place: the episode it was filed in; seq: its order of filing. cold: upkeep's cold mark holds (3a.2):
    the entry is out of the lists searched by default and reachable by its id."""
    state: str
    witnesses: tuple = ()
    repeats: int = 0
    against: tuple = ()
    due: tuple = ()
    superseded_by: Optional[str] = None
    supersedes: tuple = ()
    differs: tuple = ()
    check: Optional[str] = None
    act_check: Optional[dict] = None
    job: str = ""
    session: str = ""
    place: Optional[str] = None
    seq: int = 0
    cold: bool = False


def canonical(obj) -> str:
    """The journal's form of a record: JSON, keys sorted, no spaces, UTF-8 (KS 3.1)."""
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False)


def digest(rec) -> str:
    """sha256 of an entry's content: kind, claim, body, places, trace (trial/FORMAT.md's id rule)."""
    return hashlib.sha256(canonical({k: rec[k] for k in ("kind", "claim", "body", "places", "trace")}).encode()).hexdigest()


def _slug(text) -> str:
    return "-".join(re.findall(r"[a-z0-9]+", text.lower())[:4])[:40].strip("-") or "entry"


def _text(v, what):
    if not isinstance(v, str) or not v.strip():
        raise StoreError(f"{what} must be non-empty text")


def _state(kind, m, witnesses=None, contest_at=None) -> str:
    witnesses = WITNESSES if witnesses is None else witnesses
    contest_at = CONTEST_AT if contest_at is None else contest_at
    owner = any(by == "owner" for by, _ in m["witnesses"])
    if m["superseded_by"]:
        return "superseded"
    if kind == "open_question":
        return "open"                       # answered by a superseding entry, not settled
    if owner:
        return "settled"                    # the owner's word: only a superseding entry undoes it
    if len(m["against"]) >= contest_at:
        return "contested"
    if m["due"]:
        return "stale"
    need = witnesses.get(kind)
    if need is not None and sum(by != "owner" for by, _ in m["witnesses"]) >= need:
        return "settled"
    return "cold" if m.get("cold") else "unconfirmed"     # D9 point 5: only an unconfirmed entry goes cold


class Fold:
    """The index's state: a pure function of the records applied, in order."""

    def __init__(self, witnesses=None, contest_at=None):
        self.recs, self.m, self.by_digest, self.n = {}, {}, {}, 0   # id -> filed record; id -> marks; digest -> id
        self.witnesses, self.contest_at = witnesses, contest_at    # set points (3a.2): None is the module's start value

    def state(self, eid) -> str:
        return _state(self.recs[eid]["kind"], self.m[eid], self.witnesses, self.contest_at)

    def apply(self, r):
        """Check the record whole against the fold, then apply it. StoreError (Repeat for held content) otherwise."""
        try:
            change = self._check(r)
        except StoreError:
            raise
        except (KeyError, TypeError, ValueError, AttributeError) as x:
            raise StoreError(f"{type(x).__name__}: {x}") from None
        change()
        self.n += 1

    def _check(self, r):
        """-> the change to make, having refused anything wrong in the record."""
        rec = r.get("rec") if isinstance(r, dict) else None
        if rec not in RECORDS:
            raise StoreError(f"not a record kind the journal takes: {rec!r}")
        want = {"rec", "entry", "t"} | set(RECORDS[rec])
        if set(r) != want:
            raise StoreError(f"{rec} record: fields {sorted(set(r) ^ want)} missing or not taken")
        eid, m = r["entry"], self.m.get(r["entry"])
        _text(r["t"], "t")
        if rec == "filed":
            return self._filed(r)
        if m is None:
            raise StoreError(f"{rec} for an entry the journal does not hold: {eid}")
        if rec == "witnessed":
            if r["by"] not in WITNESS_BY:
                raise StoreError(f"a witness is by one of {WITNESS_BY}, not {r['by']!r}")
            _text(r["ref"], "ref")
            w = (r["by"], r["ref"])
            return lambda: (m["witnesses"].append(w) if w not in m["witnesses"] else None, m.update(due=(), cold=False))
        if rec == "repeated":
            _text(r["job"], "job"), _text(r["session"], "session")
            return lambda: m.update(repeats=m["repeats"] + 1, cold=False)     # a mark of worth warms it (D9 point 5)
        if rec == "cold":
            _text(r["ref"], "ref")
            if self.state(eid) != "unconfirmed":
                raise StoreError(f"only an unconfirmed entry goes cold (D9 point 5); {eid} is {self.state(eid)}")
            return lambda: m.update(cold=True)
        if rec == "against":
            if r["by"] not in AGAINST_BY:
                raise StoreError(f"a mark against is by one of {AGAINST_BY}, not {r['by']!r}")
            _text(r["ref"], "ref"), _text(r["because"], "because")
            a = (r["by"], r["ref"], r["because"])
            return lambda: None if a[:2] in [x[:2] for x in m["against"]] else m["against"].append(a)
        if rec == "invalidated":
            if r["cause"] not in CAUSES:
                raise StoreError(f"an invalidation's cause is one of {CAUSES} (J7: events only), not {r['cause']!r}")
            _text(r["ref"], "ref")
            return lambda: m.update(due=(r["cause"], r["ref"]))
        if rec == "check_proposed":
            if not isinstance(r["check"], dict) or not r["check"]:
                raise StoreError("a proposed check is a non-empty act check")
            return lambda: m.update(check="proposed", act_check=r["check"])
        if rec == "check_passed":
            if m["check"] != "proposed" or r["check"] != m["act_check"]:
                raise StoreError(f"check_passed must name the entry's proposed check (now {m['check']})")
            if not isinstance(r["tests"], dict) or set(r["tests"]) != set(CHECK_TESTS) or \
                    not all(v is True for v in r["tests"].values()):
                raise StoreError(f"a check refuses only when all of {CHECK_TESTS} passed")
            return lambda: m.update(check="armed")
        if m["check"] is None:          # check_failed
            raise StoreError(f"check_failed for {eid}, which has no check")
        _text(r["because"], "because")
        return lambda: m.update(check="disarmed")

    def _filed(self, r):
        eid, d = r["entry"], digest(r)
        _text(r["claim"], "the claim")
        if "\n" in r["claim"]:
            raise StoreError("one claim per entry: the claim is one line (the body holds the rest)")
        for k in ("body", "because"):
            if not isinstance(r[k], str):
                raise StoreError(f"{k} must be text")
        for k in ("places", "handles", "trace", "not_when", "supersedes", "differs"):
            if not isinstance(r[k], list):
                raise StoreError(f"{k} must be a list")
        if not isinstance(r["body_only"], bool):
            raise StoreError("body_only must be true or false")
        _text(r["job"], "job"), _text(r["session"], "session")
        if r["place"] is not None:
            _rel(r["place"], "place")
        if not re.fullmatch(rf"ks-[a-z0-9-]+-{d[:6]}", str(eid)):
            raise StoreError(f"entry id {eid!r} does not match its content (ks-<slug>-{d[:6]})")
        if d in self.by_digest:
            raise Repeat(self.by_digest[d])
        if eid in self.recs:
            raise StoreError(f"entry id {eid} is held with other content")
        self._entry(r, eid)            # the Entry's own checks: kind, places, handles, trace
        sup, dif = list(r["supersedes"]), list(r["differs"])
        for x in sup + dif:
            if x not in self.m:
                raise StoreError(f"{eid} names {x!r}, which the journal does not hold")
        for x in sup:
            if self.m[x]["superseded_by"]:
                raise StoreError(f"{x} is superseded by {self.m[x]['superseded_by']} already")
        if sup:
            _text(r["because"], "because (a supersession says why)")

        def change():
            self.recs[eid], self.by_digest[d] = r, eid
            self.m[eid] = dict(witnesses=[], repeats=0, against=[], due=(), superseded_by=None, supersedes=tuple(sup),
                               differs=list(dif), check=None, act_check=None, job=r["job"], session=r["session"],
                               place=r["place"], seq=len(self.recs) - 1, cold=False)
            for x in sup:
                self.m[x]["superseded_by"] = eid
            for x in dif:
                self.m[x]["differs"].append(eid)
                self.m[x]["cold"] = False          # a new entry that bears on it is a mark of worth (D9 point 5)
        return change

    def _entry(self, r, eid, state="unconfirmed", superseded_by=None) -> Entry:
        return Entry(eid, r["kind"], state, r["claim"], r["body"], tuple(r["places"]), r["body_only"],
                     tuple(tuple(h) for h in r["handles"]), tuple(Trace(**t) for t in r["trace"]),
                     tuple(r["not_when"]), superseded_by)

    def marks(self, eid) -> Marks:
        m = self.m[eid]
        return Marks(self.state(eid), tuple(m["witnesses"]), m["repeats"], tuple(m["against"]),
                     m["due"], m["superseded_by"], m["supersedes"], tuple(m["differs"]), m["check"], m["act_check"],
                     m["job"], m["session"], m["place"], m["seq"], m["cold"])

    def entry(self, eid) -> Entry:
        return self._entry(self.recs[eid], eid, self.marks(eid).state, self.m[eid]["superseded_by"])


def _when(t) -> str:
    return t if isinstance(t, str) else (t or dt.datetime.now(dt.timezone.utc)).isoformat(timespec="seconds")


class Journal:
    """The write side 2.2a, 2.2b and 2.3 call, and a `lookup.Store` over the fold for the lookup and the hook. A subclass
    keeps the records: `_fold()` is the fold of every record kept, fresh; `_append(rec)` applies a record to it and
    keeps it, or raises having kept nothing."""

    def _fold(self) -> Fold:
        raise NotImplementedError

    def _append(self, rec) -> None:
        raise NotImplementedError

    def _put(self, rec):
        try:
            rec = json.loads(canonical(rec))       # the record as the journal holds it
        except (TypeError, ValueError) as x:
            raise StoreError(f"not a JSON record: {x}") from None
        self._append(rec)

    def file(self, *, kind, claim, job, session, body="", places=(), body_only=False, handles=(), trace=(),
             not_when=(), place=None, supersedes=(), differs=(), because="", slug=None, t=None) -> str:
        """File one claim as a new entry: unconfirmed (open for an open question) until a witness. Returns its id,
        `ks-<slug>-<6 hex of the content's sha256>`. Repeat(entry) when the same content is held (the caller records
        `repeated`); StoreError for a bad form, an id in supersedes or differs the journal does not hold or that is
        superseded already, or supersedes without because. trace: lookup.Trace items; handles: (kind, value) pairs."""
        if not isinstance(claim, str):
            raise StoreError("the claim must be one line of text")
        r = {"rec": "filed", "t": _when(t), "kind": kind, "claim": claim, "body": body, "places": list(places),
             "body_only": body_only, "handles": [list(h) for h in handles],
             "trace": [{"path": x.path, "hash": x.hash, "span": x.span} for x in trace], "not_when": list(not_when),
             "job": job, "session": session, "place": place, "supersedes": list(supersedes), "differs": list(differs),
             "because": because}
        r["entry"] = f"ks-{_slug(slug or claim)}-{digest(r)[:6]}"
        self._put(r)
        return r["entry"]

    def record(self, rec, entry, *, t=None, **fields) -> None:
        """Append one state record for an entry; RECORDS gives each kind's fields (NOTES-2.1.md: who writes which).
        StoreError for a kind or field the journal does not take, an entry it does not hold, or a record the marks
        refuse (a lens as witness, check_passed without all four tests, check_failed with no check, ...)."""
        if rec == "filed":
            raise StoreError("an entry is filed with file(), not record()")
        self._put({"rec": rec, "entry": entry, "t": _when(t), **fields})

    def marks(self, entry_id) -> Marks:
        """The entry's marks; KeyError for an id the journal does not hold."""
        return self._fold().marks(entry_id)

    def filed_by(self, job) -> tuple:
        """Ids of the entries the job filed, in filing order (the job's state file keeps them: the ledger, J3, is not built)."""
        f = self._fold()
        return tuple(i for i in f.recs if f.m[i]["job"] == job)

    def checks(self) -> dict:
        """{entry id: act check} of the armed checks only: the checks that may refuse an act (J4)."""
        return {i: m["act_check"] for i, m in self._fold().m.items() if m["check"] == "armed"}

    # ---- the Store (1.1a's interface), over the fold's entries (1.4's JsonlStore: the same answers)

    def _view(self) -> JsonlStore:
        """The lists searched by default: every entry but the cold ones (D9 point 5; 3a.2). get() reaches them all."""
        f = self._fold()
        if getattr(self, "_seen", None) != (f, f.n):
            self._v, self._seen = JsonlStore([f.entry(i) for i in f.recs if not f.m[i]["cold"]]), (f, f.n)
        return self._v

    def count(self) -> int:
        return len(self._fold().recs)       # every entry, cold ones included (the n of the rarity rule)

    def at_place(self, place: str) -> frozenset:
        return self._view().at_place(place)

    def with_handle(self, kind: str, value: str) -> frozenset:
        return self._view().with_handle(kind, value)

    def by_words(self, text: str, limit: int) -> list:
        return self._view().by_words(text, limit)

    def get(self, entry_id: str) -> Entry:
        f = self._fold()
        if entry_id in f.recs and f.m[entry_id]["cold"]:
            return f.entry(entry_id)        # a cold entry stays reachable by its exact key
        return self._view().get(entry_id)


class FakeJournal(Journal):
    """In memory, for tests: `records` is the journal (in order); FakeJournal(records) rebuilds from them alone."""

    def __init__(self, records=()):
        self.records, self._f = [], Fold()
        for r in records:
            self._append(r)

    def _fold(self) -> Fold:
        return self._f

    def _append(self, rec) -> None:
        self._f.apply(rec)
        self.records.append(rec)
