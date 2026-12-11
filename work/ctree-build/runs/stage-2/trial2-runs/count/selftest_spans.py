import sqlite3, sys, subprocess
from common import *
from spans import file_spans
from maps import span_ids
run, commit = "T1", "ea98e1c4be4e5b3a8d0c7f1a9e8d2c4b5a6f7e80"
commit = git(run, "rev-parse", "ea98e1c4").strip()
con = sqlite3.connect(f"file:{R}/{run}/maps/he/{commit}.sqlite?mode=ro", uri=True)
ids = span_ids(con)
files = ["work/memory-bench/PLAN.md", "work/memory-bench/memory/lookup.py", "work/memory-bench/scripts/validate.py", "docs/program/KNOWLEDGE-STORE-DESIGN-2026-11.md", "work/memory-bench/memory/schema.sql"]
for f in files:
    want = {s: h for s, h in ids.values() if s.split("#")[0] == f}
    text = git(run, "show", f"{commit}:{f}")
    got = file_spans(f, text)
    print(f, len(want), len(got), want == got, flush=True)
