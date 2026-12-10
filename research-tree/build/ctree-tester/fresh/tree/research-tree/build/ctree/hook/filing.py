"""The filing call that answers at once (piece 2.8, the J2 piece, unit ct-file-fast; NOTES-2.8.md has it on one page).
Tested arm only; the latest arm files at once as before (hook/place.py `_file`).

  accept(...)   `ctree.sh file`: the JSON parsed, its fields, scrub and form, then one `pending` record in
                <log_dir>/pending.jsonl (the entry scrubbed, its place, commit, job and session as at the call) and the
                reply "pending p<n>". Nothing is written to the journal here.
  _keyed(...)   the keyed work, on the resident server's one background line, after any landing already on it: the map
                of the place commit, names resolved on it, trace keys, repeat, contradiction, the owner guard, the
                journal write: 2.3b's `_file` from the map on, unchanged. One `done` record (the outcome, the answer
                2.3b's `file` gave, the times) and the line of filings.jsonl.
  tell(...)     at the filing session's next hook event, every outcome it has not heard, with what to change; one `told`
                record each, written only when the reply is sent.
  resume(cfg)   at the server's start: every pending record with no outcome goes back on the line.
Without the resident server (place.BACKGROUND false) the keyed work runs inline and the reply is its answer, as before.
"""
from __future__ import annotations

import json
import os
import queue
import threading
import time

from store.entry import make_gate
from store.gate import _form
from store.gate_iface import Verdict, scrub_claim

from . import place

NAME = "pending.jsonl"
TELL = ("PreToolUse", "PostToolUse", "UserPromptSubmit", "SessionStart")   # events whose reply carries added text

_Q = queue.Queue()
_T = None
_START = threading.Lock()
_ADD = threading.Lock()          # pending ids are counted from the file: one adder at a time
IDLE = None                      # 3a.2: upkeep, run on this line when it is idle (the resident server sets it)


# ---- the background line: one thread, in order; the landing and the keyed work share it (one writer at a time)

def _run():
    while True:
        fn, args = _Q.get()
        try:
            fn(*args)
            if IDLE is not None and _Q.empty():
                IDLE()           # 3a.2: upkeep at idle, on this same thread: never beside the landing or a filing
        except Exception:        # each job records its own outcome; nothing stops the line
            pass
        finally:
            _Q.task_done()


def submit(fn, *args):
    """fn(*args) on the background line (in the resident server), else now."""
    global _T
    if not place.BACKGROUND:
        return fn(*args)
    with _START:
        if _T is None or not _T.is_alive():
            _T = threading.Thread(target=_run, name="ctree-background", daemon=True)
            _T.start()
    _Q.put((fn, args))


def wait():
    """Until the line is empty (the runner between sessions; tests)."""
    _Q.join()


# ---- the records

def path(cfg):
    return os.path.join(cfg.log_dir, NAME)


def records(cfg) -> list:
    return place._lines(path(cfg))


def _scrub(v, scrub):
    if isinstance(v, str):
        return scrub(v)
    if isinstance(v, list):
        return [_scrub(x, scrub) for x in v]
    if isinstance(v, dict):
        return {k: _scrub(x, scrub) for k, x in v.items()}
    return v


# ---- the reply

def accept(cfg, stdin, scrub):
    """(exit code, text) of `file` in the tested arm. Refusals by scrub or form are answered here, as 2.3b's gate
    answered them (the same text); anything else is pending."""
    last = (place.places(cfg) or [None])[-1]
    if last is None:
        return 1, "no place has been committed yet; commit it first (a message that starts with the place's name)"
    try:
        d = json.loads(stdin or "")
        assert isinstance(d, dict)
    except (ValueError, AssertionError):
        return 1, "the entry is one JSON object on stdin"
    st = place.state(cfg)
    job = f"{st.get('run') or st.get('job') or 'job'}/{last['place']}"
    try:
        c, kinds = scrub_claim(place._claim(d, job, last["session"], None), scrub)
    except (ValueError, TypeError) as x:
        return 1, f"not filed: {scrub(str(x))}"
    except Exception as x:     # the scrubber failed: fail closed, as the gate does
        return _refused(cfg, last, Verdict("refused", reasons=(("scrub", type(x).__name__),)), scrub)
    why = _form(c)
    if why:
        return _refused(cfg, last, Verdict("refused", reasons=(("form", why),), scrubbed=kinds), scrub)
    with _ADD:
        pid = f"p{sum(1 for r in records(cfg) if 'pid' in r) + 1}"
        rec = {"pid": pid, "t": place._now(), "place": last["place"], "commit": last["commit"],
               "commit_t": last["commit_t"], "session": last["session"], "job": job, "entry": _scrub(d, scrub),
               "scrubbed": list(kinds)}
        place._append(path(cfg), rec)
    if not place.BACKGROUND:
        out = _keyed(cfg, rec)
        return out["code"], out["text"]
    submit(_keyed, cfg, rec)
    return 0, (f"pending {pid}: taken for place {last['place']} ({last['commit'][:10]}). It is tested now, in the "
               "background; its outcome (filed, a repeat, a contradiction or a refusal, with what to change) comes with "
               "one of your next steps.")


