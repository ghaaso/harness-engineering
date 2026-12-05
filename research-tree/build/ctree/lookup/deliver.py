"""J9 step 5: score, cut and pack what the lookup found, and keep the outcome log (piece 1.1b).

    from lookup.deliver import deliver
    pk = deliver(lookup(act, store, con), budget_chars=10000, slot=None, log="outcome.jsonl")
    pk.text      # what enters the window: binding entries whole and first, then headlines, within the budget
    pk.items     # Item(id, what, form 'whole' | 'headline', chars) for each delivered id, in the text's order
    pk.outcome   # the outcome log's record (also appended to `log` as one JSON line when given)
    pk.overflow  # (id, text): binding entries that did not fit whole; the hook delivers them next, never cut
    pk.left      # ids of the other candidates the budget left out (counted on the text's last line)

Unit ct-deliver-iface lands the signature, the types and this minimal version (the lookup's own order, no score, no
slot); unit ct-lookup-b adds the untrained score, J10's cut and J11's slot. NOTES-1.1b.md has the choices.
"""
from __future__ import annotations

import dataclasses
import hashlib
import json
from typing import Mapping, Optional, Protocol, Sequence, runtime_checkable

from .iface import RARITY, SCORE_FLOOR, Candidate, Lookup
from .scrub import Scrubber

BUDGET_CHARS = 10000  # VERDICT-0.6 section 3: the platform's ceiling per delivery, about 2,500 tokens; D10 moves it
RECORD_VERSION = 1


@dataclasses.dataclass(frozen=True)
class Item:
    """One delivered id. what: 'entry' or 'span'. form: 'whole' (binding) or 'headline'. chars: the characters its
    lines take in the text, the newline before them included."""
    id: str
    what: str
    form: str
    chars: int


@dataclasses.dataclass(frozen=True)
class Pack:
    """text: what enters the window (at most the budget). items: what it holds, in order. outcome: the outcome log's
    record. overflow: (id, text) of binding entries that did not fit whole, for the next delivery. left: the other
    candidates the budget left out."""
    text: str
    items: tuple = ()
    outcome: Mapping = dataclasses.field(default_factory=dict)
    overflow: tuple = ()
    left: tuple = ()


@runtime_checkable
class Slot(Protocol):
    """J11's slot: the question record and the non-binding candidates in, a calibrated chance per candidate out (in
    the candidates' order), or None when the slot is not admitted for this kind of question. Binding entries never
    reach it."""

    def __call__(self, question, candidates: tuple) -> Optional[Sequence[float]]:
        ...


# ---------------------------------------------------------------- the lines of the text

def _one_line(s: str) -> str:
    return " ".join((s or "").split())


def _labels(c: Candidate) -> str:
    return f" [{', '.join(c.labels)}]" if c.labels else ""


def whole(c: Candidate) -> str:
    """A binding entry, whole: its headline, its body, its discriminators."""
    e = c.entry
    out = [f"## {e.kind} {c.id}: {_one_line(e.claim)}{_labels(c)}"]
    if e.body.strip():
        out.append(e.body.strip())
    out += [f"not when: {_one_line(d)}" for d in e.not_when]
    return "\n".join(out)


def headline(c: Candidate) -> str:
    """One line: an entry's kind, id and claim, or a code span's stable id (path#kind:symbol)."""
    if c.what == "entry":
        where = f" ({c.file})" if c.file else ""
        return f"- {c.entry.kind} {c.id}: {_one_line(c.entry.claim)}{_labels(c)}{where}"
    return f"- code {c.id}{_labels(c)}"


def _left_line(by_distance: Mapping) -> str:
    n = sum(by_distance.values())
    parts = ", ".join(f"{k} {v}" for k, v in by_distance.items() if v)
    return f"+ {n} more not shown ({parts}); ask the store by place or id"


def _over_line(n: int) -> str:
    return f"+ {n} binding entries continue in the next delivery"


# ---------------------------------------------------------------- the pack

