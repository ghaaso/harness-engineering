"""The hook at the act (D5, D6; piece 1.2, shrunk by VERDICT-0.6: no check of names). One call per hook event:

  1. the act's features (act.py);
  2. a write or a command against a binding entry a program can check is refused, the reason carrying the entry
     (refuse.py);
  3. the window's manifest from the session's own transcript (manifest.py);
  4. at the first touch of a place in the window (and at every prompt, command and error), the lookup and its delivery
     (`lookup.lookup`, `lookup.deliver.deliver`), added to the session with the call's result;
  5. a whole-file Read is cut to the place (cut.py);
  6. every event is written to the read-event log, whatever happened above (an error included).
What the window holds of the hook's own deliveries is read back from that log (manifest.held), not from the window's
text. Everything the hook adds stays within the platform's cap (CAP); the one exception is a binding entry longer than
the budget, which goes alone. A reply not ready by `deadline_ms` is not sent (NOTES-1.2.md, "Fixes after the trial").
Fails open: an error is logged and the tool call goes on as if there were no hook.
"""
from __future__ import annotations

import dataclasses
import datetime as dt
import importlib
import json
import os
import sqlite3
import time

import maps.core  # noqa: F401  (first: it makes filefind.stores load without numpy; the lookup needs it)
from lookup import Manifest, lookup
from lookup.scrub import Scrubber

from . import cut, place, refuse
from .act import READ_TOOLS, WRITE_TOOLS, act_of, rel
from .manifest import held, read_window

CAP = 10_000          # the platform's cap on a hook's added text (hooks page; checked in NOTES-1.2.md)
RESERVE = 1_000       # kept out of the delivery budget for the read cut's note
DEADLINE_MS = 20_000  # a reply later than this is not sent: below the settings file's hook timeout (30 s)


@dataclasses.dataclass
class Config:
    root: str                       # the repository the session works in, absolute
    map: str                        # its mb-STORES map (sqlite), read-only
    store: str                      # the store file
    log_dir: str                    # the read-event log, one file per session
    tree: str = None                # the work tree's map for the check (default: map)
    checks: str = None              # act checks file (FORMAT.md), optional
    store_loader: str = "store.jsonl:JsonlStore.load"   # 1.4's store (unit ct-store-read)
    budget_chars: int = CAP - RESERVE
    outcome_log: str = None         # deliver's outcome log (a path); default <log_dir>/outcome.jsonl
    deadline_ms: int = DEADLINE_MS  # keep below the settings file's timeout, less the bridge's own time
    code_channels: bool = False     # the cheap path (2.3a): the store's side alone; True is stage 4's ranker slot's way back
    state: str = None               # the job's state file (JOB.md section 4), read by hook/session.py and hook/place.py
    arm: str = None                 # "tested" or "latest" (2.3b): off (None) leaves the hook as it was
    boundary: str = r"^memory-bench (P[1-6]):"   # a place commit's subject; group 1 is the place's name
    cli: str = "ctree"              # how the session is told to run the commands (the host script; same text in both arms)
    witness: dict = None            # the witness feed's test run (store.feed.WITNESS is the default)
    handover_chars: int = 9_000     # VERDICT-1.8: the budget of the hand-over at a successor's start
    line: dict = None               # 3a.1: {"main", "helper", "note"}: the window's line (window/line.py); None: off
    freeze: bool = False            # 3a.2 (S9): a comparison's switch: set points, promotion and cold marks do not move
    witness_run: bool = True        # FR repair (b): False = the landing invalidates only; no test run, no witness (no judge input)
    opening: str = None             # FR repair (a): the job's opening instructions (a file held in the store home), first in a start

    @classmethod
    def load(cls, path):
        with open(path, encoding="utf-8") as f:
            return cls(**json.load(f))


_CONS = {}            # map path -> (file identity, connection), kept for the process's life
_CONS_KEPT = 4
CACHE_KIB = 262_144   # SQLite's page cache per kept map; a fresh connection rereads its pages through Colima's share


def _connect(path):
    """A read-only connection to the map at `path`, kept while the file is the same one, so the resident hook keeps
    SQLite's page cache warm between events (one-shot, the process ends after one event anyway)."""
    st = os.stat(path)
    key = (st.st_ino, st.st_size, st.st_mtime_ns)
    got = _CONS.get(path)
    if got and got[0] == key:
        return got[1]
    if got:
        got[1].close()
    while len(_CONS) >= _CONS_KEPT:
        _CONS.pop(next(iter(_CONS)))[1].close()
    con = sqlite3.connect(f"file:{path}?mode=ro", uri=True)
    con.execute(f"PRAGMA cache_size = -{CACHE_KIB}")
    _CONS[path] = (key, con)
    return con


