"""Turns an error text into a template (PLAN.md §3.3 step 1): the ordered mask pipeline.

1. `error_line` picks the line that names the error out of a traceback, a CI log or a user's sentence.
2. An ordered list of rules replaces each kind of variable part with a placeholder, so the same error
   from another file or value gives the same template.
3. `terms` are the words of a template that the lookup compares (placeholders carry no meaning).
"""
from __future__ import annotations

import hashlib
import re

_DAYS = r"(?:Mon|Tue|Wed|Thu|Fri|Sat|Sun)[a-z]*"
_MONTHS = r"(?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[a-z]*"

RULES = [
    (re.compile(r"\d{4}-\d\d-\d\d[T ]\d\d:\d\d(:\d\d(\.\d+)?)?(Z|[+-]\d\d:?\d\d)?"), "<time>"),
    (re.compile(r"\b%s,? \d{1,2} %s(?: \d{4})?(?: \d\d:\d\d(?::\d\d)?)?" % (_DAYS, _MONTHS)), "<time>"),
    (re.compile(r"\b\d{1,2} %s(?: \d{4})?(?: \d\d:\d\d(?::\d\d)?)?" % _MONTHS), "<time>"),
    (re.compile(r"\b[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\b"), "<uuid>"),
    (re.compile(r"\b0x[0-9a-fA-F]+\b"), "<hex>"),
    (re.compile(r"\b(?=[0-9a-f]*\d)(?=[0-9a-f]*[a-f])[0-9a-f]{12,64}\b"), "<hex>"),
    (re.compile(r"(?:[A-Za-z]:)?(?:/[\w.@+-]+){2,}/?|(?:\.{1,2}/)(?:[\w.@+-]+/?)+"), "<path>"),
    # a quoted value, not an apostrophe inside a word ("doctor's", "can't")
    (re.compile(r"(?<![\w])'[^'\n]*'(?![\w])|(?<![\w])\"[^\"\n]*\"(?![\w])"), "<str>"),
    (re.compile(r"\b(line|lineno|row|column|col)\s+\d+", re.I), r"\1 <n>"),
    # a setting or constant name (CLINIC_PIN_LOCK_MINUTES): a value, like a path
    (re.compile(r"\b[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+\b"), "<const>"),
    (re.compile(r"\b\d{1,2}:\d\d(:\d\d)?\b"), "<time>"),
    (re.compile(r"(?<![\w<])[-+]?\d[\d_,]*(\.\d+)?\b"), "<n>"),
]

_CI_PREFIX = re.compile(r"^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z ?")
_ERROR_NAME = re.compile(r"^[\w.]*(Error|Exception|Exit|Warning)\b")
_NOISE = re.compile(r"^(?:Use -v|At index|Full diff|Omitting|Differing items|Left contains|Right contains|\+\s+where|where\b)")


def _clean_lines(text: str):
    return [_CI_PREFIX.sub("", ln).rstrip() for ln in text.strip().splitlines()]


def error_line(text: str) -> str:
    """The line that names the error: the first line of the last pytest `E ` block, else the last
    `XError:` line, else a `FAILED ... - message` summary, else the whole text (a sentence)."""
    lines = _clean_lines(text)
    blocks, cur = [], []
    for ln in lines:
        if ln.startswith("E ") or ln == "E":
            body = ln[1:].strip()
            if body:
                cur.append(body)
        elif cur:
            blocks.append(cur)
            cur = []
    if cur:
        blocks.append(cur)
    if blocks:
        block = blocks[-1]
        first = next((b for b in block if not _NOISE.match(b)), block[0])
        return first
    for ln in reversed(lines):
        ln = ln.strip()
        if _ERROR_NAME.match(ln):
            return ln
    for ln in reversed(lines):
        m = re.match(r"^FAILED\s+\S+\s+-\s+(.+)$", ln.strip())
        if m:
            return m.group(1)
    return " ".join(ln.strip() for ln in lines if ln.strip())


def mask(text: str) -> str:
    out = error_line(text)
    for rule, placeholder in RULES:
        out = rule.sub(placeholder, out)
    return re.sub(r"\s+", " ", out).strip()


def template_hash(template: str) -> str:
    return hashlib.sha256(template.encode()).hexdigest()


_PLACEHOLDER = re.compile(r"<[a-z]+>")
_WORD = re.compile(r"[a-z][a-z_]{2,}")


def terms(text: str) -> list:
    """The distinct words (3+ letters, lower case) a template says, placeholders left out, in order."""
    seen, out = set(), []
    for w in _WORD.findall(_PLACEHOLDER.sub(" ", text or "").lower()):
        if w not in seen:
            seen.add(w)
            out.append(w)
    return out
