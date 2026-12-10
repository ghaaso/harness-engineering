"""J9 step 5: score, cut and pack what the lookup found, and keep the outcome log (piece 1.1b).

    from lookup.deliver import deliver
    pk = deliver(lookup(act, store, con), budget_chars=10000, slot=None, log="outcome.jsonl")
    pk.text      # what enters the window: binding entries whole and first, then headlines, within the budget
    pk.items     # Item(id, what, form 'whole' | 'headline', chars) for each delivered id, in the text's order
    pk.outcome   # the outcome log's record (also appended to `log` as one JSON line when given)
    pk.overflow  # (id, text): binding entries that did not fit whole; the hook delivers them next, never cut
    pk.left      # ids of the other candidates the budget left out (counted on the text's last line)

Unit ct-deliver-iface landed the signature, the types and a minimal version; unit ct-lookup-b adds the untrained score
(rank fusion over the candidates' features), the order (distance, then score), J10's cut where a chance is known, J11's
slot with its fall-back, and the record's scores. NOTES-1.1b.md has the choices.
"""
from __future__ import annotations

import dataclasses
import hashlib
import json
import math
from typing import Mapping, Optional, Protocol, Sequence, runtime_checkable

from . import steps as _steps  # noqa: F401  first: it makes filefind importable without numpy (steps.py's shim)
from filefind.channels import channel_ranks, rrf

from .iface import RARITY, SCORE_FLOOR, Candidate, Lookup
from .scrub import Scrubber

BUDGET_CHARS = 10000  # VERDICT-0.6 section 3: the platform's ceiling per delivery, about 2,500 tokens; D10 moves it
RECORD_VERSION = 1
MISS_TOKENS = 1908    # J10's M: C, the median tokens an agent spends finding a needed file alone (P count 3); an
                      # entry's h is not measured, so C, its floor, stands for it
CHARS_PER_TOKEN = 4   # 0.2's characters // 4
DISTANCE_RANK = {"place": 0, "neighbour": 1, "beyond": 2}   # D4 point 5; D5 point 5, the neighbourhood first
# An entry's "exact" feature (KS 4.1 step 4a, a strong exact hit; D4's Why, reach "a determination and not a
# likeness"): brought by place, area, reach, met before or an exact handle. 'tmpl' alone is left out: 1.1a gives it
# only to an ambiguous or unsettled template, which "never counts alone".
EXACT_ROUTES = frozenset({"place", "area", "reach", "met_before", "frames", "ctx", "doc_ref", "action"})
ENTRY_FEATURES = ("ident_score", "coverage")
SPAN_FEATURES = ("E", "L", "H", "G", "P")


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


# ---------------------------------------------------------------- the untrained score and the slot

def _channels(c: Candidate) -> dict:
    if c.what == "entry":
        out = {k: c.features.get(k, 0.0) for k in ENTRY_FEATURES}
        out["exact"] = 1.0 if c.routes & EXACT_ROUTES else 0.0
        return out
    return {k: c.features.get(k, 0.0) for k in SPAN_FEATURES}


def untrained(cands) -> list:
    """The untrained path's score per candidate, in order: rank fusion over the features as channels (entries: exact,
    ident_score, coverage; spans: E, L, H, G, P), each ranked among these candidates, 1 / (RRF_K + rank) summed. The
    fusion is mb-CHAN's own (filefind.channels: RRF_K 60, ties share the mean rank, a value of 0 is not in the
    channel). A rank, not a chance: it orders and is logged; it is never a confidence (KS T-03)."""
    feats = [_channels(c) for c in cands]
    names = sorted({k for f in feats for k in f})
    fused = rrf([channel_ranks([(i, f.get(k, 0.0)) for i, f in enumerate(feats)]) for k in names])
    return [fused.get(i, 0.0) for i in range(len(cands))]


def _ask(slot, question, cands):
    """(chances or None, why not). The slot's answer is used only when it is one finite chance in [0, 1] per
    candidate; anything else, or an error, falls back to the untrained path (J11: the untrained path always serves)."""
    if slot is None or not cands:
        return None, None
    try:
        out = slot(question, tuple(cands))
    except Exception as e:  # a failing ranker must not stop delivery
        return None, f"failed: {type(e).__name__}"
    if out is None:
        return None, "not admitted"
    try:
        ps = [float(p) for p in out]
    except (TypeError, ValueError):
        return None, "bad output"
    if len(ps) != len(cands) or not all(math.isfinite(p) and 0.0 <= p <= 1.0 for p in ps):
        return None, "bad output"
    return ps, None


def worth(p: float, tokens: int, calls_left: Optional[int]) -> bool:
    """J10's rule (c): deliver if p * M >= t * w; w the residence weight, m counted (the calls left; 1 when unknown,
    which is P7's form)."""
    return p * MISS_TOKENS >= tokens * max(1, calls_left or 1)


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

