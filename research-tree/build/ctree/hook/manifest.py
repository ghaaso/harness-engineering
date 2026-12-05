"""The window's manifest, read from the session's own transcript (D5 point 6; J3: kept by the hook until the ledger owns
it), and the window's recent text for the read cut.

The window is what follows the last compaction (a `system` line with subtype `compact_boundary`); before that point
nothing is held. In it:
  places   files the window read (a Read result) or changed (an Edit or Write result), repository-relative
  entries, spans  ids the hook delivered, found by the marker it writes into every delivery and refusal
  edits    {path: [(first, last)]} lines the window changed (Edit results' patches), for the cut's "never cut"
  named    the last prompt's text and every tool input and result since: where the read cut finds the place
Transcript lines as Claude Code 2.1.328 writes them (checked in NOTES-1.2.md, platform run s1).
"""
from __future__ import annotations

import dataclasses
import json
import re

from lookup import Manifest

from .act import rel

MARK = "ctree held:"
_MARK = re.compile(r"\[ctree held:([^\]]*)\]")
_SKIP = ('{"type":"api-request', '{"type":"data-flow', '{"type":"file-history')   # as counts.reader: big, unread


def marker(entries=(), spans=()):
    """The line the hook writes at the end of what it adds; the next call reads it back from the transcript."""
    return "[" + MARK + "".join(f" e:{i}" for i in entries) + "".join(f" s:{i}" for i in spans) + "]"


@dataclasses.dataclass
class Window:
    manifest: Manifest
    edits: dict
    named: list
    lines: int          # transcript lines read (for the log)


def _text(c):
    if isinstance(c, str):
        return c
    if isinstance(c, list):
        return "\n".join(_text(x.get("text") if x.get("type") == "text" else x.get("content")) if isinstance(x, dict)
                         else _text(x) for x in c)
    return "" if c is None else str(c)


def read_window(transcript_path, root):
    """The Window of the transcript at `transcript_path` (missing or unreadable: an empty window)."""
    try:
        with open(transcript_path, encoding="utf-8", errors="replace") as f:
            raw = f.readlines()
    except (OSError, TypeError):
        return Window(Manifest(), {}, [], 0)
    start = 0
    for i, line in enumerate(raw):
        if '"compact_boundary"' in line:
            try:
                d = json.loads(line)
            except ValueError:
                continue
            if d.get("type") == "system" and d.get("subtype") == "compact_boundary":
                start = i + 1
    entries, spans, places, edits, named = set(), set(), set(), {}, []
    for line in raw[start:]:
        if line.startswith(_SKIP):
            continue
        for m in _MARK.finditer(line):
            for tok in m.group(1).split():
                if tok.startswith("e:"):
                    entries.add(tok[2:])
                elif tok.startswith("s:"):
                    spans.add(tok[2:])
        try:
            d = json.loads(line)
        except ValueError:
            continue
        msg = d.get("message") if isinstance(d.get("message"), dict) else {}
        content = msg.get("content")
        if d.get("type") == "user":
            res = d.get("toolUseResult")
            is_result = isinstance(content, list) and any(isinstance(x, dict) and x.get("type") == "tool_result"
                                                          for x in content)
            if not is_result:
                if not d.get("isMeta"):
                    named = [_text(content)]      # a new prompt: the window's recent text starts again
                continue
            named.append(_text(content))
            if isinstance(res, dict):
                f = res.get("file") if isinstance(res.get("file"), dict) else None
                p = rel((f or {}).get("filePath") or res.get("filePath"), root)
                if p:
                    places.add(p)
                for h in res.get("structuredPatch") or ():
                    if p and isinstance(h, dict) and h.get("newStart"):
                        n = max(1, int(h.get("newLines") or 1))
                        edits.setdefault(p, []).append((int(h["newStart"]), int(h["newStart"]) + n - 1))
        elif d.get("type") == "assistant" and isinstance(content, list):
            for x in content:
                if isinstance(x, dict) and x.get("type") == "tool_use":
                    named.append(json.dumps(x.get("input") or {}))
    return Window(Manifest(entries=frozenset(entries), spans=frozenset(spans), places=frozenset(places)),
                  edits, named, len(raw) - start)
