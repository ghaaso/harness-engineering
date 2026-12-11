#!/usr/bin/env python3
"""The memory (PLAN.md section 3): one SQLite file, reached through Python's built-in sqlite3.

    mem init                create the store from schema.sql
    mem rebuild             rebuild `entries` and the trigram index from `events` (3.5)
    mem lookup "<error>"    mask, search two tiers, check a lead in --tree, reply in 2,000 characters (3.3)
    mem add entry.json      the write gate (3.4): scrub, duplicate, missed lookup, control pair, review

The store is found with --db or $MEM_DB (default: memory/memory.db). `events` is the record and is only
ever added to; `entries` is a fold of it, so `rebuild` can recreate `entries` at any time.
    mem refresh --tree DIR  mark entries suspect whose footprint files changed (3.5)
    mem check <id>          run one entry's check; with --repo, re-run its control pair
    mem diff <patch> --tree DIR   warn when a change brings back what an entry protects
Code stays compatible with Python 3.9 so that the system python3 runs it too.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import re
import sqlite3
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCHEMA = HERE / "schema.sql"
DEFAULT_DB = HERE / "memory.db"

# Event kinds `mem` writes. The schema leaves the list open (see schema.sql).
KINDS = {"recorded", "reviewed", "refuted", "suspect", "check_passed", "retired",
         "refused", "missed_lookup"}

REQUIRED = ("symptom", "cause", "fix", "check_cmd", "control_bad", "control_good", "author_model")
TEXT_FIELDS = ("symptom", "template", "cause", "fix", "check_cmd")


class GateRefused(Exception):
    """An entry failed a step of the write gate. `.gate` names the step."""

    def __init__(self, gate: str, reason: str, entry_id: str | None = None):
        super().__init__("%s: %s" % (gate, reason))
        self.gate, self.reason, self.entry_id = gate, reason, entry_id


# ---------------------------------------------------------------- the store

def open_store(path, write: bool = True) -> sqlite3.Connection:
    """Open a store. Read-only runs get `mode=ro`, so they cannot add or change lessons (3.6)."""
    path = Path(path)
    if write:
        con = sqlite3.connect(str(path))
    else:
        con = sqlite3.connect("file:%s?mode=ro" % path, uri=True)
    con.row_factory = sqlite3.Row
    return con


def init_store(path) -> None:
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    con = sqlite3.connect(str(path))
    try:
        con.executescript(SCHEMA.read_text())
        con.commit()
    finally:
        con.close()


def add_event(con, entry_id: str, kind: str, body: dict, actor: str | None = None) -> int:
    if kind not in KINDS:
        raise ValueError("unknown event kind %r" % kind)
    cur = con.execute("INSERT INTO events(entry_id, kind, actor, body) VALUES (?,?,?,?)",
                      (entry_id, kind, actor, json.dumps(body, sort_keys=True)))
    return cur.lastrowid


# ---------------------------------------------------------------- scrubbing (gate step 1)

REDACTED = "[REDACTED]"
SECRET_PATTERNS = [
    re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----.*?(?:-----END [A-Z ]*PRIVATE KEY-----|\Z)", re.S),
    re.compile(r"\bAKIA[0-9A-Z]{16}\b"),                                  # AWS access key id
    re.compile(r"\b(?:ghp|gho|ghu|ghs|ghr|github_pat)_[A-Za-z0-9_]{20,}\b"),  # GitHub tokens
    re.compile(r"\bsk-[A-Za-z0-9_-]{16,}\b"),                              # API keys of the sk- kind
    re.compile(r"\bxox[abprs]-[A-Za-z0-9-]{10,}\b"),                       # Slack tokens
    re.compile(r"\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\b"),  # JWT
    re.compile(r"(?i)\bbearer\s+[A-Za-z0-9._~+/=-]{16,}"),
]
# user:password@host in a URL: keep the shape, drop the password.
URL_PASSWORD = re.compile(r"(?P<head>\b[a-z][a-z0-9+.-]*://[^\s:/@]+:)(?P<pw>[^\s@/]+)(?P<tail>@)")
# name=value where the name says it is secret.
ASSIGNMENT = re.compile(
    r"""(?ix)(?P<name>\b[\w.-]*(?:password|passwd|secret|api[_-]?key|access[_-]?key|token|pin)[\w.-]*\b
        ["']?\s*[:=]\s*["']?)(?P<val>[^\s"',;&]{4,})""")


def scrub(text: str) -> tuple[str, int]:
    """Replace secrets with [REDACTED]. Returns (clean text, number of replacements)."""
    n = 0

    def sub(pattern, repl, s):
        nonlocal n
        s, k = pattern.subn(repl, s)
        n += k
        return s

    for p in SECRET_PATTERNS:
        text = sub(p, REDACTED, text)
    text = sub(URL_PASSWORD, lambda m: m.group("head") + REDACTED + m.group("tail"), text)
    text = sub(ASSIGNMENT,
               lambda m: m.group("name") + (m.group("val") if m.group("val") == REDACTED else REDACTED),
               text)
    return text, n


def scrub_entry(entry: dict) -> tuple[dict, int]:
    out, total = dict(entry), 0
    for f in TEXT_FIELDS:
        if isinstance(out.get(f), str):
            out[f], k = scrub(out[f])
            total += k
    fa = []
    for item in out.get("failed_approaches") or []:
        item = dict(item)
        for f in ("approach", "why_failed"):
            if isinstance(item.get(f), str):
                item[f], k = scrub(item[f])
                total += k
        fa.append(item)
    out["failed_approaches"] = fa
    return out, total


# ---------------------------------------------------------------- the mask (3.3 step 1)

ANSI = re.compile(r"\x1b\[[0-9;?]*[ -/]*[@-~]")
LOG_STAMP = re.compile(r"^\d{4}-\d\d-\d\dT[\d:.]+Z ", re.M)          # CI log line prefix
KEEP_QUOTED = re.compile(r"^(?:[A-Z][A-Za-z0-9_]*|int|str|float|bool|bytes|list|dict|tuple|set)$")
QUOTED = re.compile(r"'([^'\n]*)'|\"([^\"\n]*)\"")
# Ordered: each step runs on the output of the one before. Paths and times go before the bare numbers.
MASK_STEPS = [
    ("uuid", re.compile(r"\b[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\b"), "<id>"),
    ("timestamp", re.compile(r"\b\d{4}-\d\d-\d\d(?:[T ]\d\d:\d\d(?::\d\d(?:\.\d+)?)?(?:Z|[+-]\d\d:?\d\d)?)?"), "<ts>"),
    ("path", re.compile(r"(?:[A-Za-z]:\\|~?/)[^\s:'\"),;]+|\b[\w.-]+(?:/[\w.-]+)+\.\w+\b"), "<path>"),
    ("address", re.compile(r"\b0x[0-9a-fA-F]+\b"), "<hex>"),
    ("hex run", re.compile(r"\b(?=[0-9a-f]*\d)(?=[0-9a-f]*[a-f])[0-9a-f]{8,}\b"), "<hex>"),
    ("calendar word", re.compile(r"\b(?:Mon(?:day)?|Tue(?:s|sday)?|Wed(?:nesday)?|Thu(?:rs|rsday)?|Fri(?:day)?|Sat(?:urday)?"
                                 r"|Sun(?:day)?|Jan(?:uary)?|Feb(?:ruary)?|Mar(?:ch)?|Apr(?:il)?|May|June?|July?|Aug(?:ust)?"
                                 r"|Sep(?:t|tember)?|Oct(?:ober)?|Nov(?:ember)?|Dec(?:ember)?)\b"), "<date>"),
    ("number", re.compile(r"\d+(?:\.\d+)?"), "<n>"),
]


def error_lines(raw: str, max_lines: int = 2) -> list:
    """The lines that carry the error: pytest `E` lines, else the first line that names an exception."""
    text = LOG_STAMP.sub("", ANSI.sub("", raw.replace("\r\n", "\n").replace("\r", "\n")))
    lines = text.split("\n")
    e = [l.strip()[1:].strip() for l in lines if re.match(r"\s*E(\s|$)", l)]
    e = [l for l in e if l]
    if e:
        return e[:max_lines]
    for l in lines:
        if re.search(r"\b\w*(?:Error|Exception|Failure|Warning)\b|\bFAILED\b", l):
            return [l.strip()]
    for l in lines:
        if l.strip():
            return [l.strip()]
    return []


def mask_line(line: str) -> str:
    def quoted(m):
        inner = m.group(1) if m.group(1) is not None else m.group(2)
        return m.group(0) if KEEP_QUOTED.match(inner) else "<q>"
    line = QUOTED.sub(quoted, line)
    for _name, pattern, repl in MASK_STEPS:
        line = pattern.sub(repl, line)
    return " ".join(line.split())


def make_template(raw: str) -> str:
    """Mask a raw error into its template: the same error from another file gives the same text."""
    return " | ".join(mask_line(l) for l in error_lines(raw))


def template_hash(template: str) -> str:
    return hashlib.sha256(template.encode()).hexdigest()


def norm(text: str) -> str:
    return " ".join((text or "").lower().split())


def make_id(template: str, cause: str) -> str:
    return "e-" + hashlib.sha256((template + "\0" + norm(cause)).encode()).hexdigest()[:10]


# ---------------------------------------------------------------- the control pair (gate step 4)

def run_check(repo, commit: str, check_cmd: str, timeout: int = 300) -> int:
    """Run `check_cmd` in a clean export of `commit`. Exit 0 = quiet, anything else = it fires."""
    with tempfile.TemporaryDirectory(prefix="mem-check-") as tmp:
        tar = subprocess.run(["git", "-C", str(repo), "archive", commit], capture_output=True)
        if tar.returncode != 0:
            raise GateRefused("control_pair", "cannot read commit %s: %s"
                              % (commit, tar.stderr.decode(errors="replace").strip()))
        subprocess.run(["tar", "-x", "-C", tmp], input=tar.stdout, check=True)
        try:
            proc = subprocess.run(check_cmd, shell=True, cwd=tmp, capture_output=True, timeout=timeout)
        except subprocess.TimeoutExpired:
            return 124
        return proc.returncode


def file_sha256(repo, commit: str, path: str) -> str | None:
    p = subprocess.run(["git", "-C", str(repo), "show", "%s:%s" % (commit, path)], capture_output=True)
    return hashlib.sha256(p.stdout).hexdigest() if p.returncode == 0 else None


def normalise_footprint(repo, commit: str, footprint) -> list:
    out = []
    for item in footprint or []:
        path = item if isinstance(item, str) else item.get("path")
        sha = None if isinstance(item, str) else item.get("sha256")
        sha = sha or file_sha256(repo, commit, path)
        if sha is None:
            raise GateRefused("footprint", "%s does not exist at %s" % (path, commit))
        out.append({"path": path, "sha256": sha})
    return out


# ---------------------------------------------------------------- the write gate

def add_entry(con, entry: dict, repo, timeout: int = 300) -> dict:
    """Run the five steps in order. Returns {id, status, scrubbed}; raises GateRefused otherwise.

    Every refusal is written as a `refused` event (and a refuted entry as `refuted`), so the counts
    for M2 to M4 come from the record. A refused entry never gets a `recorded` event, so it has no row.
    """
    missing = [f for f in REQUIRED if not entry.get(f)]
    if missing:
        raise GateRefused("shape", "missing field(s): " + ", ".join(missing))

    # 1. Scrub secrets.
    entry, scrubbed = scrub_entry(entry)
    given = bool(entry.get("template"))
    template = entry.get("template") or make_template(entry["symptom"])
    entry["template"] = template
    thash = template_hash(template)
    eid = entry.get("id") or make_id(template, entry["cause"])
    entry["id"] = eid

    def refuse(gate, reason, on=eid):
        add_event(con, on, "refused", {"gate": gate, "reason": reason, "candidate": eid}, entry["author_model"])
        con.commit()
        raise GateRefused(gate, reason, on)

    # 2. Duplicate: same template and same cause.
    rows = con.execute("SELECT id, cause, fix, template FROM entries WHERE template_hash = ?", (thash,)).fetchall()
    for r in rows:
        if norm(r["cause"]) == norm(entry["cause"]):
            refuse("duplicate", "same template and cause as %s" % r["id"], r["id"])
    if con.execute("SELECT 1 FROM entries WHERE id = ?", (eid,)).fetchone():
        refuse("duplicate", "id %s is already stored" % eid)

    # 3. Already stored but not found: the same cause and fix under another template.
    for r in con.execute("SELECT id, cause, fix FROM entries WHERE status != 'retired'"):
        if norm(r["cause"]) == norm(entry["cause"]) and norm(r["fix"]) == norm(entry["fix"]):
            add_event(con, r["id"], "missed_lookup",
                      {"new_template": template, "candidate": eid}, entry["author_model"])
            refuse("already_stored", "%s holds this cause and fix under another template" % r["id"], r["id"])

    # 4. Control pair: the check fires on the bad commit and stays quiet on the good one.
    fires = run_check(repo, entry["control_bad"], entry["check_cmd"], timeout)
    quiet = run_check(repo, entry["control_good"], entry["check_cmd"], timeout)
    if fires == 0:
        refuse("control_pair", "the check stayed quiet on the known-bad commit")
    if quiet != 0:
        refuse("control_pair", "the check fired on the known-good commit (exit %d)" % quiet)
    try:
        footprint = normalise_footprint(repo, entry["control_good"], entry.get("footprint"))
    except GateRefused as e:
        refuse(e.gate, e.reason)

    # 5. A reviewer who is not the author tries to refute it.
    reviewer, verdict = entry.get("reviewer"), entry.get("verdict")
    if not reviewer or not verdict:
        refuse("review", "no reviewer verdict")
    if norm(reviewer) == norm(entry["author_model"]):
        refuse("review", "the reviewer is the author")
    if verdict not in ("upheld", "refuted"):
        refuse("review", "verdict must be 'upheld' or 'refuted', not %r" % verdict)

    record = {k: entry.get(k) for k in ("symptom", "template", "cause", "fix", "check_cmd",
                                         "control_bad", "control_good", "author_model", "source")}
    record.update(template_given=given, template_hash=thash, ambiguous=int(bool(entry.get("ambiguous"))),
                  failed_approaches=entry.get("failed_approaches") or [], footprint=footprint,
                  scrubbed=scrubbed)
    add_event(con, eid, "recorded", record, entry["author_model"])
    add_event(con, eid, "check_passed", {"bad": "fired", "good": "quiet"}, "mem")
    if verdict == "refuted":
        add_event(con, eid, "refuted", {"reviewer": reviewer, "why": entry.get("review_note", "")}, reviewer)
        add_event(con, eid, "retired", {"because": "refuted by reviewer"}, "mem")
        status = "retired"
    else:
        add_event(con, eid, "reviewed", {"reviewer": reviewer, "verdict": verdict,
                                         "note": entry.get("review_note", "")}, reviewer)
        status = "verified"
    con.commit()
    rebuild(con)
    return {"id": eid, "status": status, "scrubbed": scrubbed}


# ---------------------------------------------------------------- rebuild (3.5)

def fold(events) -> dict:
    """Fold events (in id order) into entry rows. Pure: the same events always give the same rows."""
    rows: dict = {}
    for ev in events:
        eid, kind = ev["entry_id"], ev["kind"]
        body = json.loads(ev["body"])
        if kind == "recorded":
            template, thash = body["template"], body["template_hash"]
            if not body.get("template_given"):      # the mask may have changed since: derive it again
                template = make_template(body["symptom"])
                thash = template_hash(template)
            rows[eid] = {
                "id": eid, "symptom": body["symptom"], "template": template,
                "template_hash": thash, "ambiguous": int(body.get("ambiguous", 0)),
                "cause": body["cause"], "fix": body["fix"],
                "failed_approaches": json.dumps(body.get("failed_approaches") or [], sort_keys=True),
                "check_cmd": body.get("check_cmd"), "control_bad": body.get("control_bad"),
                "control_good": body.get("control_good"),
                "footprint": json.dumps(body.get("footprint") or [], sort_keys=True),
                "author_model": body.get("author_model"), "reviewer": None, "verdict": None,
                "_checked": False, "_retired": False, "_suspect": False,
            }
            continue
        row = rows.get(eid)
        if row is None:
            continue                       # refused, missed_lookup and the like: no entry row
        if kind == "check_passed":
            row["_checked"], row["_suspect"] = True, False
            if body.get("footprint"):                # re-checked on changed code: the new hashes are the baseline
                row["footprint"] = json.dumps(body["footprint"], sort_keys=True)
        elif kind == "reviewed":
            if "verdict" in body:
                row["reviewer"], row["verdict"] = body.get("reviewer"), body["verdict"]
        elif kind == "refuted":
            row["reviewer"], row["verdict"] = body.get("reviewer"), "refuted"
        elif kind == "suspect":
            row["_suspect"] = True
        elif kind == "retired":
            row["_retired"] = True
    for row in rows.values():
        if row.pop("_retired"):
            status = "retired"
        elif row.pop("_suspect"):
            status = "suspect"
        elif row.pop("_checked") and row["verdict"] == "upheld":
            status = "verified"
        else:
            status = "provisional"
        row["status"] = status
        row.pop("_checked", None)
    return rows


ENTRY_COLUMNS = ("id", "symptom", "template", "template_hash", "ambiguous", "cause", "fix",
                 "failed_approaches", "check_cmd", "control_bad", "control_good", "footprint",
                 "status", "author_model", "reviewer", "verdict")


def rebuild(con) -> int:
    """Throw `entries` and the index away and make them again from `events`. Returns the entry count."""
    rows = fold(con.execute("SELECT * FROM events ORDER BY id").fetchall())
    con.execute("DELETE FROM entries")
    for row in rows.values():
        con.execute("INSERT INTO entries(%s) VALUES (%s)" % (",".join(ENTRY_COLUMNS),
                                                            ",".join("?" * len(ENTRY_COLUMNS))),
                    [row[c] for c in ENTRY_COLUMNS])
    con.execute("INSERT INTO entries_fts(entries_fts) VALUES ('rebuild')")
    con.commit()
    return len(rows)


# ---------------------------------------------------------------- lookup (3.3 steps 1 to 3)

TRIGGERS = ("plan", "retry", "stronger_model", "apply_fix")
# Starting marks from the design (4.2). thresholds.json is made only in step 6; until then these apply.
DEFAULT_MARKS = {"theta_lead": 0.5, "theta_cand": 0.3, "mu": 0.2}
DEPTH = 20
WORD = re.compile(r"[a-z][a-z0-9_]{2,}")


def terms_of(text: str) -> list:
    """Distinct lower-case words of 3 or more letters, placeholders left out, in order of appearance."""
    seen, out = set(), []
    for w in WORD.findall(re.sub(r"<[a-z]+>", " ", text.lower())):
        if w not in seen:
            seen.add(w)
            out.append(w)
    return out


def load_marks(path=None) -> dict:
    marks = dict(DEFAULT_MARKS)
    if path:
        marks.update({k: float(v) for k, v in json.loads(Path(path).read_text()).items() if k in marks})
    return marks


def lookup(con, raw_error: str, trigger: str = "plan", marks: dict | None = None, tree=None) -> dict:
    """Mask the error, search both tiers and answer lead, candidate or not_recorded. Reads only.

    Tier (a): the template hash. Tier (b): FTS5 trigram over template, symptom and cause, in BM25 order.
    BM25 only orders results. The answer comes from score-free signals: an exact template hit, coverage
    (the share of the query's words, weighted by rarity, that the entry has) and the margin to the runner-up.
    With `tree`, an entry whose footprint files differ from that copy is suspect for this lookup only (3.6:
    worked out against the run's own copy, never saved), so it can be a candidate but never a lead.
    """
    if trigger not in TRIGGERS:
        raise ValueError("unknown trigger %r" % trigger)
    marks = marks or DEFAULT_MARKS
    template = make_template(raw_error)
    thash = template_hash(template)
    out = {"result": "not_recorded", "entry_id": None, "tier": None, "coverage": 0.0, "margin": 0.0,
           "template": template, "template_hash": thash, "trigger": trigger, "alternatives": [], "why": ""}

    rows = {r["id"]: dict(r) for r in con.execute("SELECT * FROM entries WHERE status != 'retired'")}
    if tree:
        for r in rows.values():
            if r["status"] in ("verified", "provisional") and footprint_changes(tree, r["footprint"]):
                r["status"] = "suspect"
    if not rows or not template:
        out["why"] = "the store holds no usable entry" if not rows else "no error text"
        return out

    # Coverage reads the masked error and the cause. The stored symptom is a raw traceback full of code
    # words; it is indexed for search (tier b) but would inflate coverage.
    words = {i: set(terms_of(" ".join((r["template"], r["cause"])))) for i, r in rows.items()}
    n = len(rows)
    df: dict = {}
    for ws in words.values():
        for w in ws:
            df[w] = df.get(w, 0) + 1
    max_idf = math.log(1 + (n + 0.5) / 0.5)                      # a word no entry has: the rarest possible

    def idf(w):
        return math.log(1 + (n - df[w] + 0.5) / (df[w] + 0.5)) if w in df else max_idf

    qterms = terms_of(template)
    total = sum(idf(w) for w in qterms) or 1.0

    def coverage(i):
        return sum(idf(w) for w in qterms if w in words[i]) / total

    exact = sorted(i for i, r in rows.items() if r["template_hash"] == thash)
    fts, order = [], {}
    if qterms:
        match = " OR ".join('"%s"' % w for w in qterms)
        try:
            for k, r in enumerate(con.execute(
                    "SELECT e.id FROM entries_fts JOIN entries e ON e.rowid = entries_fts.rowid "
                    "WHERE entries_fts MATCH ? ORDER BY bm25(entries_fts) LIMIT ?", (match, DEPTH))):
                if r["id"] in rows:
                    fts.append(r["id"])
                    order[r["id"]] = k
        except sqlite3.OperationalError:
            fts = []                                              # an index that is not built finds nothing
    pool = list(dict.fromkeys(exact + fts))
    if not pool:
        out["why"] = "nothing in the store shares the error's words"
        return out

    cov = {i: coverage(i) for i in pool}
    ranked = sorted(pool, key=lambda i: (i not in exact, -cov[i], order.get(i, DEPTH), i))
    top = ranked[0]
    margin = cov[top] - (cov[ranked[1]] if len(ranked) > 1 else 0.0)
    out.update(entry_id=top, coverage=round(cov[top], 4), margin=round(margin, 4),
               tier="exact" if top in exact else "fts",
               alternatives=[{"id": i, "coverage": round(cov[i], 4)} for i in ranked[1:4]])

    row = rows[top]
    out["status"] = row["status"]
    can_lead = row["status"] == "verified" and not row["ambiguous"]
    if top in exact:
        if len(exact) > 1:
            out.update(result="candidate", why="%d entries share this template" % len(exact))
        elif can_lead:
            out.update(result="lead", why="exact template")
        else:
            out.update(result="candidate", why="exact template, but the entry is %s" %
                       ("ambiguous" if row["ambiguous"] else row["status"]))
    elif cov[top] >= marks["theta_lead"] and margin >= marks["mu"] and can_lead:
        out.update(result="lead", why="coverage %.2f, margin %.2f" % (cov[top], margin))
    elif cov[top] >= marks["theta_cand"]:
        out.update(result="candidate", why="coverage %.2f, margin %.2f" % (cov[top], margin))
    else:
        out.update(entry_id=None, tier=None, why="best coverage %.2f is under the candidate mark" % cov[top])
    if out["result"] == "candidate" and row["status"] == "suspect":
        out["why"] += "; suspect: the code it protects changed, so its check must pass again"
    return out


# ---------------------------------------------------------------- verify gate and reply (3.3 steps 4 and 5)

REPLY_CAP = 2000
CHECK_TIMEOUT = 300
# Exit codes that mean the check itself could not run, not that it fired: timeout, not executable, not found.
CHECK_BROKEN = {124, 126, 127}


def verify_in_tree(check_cmd, tree, timeout: int = CHECK_TIMEOUT) -> str:
    """Run an entry's check in the run's own copy. Exit 0 is quiet (the cause is not here).

    Returns 'passed' (the check fired: the cause is really there), 'blocked' (it stayed quiet: the cause
    is not there, so the fix stays hidden), 'failed' (the check could not run) or 'not_run' (no copy given).
    """
    if not tree:
        return "not_run"
    if not check_cmd or not Path(tree).is_dir():
        return "failed"
    try:
        code = subprocess.run(check_cmd, shell=True, cwd=str(tree), capture_output=True, timeout=timeout).returncode
    except subprocess.TimeoutExpired:
        return "failed"
    except OSError:
        return "failed"
    if code in CHECK_BROKEN:
        return "failed"
    return "blocked" if code == 0 else "passed"


def clip(text: str, n: int) -> str:
    text = " ".join((text or "").split())
    return text if len(text) <= n else text[:max(0, n - 1)].rstrip() + "\u2026"


def render_reply(ans: dict, row, outcome: str, cap: int = REPLY_CAP) -> str:
    """The text the AI gets: at most `cap` characters. Cause, then the fix only if the check found the cause."""
    if ans["result"] == "not_recorded" or row is None:
        return "not recorded"
    head = {
        "passed": "%s %s: the check found this cause in your copy." % (ans["result"], row["id"]),
        "blocked": "%s %s: its check ran on your copy and the cause is NOT there. Its fix is not shown; "
                   "do not apply it." % (ans["result"], row["id"]),
        "failed": "%s %s: its check could not run, so the fix is not shown." % (ans["result"], row["id"]),
        "not_run": "%s %s: not checked against your copy, so the fix is not shown." % (ans["result"], row["id"]),
    }[outcome]
    if ans["result"] == "candidate" and outcome == "not_run":
        head = "candidate %s: a possible match (%s), not checked, so the fix is not shown." % (row["id"], ans["why"])
    parts = [("head", head, 300)]
    if outcome != "blocked":
        parts.append(("cause", "cause: " + (row["cause"] or ""), 600))
    show_fix = ans["result"] == "lead" and outcome == "passed"
    if show_fix:
        parts.append(("fix", "fix: " + (row["fix"] or ""), 800))
    elif row["check_cmd"] and outcome != "blocked":
        parts.append(("how", "to test it yourself, the check is: " + row["check_cmd"], 200))
    warnings = json.loads(row["failed_approaches"] or "[]")
    for w in warnings:
        what = w.get("approach") if isinstance(w, dict) else str(w)
        why = w.get("why_failed", "") if isinstance(w, dict) else ""
        parts.append(("warn", "do not apply: %s (it fails because: %s)" % (what, why or "see entry"), 300))
    lines = [clip(t, n) for _k, t, n in parts]
    text = "\n".join(lines)
    if len(text) > cap:                                     # shrink every field in turn until it fits
        for scale in (0.75, 0.5, 0.35, 0.2):
            lines = [clip(t, max(40, int(n * scale))) for _k, t, n in parts]
            text = "\n".join(lines)
            if len(text) <= cap:
                break
        else:                                               # many warnings: keep head, cause and fix, then the first warnings
            keep, used = [], 0
            for ln in lines:
                if used + len(ln) + 1 > cap - 1:
                    break
                keep.append(ln)
                used += len(ln) + 1
            text = "\n".join(keep)
    return text[:cap]


def answer(con, raw_error: str, trigger: str = "plan", marks: dict | None = None, tree=None,
           timeout: int = CHECK_TIMEOUT) -> dict:
    """lookup, then the verify gate for a lead, then the reply. `tree` is the run's own copy of the code."""
    ans = lookup(con, raw_error, trigger, marks, tree)
    row = con.execute("SELECT * FROM entries WHERE id = ?", (ans["entry_id"],)).fetchone() if ans["entry_id"] else None
    outcome = "not_run"
    if ans["result"] == "lead":
        outcome = verify_in_tree(row["check_cmd"], tree, timeout)
    ans["check_outcome"] = outcome
    ans["reply"] = render_reply(ans, row, outcome)
    return ans


def log_lookup(path, run: str, arm: str, stage: str, raw_error: str, ans: dict, chars: int | None = None,
               check_outcome: str | None = None, tokens: int | None = None) -> None:
    """Append one row to this run's own lookups-<run>.db (the store copy itself stays read-only)."""
    con = sqlite3.connect(str(path))
    try:
        con.executescript((HERE / "lookups.sql").read_text())
        con.execute("INSERT INTO lookups(run, arm, stage, trigger_point, raw_error, template, result, entry_id,"
                    " score, check_outcome, chars_returned, tokens_returned) VALUES (?,?,?,?,?,?,?,?,?,?,?,?)",
                    (run, arm, stage, ans["trigger"], raw_error, ans["template"], ans["result"], ans["entry_id"],
                     ans["coverage"] if ans["entry_id"] else None, check_outcome or ans.get("check_outcome", "not_run"),
                     len(ans["reply"]) if chars is None else chars, tokens))
        con.commit()
    finally:
        con.close()


# ---------------------------------------------------------------- staying true (3.5): refresh, check, diff

def footprint_changes(tree, footprint) -> list:
    """Paths in an entry's footprint whose file in `tree` is missing or hashes differently."""
    items = json.loads(footprint) if isinstance(footprint, str) else (footprint or [])
    changed = []
    for it in items:
        try:
            same = hashlib.sha256((Path(tree) / it["path"]).read_bytes()).hexdigest() == it["sha256"]
        except OSError:
            same = False
        if not same:
            changed.append(it["path"])
    return changed


def refresh(con, tree, write: bool = True) -> list:
    """Compare every live entry's footprint hashes with `tree`. A changed one gets a `suspect` event.

    Returns [{id, changed, new}] for each changed entry (`new` is False if it was already suspect, which
    writes nothing again). With write=False nothing is stored.
    """
    out = []
    for r in con.execute("SELECT id, footprint, status FROM entries WHERE status != 'retired' ORDER BY id").fetchall():
        changed = footprint_changes(tree, r["footprint"])
        if not changed:
            continue
        new = r["status"] != "suspect"
        out.append({"id": r["id"], "changed": changed, "new": new})
        if new and write:
            add_event(con, r["id"], "suspect", {"changed": changed, "why": "footprint changed"}, "mem")
    if write:
        con.commit()
        if any(o["new"] for o in out):
            rebuild(con)
    return out


def run_in_dir(check_cmd, tree, timeout: int = CHECK_TIMEOUT) -> str:
    """'fires', 'quiet' or 'broken' for a check run in a directory."""
    outcome = verify_in_tree(check_cmd, tree, timeout)
    return {"passed": "fires", "blocked": "quiet"}.get(outcome, "broken")


def check_entry(con, eid, repo=None, tree=None, timeout: int = CHECK_TIMEOUT) -> dict:
    """`mem check <id>`: run one entry's check.

    With `tree` only: read-only, says whether the check fires in that copy. With `repo`: the control pair is run
    again (fires on the bad commit, quiet on the good one); if it holds, a `check_passed` event is written, which
    clears `suspect`, and with `tree` the footprint hashes are taken again from that copy so the entry stops
    being suspect against it. Returns {id, in_tree, pair, recorded}.
    """
    row = con.execute("SELECT * FROM entries WHERE id = ?", (eid,)).fetchone()
    if row is None:
        raise KeyError(eid)
    res = {"id": eid, "in_tree": None, "pair": None, "recorded": False}
    if tree:
        res["in_tree"] = run_in_dir(row["check_cmd"], tree, timeout)
    if repo:
        holds = False
        if row["check_cmd"]:
            fires = run_check(repo, row["control_bad"], row["check_cmd"], timeout)
            quiet = run_check(repo, row["control_good"], row["check_cmd"], timeout)
            holds = fires != 0 and fires not in CHECK_BROKEN and quiet == 0
        res["pair"] = "holds" if holds else "broken"
        if holds:
            body = {"bad": "fired", "good": "quiet", "again": True}
            if tree:
                body["footprint"] = [
                    {"path": it["path"], "sha256": hashlib.sha256((Path(tree) / it["path"]).read_bytes()).hexdigest()}
                    for it in json.loads(row["footprint"]) if (Path(tree) / it["path"]).is_file()]
            add_event(con, eid, "check_passed", body, "mem")
            con.commit()
            rebuild(con)
            res["recorded"] = True
    return res


PATCH_FILE = re.compile(r"^(?:\+\+\+ b/|--- a/)(\S+)", re.M)


def patch_paths(text: str) -> list:
    """The files a unified diff touches (both sides, so a deletion or a rename counts)."""
    return sorted({m.group(1) for m in PATCH_FILE.finditer(text)})


def diff_warnings(con, patch_text: str, tree, timeout: int = CHECK_TIMEOUT) -> dict:
    """`mem diff`: warn for each entry whose footprint the patch touches and whose check fires on the result.

    The patch is applied to a scratch copy of `tree`; the tree itself is never changed. Each warning says
    whether the check was already firing before the change.
    """
    touched = patch_paths(patch_text)
    res = {"touched": touched, "warnings": [], "applied": True}
    hits = []
    for r in con.execute("SELECT * FROM entries WHERE status != 'retired' ORDER BY id").fetchall():
        shared = sorted({it["path"] for it in json.loads(r["footprint"] or "[]")} & set(touched))
        if shared and r["check_cmd"]:
            hits.append((r, shared))
    if not hits:
        return res
    with tempfile.TemporaryDirectory(prefix="mem-diff-") as tmp:
        work = Path(tmp) / "tree"
        subprocess.run(["cp", "-R", str(tree), str(work)], check=True)
        pf = Path(tmp) / "change.patch"
        pf.write_text(patch_text)
        ap = subprocess.run(["git", "apply", "--whitespace=nowarn", str(pf)], cwd=str(work), capture_output=True)
        if ap.returncode != 0:
            res["applied"] = False
            res["error"] = ap.stderr.decode(errors="replace").strip()[:300]
            return res
        for r, shared in hits:
            if run_in_dir(r["check_cmd"], work, timeout) != "fires":
                continue
            before = run_in_dir(r["check_cmd"], tree, timeout)
            res["warnings"].append({"id": r["id"], "files": shared, "cause": r["cause"],
                                    "already_firing": before == "fires"})
    return res


def render_diff(res: dict) -> str:
    if not res["applied"]:
        return "mem diff: the patch does not apply to the tree: %s" % res.get("error", "")
    if not res["warnings"]:
        return "no warnings (%d file(s) touched)" % len(res["touched"])
    lines = []
    for w in res["warnings"]:
        note = " It was already firing before this change." if w["already_firing"] else ""
        lines.append("warning %s: this change touches %s and the entry's check fires on the result. %s%s"
                     % (w["id"], ", ".join(w["files"]), clip(w["cause"], 300), note))
    return "\n".join(lines)


# ---------------------------------------------------------------- command line

def main(argv=None) -> int:
    ap = argparse.ArgumentParser(prog="mem", description="The memory benchmark's store.")
    ap.add_argument("--db", default=os.environ.get("MEM_DB", str(DEFAULT_DB)),
                    help="store file (default $MEM_DB or memory/memory.db)")
    sub = ap.add_subparsers(dest="cmd", metavar="command")
    sub.add_parser("init", help="create an empty store")
    sub.add_parser("rebuild", help="rebuild entries and the index from events")
    a = sub.add_parser("add", help="add an entry through the write gate")
    a.add_argument("entry", help="entry.json")
    a.add_argument("--repo", required=True, help="git repository holding control_bad and control_good")
    a.add_argument("--timeout", type=int, default=300, help="seconds per check run")
    rf = sub.add_parser("refresh", help="mark entries suspect whose footprint files changed in --tree")
    rf.add_argument("--tree", required=True, help="the code to compare the footprint hashes with")
    rf.add_argument("--dry-run", action="store_true", help="list them, write nothing")
    ck = sub.add_parser("check", help="run one entry's check")
    ck.add_argument("id")
    ck.add_argument("--tree", help="run the check in this copy (read-only unless --repo is also given)")
    ck.add_argument("--repo", help="re-run the control pair here; if it holds, the entry is checked again")
    ck.add_argument("--timeout", type=int, default=CHECK_TIMEOUT)
    df = sub.add_parser("diff", help="warn when a patch brings back what an entry protects (read-only)")
    df.add_argument("patch", help="a unified diff file, or - for stdin")
    df.add_argument("--tree", required=True, help="the code the patch would be applied to")
    df.add_argument("--timeout", type=int, default=CHECK_TIMEOUT)
    df.add_argument("--json", action="store_true")
    lk = sub.add_parser("lookup", help="ask the store about an error (read-only)")
    lk.add_argument("error", help="the raw error text, or - to read it from stdin")
    lk.add_argument("--trigger", choices=TRIGGERS, default="plan")
    lk.add_argument("--marks", help="json file with theta_lead, theta_cand, mu (default: the design's starting marks)")
    lk.add_argument("--log", help="this run's lookups-<run>.db; every lookup is added to it")
    lk.add_argument("--run", default="adhoc")
    lk.add_argument("--arm", default="SM")
    lk.add_argument("--stage", default="work", choices=("plan", "admit", "work", "check", "learn"))
    lk.add_argument("--tree", help="the run's own copy of the code: a lead's check runs here before its fix is shown, and an entry whose footprint differs from it is suspect")
    lk.add_argument("--timeout", type=int, default=CHECK_TIMEOUT, help="seconds the check may run")
    lk.add_argument("--json", action="store_true", help="print the answer as json")
    args = ap.parse_args(argv)
    if not args.cmd:
        ap.print_help()
        return 2

    if args.cmd == "init":
        init_store(args.db)
        print("created %s" % args.db)
        return 0
    if not Path(args.db).exists():
        print("mem: no store at %s (run `mem init`)" % args.db, file=sys.stderr)
        return 2
    if args.cmd == "lookup":
        raw = sys.stdin.read() if args.error == "-" else args.error
        con = open_store(args.db, write=False)
        try:
            ans = answer(con, raw, args.trigger, load_marks(args.marks), args.tree, args.timeout)
        finally:
            con.close()
        print(json.dumps(ans, indent=1) if args.json else ans["reply"])
        if args.log:
            log_lookup(args.log, args.run, args.arm, args.stage, raw, ans)
        return 0
    if args.cmd == "diff":
        raw = sys.stdin.read() if args.patch == "-" else Path(args.patch).read_text()
        con = open_store(args.db, write=False)
        try:
            res = diff_warnings(con, raw, args.tree, args.timeout)
        finally:
            con.close()
        print(json.dumps(res, indent=1) if args.json else render_diff(res))
        return 2 if not res["applied"] else (1 if res["warnings"] else 0)
    con = open_store(args.db, write=not (args.cmd == "refresh" and args.dry_run))
    try:
        if args.cmd == "refresh":
            res = refresh(con, args.tree, write=not args.dry_run)
            for o in res:
                print("%s %s: %s" % ("suspect" if o["new"] else "still suspect", o["id"], ", ".join(o["changed"])))
            print("%d changed" % len(res))
            return 0
        if args.cmd == "check":
            try:
                res = check_entry(con, args.id, args.repo, args.tree, args.timeout)
            except KeyError:
                print("mem: no entry %s" % args.id, file=sys.stderr)
                return 2
            print(json.dumps(res))
            return 0 if "broken" not in (res["pair"], res["in_tree"]) else 1
        if args.cmd == "rebuild":
            print("rebuilt %d entries" % rebuild(con))
            return 0
        if args.cmd == "add":
            try:
                entry = json.loads(Path(args.entry).read_text())
                res = add_entry(con, entry, args.repo, args.timeout)
            except GateRefused as e:
                print("refused at %s: %s" % (e.gate, e.reason), file=sys.stderr)
                return 1
            except (OSError, ValueError) as e:
                print("mem: cannot read entry: %s" % e, file=sys.stderr)
                return 2
            print("%s %s (scrubbed %d)" % (res["status"], res["id"], res["scrubbed"]))
            return 0
    finally:
        con.close()
    return 2


if __name__ == "__main__":
    sys.exit(main())
