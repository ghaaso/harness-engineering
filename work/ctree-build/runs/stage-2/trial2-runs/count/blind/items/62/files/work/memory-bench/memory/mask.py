"""Mask an error into a template (PLAN.md 3.3 step 1): an ordered, deterministic pipeline.

Numbers, paths, ids, timestamps and quoted values become placeholders, so the same error from
another file or another day gives the same template. The order matters: quoted values go first
(they may contain anything), then paths, ids and dates, and bare numbers last.
Step 4b may refine the rules; `template_hash` is what the store keys on, so a rule change means
re-deriving hashes (the entry keeps its template text, so that stays possible).
"""
from __future__ import annotations

import hashlib
import re

_WEEKDAYS = "Mon|Tue|Wed|Thu|Fri|Sat|Sun"
_MONTHS = "Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec"

RULES = [
    ("str", re.compile(r"""'[^'\n]*'|"[^"\n]*\""""), "<str>"),
    ("url", re.compile(r"\b[a-z][a-z0-9+.-]*://[^\s<>]+", re.I), "<url>"),
    ("path", re.compile(r"(?<![\w<])(?:[A-Za-z]:\\|~?/)?(?:[\w.\-]+[/\\])+[\w.\-]*"), "<path>"),
    ("file", re.compile(r"\b[\w\-]+\.(?:py|sql|toml|json|txt|cfg|ini|ya?ml|log)\b"), "<file>"),
    ("uuid", re.compile(r"\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b", re.I), "<id>"),
    ("hex", re.compile(r"\b(?=[0-9a-f]*\d)[0-9a-f]{8,}\b", re.I), "<hex>"),
    ("ts", re.compile(r"\b\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(?:Z|[+-]\d{2}:?\d{2})?"), "<ts>"),
    ("date", re.compile(r"\b\d{4}-\d{2}-\d{2}\b"), "<date>"),
    ("time", re.compile(r"\b\d{1,2}:\d{2}(?::\d{2}(?:\.\d+)?)?\b"), "<time>"),
    ("weekday", re.compile(r"\b(?:%s)\b" % _WEEKDAYS), "<weekday>"),
    ("month", re.compile(r"\b(?:%s)\b(?=\s+\d|\s*$)|(?<=\d )\b(?:%s)\b" % (_MONTHS, _MONTHS)), "<month>"),
    ("num", re.compile(r"(?<![\w.<])-?\d+(?:\.\d+)?(?=(?:ms|s|m|h|d|%)?(?![\w>]))"), "<n>"),
]


def mask(text):
    """Return the template of `text`."""
    out = text
    for _name, rx, placeholder in RULES:
        out = rx.sub(placeholder, out)
    return " ".join(out.split())


def template_hash(template):
    return hashlib.sha256(template.encode("utf-8")).hexdigest()
