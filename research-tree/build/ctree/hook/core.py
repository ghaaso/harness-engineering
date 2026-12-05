"""The hook at the act (D5, D6; piece 1.2, shrunk by VERDICT-0.6: no check of names). One call per hook event:

  1. the act's features (act.py);
  2. a write or a command against a binding entry a program can check is refused, the reason carrying the entry
     (refuse.py);
  3. the window's manifest from the session's own transcript (manifest.py);
  4. at the first touch of a place in the window (and at every prompt, command and error), the lookup and its delivery
     (`lookup.lookup`, `lookup.deliver.deliver`), added to the session with the call's result;
  5. a whole-file Read is cut to the place (cut.py);
  6. every event is written to the read-event log, whatever happened above (an error included).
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
from lookup import lookup
from lookup.scrub import Scrubber

from . import cut, refuse
from .act import READ_TOOLS, WRITE_TOOLS, act_of, rel
from .manifest import marker, read_window

CAP = 10_000          # the platform's cap on a hook's added text (hooks page; checked in NOTES-1.2.md)
RESERVE = 1_000       # kept out of the delivery budget for the cut's note and the marker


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

    @classmethod
    def load(cls, path):
        with open(path, encoding="utf-8") as f:
            return cls(**json.load(f))


def _connect(path):
    return sqlite3.connect(f"file:{path}?mode=ro", uri=True)


def _default_deliver():
    from lookup.deliver import deliver   # piece 1.1b (unit ct-deliver-iface)
    return deliver


def _sid(ev):
    return "".join(c for c in str(ev.get("session_id") or "nosession") if c.isalnum() or c == "-")[:64]


def _log(cfg, ev, rec):
    os.makedirs(cfg.log_dir, exist_ok=True)
    with open(os.path.join(cfg.log_dir, f"{_sid(ev)}.jsonl"), "a", encoding="utf-8") as f:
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


def handle(ev, cfg, *, deliver=None, now=None, store=None):
    """The hook's output (a dict to print as JSON) for the event `ev`, or None. Always logs one record."""
    t0 = time.perf_counter()
    ti = ev.get("tool_input") or {}
    rec = {"t": (now or dt.datetime.now(dt.timezone.utc)).isoformat(timespec="milliseconds"),
           "session": ev.get("session_id"), "event": ev.get("hook_event_name"), "tool": ev.get("tool_name"),
           "tool_use_id": ev.get("tool_use_id"), "kind": _kind(ev), "path": None, "asked": None, "given": None,
           "held": None, "delivered": [], "chars": 0, "refused": None, "cut": None, "error": None}
    if ev.get("tool_name") == "Read":
        from .act import read_range
        rec["asked"] = list(read_range(ti)) if read_range(ti) else "whole"
        rec["given"] = rec["asked"]
    out = None
    try:
        out = _handle(ev, cfg, rec, deliver, now or dt.datetime.now(dt.timezone.utc), store)
    except Exception as e:   # fail open; the record says why
        rec["error"] = f"{type(e).__name__}: {Scrubber.from_env(root=cfg.root)(str(e))[:300]}"
        out = None
    finally:
        rec["ms"] = round((time.perf_counter() - t0) * 1000, 1)
        _log(cfg, ev, rec)
    return out


