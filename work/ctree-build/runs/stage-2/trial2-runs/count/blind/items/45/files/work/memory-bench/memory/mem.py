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
import fresh  # noqa: E402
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


def _need_store(path: str) -> None:
    if not Path(path).is_file():
        raise store.StoreError("no store at %s" % path)


def cmd_refresh(args) -> int:
    _need_store(args.db)
    con = store.connect(args.db, readonly=args.no_save)
    try:
        out = fresh.refresh(con, args.workdir, save=not args.no_save)
    finally:
        con.close()
    print(json.dumps(out, sort_keys=True))
    return 0


def cmd_check(args) -> int:
    _need_store(args.db)
    con = store.connect(args.db, readonly=not args.record)
    try:
        out = fresh.recheck(con, args.id, args.workdir, timeout=args.timeout, record=args.record)
    finally:
        con.close()
    print(json.dumps(out, sort_keys=True))
    return {"fires": 1, "quiet": 0}.get(out["outcome"], 2)


def cmd_diff(args) -> int:
    _need_store(args.db)
    try:
        text = sys.stdin.read() if args.patch == "-" else Path(args.patch).read_text()
    except (OSError, ValueError) as e:
        print("mem: cannot read %s: %s" % (args.patch, e), file=sys.stderr)
        return 2
    con = store.connect(args.db, readonly=True)
    try:
        res = fresh.diff(con, text, args.workdir, timeout=args.check_timeout)
    finally:
        con.close()
    print(json.dumps(res, sort_keys=True) if args.json else fresh.diff_text(res))
    return 1 if res["warnings"] else 0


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
    rf = sub.add_parser("refresh", help="mark entries whose footprint files changed as suspect (writes events)")
    rf.add_argument("--workdir", default=os.environ.get("MEM_WORKDIR") or os.getcwd(),
                    help="the code to compare with (default: $MEM_WORKDIR or cwd)")
    rf.add_argument("--no-save", action="store_true", help="only report: open the store read-only, write nothing")
    rf.set_defaults(func=cmd_refresh)
    ck = sub.add_parser("check", help="run one entry's check on a copy of the code; exit 1 fires, 0 quiet, 2 broken")
    ck.add_argument("id", help="the entry id")
    ck.add_argument("--workdir", default=os.environ.get("MEM_WORKDIR") or os.getcwd())
    ck.add_argument("--timeout", type=int, default=lookup.CHECK_TIMEOUT, help="seconds the check may run")
    ck.add_argument("--record", action="store_true",
                    help="on a conclusive answer, write check_passed with the footprint's new hashes (ends suspect)")
    ck.set_defaults(func=cmd_check)
    df = sub.add_parser("diff", help="warn when a patch touches what an entry protects and its check fires after it")
    df.add_argument("patch", help="a unified diff file, or - for stdin")
    df.add_argument("--workdir", default=os.environ.get("MEM_WORKDIR") or os.getcwd(),
                    help="the code the patch applies to (it is applied to a scratch copy only)")
    df.add_argument("--check-timeout", type=int, default=lookup.CHECK_TIMEOUT)
    df.add_argument("--json", action="store_true")
    df.set_defaults(func=cmd_diff)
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