_STORES = {}   # (loader, store file) -> (file identity or None, store), kept for the process's life


def _store(cfg):
    """The store at cfg.store, loaded once. A journal (it has `_fold`) is kept: it brings itself up to date by reading
    only the bytes appended since. Any other store is reloaded when its file changes."""
    key = (cfg.store_loader, cfg.store)
    st = os.stat(cfg.store)
    sig = (st.st_ino, st.st_size, st.st_mtime_ns)
    got = _STORES.get(key)
    if got and got[0] in (None, sig):
        return got[1]
    obj = _resolve(cfg.store_loader)(cfg.store)
    _STORES[key] = (None if hasattr(obj, "_fold") else sig, obj)
    return obj


_CHECKS = {}   # (store file, checks file) -> (identities of both, the checks)


def _checks(cfg, store=None):
    """The act checks. With a journal as the store they are the journal's armed checks and no others: the file is
    brought into step first (store.feed.sync_checks), and an id the journal does not arm now never refuses, whatever
    the file says (2.3b: the checks file never lags)."""
    from .storefile import checks
    if cfg.checks and hasattr(store, "_fold"):
        from store.feed import sync_checks
        try:
            sync_checks(store, cfg.checks)
        except OSError:
            pass
        armed = store.checks()
        return {i: v for i, v in checks(cfg.checks).items() if i in armed}
    sigs = tuple((st.st_ino, st.st_size, st.st_mtime_ns) for st in (os.stat(p) for p in (cfg.store, cfg.checks) if p))
    got = _CHECKS.get((cfg.store, cfg.checks))
    if not got or got[0] != sigs:
        got = _CHECKS[(cfg.store, cfg.checks)] = (sigs, checks(cfg.store, cfg.checks))
    return got[1]


def command(req, cfg):
    """A session's command to the store (2.3b: `file`, `show`, `against`; hook/place.py) -> {"code", "out"}."""
    code, out = place.command(cfg, _store(cfg), req.get("cmd"), list(req.get("argv") or []), req.get("stdin") or "",
                              req.get("env"))
    return {"code": code, "out": out}


def _session_kw(cfg, ev):
    """The session's context (hook/session.py) for a refusal that takes one, as a keyword `session` (2.3c's checks)."""
    import inspect
    if "session" not in inspect.signature(refuse.refusal).parameters:
        return {}
    from .session import context
    return {"session": context(cfg, ev)}


def _default_deliver():
    from lookup.deliver import deliver   # piece 1.1b (unit ct-deliver-iface)
    return deliver


def _sid(ev):
    return "".join(c for c in str(ev.get("session_id") or "nosession") if c.isalnum() or c == "-")[:64]


def _log_path(cfg, ev):
    return os.path.join(cfg.log_dir, f"{_sid(ev)}.jsonl")


def _log(cfg, ev, rec):
    os.makedirs(cfg.log_dir, exist_ok=True)
    with open(_log_path(cfg, ev), "a", encoding="utf-8") as f:
        f.write(json.dumps(rec, sort_keys=True) + "\n")


def _pending_path(cfg, ev):
    return os.path.join(cfg.log_dir, f"{_sid(ev)}.pending.json")


def _load_pending(cfg, ev):
    """Binding entries deliver() could not fit (Pack.overflow), waiting for this session's next delivery."""
    try:
        with open(_pending_path(cfg, ev), encoding="utf-8") as f:
            return [tuple(x) for x in json.load(f)]
    except FileNotFoundError:
        return []


def _save_pending(cfg, ev, pending):
    os.makedirs(cfg.log_dir, exist_ok=True)
    tmp = _pending_path(cfg, ev) + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump([list(x) for x in pending], f)
    os.replace(tmp, _pending_path(cfg, ev))


def _take(pending, budget):
    """The waiting binding entries this delivery carries, in order, within `budget`; one entry longer than the whole
    budget goes alone, whole, over the budget (binding is never cut; NOTES-1.2.md choice 6). -> (taken, over)."""
    take, used = [], 0
    for i, text in pending:
        if not take and len(text) > budget:
            return [(i, text)], True
        if used + len(text) + 2 > budget:
            break
        take.append((i, text))
        used += len(text) + 2
    return take, False


def _resolve(spec):
    mod, attr = spec.split(":")
    obj = importlib.import_module(mod)
    for a in attr.split("."):
        obj = getattr(obj, a)
    return obj


