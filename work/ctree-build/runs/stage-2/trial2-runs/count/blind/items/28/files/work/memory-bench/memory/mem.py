#!/usr/bin/env python3
"""mem: the memory's command line (PLAN.md §3).

The store is $MEM_DB, or `memory.db` beside this file, unless --db says otherwise.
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


def default_db() -> str:
    return os.environ.get("MEM_DB") or str(Path(__file__).resolve().parent / "memory.db")


def cmd_init(args) -> int:
    con = store.create(args.db)
    print(json.dumps({"db": args.db, "events": con.execute("SELECT count(*) FROM events").fetchone()[0]}))
    return 0


def cmd_rebuild(args) -> int:
    con = store.create(args.db)
    print(json.dumps(store.rebuild(con), sort_keys=True))
    return 0


def cmd_add(args) -> int:
    try:
        entry = json.loads(Path(args.entry).read_text())
    except (OSError, ValueError) as e:
        print("mem: cannot read %s: %s" % (args.entry, e), file=sys.stderr)
        return 2
    cmd = args.reviewer_cmd or os.environ.get("MEM_REVIEWER_CMD")
    reviewer = gate.command_reviewer(cmd) if cmd else None
    con = store.create(args.db)
    out = gate.add(con, entry, repo=args.repo, reviewer=reviewer, actor=args.actor, timeout=args.timeout)
    print(json.dumps(out, sort_keys=True))
    return 0 if out["ok"] else 1


def cmd_lookup(args) -> int:
    raw = sys.stdin.read() if args.error == "-" else args.error
    reply, ans = lookup.lookup(args.db, raw, args.trigger, log_path=args.log, run=args.run, arm=args.arm,
                               stage=args.stage, workdir=args.workdir, check_timeout=args.check_timeout)
    print(json.dumps(ans, sort_keys=True) if args.json else reply)
    return 0


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(prog="mem", description=__doc__.strip())
    p.add_argument("--db", default=default_db(), help="the store file (default: $MEM_DB or memory.db)")
    sub = p.add_subparsers(dest="command", metavar="command")
    sub.required = True
    sub.add_parser("init", help="create the store file").set_defaults(func=cmd_init)
    add = sub.add_parser("add", help="add an entry from entry.json through the write gate")
    add.add_argument("entry", help="entry.json")
    add.add_argument("--repo", default=str(Path(__file__).resolve().parent.parent / "clinic-lite"),
                     help="git repository holding the control commits (default: clinic-lite)")
    add.add_argument("--reviewer-cmd", help="command that reads the entry as JSON and prints the verdict "
                                            "(default: $MEM_REVIEWER_CMD)")
    add.add_argument("--actor", default="mem", help="who is writing (recorded in events)")
    add.add_argument("--timeout", type=int, default=600, help="seconds allowed per check run")
    add.set_defaults(func=cmd_add)
    lk = sub.add_parser("lookup", help="ask the store about an error (opens it read-only)")
    lk.add_argument("error", help="the error text, or - to read it from stdin")
    lk.add_argument("--trigger", required=True, choices=lookup.TRIGGERS, help="why the lookup is made")
    lk.add_argument("--log", default=os.environ.get("MEM_LOOKUPS"),
                    help="this run's lookups-<run>.db (default: $MEM_LOOKUPS; none means no log)")
    lk.add_argument("--run", default=os.environ.get("MEM_RUN", "adhoc"))
    lk.add_argument("--arm", default=os.environ.get("MEM_ARM", ""))
    lk.add_argument("--stage", default=os.environ.get("MEM_STAGE", "work"))
    lk.add_argument("--workdir", default=os.environ.get("MEM_WORKDIR") or os.getcwd(),
                    help="the run's own copy of the code, where a lead's check runs (default: $MEM_WORKDIR or cwd)")
    lk.add_argument("--check-timeout", type=int, default=lookup.CHECK_TIMEOUT, help="seconds a check may run")
    lk.add_argument("--json", action="store_true", help="print the answer as JSON instead of the reply")
    lk.set_defaults(func=cmd_lookup)
    sub.add_parser("rebuild", help="rebuild entries and the indexes from events").set_defaults(func=cmd_rebuild)
    return p


def main(argv=None) -> int:
    args = build_parser().parse_args(argv)
    try:
        return args.func(args)
    except store.StoreError as e:
        print("mem: %s" % e, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
