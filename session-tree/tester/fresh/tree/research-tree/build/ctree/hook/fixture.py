"""Hand-made fixtures for the hook's tests: a small repository with its map, a store file, a transcript, and a spy on
1.1b's deliver. No real data."""
from __future__ import annotations

import dataclasses
import datetime as dt
import json
import sqlite3
import time

import maps.core as core
from maps import map_at
from maps.test_maps import T0, git

NOW = dt.datetime(2026, 12, 5, 12, 0, tzinfo=dt.timezone.utc)
N_FN = 50
BIG = "".join(f"def fn_{i:02d}():\n    x = {i}\n    y = x + 1\n    return y\n\n" for i in range(N_FN))  # 250 lines
SMALL = "def tiny():\n    return 1\n"
FROZEN = "def frozen():\n    return 2\n"
PREREG = "# prereg\n\nrule one\nrule two\n--- frozen above ---\n\nlog entry 1\n"


def fn_lines(i):
    """Lines of fn_i in BIG, (first, last) inclusive, as the map's span gives them (the def to the return)."""
    return 5 * i + 1, 5 * i + 4


def make_repo(tmp_path, monkeypatch):
    monkeypatch.setenv("CTREE_MAPS_DIR", str(tmp_path / "maps"))
    for f in (core._common_dir, core._root_of, core._reflog):
        f.cache_clear()
    r = tmp_path / "proj"
    (r / "pkg").mkdir(parents=True)
    (r / "docs").mkdir()
    for p, t in (("pkg/big.py", BIG), ("pkg/small.py", SMALL), ("pkg/frozen.py", FROZEN), ("docs/prereg.md", PREREG)):
        (r / p).write_text(t)
    git(r, "init", "-q", "-b", "main")
    git(r, "add", "-A")
    git(r, "commit", "-q", "-m", "first", t=T0)
    c = git(r, "rev-parse", "HEAD")
    return str(r), map_at(str(r), c)


def entry(i, **kw):
    d = {"id": i, "kind": "finding", "state": "settled", "claim": f"claim of {i}", "body": "", "places": [],
         "body_only": True, "handles": [], "trace": [], "not_when": [], "superseded_by": None}
    d.update(kw)
    return d


def write_jsonl(path, rows):
    with open(path, "w", encoding="utf-8") as f:
        for r in rows:
            f.write(json.dumps(r) + "\n")
    return str(path)


def config(tmp_path, root, map_path, entries, checks=None):
    from hook import Config
    st = write_jsonl(tmp_path / "store.jsonl", entries)
    ck = write_jsonl(tmp_path / "checks.jsonl", checks) if checks else None
    return Config(root=root, map=map_path, store=st, log_dir=str(tmp_path / "log"), checks=ck)


def log_records(cfg, session="s1"):
    try:
        with open(f"{cfg.log_dir}/{session}.jsonl") as f:
            return [json.loads(x) for x in f]
    except FileNotFoundError:
        return []


# ---- transcript lines (the form Claude Code 2.1.328 writes; NOTES-1.2.md, platform run s1)

def t_prompt(text, meta=False):
    d = {"type": "user", "message": {"role": "user", "content": text}}
    if meta:
        d["isMeta"] = True
    return d


def t_tool_use(name, inp):
    return {"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "tu", "name": name, "input": inp}]}}


def t_read_result(abs_path, text="...", start=1):
    return {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "tu", "content": text}]},
            "toolUseResult": {"type": "text", "file": {"filePath": abs_path, "content": text, "numLines": 1,
                                                       "startLine": start, "totalLines": 1}}}


def t_result(text):
    return {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "tu", "content": text}]},
            "toolUseResult": {"stdout": text}}


def t_edit_result(abs_path, new_start, new_lines):
    return {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "tu", "content": "ok"}]},
            "toolUseResult": {"filePath": abs_path, "structuredPatch": [
                {"oldStart": new_start, "oldLines": 1, "newStart": new_start, "newLines": new_lines}]}}


def t_context(text):
    return {"type": "attachment", "attachment": {"type": "hook_additional_context", "content": [text],
                                                 "hookName": "PreToolUse:Read", "hookEvent": "PreToolUse"}}


def t_compact():
    return {"type": "system", "subtype": "compact_boundary", "content": "Conversation compacted"}


def event(name, tool=None, ti=None, transcript=None, cwd=None, root=None, tuid="tu1", **kw):
    d = {"session_id": "s1", "hook_event_name": name, "transcript_path": transcript, "cwd": cwd or root,
         "tool_use_id": tuid}
    if tool:
        d["tool_name"] = tool
        d["tool_input"] = ti or {}
    d.update(kw)
    return d


# ---- a stub of 1.1b's deliver (until ct-deliver-iface lands): binding whole, then headlines, within the budget

class Spy:
    """1.1b's real deliver, with its calls kept (lookup, kwargs). fill: extra text added (to test the cap);
    fail: raise instead (to test that the log still gets its record); delay: seconds slept first (a slow hook)."""

    def __init__(self, fill=0, fail=False, delay=0):
        self.calls, self.fill, self.fail, self.delay = [], fill, fail, delay

    def __call__(self, lk, **kw):
        time.sleep(self.delay)
        if self.fail:
            raise RuntimeError("deliver failed")
        from lookup.deliver import deliver
        self.calls.append((lk, kw))
        p = deliver(lk, **kw)
        return dataclasses.replace(p, text=p.text + "x" * self.fill) if self.fill else p


def connect(map_path):
    return sqlite3.connect(map_path)
