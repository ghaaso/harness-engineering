"""The hand-over packet (piece 3a.1; T2, the start packet, hypothesis line 218; D8 point 6): the first input of the
fresh window a program starts when a window reaches its line.

    from window.packet import build, seed
    p = build(state, store, note=<the note's text>, budget=9000)
    p.text       # the packet, at most `budget` characters, except one binding entry longer than the room: whole, alone
    seed(log_dir, "<the fresh window's session id>", p)   # the hook then treats the packet as held

Where each part comes from:
  state  the job's state file (a program): what is done (place, commit), the range (`next`, else every open place),
         the open items with their next step (what the place builds; FR repair (b): never its done test).
  store  the store, through `lookup.deliver` (binding whole first, then one headline each): the settled binding entries
         at '.' (what binds everywhere and no key of an act brings) and the entries the done places filed (2.3's
         hand-over). Binding entries that do not fit wait in the fresh window's pending file for the hook.
  note   the session's own note (the step in flight), checked for form: lines `step:`, `next:`, optional `files:`, at
         most NOTE_MAX characters; refused, it is left out and the packet says so.
  opening the job's opening instructions (FR repair (a)): first, whole, outside the budget.
With no note (None) the start claims nothing about a last window (FR repair (c)).
Every part is scrubbed. The state part takes at most half the budget, the note NOTE_MAX; deliver gets the rest.

Command line (run where the store is, e.g. in the daemon): `python -m window.packet --config <hook config> --note
<note file> --sid <fresh session id> --out <packet file>` prints a JSON summary.
"""
from __future__ import annotations

import argparse
import dataclasses
import datetime as dt
import json
import os
import sys

from lookup import Candidate, Lookup, Question
from lookup.deliver import deliver
from lookup.scrub import Scrubber
from store.jsonl import is_binding

BUDGET = 9_000          # VERDICT-2.7 section 4: the delivery budget, unchanged
NOTE_MAX = 1_500
NOTE_KEYS = ("step", "next", "files")
ITEM_MAX = 400          # one open item's line


@dataclasses.dataclass(frozen=True)
class Packet:
    text: str
    ids: tuple = ()             # entry ids the packet carries, in order
    parts: tuple = ()           # the parts present: state, store, note
    over: bool = False          # one binding entry longer than the room, sent whole and alone
    overflow: tuple = ()        # (id, text) binding entries that wait for the hook
    note_refused: str = None    # why the note was left out


def check_note(text):
    """-> ({key: value}, None) for a note in form, else (None, why)."""
    if not text or not text.strip():
        return None, "no note"
    if len(text) > NOTE_MAX:
        return None, f"note longer than {NOTE_MAX} characters"
    out = {}
    for raw in text.strip().splitlines():
        if not raw.strip():
            continue
        k, sep, v = raw.partition(":")
        k, v = k.strip().lower(), v.strip()
        if not sep or k not in NOTE_KEYS:
            return None, f"a line outside the form ({', '.join(NOTE_KEYS)})"
        if k in out:
            return None, f"'{k}' twice"
        if not v:
            return None, f"'{k}' empty"
        out[k] = v
    for k in ("step", "next"):
        if k not in out:
            return None, f"no '{k}' line"
    return out, None


def _cut(s, n):
    s = " ".join(str(s).split())
    return s if len(s) <= n else s[:n - 1] + "…"


def _state_part(state, room):
    places = state.get("places") or []
    done = [p for p in places if p.get("status") == "done"]
    open_ = [p for p in places if p.get("status") != "done"]
    rng = state.get("next") or [p.get("id") for p in open_]
    lines = [f"Range: {', '.join(map(str, rng)) or 'none'}."]
    if done:
        lines.append("Done: " + ", ".join(f"{p.get('id')} ({str(p.get('commit') or '')[:8]})" for p in done) + ".")
    lines.append("Open items, each with its next step:")
    used = sum(len(x) + 1 for x in lines)
    for i, p in enumerate(open_):
        # FR repair (b): the place's done test (the job's check) is not shown; the next step is what the place builds
        item = _cut(f"- {p.get('id')} ({p.get('status') or 'open'}): builds {p.get('builds') or '-'} "
                    f"Next: build it.", ITEM_MAX)
        rest = f"- and {len(open_) - i} more open places in the job's state file."
        if used + len(item) + 1 + len(rest) + 1 > room:
            lines.append(rest)
            break
        lines.append(item)
        used += len(item) + 1
    return "\n".join(lines)


def _candidates(state, store):
    handed = [e for p in state.get("places") or () if p.get("status") == "done" for e in p.get("entries") or ()]
    out, seen = [], set()
    for i, route in [(i, "met_before") for i in handed] + [(i, "place") for i in sorted(store.at_place("."))]:
        if i in seen:
            continue
        try:
            e = store.get(i)
        except KeyError:
            continue
        if e.state == "superseded" or (route == "place" and not is_binding(e)):
            continue
        seen.add(i)
        labels = () if is_binding(e) else ("hint",) if e.state == "unconfirmed" else \
            ("stale:marked",) if e.state == "stale" else (e.state,)
        out.append(Candidate("entry", i, e.places[0] if e.places else None, frozenset({route}), "place",
                             labels=labels, entry=e))
    return out


