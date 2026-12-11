#!/usr/bin/env python3
"""mem: the memory benchmark's store (PLAN.md §3). Standard library only.

    mem init                create the store file
    mem add entry.json      the write gate (section 3.4)
    mem event ID KIND       record one more event for an entry (suspect, retired, ...)
    mem rebuild             rebuild `entries` and its indexes from `events`
    mem show ID             print one entry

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
import store  # noqa: E402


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
    s = sub.add_parser("show", help="print one entry")
    s.add_argument("id")
    s.set_defaults(fn=cmd_show)
    args = p.parse_args(argv)
    return args.fn(args)


if __name__ == "__main__":
    sys.exit(main())