def _handle(ev, cfg, rec, deliver, now, store):
    name, tool, ti = ev.get("hook_event_name"), ev.get("tool_name"), ev.get("tool_input") or {}
    act = act_of(ev, cfg.root, now)
    p = rel(ti.get("file_path") or ti.get("notebook_path") or ti.get("path"), cfg.root, ev.get("cwd"))
    rec["path"] = p
    if store is None and (act is not None or tool in WRITE_TOOLS or tool == "Bash"):
        store = _resolve(cfg.store_loader)(cfg.store)
    scrub = Scrubber.from_env(root=cfg.root)
    os.makedirs(cfg.log_dir, exist_ok=True)

    # 2. refusal of a checkable binding
    if name == "PreToolUse" and (tool in WRITE_TOOLS or tool == "Bash"):
        from .storefile import checks as load_checks
        hit = refuse.refusal(store, load_checks(cfg.store, cfg.checks), tool, ti, cfg.root, ev.get("cwd"))
        if hit:
            e, _check = hit
            rec["refused"] = e.id
            return {"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny",
                                           "permissionDecisionReason": refuse.reason(e, scrub, marker([e.id]))}}
    if act is None:
        return None

    # 3. the window's manifest
    win = read_window(ev.get("transcript_path"), cfg.root)
    rec["window_lines"] = win.lines
    held = act.kind in ("place", "edit") and act.path in win.manifest.places
    rec["held"] = held        # held: not the first touch of this place in the window; nothing is delivered again

    # 4a. binding entries left over from the last delivery come first (Pack.overflow; 1.1b's duty for the hook)
    budget = min(cfg.budget_chars, CAP - RESERVE)
    pending = [(i, t) for i, t in _load_pending(cfg, ev) if i not in win.manifest.entries]
    take, over = _take(pending, budget)
    parts = [t for _, t in take]
    ents, spans, upd = [i for i, _ in take], [], None
    rec["overflow_in"] = [i for i, _ in take]
    if over:
        rec["over_budget"] = take[0][0]
    room = 0 if over else max(0, budget - sum(len(t) + 2 for t in parts))
    new_over = []

    con = _connect(cfg.map)
    tree = _connect(cfg.tree) if cfg.tree else None
    try:
        # 4b. the lookup and its delivery
        if not held:
            lk = lookup(act, store, con, tree=tree, manifest=win.manifest, scrubber=scrub)
            pack = (deliver or _default_deliver())(
                lk, budget_chars=room, log=cfg.outcome_log or os.path.join(cfg.log_dir, "outcome.jsonl"),
                session=ev.get("session_id"), scrubber=scrub, calls_left=None)   # calls left: unknown to the hook
            got = {c.id: c for c in lk.binding + lk.others}
            ents += [it.id for it in pack.items if it.what == "entry"]
            spans += [it.id for it in pack.items if it.what == "span"]
            rec["delivered"] = [it.id for it in pack.items]
            new_over = list(pack.overflow)
            if pack.text and pack.text.strip():
                parts.append(pack.text.strip())
        else:
            got = {}

        # 5. the read cut
        if tool == "Read" and act.range is None:
            traces = [t for i in ents if i in got and got[i].entry is not None for t in got[i].entry.trace
                      if t.path == act.path]
            c = cut.plan(con, cfg.root, act.path, win.named, {t.span for t in traces if t.span},
                         any(t.span is None for t in traces), win.edits.get(act.path))
            if c:
                rec["cut"] = {k: c[k] for k in ("first", "last", "total")}
                rec["given"] = [c["first"], c["last"]]
                upd = dict(ti, offset=c["first"], limit=c["last"] - c["first"] + 1)
                parts.append(cut.note(act.path, c))
    finally:
        con.close()
        if tree is not None:
            tree.close()
    waiting = pending[len(take):] + [x for x in new_over if x[0] not in {i for i, _ in pending}]
    rec["overflow_out"] = [i for i, _ in waiting]
    if waiting or pending:
        _save_pending(cfg, ev, waiting)
    if not parts:
        return None
    if ents or spans:
        parts.append(marker(ents, spans))
    text = "\n\n".join(parts)
    if len(text) > CAP and not over:
        raise AssertionError(f"added text {len(text)} chars over the cap {CAP}")
    rec["chars"] = len(text)
    hso = {"hookEventName": name, "additionalContext": text}
    if upd is not None:
        hso.update(permissionDecision="allow", permissionDecisionReason="ctree read cut", updatedInput=upd)
    return {"hookSpecificOutput": hso}
