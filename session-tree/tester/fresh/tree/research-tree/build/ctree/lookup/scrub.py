"""The scrubber (KS 5.4; J9 step 1: "scrubbed before anything else touches it"; at return time too).

Runs in process, standard library only. Exact values of live secrets (the environment's and the root's .env files',
under secret-like names) first, then token shapes, then secret-like key=value pairs, then PII (emails, Pakistani mobile
numbers, CNIC, user-profile folders). Placeholders are typed and carry nothing of the value (`<secret>`, `<jwt>`,
`<token>`, `<email>`, `<phone>`, `<cnic>`, `<user>`), so the same input always gives the same output.
Known miss, by design (KS 5.4): personal names and street addresses are not detectable here and pass unchanged.
"""
from __future__ import annotations

import os
import re

SECRET_NAME = re.compile(r"(?i)(?:PASSWORD|PASSWD|PASS|SECRET|TOKEN|API_?KEY|PRIVATE_?KEY|ACCESS_?KEY|CREDENTIALS?|DSN"
                         r"|AUTH)$")
MIN_SECRET = 8  # an exact value shorter than this is not redacted everywhere (it would hit ordinary words and numbers)
MEMO_LEN = 512  # texts up to this long (ids, paths, labels, headlines) keep their result: deliver scrubs thousands a call
MEMO_MAX = 200_000

_RULES = [
    (re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----.*?-----END [A-Z ]*PRIVATE KEY-----", re.S), "<private-key>"),
    (re.compile(r"\b([a-z][a-z0-9+.-]*://)[^:/\s@]+:[^@\s/]+@"), r"\1<user>:<secret>@"),
    (re.compile(r"(?i)\b(authorization\s*[:=]\s*[\"']?)(?:(bearer|basic|token)\s+)?[^\s\"',;]+"),
     lambda m: m.group(1) + (m.group(2) + " " if m.group(2) else "") + "<secret>"),
    (re.compile(r"(?i)\bbearer\s+[A-Za-z0-9._~+/=-]{8,}"), "Bearer <secret>"),
    (re.compile(r"(?i)\b(x-[a-z0-9-]*(?:token|key|secret|signature)[a-z0-9-]*\s*[:=]\s*[\"']?)[^\s\"',;]+"),
     r"\1<secret>"),
    (re.compile(r"\beyJ[A-Za-z0-9_-]{5,}\.eyJ[A-Za-z0-9_-]{5,}\.[A-Za-z0-9_-]{5,}"), "<jwt>"),
    (re.compile(r"\b(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{20,}|sk-(?:ant-)?[A-Za-z0-9_-]{20,}"
                r"|AKIA[0-9A-Z]{16}|sbp_[0-9a-f]{40}|xox[abprs]-[A-Za-z0-9-]{10,})"), "<token>"),
    # key=value with a secret-like key name ending the key; the value must end at a delimiter, so code such as
    # `token = get_token()` or `password = form["password"]` keeps its identifiers.
    (re.compile(r"(?i)\b([A-Za-z0-9_.-]*(?:password|passwd|secret|token|api_?key|apikey|private_?key|access_?key))"
                r"([\"']?\s*[:=]\s*[\"']?)([^\s\"',;()\[\]{}<>]{4,})(?=[\s\"',;)\]}]|$)"), r"\1\2<secret>"),
    (re.compile(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}\b"), "<email>"),
    (re.compile(r"(?<![\d+])(?:\+92[\s-]?|0092[\s-]?|0)3\d{2}[\s-]?\d{7}(?!\d)"), "<phone>"),
    (re.compile(r"(?<!\d)\d{5}-\d{7}-\d(?!\d)"), "<cnic>"),
    (re.compile(r"(?i)(/Users/|/home/|\b[A-Z]:[\\/]+Users[\\/]+)(?!<user>)[^/\\\s\"']+"), r"\1<user>"),
]


def _dotenv_values(path):
    out = {}
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            for line in f:
                line = line.strip()
                if not line or line.startswith("#") or "=" not in line:
                    continue
                k, v = line.split("=", 1)
                k = k.strip()
                if k.startswith("export "):
                    k = k[len("export "):].strip()
                out[k] = v.strip().strip("\"'")
    except OSError:
        pass
    return out


class Scrubber:
    """scrub = Scrubber(secrets); scrub(text) -> text. `secrets`: exact values to redact (their names are never kept)."""

    _kept = {}   # one Scrubber per set of secrets, so the resident hook keeps the results between events

    def __init__(self, secrets=()):
        self._exact = sorted({s for s in secrets if isinstance(s, str) and len(s) >= MIN_SECRET}, key=len,
                             reverse=True)
        self._memo = {}

    @classmethod
    def from_env(cls, environ=None, root=None):
        """Live secrets: values under secret-like names (SECRET_NAME) in `environ` (default os.environ) and in the
        `.env*` files at `root`. Read to redact, never stored or returned."""
        env = dict(os.environ if environ is None else environ)
        if root and os.path.isdir(root):
            for name in sorted(os.listdir(root)):
                if name == ".env" or name.startswith(".env."):
                    env.update({f"{name}:{k}": v for k, v in _dotenv_values(os.path.join(root, name)).items()})
        new = cls(v for k, v in env.items() if SECRET_NAME.search(k.split(":")[-1]))
        if len(cls._kept) > 8:
            cls._kept.clear()
        return cls._kept.setdefault(tuple(sorted(new._exact)), new)

    def __call__(self, text):
        if not text:
            return text
        if len(text) > MEMO_LEN:
            return self._scrub(text)
        got = self._memo.get(text)
        if got is None:
            if len(self._memo) >= MEMO_MAX:
                self._memo.clear()
            got = self._memo[text] = self._scrub(text)
        return got

    def _scrub(self, text):
        for s in self._exact:
            text = text.replace(s, "<secret>")
        for rx, sub in _RULES:
            text = rx.sub(sub, text)
        return text