def _refused(cfg, last, v, scrub):
    place._append(place._path(cfg, "filings.jsonl"), {"t": place._now(), "place": last["place"], "commit": last["commit"],
                                                      "commit_t": last["commit_t"], "session": last["session"],
                                                      "outcome": v.outcome, "entry": v.entry, "state": v.state})
    return place._say(v, scrub)


# ---- the keyed work

def _keyed(cfg, rec) -> dict:
    """The keyed work for one pending record; never raises; returns the `done` record it wrote."""
    from lookup.scrub import Scrubber
    t0 = time.perf_counter()
    scrub = Scrubber.from_env({}, root=cfg.root)      # the entry is scrubbed already; the session's values stay out
    out = {"done": rec["pid"], "session": rec["session"], "place": rec["place"], "outcome": "refused", "entry": None,
           "state": None}
    try:
        journal = place._resolve(cfg.store_loader)(cfg.store)     # a journal of its own, as the landing's
        gate = make_gate(cfg.arm, journal, scrub)
        cons = place._maps(cfg, rec["commit"])
        out["map_ms"] = round((time.perf_counter() - t0) * 1000, 1)
        try:
            claim = place._claim(rec["entry"], rec["job"], rec["session"], cons[0] if cons else None)
            v = gate.file(claim, maps=tuple(cons))
        finally:
            for c in cons:
                c.close()
        out.update(outcome=v.outcome, entry=v.entry, state=v.state)
        out["code"], out["text"] = place._say(v, scrub)
    except (ValueError, TypeError) as x:
        out["code"], out["text"] = 1, f"not filed: {scrub(str(x))}"
    except Exception as x:
        out["code"], out["text"] = 1, scrub(f"not filed: {type(x).__name__}: {str(x)[:300]}")
    out["ms"] = round((time.perf_counter() - t0) * 1000, 1)
    out["t"] = place._now()
    head = f"[session tree] your entry {rec['pid']} for place {rec['place']} (\"{scrub(str(rec['entry'].get('claim')))[:80]}\"): "
    out["say"] = head + out["text"] + ("\nChange it and file it again." if out["code"] else "")
    place._append(place._path(cfg, "filings.jsonl"), {"t": out["t"], "place": rec["place"], "commit": rec["commit"],
                                                      "commit_t": rec["commit_t"], "session": rec["session"],
                                                      "outcome": out["outcome"], "entry": out["entry"],
                                                      "state": out["state"], "pending": rec["pid"], "asked_t": rec["t"]})
    place._append(path(cfg), out)
    return out


def resume(cfg):
    """Every pending record with no outcome back on the line (the server's start)."""
    recs = records(cfg)
    ended = {r["done"] for r in recs if "done" in r}
    for r in recs:
        if "pid" in r and r["pid"] not in ended:
            submit(_keyed, cfg, r)


# ---- the next event

def tell(cfg, ev, out, rec):
    """The hook's output with every outcome the session has not heard added (within the cap), and one `told` record
    each. Called only for a reply that is sent. Never raises: the event's own reply stands."""
    try:
        name = ev.get("hook_event_name")
        hso = (out or {}).get("hookSpecificOutput") or {}
        if name not in TELL or hso.get("permissionDecision") == "deny" or not os.path.exists(path(cfg)):
            return out
        sid = ev.get("session_id") or "nosession"
        recs = records(cfg)
        heard = {r["told"] for r in recs if "told" in r}
        news = [r for r in recs if "done" in r and r.get("session") == sid and r["done"] not in heard]
        if not news:
            return out
        from .core import CAP
        text = "\n\n".join(([hso["additionalContext"]] if hso.get("additionalContext") else []) + [r["say"] for r in news])
        if len(text) > CAP:
            return out                  # the next event tells it
        for r in news:
            place._append(path(cfg), {"told": r["done"], "session": sid, "t": place._now()})
        rec["told"] = [r["done"] for r in news]
        return {"hookSpecificOutput": dict(hso, hookEventName=name, additionalContext=text)}
    except Exception as x:
        rec["tell_error"] = type(x).__name__
        return out
