#!/usr/bin/env python3
"""mem: the memory benchmark's store (PLAN.md §3). Standard library only.

    mem init                create the store file
    mem add entry.json      the write gate (section 3.4)
    mem event ID KIND       record one more event for an entry (suspect, retired, ...)
    mem rebuild             rebuild `entries` and its indexes from `events`
    mem show ID             print one entry
    mem refresh             mark entries whose protected files changed as suspect (--dry-run only reports)
    mem check ID            re-run one entry's check; a pass makes a suspect entry verified again
    mem diff PATCH          warn when a patch touches what an entry protects and that entry's check fires on the result
    mem lookup ERROR       mask, search the store, check a lead on this copy, reply (<= 2,000 characters)

The store file is --db, else $MEM_DB, else memory.db beside this file.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import gate  # noqa: E402
import lookup  # noqa: E402
import store  # noqa: E402
import upkeep  # noqa: E402


def _db(args):
    return args.db or os.environ.get("MEM_DB") or str(store.HERE / "memory.db")


def cmd_init(args):
    store.init(_db(args)).close()
    print("store ready:", _db(args))
    return 0


def cmd_rebuild(args):
    conn = store.connect(_db(args))
    n = store.rebuild(conn)
    print("rebuilt %d entries from %d events" % (n, conn.execute("SELECT COUNT(*) FROM events").fetchone()[0]))
    return 0


def cmd_event(args):
    if args.kind == "recorded":
        print("mem: an entry is recorded only by `mem add`", file=sys.stderr)
        return 2
    conn = store.connect(_db(args))
    body = json.loads(args.body)
    conn.execute("BEGIN IMMEDIATE")
    try:
        store.append_event(conn, args.id, args.kind, body, actor=args.actor)
        store.refresh_entry(conn, args.id)
        conn.execute("COMMIT")
    except BaseException:
        conn.execute("ROLLBACK")
        raise
    return 0


def cmd_show(args):
    conn = store.connect(_db(args), readonly=True)
    row = conn.execute("SELECT * FROM entries WHERE id = ?", (args.id,)).fetchone()
    if row is None:
        print("no entry", args.id, file=sys.stderr)
        return 1
    print(json.dumps(dict(row), indent=2, sort_keys=True))
    return 0


def cmd_add(args):
    entry = json.loads(Path(args.entry).read_text())
    conn = store.connect(_db(args))
    result = gate.add(conn, entry, repo=args.repo)
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0 if result["ok"] else 1


def cmd_lookup(args):
    raw = sys.stdin.read() if args.error == "-" else args.error
    reply, ans, outcome = lookup.respond(_db(args), raw, repo=args.repo or os.getcwd(), gate_on=not args.no_gate,
                                         marks=lookup.load_marks(args.thresholds), timeout=args.check_timeout)
    print(reply)
    log_path = args.log or os.environ.get("MEM_LOG")
    if log_path:
        lookup.log(log_path, run=args.run or os.environ.get("MEM_RUN") or "adhoc", arm=args.arm or "adhoc",
                   stage=args.stage, trigger=args.trigger, raw_error=raw, ans=ans, chars=len(reply),
                   check_outcome=outcome)
    return 0


def cmd_refresh(args):
    conn = store.connect(_db(args), readonly=args.dry_run)
    print(json.dumps(upkeep.refresh(conn, args.repo or os.getcwd(), save=not args.dry_run), indent=2, sort_keys=True))
    return 0


def cmd_check(args):
    conn = store.connect(_db(args))
    res = upkeep.check(conn, args.id, args.repo or os.getcwd(), timeout=args.check_timeout, save=not args.dry_run)
    print(json.dumps(res, indent=2, sort_keys=True))
    return 0 if res["ok"] else 1


def cmd_diff(args):
    patch = sys.stdin.read() if args.patch == "-" else Path(args.patch).read_text()
    conn = store.connect(_db(args), readonly=True)
    res = upkeep.diff(conn, patch, args.repo or os.getcwd(), timeout=args.check_timeout)
    if not res["ok"]:
        print("mem diff:", res["reason"], file=sys.stderr)
        return 2
    for w in res["warnings"]:
        print("WARNING: this change touches %s, which %s protects, and its check finds the cause on the result: %s"
              % (", ".join(w["files"]), w["id"], w["cause"]))
    if not res["warnings"]:
        print("no warnings (%d entries protect files this change touches)" % len(res["considered"]))
    return 0


def main(argv=None):
    p = argparse.ArgumentParser(prog="mem", description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--db", help="the store file")
    sub = p.add_subparsers(dest="cmd", required=True, metavar="COMMAND")
    sub.add_parser("init", help="create the store file").set_defaults(fn=cmd_init)
    a = sub.add_parser("add", help="the write gate: scrub, duplicate, already stored, control pair, review")
    a.add_argument("entry", help="entry.json")
    a.add_argument("--repo", help="the git repository the control pair runs in (default: entry's `repo`)")
    a.set_defaults(fn=cmd_add)
    sub.add_parser("rebuild", help="rebuild entries and indexes from events").set_defaults(fn=cmd_rebuild)
    e = sub.add_parser("event", help="record an event for an entry")
    e.add_argument("id")
    e.add_argument("kind", choices=[k for k in store.KINDS if k != "recorded"])
    e.add_argument("--body", default="{}")
    e.add_argument("--actor")
    e.set_defaults(fn=cmd_event)
    r = sub.add_parser("refresh", help="mark entries whose protected files changed as suspect")
    r.add_argument("--repo", help="the project to compare with (default: here)")
    r.add_argument("--dry-run", action="store_true", help="only report; open the store read-only and save nothing")
    r.set_defaults(fn=cmd_refresh)
    c = sub.add_parser("check", help="re-run one entry's check (control pair, then this project)")
    c.add_argument("id")
    c.add_argument("--repo", help="the project (default: here); control commits are read from it")
    c.add_argument("--dry-run", action="store_true", help="run the check but record nothing")
    c.add_argument("--check-timeout", type=int, default=600)
    c.set_defaults(fn=cmd_check)
    d = sub.add_parser("diff", help="warn when a patch brings a stored cause back (read-only)")
    d.add_argument("patch", help="a unified diff file, or - for stdin")
    d.add_argument("--repo", help="the project the patch is for (default: here); it is copied, never changed")
    d.add_argument("--check-timeout", type=int, default=600)
    d.set_defaults(fn=cmd_diff)
    s = sub.add_parser("show", help="print one entry")
    s.add_argument("id")
    s.set_defaults(fn=cmd_show)
    l = sub.add_parser("lookup", help="ask the store about an error (read-only); nothing is pushed, you ask")
    l.add_argument("error", help="the error text, or - to read it from stdin")
    l.add_argument("--trigger", required=True, choices=lookup.TRIGGERS, help="why you are asking")
    l.add_argument("--log", help="this run's lookup log, lookups-<run>.db (else $MEM_LOG; no log if neither)")
    l.add_argument("--run", help="run id for the log (else $MEM_RUN)")
    l.add_argument("--arm", help="arm for the log")
    l.add_argument("--stage", default="work", choices=("plan", "admit", "work", "check", "learn"))
    l.add_argument("--repo", help="the run's own copy of the project, where a lead's check runs (default: here)")
    l.add_argument("--no-gate", action="store_true", help="show a lead's fix without running its check (the SM-g arm only)")
    l.add_argument("--check-timeout", type=int, default=600, help="seconds a check may run")
    l.add_argument("--thresholds", help="thresholds.json (else $MEM_THRESHOLDS, else the frozen file if step 6 made it)")
    l.set_defaults(fn=cmd_lookup)
    args = p.parse_args(argv)
    return args.fn(args)


if __name__ == "__main__":
    sys.exit(main())
