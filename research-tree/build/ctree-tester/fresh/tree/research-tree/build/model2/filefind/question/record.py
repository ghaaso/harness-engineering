"""The question record (PD P3, inventory C10): one record {kind, text, named, time} and the list of spans delivered.

Kind: from the caller where it knows (the hook that sent a diff or an error); otherwise by pattern: diff headers make a
`change`, a stack-trace frame or a traceback header an `error`, anything else an `issue`. `named` is, in text order,
every path-like token that is a file of the name table, every identifier that is a symbol of it, every trace frame
resolved to the span holding its line; frames of outside libraries are dropped (their words stay in `text`).
Pure functions of their arguments: no clock, no network, no model.
"""
from __future__ import annotations

import dataclasses
import datetime as dt
import re

from .frames import Frame, find_frames, has_trace
from .names import NameTable

KINDS = ("change", "issue", "error")

_DIFF_GIT = re.compile(r"^diff --git a/(?P<a>.+?) b/(?P<b>.+)$", re.M)
_DIFF_OLD = re.compile(r"^--- (?:a/)?(?P<p>[^\t\n]+)", re.M)
_DIFF_NEW = re.compile(r"^\+\+\+ (?:b/)?(?P<p>[^\t\n]+)", re.M)
_DIFF_REN = re.compile(r"^rename (?:from|to) (?P<p>.+)$", re.M)
_HUNK = re.compile(r"^@@ -\d+(?:,\d+)? \+\d+(?:,\d+)? @@", re.M)
_TOKEN = re.compile(r"[^\s\"'`()\[\]<>,;=]+")
_TAIL = re.compile(r"(?::\d+)+:?$|::\S*$|[:.,]+$")
_IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*")


@dataclasses.dataclass(frozen=True)
class Named:
    """kind `path`: a file; `symbol`: an identifier that names spans; `frame`: a trace frame in the repository."""
    kind: str
    token: str                  # as written in the text (a frame: its raw path)
    paths: tuple                # repository paths (a symbol may be in several files)
    spans: tuple                # span ids; () where no span holds the frame's line or the token is a file
    line: int | None = None     # frame only
    func: str | None = None     # frame only


@dataclasses.dataclass(frozen=True)
class QuestionRecord:
    kind: str
    text: str
    named: tuple
    time: dt.datetime
    delivered: tuple = ()

    def after_delivery(self, span_ids):
        """The record for the next question of the same conversation: the spans just delivered added, once each, in order."""
        seen = list(self.delivered)
        for s in span_ids:
            if s not in seen:
                seen.append(s)
        return dataclasses.replace(self, delivered=tuple(seen))

    def undelivered(self, span_ids):
        """Of `span_ids`, those not yet delivered, in the order given: later answers are differences."""
        d = set(self.delivered)
        out = []
        for s in span_ids:
            if s not in d and s not in out:
                out.append(s)
        return tuple(out)


def has_diff(text):
    return bool(_DIFF_GIT.search(text)) or bool(_DIFF_OLD.search(text) and _DIFF_NEW.search(text) and _HUNK.search(text))


def detect_kind(text, names):
    """The kind by pattern: diff headers -> change, a trace -> error, else issue."""
    if has_diff(text):
        return "change"
    if has_trace(text, find_frames(text, names)):
        return "error"
    return "issue"


def _blank(chars, a, b):
    for i in range(a, b):
        if chars[i] not in "\n":
            chars[i] = " "


def _scan(text, names, base):
    """(position, Named) pairs for one piece of text; positions start at `base`."""
    chars = list(text)
    found = []

    # 1. diff headers: the paths they give, then the lines are not read again.
    for rx in (_DIFF_GIT, _DIFF_OLD, _DIFF_NEW, _DIFF_REN):
        for m in rx.finditer(text):
            if rx is _DIFF_GIT:
                cands = (m["a"], m["b"])
            else:
                cands = (m["p"],)
            for c in cands:
                if c != "/dev/null" and c in names.files:
                    found.append((base + m.start(), Named("path", c, (c,), ())))
            _blank(chars, m.start(), m.end())

    # 2. trace frames: a frame line is read as a frame only (in or out of the repository), never again as words.
    for fr in find_frames(text, names):
        end = text.find("\n", fr.pos)
        _blank(chars, fr.pos, len(text) if end < 0 else end)
        if fr.in_repo:
            sp = names.span_at(fr.path, fr.line)
            found.append((base + fr.pos, Named("frame", fr.raw_path, (fr.path,), (sp.id,) if sp else (),
                                               fr.line, fr.func)))

    # 3. path-like tokens that are files.
    masked = "".join(chars)
    for m in _TOKEN.finditer(masked):
        tok = _TAIL.sub("", m.group(0))
        if "/" not in tok and "." not in tok:
            continue
        res = names.resolve_path(tok)
        if res is not None:
            found.append((base + m.start(), Named("path", tok, (res,), ())))
            _blank(chars, m.start(), m.start() + len(tok))

    # 4. identifiers that are symbols (what a path or a header covered is not read again).
    masked = "".join(chars)
    for m in _IDENT.finditer(masked):
        chain = m.group(0)
        parts = chain.split(".")
        if len(parts) > 1:
            q = names.with_qualified(chain)
            if q:
                found.append((base + m.start(), Named("symbol", chain, tuple(dict.fromkeys(s.file for s in q)),
                                                      tuple(s.id for s in q))))
        offset = m.start()
        for p in parts:
            sp = names.with_symbol(p)
            if sp:
                found.append((base + offset, Named("symbol", p, tuple(dict.fromkeys(s.file for s in sp)),
                                                   tuple(s.id for s in sp))))
            offset += len(p) + 1
    return found


def _key(n):
    if n.kind == "frame":
        return ("frame", n.paths, n.line, n.func)
    return (n.kind, n.paths if n.kind == "path" else n.token)


def parse_question(text, names, *, time, kind=None, patch=None, delivered=()):
    """Make the question record.

    text: the prompt, the error output or the diff as handed over. patch: a diff sent beside the text (a change
    question's own change), read for names but not joined to `text`. names: the NameTable of the state the question is
    asked in. time: the moment of asking, a timezone-aware datetime (the clock is the caller's). kind: the caller's, or
    None to detect. A kind outside change/issue/error, a table that is not a NameTable and a time without a zone raise."""
    if not isinstance(text, str):
        raise TypeError("text must be a string")
    if not isinstance(names, NameTable):
        raise TypeError("names must be a NameTable")
    if not isinstance(time, dt.datetime) or time.tzinfo is None or time.utcoffset() != dt.timedelta(0):
        raise ValueError("time must be a timezone-aware UTC datetime")
    if kind is not None and kind not in KINDS:
        raise ValueError(f"kind must be one of {KINDS}, not {kind!r}")
    if patch is not None and not isinstance(patch, str):
        raise TypeError("patch must be a string")
    if kind is None:
        kind = "change" if patch else detect_kind(text, names)
    found = _scan(text, names, 0)
    if patch:
        found += _scan(patch, names, len(text) + 1)
    found.sort(key=lambda f: f[0])
    named, seen = [], set()
    for _pos, n in found:
        k = _key(n)
        if k not in seen:
            seen.add(k)
            named.append(n)
    return QuestionRecord(kind=kind, text=text, named=tuple(named), time=time.astimezone(dt.timezone.utc),
                          delivered=tuple(delivered))
