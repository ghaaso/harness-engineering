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


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(prog="mem", description=__doc__.strip())
    p.add_argument("--db", default=default_db(), help="the store file (default: $MEM_DB or memory.db)")
    sub = p.add_subparsers(dest="command", metavar="command")
    sub.required = True
    sub.add_parser("init", help="create the store file").set_defaults(func=cmd_init)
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