def _kind(ev):
    tool = ev.get("tool_name")
    if ev.get("hook_event_name") == "UserPromptSubmit":
        return "prompt"
    if ev.get("hook_event_name") == "PostToolUseFailure":
        return "error"
    return {"Read": "read", "Grep": "search", "Glob": "search", "Bash": "command"}.get(
        tool, "write" if tool in WRITE_TOOLS else "other")


def handle(ev, cfg, *, deliver=None, now=None, store=None, environ=None, started=None):
    """The hook's output (a dict to print as JSON) for the event `ev`, or None. Always logs one record.
    environ: the calling process's environment, for the scrubber (the resident server passes its client's; default
    os.environ). started: time.time() when the call reached the daemon (default: now). A reply not ready
    cfg.deadline_ms after `started` is not sent; the record keeps its ids under `late`, and they are not held."""
    started = time.time() if started is None else started
    t0 = time.perf_counter()
    ti = ev.get("tool_input") or {}
    rec = {"t": (now or dt.datetime.now(dt.timezone.utc)).isoformat(timespec="milliseconds"),
           "session": ev.get("session_id"), "event": ev.get("hook_event_name"), "tool": ev.get("tool_name"),
           "tool_use_id": ev.get("tool_use_id"), "kind": _kind(ev), "path": None, "asked": None, "given": None,
           "held": None, "delivered": [], "entries": [], "spans": [], "window": None, "chars": 0, "refused": None,
           "cut": None, "error": None}
    if ev.get("tool_name") == "Read":
        from .act import read_range
        rec["asked"] = list(read_range(ti)) if read_range(ti) else "whole"
        rec["given"] = rec["asked"]
    out = None
    try:
        out, save = _handle(ev, cfg, rec, deliver, now or dt.datetime.now(dt.timezone.utc), store, environ)
        late = out is not None and (time.time() - started) * 1000 > cfg.deadline_ms
        if late:   # the platform has killed the call or soon will: nothing reaches the session, nothing is held
            rec["late"] = rec["entries"] + rec["spans"]
            rec.update(delivered=[], entries=[], spans=[], chars=0)
            out = None
        elif cfg.arm and (time.time() - started) * 1000 <= cfg.deadline_ms:     # 2.8: the outcomes of the session's filings it has not heard (hook/filing.py)
            from .filing import tell
            out = tell(cfg, ev, out, rec)
        if save is not None:
            _save_pending(cfg, ev, save[1] if late else save[0])
    except Exception as e:   # fail open; the record says why
        rec["error"] = f"{type(e).__name__}: {Scrubber.from_env(environ, root=cfg.root)(str(e))[:300]}"
        rec.update(delivered=[], entries=[], spans=[], chars=0)
        out = None
    finally:
        rec["ms"] = round((time.perf_counter() - t0) * 1000, 1)
        _log(cfg, ev, rec)
    return out