def _record(lk: Lookup, budget, session, scorer, offered, text):
    q = lk.question
    rec = {"v": RECORD_VERSION, "time": q.time.isoformat(), "session": session, "kind": q.kind, "path": q.path,
           "range": list(q.range) if q.range else None, "places": list(q.places), "budget_chars": budget,
           "chars": len(text), "set_points": {"budget_chars": budget, "score_floor": SCORE_FLOOR, "rarity": RARITY},
           "scorer": scorer, "offered": offered, "dropped": [list(d) for d in lk.dropped],
           "text_sha256": hashlib.sha256(text.encode()).hexdigest()}
    rec["id"] = hashlib.sha256(json.dumps(rec, sort_keys=True).encode()).hexdigest()[:16]
    return rec


def _offer(c, scrub, form, chars, score=None, chance=None):
    return {"id": c.id, "what": c.what, "file": c.file, "hash": c.hash, "routes": sorted(c.routes),
            "distance": c.distance, "labels": [scrub(x) for x in c.labels],
            "features": {k: float(v) for k, v in sorted(c.features.items())}, "score": score, "chance": chance,
            "form": form, "chars": chars}


def deliver(lookup: Lookup, *, budget_chars: int = BUDGET_CHARS, slot: Optional[Slot] = None, log=None,
            session: Optional[str] = None, scrubber: Optional[Scrubber] = None) -> Pack:
    """J9 step 5 over one Lookup. Binding entries whole and first, never scored or cut (one that does not fit goes to
    `overflow`, whole); then one headline per other candidate while the budget holds; then a line counting what was
    left. Every line passes the scrubber before it is measured. log: a path; the record is appended as one JSON line.
    session: the session's id, kept in the record. scrubber: the one the hook gave the lookup (default: from the
    process environment)."""
    if budget_chars < 0:
        raise ValueError("budget_chars must be >= 0")
    scrub = scrubber if scrubber is not None else Scrubber.from_env()
    q = lookup.question
    header = scrub(f"[session tree] {q.kind} at {q.path or '-'}")
    lines, items, offered, overflow, left = [], [], [], [], []
    used = len(header)

    def fits(block, reserve):
        return used + 1 + len(block) + reserve <= budget_chars

    reserve = 1 + len(_over_line(len(lookup.binding))) if lookup.binding else 0
    for c in lookup.binding:
        block = scrub(whole(c))
        if fits(block, reserve):
            lines.append(block)
            used += 1 + len(block)
            items.append(Item(c.id, c.what, "whole", 1 + len(block)))
            offered.append(_offer(c, scrub, "whole", 1 + len(block)))
        else:
            overflow.append((c.id, block))
            offered.append(_offer(c, scrub, "overflow", 0))

    others = list(lookup.others)
    if not overflow:
        worst = {d: len(others) for d in ("place", "neighbour", "beyond")}
        reserve = 1 + len(_left_line(worst)) if others else 0
        for c in others:
            line = scrub(headline(c))
            if fits(line, reserve):
                lines.append(line)
                used += 1 + len(line)
                items.append(Item(c.id, c.what, "headline", 1 + len(line)))
                offered.append(_offer(c, scrub, "headline", 1 + len(line)))
            else:
                left.append(c)
                offered.append(_offer(c, scrub, "left", 0))
    else:
        left = others
        offered += [_offer(c, scrub, "left", 0) for c in others]

    if items:
        if overflow:
            lines.append(_over_line(len(overflow)))
        elif left:
            by = {d: sum(1 for c in left if c.distance == d) for d in ("place", "neighbour", "beyond")}
            lines.append(_left_line(by))
        text = "\n".join([header] + lines)
    else:
        text = ""
    assert len(text) <= budget_chars
    rec = _record(lookup, budget_chars, session, "untrained", offered, text)
    if log is not None:
        with open(log, "a", encoding="utf-8") as f:
            f.write(json.dumps(rec, sort_keys=True) + "\n")
    return Pack(text, tuple(items), rec, tuple(overflow), tuple(c.id for c in left))
