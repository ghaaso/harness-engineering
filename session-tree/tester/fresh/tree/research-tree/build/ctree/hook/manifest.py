"""The window's manifest, read from the session's own transcript (D5 point 6; J3: kept by the hook until the ledger owns
it), and the window's recent text for the read cut.

The window is what follows the last compaction (a `system` line with subtype `compact_boundary`); before that point
nothing is held. In it:
  places   files the window read (a Read result) or changed (an Edit or Write result), repository-relative
  edits    {path: [(first, last)]} lines the window changed (Edit results' patches), for the cut's "never cut"
  named    the last prompt's text and every tool input and result since: where the read cut finds the place
The ids the hook delivered in the window are not read from the transcript but from the hook's own log (`held`): each
record carries the window it was made in (the number of compactions the transcript held then), and only a reply the
hook returned counts (NOTES-1.2.md, "Fixes after the trial").
Transcript lines as Claude Code 2.1.328 writes them (checked in NOTES-1.2.md, platform run s1).
"""
from __future__ import annotations

import dataclasses
import json

from lookup import Manifest

from .act import rel

_SKIP = ('{"type":"api-request', '{"type":"data-flow', '{"type":"file-history')   # as counts.reader: big, unread


@dataclasses.dataclass
class Window:
    manifest: Manifest  # places only; the hook adds the held ids from its log
    edits: dict
    named: list
    lines: int          # transcript lines read (for the log)
    window: int = 0     # compactions before it: the window's number in this session


def held(log_path, window):
    """(entry ids, span ids) the hook's replies carried in window number `window` of the session whose log is at
    `log_path`: its delivered entries and spans and its refusals. A record with no reply (an error, a late reply) has
    none."""
    entries, spans = set(), set()
    try:
        with open(log_path, encoding="utf-8") as f:
            for line in f:
                try:
                    r = json.loads(line)
                except ValueError:
                    continue
                if r.get("window") == window:
                    entries.update(r.get("entries") or ())
                    spans.update(r.get("spans") or ())
    except OSError:
        pass
    return frozenset(entries), frozenset(spans)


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
    start = window = 0
    for i, line in enumerate(raw):
        if '"compact_boundary"' in line:
            try:
                d = json.loads(line)
            except ValueError:
                continue
            if d.get("type") == "system" and d.get("subtype") == "compact_boundary":
                start = i + 1
                window += 1
    places, edits, named = set(), {}, []
    for line in raw[start:]:
        if line.startswith(_SKIP):
            continue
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
    return Window(Manifest(places=frozenset(places)), edits, named, len(raw) - start, window)
