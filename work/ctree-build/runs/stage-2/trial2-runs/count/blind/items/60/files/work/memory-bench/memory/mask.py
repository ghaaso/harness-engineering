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
    ("path", re.compile(
        r"(?<![\w<])(?:"
        r"(?:[A-Za-z]:\\|~?/|\.{1,2}/)(?:[\w.\-]+[/\\])*[\w.\-]*"      # anchored: /a/b, ~/a, ./a, C:\\a
        r"|(?:[\w.\-]+[/\\]){2,}[\w.\-]*"                              # two or more separators
        r"|(?:[\w.\-]+[/\\])[\w\-]*\.\w+"                              # one separator and an extension
        r")"), "<path>"),
    ("file", re.compile(r"\b[\w\-]+\.(?:py|sql|toml|json|txt|cfg|ini|ya?ml|log)\b"), "<file>"),
    ("uuid", re.compile(r"\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b", re.I), "<id>"),
    ("addr", re.compile(r"\b0x[0-9a-f]+\b", re.I), "<hex>"),
    ("ip", re.compile(r"\b\d{1,3}(?:\.\d{1,3}){3}\b"), "<ip>"),
    ("hex", re.compile(r"\b(?=[0-9a-f]*\d)[0-9a-f]{8,}\b", re.I), "<hex>"),
    ("ts", re.compile(r"\b\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(?:Z|[+-]\d{2}:?\d{2})?"), "<ts>"),
    ("date", re.compile(r"\b\d{4}-\d{2}-\d{2}\b"), "<date>"),
    ("time", re.compile(r"\b\d{1,2}:\d{2}(?::\d{2}(?:\.\d+)?)?\b"), "<time>"),
    ("weekday", re.compile(r"\b(?:%s)\b" % _WEEKDAYS), "<weekday>"),
    ("month", re.compile(r"\b(?:%s)\b(?=\s+\d|\s*$)|(?<=\d )\b(?:%s)\b" % (_MONTHS, _MONTHS)), "<month>"),
    ("num", re.compile(r"(?<![\w.<])-?\d+(?:\.\d+)?(?=(?:ms|s|m|h|d|%)?(?![\w>]))"), "<n>"),
    ("month_after_n", re.compile(r"(?<=<n> )(?:%s)\b" % _MONTHS), "<month>"),
]


def mask(text):
    """Return the template of `text`."""
    out = text
    for _name, rx, placeholder in RULES:
        out = rx.sub(placeholder, out)
    return " ".join(out.split())


def template_hash(template):
    return hashlib.sha256(template.encode("utf-8")).hexdigest()


# --- the signature: which part of a pasted failure is "the error" ---------------------------------
_CI_PREFIX = re.compile(r"^\d{4}-\d{2}-\d{2}T[\d:.]+Z ", re.M)
_ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
_EXC_LINE = re.compile(r"^[A-Za-z_][\w.]*(?:Error|Exception|Exit|Interrupt|Warning)\b.*$")
MAX_SIGNATURE_LINES = 6
MAX_SIGNATURE_CHARS = 600


def signature(raw):
    """The error proper, out of whatever the caller pasted (PLAN.md 3.3 step 1).

    A pytest failure gives its first block of `E` lines; a Python traceback gives its last exception
    line; anything else is used whole. CI timestamps and ANSI colours go first. Both a one-line
    error and a whole log therefore reach the mask as the same few lines.
    """
    text = _ANSI.sub("", raw.replace("\r\n", "\n"))
    text = _CI_PREFIX.sub("", text)
    lines = text.split("\n")
    block = []
    for line in lines:
        if re.match(r"^E( |$)", line):
            body = line[1:].strip()
            if not re.match(r"^\+\s+where\b", body):  # pytest's "+ where x = f(...)" lines repeat values
                block.append(body)
        elif block:
            break
    if block:
        text = " ".join(x for x in block[:MAX_SIGNATURE_LINES] if x)
    elif "Traceback (most recent call last)" in text:
        exc = [x.strip() for x in lines if _EXC_LINE.match(x.strip())]
        if exc:
            text = exc[-1]
    return text[:MAX_SIGNATURE_CHARS * 4] if len(text) > MAX_SIGNATURE_CHARS * 4 else text


def template_of(raw):
    """Signature, then mask: the template a lookup and a write both use."""
    return mask(signature(raw))[:MAX_SIGNATURE_CHARS]
