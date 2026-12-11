"""Turns an error text into a template: the first cut of PLAN.md §3.3 step 1 (step 4b owns the final pipeline).

An ordered list of rules; each replaces one kind of variable part with a placeholder, so the same
error from another file or value gives the same template.
"""
from __future__ import annotations

import hashlib
import re

RULES = [
    (re.compile(r"\d{4}-\d\d-\d\d[T ]\d\d:\d\d(:\d\d(\.\d+)?)?(Z|[+-]\d\d:?\d\d)?"), "<time>"),
    (re.compile(r"\b[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\b"), "<uuid>"),
    (re.compile(r"\b0x[0-9a-fA-F]+\b"), "<hex>"),
    (re.compile(r"\b[0-9a-f]{12,64}\b"), "<hex>"),
    (re.compile(r"(?:[A-Za-z]:)?(?:/[\w.@+-]+){2,}/?|(?:\.{1,2}/)(?:[\w.@+-]+/?)+"), "<path>"),
    (re.compile(r"'[^'\n]*'|\"[^\"\n]*\""), "<str>"),
    (re.compile(r"\b(line|lineno|row|column|col)\s+\d+", re.I), r"\1 <n>"),
    (re.compile(r"(?<![\w<])[-+]?\d+(\.\d+)?\b"), "<n>"),
]


def error_line(text: str) -> str:
    """The line that names the error: the last pytest `E ` line or `XError:` line, else the whole text."""
    lines = [ln.strip() for ln in text.strip().splitlines() if ln.strip()]
    for ln in reversed(lines):
        body = ln[2:].strip() if ln.startswith("E ") else ln
        if re.match(r"^[\w.]*(Error|Exception|Exit|Warning)\b", body) or ln.startswith("E "):
            return body
    return " ".join(lines)


def mask(text: str) -> str:
    out = error_line(text)
    for rule, placeholder in RULES:
        out = rule.sub(placeholder, out)
    return re.sub(r"\s+", " ", out).strip()


def template_hash(template: str) -> str:
    return hashlib.sha256(template.encode()).hexdigest()