def _handle(ev, cfg, rec, deliver, now, store, environ):
    """-> (the output or None, the waiting binding entries to keep (if the reply is sent, if it is not) or None)."""
    name, tool, ti = ev.get("hook_event_name"), ev.get("tool_name"), ev.get("tool_input") or {}
    act = act_of(ev, cfg.root, now)
    p = rel(ti.get("file_path") or ti.get("notebook_path") or ti.get("path"), cfg.root, ev.get("cwd"))
    rec["path"] = p
    checkable = name == "PreToolUse" and (tool in WRITE_TOOLS or tool == "Bash")
    if cfg.line and name == "PreToolUse":                        # the line (3a.1): past it only the hand-over runs
        from window.line import gate
        past, out = gate(ev, cfg.line, cfg.log_dir, cli=cfg.cli if cfg.arm else None, now=now, root=cfg.root)
        if past:
            rec["refused"] = "line" if out else None
            return out, None
    if cfg.arm and name == "PostToolUse" and tool == "Bash":     # the place boundary (2.3b)
        text = place.boundary(ev, cfg, rec, now, environ)
        return ({"hookSpecificOutput": {"hookEventName": name, "additionalContext": text}}, None) if text else (None, None)
    if cfg.arm and name == "SessionStart":                       # the hand-over, when the session starts on its own
        win = read_window(ev.get("transcript_path"), cfg.root)
        rec["window"] = win.window
        h = place.handover(ev, cfg, store or _store(cfg), Scrubber.from_env(environ, root=cfg.root), now)
        rec.update(delivered=list(h.ids), entries=list(h.ids), chars=len(h.text))
        if h.overflow:
            _save_pending(cfg, ev, list(h.overflow))
        return ({"hookSpecificOutput": {"hookEventName": name, "additionalContext": h.text}}, None) if h.text else (None, None)
    if act is None and not checkable:
        return None, None
    if store is None:
        store = _store(cfg)
    scrub = Scrubber.from_env(environ, root=cfg.root)
    os.makedirs(cfg.log_dir, exist_ok=True)
    win = read_window(ev.get("transcript_path"), cfg.root)
    rec["window"], rec["window_lines"] = win.window, win.lines

    # 2. refusal of a checkable binding
    if checkable:
        hit = refuse.refusal(store, _checks(cfg, store), tool, ti, cfg.root, ev.get("cwd"), **_session_kw(cfg, ev))
        if hit:
            e, _check = hit
            rec["refused"] = e.id
            rec["entries"] = [e.id]
            return {"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny",
                                           "permissionDecisionReason": refuse.reason(e, scrub)}}, None
    if act is None:
        return None, None

    # 3. the window's manifest: its places from the transcript, the hook's own deliveries in it from the log
    got_e, got_s = held(_log_path(cfg, ev), win.window)
    manifest = Manifest(entries=got_e, spans=got_s, places=win.manifest.places)
    at_held = act.kind in ("place", "edit") and act.path in manifest.places
    rec["held"] = at_held     # held: not the first touch of this place in the window; nothing is delivered again

    # 4a. binding entries left over from the last delivery come first (Pack.overflow; 1.1b's duty for the hook)
    budget = min(cfg.budget_chars, CAP - RESERVE)
    ho = place.handover(ev, cfg, store, scrub, now) if cfg.arm and name == "UserPromptSubmit" else place.Hand()
    pending = list(ho.overflow) + [(i, t) for i, t in _load_pending(cfg, ev) if i not in manifest.entries]
    take, over = _take(pending, budget - len(ho.text))
    parts = ([ho.text] if ho.text else []) + [t for _, t in take]
    ents, spans, upd = list(ho.ids) + [i for i, _ in take], [], None
    rec["overflow_in"] = [i for i, _ in take]
    if over:
        rec["over_budget"] = take[0][0]
    room = 0 if over else max(0, budget - sum(len(t) + 2 for t in parts))
    delivered = list(ho.ids)
    new_over = []

    con = _connect(cfg.map)
    tree = _connect(cfg.tree) if cfg.tree else None
    # 4b. the lookup and its delivery
    if not at_held:
        lk = lookup(act, store, con, tree=tree, manifest=manifest, scrubber=scrub, code_channels=cfg.code_channels)
        pack = (deliver or _default_deliver())(
            lk, budget_chars=room, log=cfg.outcome_log or os.path.join(cfg.log_dir, "outcome.jsonl"),
            session=ev.get("session_id"), scrubber=scrub, calls_left=None)   # calls left: unknown to the hook
        got = {c.id: c for c in lk.binding + lk.others}
        ents += [it.id for it in pack.items if it.what == "entry"]
        spans += [it.id for it in pack.items if it.what == "span"]
        delivered += [it.id for it in pack.items]
        new_over = list(pack.overflow)
        if pack.text and pack.text.strip():
            parts.append(pack.text.strip())
    else:
        got = {}

    # 5. the read cut; its note within the cap or no cut (never beside an entry longer than the budget)
    if tool == "Read" and act.range is None and not over:
        traces = [t for i in ents if i in got and got[i].entry is not None for t in got[i].entry.trace
                  if t.path == act.path]
        c = cut.plan(con, cfg.root, act.path, win.named, {t.span for t in traces if t.span},
                     any(t.span is None for t in traces), win.edits.get(act.path))
        note = cut.note(act.path, c) if c else ""
        if c and len("\n\n".join(parts + [note])) <= CAP:
            rec["cut"] = {k: c[k] for k in ("first", "last", "total")}
            rec["given"] = [c["first"], c["last"]]
            upd = dict(ti, offset=c["first"], limit=c["last"] - c["first"] + 1)
            parts.append(note)
    new = [x for x in new_over if x[0] not in {i for i, _ in pending}]
    waiting = pending[len(take):] + new
    rec["overflow_out"] = [i for i, _ in waiting]
    save = (waiting, pending + new) if waiting or pending else None   # (the reply sent, the reply not sent)
    if not parts:
        return None, save
    text = "\n\n".join(parts)
    if len(text) > CAP and not (over and len(parts) == 1):
        raise AssertionError(f"added text {len(text)} chars over the cap {CAP}")   # deliver broke its budget
    rec.update(chars=len(text), delivered=delivered, entries=ents, spans=spans)
    hso = {"hookEventName": name, "additionalContext": text}
    if upd is not None:
        hso.update(permissionDecision="allow", permissionDecisionReason="ctree read cut", updatedInput=upd)
    return {"hookSpecificOutput": hso}, save
