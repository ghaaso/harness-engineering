"""Stack-trace frames out of error text: Python (traceback and pytest short form) and V8 (Node, browsers).

Other languages' forms are not written: the designs say "per language" and define none (inventory C10), and the parser
offline serves these languages only. A frame is {raw_path, path, line, func, in_repo}, the form of the contract's
`errors.frames`; `path` is the repository path or None, and `in_repo` is `path is not None`.
"""
from __future__ import annotations

import dataclasses
import re

PY_FRAME = re.compile(r'^[ \t]*File "(?P<raw>[^"\n]+)", line (?P<line>\d+)(?:, in (?P<func>[^\n]+?))?[ \t]*$', re.M)
# pytest's short form: `calc/stats.py:2: in mean`
PYTEST_FRAME = re.compile(r'^[ \t]*(?P<raw>[^\s:"][^\n:]*?):(?P<line>\d+): in (?P<func>\S[^\n]*?)[ \t]*$', re.M)
# V8: `    at fn (/p/x.js:10:5)`, `    at /p/x.js:10:5`, `    at async fn (file:///p/x.mjs:3:1)`
V8_FRAME = re.compile(
    r'^[ \t]*at (?:(?P<func>[^\n()]+?) \((?P<raw1>[^\n()]+?):(?P<line1>\d+):\d+\)'
    r'|(?P<raw2>[^\s()][^\n()]*?):(?P<line2>\d+):\d+)[ \t]*$', re.M)
TRACEBACK_HEADER = re.compile(r"^[ \t]*Traceback \(most recent call last\):", re.M)


@dataclasses.dataclass(frozen=True)
class Frame:
    raw_path: str
    path: str | None
    line: int
    func: str
    in_repo: bool
    pos: int          # where the frame starts in the text


def find_frames(text, names):
    """Every frame in `text`, in text order, resolved against the name table."""
    found = []
    for m in PY_FRAME.finditer(text):
        found.append((m.start(), m["raw"], int(m["line"]), (m["func"] or "").strip()))
    for m in PYTEST_FRAME.finditer(text):
        found.append((m.start(), m["raw"].strip(), int(m["line"]), m["func"].strip()))
    for m in V8_FRAME.finditer(text):
        raw = m["raw1"] or m["raw2"]
        line = m["line1"] or m["line2"]
        found.append((m.start(), raw.strip(), int(line), (m["func"] or "").strip()))
    found.sort(key=lambda f: f[0])
    out, seen_pos = [], set()
    for pos, raw, line, func in found:
        if pos in seen_pos:
            continue
        seen_pos.add(pos)
        path = names.resolve_path(raw)
        out.append(Frame(raw, path, line, func, path is not None, pos))
    return tuple(out)


def has_trace(text, frames):
    return bool(frames) or bool(TRACEBACK_HEADER.search(text))