def build(state, store, note=None, budget=BUDGET, scrub=None, now=None, log=None, session=None,
          opening=None) -> Packet:
    """note None: a start with no last window (FR repair (c)): no claim about a last window or its note. A note (also
    an empty one) is the hand-over after a line crossing, as before. opening: the job's opening instructions (FR repair
    (a)), first and whole, outside `budget` (the budget is the tree's own parts')."""
    scrub = scrub if scrub is not None else Scrubber.from_env()
    now = now or dt.datetime.now(dt.timezone.utc)
    job = f"the job {state.get('job') or '-'} (run {state.get('run') or '-'})"
    if note is None:
        head = scrub(f"[session tree] Start: a fresh window takes up {job}. Below: what is done, what is open, and the "
                     "entries filed for the job in the tree's store.")
    else:
        head = scrub(f"[session tree] Hand-over: a fresh window continues {job}. "
                     "The last window reached its line; this packet replaces it.")
    st = scrub(_state_part(state, max(0, budget // 2 - len(head) - 1)))
    fields, why = check_note(note)
    parts, blocks = ["state"], [head, st]
    if note is not None:
        parts.append("note")
        if fields:
            blocks.append(scrub("In flight (the last window's note): "
                                + "; ".join(f"{k}: {fields[k]}" for k in NOTE_KEYS if k in fields)))
        else:
            blocks.append(f"In flight: not known (the last window's note: {why}).")
    op = scrub(opening.strip()) if opening and opening.strip() else ""
    room = budget - sum(len(b) + 1 for b in blocks)
    cands = _candidates(state, store)
    lk = Lookup(Question("prompt", "", now), tuple(c for c in cands if is_binding(c.entry)),
                tuple(c for c in cands if not is_binding(c.entry)))
    pk = deliver(lk, budget_chars=max(0, room), scrubber=scrub, session=session, log=log)
    over, overflow, ids, text = False, list(pk.overflow), [i.id for i in pk.items], pk.text.strip()
    if not pk.items and overflow:          # one binding entry longer than the room: whole and alone (never cut)
        i, t = overflow.pop(0)
        over, ids, text = True, [i], t
    if text:
        blocks.append(text)
        parts.append("store")
    out = "\n".join(blocks)
    assert over or len(out) <= budget, (len(out), budget)
    if op:
        out = op + "\n\n" + out
        parts.append("opening")
    return Packet(out, tuple(ids), tuple(sorted(parts)), over, tuple(overflow),
                  None if fields or note is None else why)


def seed(log_dir, sid, p: Packet):
    """Make the hook treat the packet as the fresh window's own: its entries held in window 0 (no second delivery),
    2.3's hand-over marked done (place.handover), the waiting binding entries in the pending file. Idempotent."""
    os.makedirs(log_dir, exist_ok=True)
    open(os.path.join(log_dir, f"{sid}.handover"), "a").close()
    log = os.path.join(log_dir, f"{sid}.jsonl")
    try:
        with open(log, encoding="utf-8") as f:
            if any('"event": "Packet"' in x for x in f):
                return
    except OSError:
        pass
    rec = {"t": dt.datetime.now(dt.timezone.utc).isoformat(timespec="milliseconds"), "session": sid, "event": "Packet",
           "kind": "packet", "window": 0, "delivered": list(p.ids), "entries": list(p.ids), "spans": [],
           "chars": len(p.text), "over": p.over, "overflow_out": [i for i, _ in p.overflow]}
    with open(log, "a", encoding="utf-8") as f:
        f.write(json.dumps(rec, sort_keys=True) + "\n")
    if p.overflow:
        tmp = os.path.join(log_dir, f"{sid}.pending.json.tmp")
        with open(tmp, "w", encoding="utf-8") as f:
            json.dump([list(x) for x in p.overflow], f)
        os.replace(tmp, os.path.join(log_dir, f"{sid}.pending.json"))


def main(argv=None):
    from hook.core import Config, _store
    a = argparse.ArgumentParser(prog="window.packet")
    a.add_argument("--config", required=True)
    a.add_argument("--note", default=None, help="the last window's note; leave out for a start with no last window")
    a.add_argument("--opening", default=None, help="the job's opening instructions (default: the config's `opening`)")
    a.add_argument("--sid", required=True)
    a.add_argument("--out", required=True)
    a.add_argument("--budget", type=int, default=None)
    o = a.parse_args(argv)
    cfg = Config.load(o.config)
    os.makedirs(cfg.log_dir, exist_ok=True)
    note = None
    if o.note is not None:
        try:
            with open(o.note, encoding="utf-8") as f:
                note = f.read()
        except OSError:
            note = ""                        # a hand-over whose window left no note: said so in the packet
    opening = None
    if o.opening or cfg.opening:
        with open(o.opening or cfg.opening, encoding="utf-8") as f:     # named and missing: an error, never left out
            opening = f.read()
    with open(cfg.state, encoding="utf-8") as f:
        state = json.load(f)
    p = build(state, _store(cfg), note=note, budget=o.budget or cfg.handover_chars,
              scrub=Scrubber.from_env(root=cfg.root), log=cfg.outcome_log or os.path.join(cfg.log_dir, "outcome.jsonl"),
              session=o.sid, opening=opening)
    seed(cfg.log_dir, o.sid, p)
    with open(o.out, "w", encoding="utf-8") as f:
        f.write(p.text)
    _, why = check_note(note)
    summary = {"text": p.text, "chars": len(p.text), "ids": list(p.ids), "parts": list(p.parts), "over": p.over,
               "overflow": [i for i, _ in p.overflow], "note": "none (a fresh start)" if note is None else why or "ok"}
    print(json.dumps({k: v for k, v in summary.items() if k != "text"}))
    return summary


if __name__ == "__main__":
    main(sys.argv[1:])
