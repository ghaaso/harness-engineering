#!/usr/bin/env python3
"""mem: the benchmark's memory tool (PLAN.md section 3).

  mem init                  create the store file
  mem add entry.json        the write gate: scrub, duplicate, stored-not-found, control pair, review
  mem event ID KIND         append one event to the record
  mem rebuild               rebuild `entries` and the indexes from `events`
  mem lookup ERROR --trigger T   what the store knows about this error (read-only; "-" reads stdin);
                            a lead's check runs in --repo first, and its fix is shown only if it finds the cause

The store is the file named by --store, or $MEM_STORE. Exit codes: 0 done, 1 refused, 2 usage error.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gate  # noqa: E402
import lookup as lookup_mod  # noqa: E402
import store  # noqa: E402


def _store_path(args):
    path = args.store or os.environ.get("MEM_STORE")
    if not path:
        raise store.StoreError("no store: pass --store FILE or set MEM_STORE")
    return path


def cmd_init(args):
    store.init(_store_path(args))
    print(json.dumps({"store": str(_store_path(args)), "ok": True}))
    return 0


def cmd_add(args):
    try:
        entry = json.loads(Path(args.entry).read_text())
    except (OSError, ValueError) as e:
        raise store.StoreError("cannot read %s: %s" % (args.entry, e))
    if not isinstance(entry, dict):
        raise store.StoreError("%s is not a JSON object" % args.entry)
    con = store.connect(_store_path(args))
    try:
        store.rebuild(con)  # so the duplicate checks see exactly what `events` holds
        result = gate.add_entry(con, entry, repo=args.repo, timeout=args.timeout)
    finally:
        con.close()
    print(json.dumps(result))
    return 0 if result["stored"] else 1


def cmd_event(args):
    try:
        body = json.loads(args.body)
    except ValueError as e:
        raise store.StoreError("--body is not JSON: %s" % e)
    con = store.connect(_store_path(args))
    try:
        with con:
            event_id = store.append_event(con, args.entry_id, args.kind, args.actor, body)
    finally:
        con.close()
    print(json.dumps({"event": event_id}))
    return 0


def cmd_rebuild(args):
    con = store.connect(_store_path(args))
    try:
        n = store.rebuild(con)
    finally:
        con.close()
    print(json.dumps({"rebuilt": n}))
    return 0


def cmd_lookup(args):
    raw = sys.stdin.read() if args.error == "-" else args.error
    if not raw.strip():
        raise store.StoreError("no error text to look up")
    marks = lookup_mod.load_thresholds(args.thresholds or os.environ.get("MEM_THRESHOLDS"))
    con = store.connect(_store_path(args), readonly=True)  # a lookup never writes to the store
    try:
        res = lookup_mod.answer(con, raw, args.trigger, marks, repo=args.repo or os.getcwd(), timeout=args.timeout)
        reply = res["reply"]
    finally:
        con.close()
    log = args.log or os.environ.get("MEM_LOG")
    if log:
        log_con = lookup_mod.open_log(log)
        try:
            lookup_mod.log_lookup(
                log_con, args.run or os.environ.get("MEM_RUN", "adhoc"), args.arm or os.environ.get("MEM_ARM", "adhoc"),
                args.stage or os.environ.get("MEM_STAGE", "work"), res, raw, reply)
        finally:
            log_con.close()
    print(json.dumps(res) if args.json else reply)
    return 0


def build_parser():
    p = argparse.ArgumentParser(prog="mem", description=__doc__.split("\n\n")[0])
    p.add_argument("--store", help="the store file (default: $MEM_STORE)")
    sub = p.add_subparsers(dest="command", metavar="COMMAND")
    sub.required = True
    sub.add_parser("init", help="create the store file").set_defaults(func=cmd_init)
    a = sub.add_parser("add", help="add an entry through the write gate")
    a.add_argument("entry", help="entry.json")
    a.add_argument("--repo", help="git repository holding the control commits")
    a.add_argument("--timeout", type=int, default=300, help="seconds per check run (default 300)")
    a.set_defaults(func=cmd_add)
    e = sub.add_parser("event", help="append one event to the record")
    e.add_argument("entry_id")
    e.add_argument("kind", choices=store.EVENT_KINDS)
    e.add_argument("--actor")
    e.add_argument("--body", default="{}", help="JSON object (default {})")
    e.set_defaults(func=cmd_event)
    sub.add_parser("rebuild", help="rebuild entries and the indexes from events").set_defaults(func=cmd_rebuild)
    l = sub.add_parser("lookup", help="look an error up in the store (read-only); a lead's fix is shown only if its check finds the cause")
    l.add_argument("error", help='the error text, or "-" for stdin')
    l.add_argument("--trigger", required=True, choices=lookup_mod.TRIGGERS, help="why the AI is asking")
    l.add_argument("--log", help="this run's lookups-<run>.db (default: $MEM_LOG; no log if neither)")
    l.add_argument("--run", help="run id for the log (default: $MEM_RUN)")
    l.add_argument("--arm", help="arm for the log (default: $MEM_ARM)")
    l.add_argument("--stage", help="plan, admit, work, check or learn (default: $MEM_STAGE)")
    l.add_argument("--thresholds", help="thresholds.json (default: $MEM_THRESHOLDS, else the frozen file if it exists)")
    l.add_argument("--repo", help="the run's own copy of the code, where a lead's check runs (default: the current folder)")
    l.add_argument("--timeout", type=int, default=300, help="seconds for a lead's check (default 300)")
    l.add_argument("--json", action="store_true", help="print the whole result as JSON")
    l.set_defaults(func=cmd_lookup)
    return p


def main(argv=None):
    args = build_parser().parse_args(argv)
    try:
        return args.func(args)
    except store.StoreError as e:
        print("mem: %s" % e, file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