def _record(lk: Lookup, budget, session, scorer, offered, text, scrub, extra):
    q = lk.question
    rec = {"v": RECORD_VERSION, "time": q.time.isoformat(), "session": session, "kind": q.kind, "path": q.path,
           "range": list(q.range) if q.range else None, "places": list(q.places), "budget_chars": budget,
           "chars": len(text), "set_points": {"budget_chars": budget, "score_floor": SCORE_FLOOR, "rarity": RARITY},
           "scorer": scorer, **extra, "offered": offered, "dropped": [[scrub(i), scrub(w)] for i, w in lk.dropped],
           "text_sha256": hashlib.sha256(text.encode()).hexdigest()}
    rec["id"] = hashlib.sha256(json.dumps(rec, sort_keys=True).encode()).hexdigest()[:16]
    return rec


def _offer(c, scrub, form, chars, score=None, chance=None):
    return {"id": scrub(c.id), "what": c.what, "file": scrub(c.file), "hash": c.hash, "routes": sorted(c.routes),
            "distance": c.distance, "labels": [scrub(x) for x in c.labels],
            "features": {k: float(v) for k, v in sorted(c.features.items())}, "score": score, "chance": chance,
            "form": form, "chars": chars}


def deliver(lookup: Lookup, *, budget_chars: int = BUDGET_CHARS, slot: Optional[Slot] = None, log=None,
            session: Optional[str] = None, scrubber: Optional[Scrubber] = None,
            calls_left: Optional[int] = None) -> Pack:
    """J9 step 5 over one Lookup. Binding entries whole and first, never scored, never sent to the slot and never cut
    (one that does not fit goes to `overflow`, whole, and no headline goes while one waits). Then the others as one
    headline each, by distance (place, neighbour, beyond) and then by score: the slot's chance when it is admitted and
    answers well (J10's rule then cuts what is not worth its residence), else the untrained score. A headline that does
    not fit is left and the next one tried. A last line counts what was left. Every line passes the scrubber before it
    is measured, so the text never exceeds the budget. log: a path; the record is appended as one JSON line. session:
    the session's id, kept in the record. scrubber: the one the hook gave the lookup (default: from the process
    environment). calls_left: m of J10's residence weight (unknown: 1)."""
    if budget_chars < 0:
        raise ValueError("budget_chars must be >= 0")
    scrub = scrubber if scrubber is not None else Scrubber.from_env()
    q = lookup.question
    header = scrub(f"[session tree] {q.kind} at {q.path or '-'}")
    lines, items, offered, overflow, left = [], [], [], [], []
    used = len(header)

    def fits(block, reserve):
        return used + 1 + len(block) + reserve <= budget_chars

    others = list(lookup.others)
    worst = {d: len(others) for d in DISTANCE_RANK}
    tail_left = 1 + len(_left_line(worst)) if others else 0      # room kept for the last line, whichever it is
    reserve = max(1 + len(_over_line(len(lookup.binding))), tail_left) if lookup.binding else 0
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

    score = untrained(others)
    chance, why = _ask(slot, q, others)
    value = chance if chance is not None else score
    order = sorted(range(len(others)), key=lambda i: (DISTANCE_RANK[others[i].distance], -value[i], others[i].what,
                                                      others[i].id))
    reserve = tail_left
    sent = []
    for i in order:
        c, p = others[i], (chance[i] if chance is not None else None)
        line = scrub(headline(c))
        if p is not None and not worth(p, max(1, len(line) // CHARS_PER_TOKEN), calls_left):
            offered.append(_offer(c, scrub, "cut", 0, score[i], p))
        elif not overflow and fits(line, reserve):
            lines.append(line)
            used += 1 + len(line)
            items.append(Item(c.id, c.what, "headline", 1 + len(line)))
            offered.append(_offer(c, scrub, "headline", 1 + len(line), score[i], p))
            sent.append(value[i])
        else:
            left.append(c)
            offered.append(_offer(c, scrub, "left", 0, score[i], p))

    if items:
        if overflow:
            lines.append(_over_line(len(overflow)))
        elif left:
            lines.append(_left_line({d: sum(1 for c in left if c.distance == d) for d in DISTANCE_RANK}))
        text = "\n".join([header] + lines)
    else:
        text = ""
    assert len(text) <= budget_chars
    covs = sorted((c.features.get("coverage", 0.0) for c in others if c.what == "entry"), reverse=True)
    extra = {"slot": why, "calls_left": calls_left,
             # KS 4.1 step 4c: the top coverage minus the second, among the non-binding entries
             "margin": covs[0] - covs[1] if len(covs) > 1 else None,
             # D10 point 5's brake: the value the budget actually held this delivery to (the last headline sent)
             "brake": min(sent) if sent and left else None}
    rec = _record(lookup, budget_chars, session, "slot" if chance is not None else "untrained", offered, text, scrub,
                  extra)
    if log is not None:
        with open(log, "a", encoding="utf-8") as f:
            f.write(json.dumps(rec, sort_keys=True) + "\n")
    return Pack(text, tuple(items), rec, tuple(overflow), tuple(c.id for c in left))
