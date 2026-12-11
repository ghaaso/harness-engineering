"""`mem lookup` (PLAN.md §3.3), steps 1 to 3: the template, the two search tiers and the answer.

1. `mask` turns a raw error into a template: the error lines are picked out of the log, then an ordered
   pipeline replaces ids, times, paths, quoted values and numbers with placeholders.
2. `search` finds entries by (a) exact template hash and (b) an FTS5 trigram search ranked by BM25.
3. `answer` decides lead, candidate or "not recorded" from three signals that don't use the raw score:
   an exact template hit, coverage of the query (IDF-weighted), and the margin to the runner-up.

The store is opened read-only (PLAN.md §3.6). Each run logs to its own `lookups-<run>.db`.
Written to run on Python 3.9 and later.
"""
from __future__ import annotations

import json
import math
import os
import re
import sqlite3
from pathlib import Path

import fresh
import gate
import store

HERE = Path(__file__).resolve().parent
LOOKUPS_SQL = HERE / "lookups.sql"
TRIGGERS = ("plan", "retry", "stronger_model", "apply_fix")
DEPTH = 20                                         # entries kept from the trigram search
MIN_TERMS = 3                                      # fewer content words than this: too generic to rank on

# Starting marks (design §4.2). Step 6 tunes them on the calibration families and freezes them in
# thresholds.json; until that file exists these are used.
DEFAULTS = {"theta_lead": 0.5, "theta_cand": 0.3, "mu": 0.2}


def load_thresholds(path=None) -> dict:
    path = path or os.environ.get("MEM_THRESHOLDS") or HERE.parent / "thresholds.json"
    marks = dict(DEFAULTS)
    p = Path(path)
    if p.is_file():
        data = json.loads(p.read_text())
        for k in DEFAULTS:
            if k in data:
                marks[k] = float(data[k])
    return marks


# --- step 1: the template ---------------------------------------------------------------------------

_ANSI = re.compile(r"\x1b\[[0-9;?]*[A-Za-z]")
_STAMP = re.compile(r"^\d{4}-\d\d-\d\dT[\d:.]+Z\s?")             # CI log line prefix
_E_LINE = re.compile(r"^E\s{2,}(.*\S)\s*$")                      # pytest's error lines
_EXC = re.compile(r"^(?:[A-Za-z_][\w.]*\.)?[A-Z]\w*(?:Error|Exception|Exit|Conflict|Warning)\b.*$")
_FAILED = re.compile(r"^FAILED\s+\S+\s+-\s+(.*\S)")

# Applied in this order; longer shapes first.
_MASKS = (
    ("object", re.compile(r"<[\w.]+(?: [^<>\n]{0,120})? at 0x[0-9a-fA-F]+>"), "<OBJ>"),
    ("uuid", re.compile(r"\b[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\b"), "<ID>"),
    ("url", re.compile(r"\b[a-zA-Z][a-zA-Z0-9+.-]*://[^\s'\")>]+"), "<URL>"),
    ("path", re.compile(r"(?:[A-Za-z]:\\|~?/)[^\s'\":,;)\]>]*[\\/][^\s'\":,;)\]>]*|\b[\w.-]+(?:/[\w.-]+)+\.\w+\b"),
     "<PATH>"),
    ("quoted", re.compile(r"(?<![A-Za-z0-9])(?:'[^'\n]*'|\"[^\"\n]*\"|`[^`\n]*`)(?![A-Za-z0-9])"), "<STR>"),
    ("timestamp", re.compile(r"\b\d{4}-\d\d-\d\d(?:[T ]\d\d:\d\d(?::\d\d(?:\.\d+)?)?)?(?:Z|[+-]\d\d:?\d\d)?"), "<TIME>"),
    ("clock", re.compile(r"\b\d{1,2}:\d\d(?::\d\d(?:\.\d+)?)?\b"), "<TIME>"),
    ("ip", re.compile(r"\b\d{1,3}(?:\.\d{1,3}){3}(?::\d+)?\b"), "<IP>"),
    ("hex", re.compile(r"\b(?:0x[0-9a-fA-F]+|[0-9a-fA-F]{8,})\b"), "<HEX>"),
    ("day_name", re.compile(r"\b(?:Mon|Tue|Wed|Thu|Fri|Sat|Sun)(?:day|sday|nesday|rsday|urday)?\b"), "<DAY>"),
    ("month_name", re.compile(r"\b(?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[a-z]*\b(?=\s*[<\d,])|"
                              r"(?<=\d )\b(?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[a-z]*\b"), "<MON>"),
    ("number", re.compile(r"(?<![A-Za-z_])[-+]?\d+(?:\.\d+)?(?:e[-+]?\d+)?(?![A-Za-z_])"), "<N>"),
)


def _keep_class(m) -> str:
    """A quoted CamelCase name ('NoneType') is an exception detail worth keeping; other quoted values are masked."""
    return m.group(0) if re.fullmatch(r"""['"`][A-Z][A-Za-z]+['"`]""", m.group(0)) else "<STR>"


def canonical(text: str) -> str:
    """Scrubs secrets first, then CRLF to LF, ANSI and CI timestamps stripped."""
    text = gate.scrub_text(text or "", {})
    text = _ANSI.sub("", text.replace("\r\n", "\n").replace("\r", "\n"))
    return "\n".join(_STAMP.sub("", line).rstrip() for line in text.split("\n"))


def error_lines(text: str, keep: int = 3) -> list:
    """The first error line(s) of a log: pytest's `E ...` lines, else an exception line, else a
    `FAILED ... - message` line, else the last non-empty line."""
    lines = text.split("\n")
    e_lines = []
    for ln in lines:
        m = _E_LINE.match(ln)
        if m:
            e_lines.append(m.group(1))
            if len(e_lines) == keep:
                break
        elif e_lines and not ln.strip():
            continue
        elif e_lines:
            break
    if e_lines:
        return e_lines
    for ln in lines:
        s = ln.strip()
        if _EXC.match(s):
            return [s]
    for ln in lines:
        m = _FAILED.match(ln.strip())
        if m:
            return [m.group(1)]
    nonempty = [ln.strip() for ln in lines if ln.strip()]
    return nonempty[-1:] if nonempty else []


def mask(raw: str) -> str:
    """The template of a raw error: the same error from another file, test or value gives the same text."""
    out = []
    for ln in error_lines(canonical(raw)):
        for _name, rx, placeholder in _MASKS:
            ln = rx.sub(_keep_class if _name == "quoted" else placeholder, ln)
        out.append(" ".join(ln.split()))
    return "\n".join(out)


# --- step 2: the two search tiers -------------------------------------------------------------------

_WORD = re.compile(r"[a-z_][a-z0-9_]+")
_PLACEHOLDER = re.compile(r"<[A-Z]+>")


def terms(text: str) -> list:
    """The distinct words of a text, placeholders dropped, in order of first appearance."""
    seen, out = set(), []
    for w in _WORD.findall(_PLACEHOLDER.sub(" ", text or "").lower()):
        if w not in seen:
            seen.add(w)
            out.append(w)
    return out


def _doc_terms(row) -> set:
    """What coverage counts against: the entry's template and cause. Its symptom (a whole traceback)
    is searched by the trigram tier but would make nearly every query look covered."""
    return set(terms(row["template"] + " " + row["cause"]))


def fts_query(words) -> str:
    return " OR ".join('"%s"' % w.replace('"', '""') for w in words if len(w) >= 3)


def search(con, template: str) -> dict:
    """Tier (a): entries whose template hash equals this template's. Tier (b): the trigram search over
    template, symptom and cause, best BM25 first. Retired entries are never returned."""
    exact = con.execute("SELECT * FROM entries WHERE template_hash = ? AND status <> 'retired' ORDER BY id",
                        (store.template_hash(template),)).fetchall()
    fuzzy = []
    q = fts_query(terms(template))
    if q:
        fuzzy = con.execute(
            "SELECT e.* FROM entries_fts f JOIN entries e ON e.rowid = f.rowid "
            "WHERE entries_fts MATCH ? AND e.status <> 'retired' ORDER BY bm25(entries_fts), e.id LIMIT ?",
            (q, DEPTH)).fetchall()
    return {"exact": exact, "fuzzy": fuzzy}


def idf_table(con) -> tuple:
    """Document frequencies over the live entries: (n, {term: df})."""
    df: dict = {}
    n = 0
    for row in con.execute("SELECT template, cause FROM entries WHERE status <> 'retired'"):
        n += 1
        for t in _doc_terms(row):
            df[t] = df.get(t, 0) + 1
    return n, df


def coverage(query_terms, doc: set, n: int, df: dict) -> float:
    """Summed IDF of the query terms the entry has, over the summed IDF of all of them. A term no entry
    has counts in the denominator at the largest IDF."""
    def idf(t):
        return math.log(1.0 + (n - df.get(t, 0) + 0.5) / (df.get(t, 0) + 0.5))
    total = sum(idf(t) for t in query_terms)
    have = sum(idf(t) for t in query_terms if t in doc)
    return have / total if total else 0.0


# --- step 3: the answer -----------------------------------------------------------------------------

def answer(con, template: str, marks: dict = None, stale=None) -> dict:
    """{"result": lead|candidate|not_recorded, "entry_id", "coverage", "margin", "exact", "tier", "ranked"}.
    Only a `verified` entry can be a lead; a template shared by several entries, or marked ambiguous,
    is never a lead on its own, and nor is one with fewer than MIN_TERMS content words. `stale` (row -> changed
    footprint paths) is the run's own check against its code copy: such an entry counts as suspect for this
    call, so it is a candidate at most. It is never written to the store (PLAN.md §3.6)."""
    marks = marks or load_thresholds()
    found = search(con, template)
    n, df = idf_table(con)
    qterms = terms(template)
    exact_ids = [r["id"] for r in found["exact"]]
    generic = len(qterms) < MIN_TERMS
    if generic:                       # "assert <N> == <N>" says nothing about the cause: only an exact hit counts
        found["fuzzy"] = []
    rows, order = {}, {}
    for r in found["exact"] + found["fuzzy"]:
        rows.setdefault(r["id"], r)
    for i, r in enumerate(found["fuzzy"]):
        order.setdefault(r["id"], i)
    scored = []
    for eid, r in rows.items():
        cov = coverage(qterms, _doc_terms(r), n, df)
        scored.append((0 if eid in exact_ids else 1, -cov, order.get(eid, DEPTH), eid, cov))
    scored.sort()
    ranked = [s[3] for s in scored]
    out = {"result": "not_recorded", "entry_id": None, "coverage": 0.0, "margin": 0.0,
           "exact": False, "tier": None, "ranked": ranked, "marks": marks}
    if not scored:
        return out
    top = rows[ranked[0]]
    top_cov = scored[0][4]
    second_cov = scored[1][4] if len(scored) > 1 else 0.0
    margin = top_cov - second_cov
    is_exact = ranked[0] in exact_ids
    ambiguous = bool(top["ambiguous"]) or len(exact_ids) > 1
    lead_shaped = not ambiguous and not generic and (
        (is_exact and len(exact_ids) == 1) or (top_cov >= marks["theta_lead"] and margin >= marks["mu"]))
    changed = stale(top) if stale and top["status"] != "retired" else []
    status = "suspect" if changed else top["status"]
    if lead_shaped and status == "verified":
        result = "lead"
    elif lead_shaped or is_exact or (top_cov >= marks["theta_cand"] and not generic):
        result = "candidate"
    else:
        return out
    out.update(result=result, entry_id=top["id"], coverage=round(top_cov, 4), margin=round(margin, 4),
               exact=is_exact, tier="template" if is_exact else "trigram", status=status, changed=changed)
    return out


# --- the log, and the whole call --------------------------------------------------------------------

def open_log(path) -> sqlite3.Connection:
    con = sqlite3.connect(str(path), isolation_level=None)
    con.executescript(LOOKUPS_SQL.read_text())
    return con


def log(con, run, arm, stage, trigger, raw, template, ans, chars, check_outcome="not_run") -> int:
    cur = con.execute(
        "INSERT INTO lookups(run, arm, stage, trigger_point, raw_error, template, result, entry_id, score, "
        "check_outcome, chars_returned, tokens_returned) VALUES (?,?,?,?,?,?,?,?,?,?,?,NULL)",
        (run, arm, stage, trigger, raw, template, ans["result"], ans["entry_id"],
         ans["coverage"] if ans["entry_id"] else None, check_outcome, chars))
    return cur.lastrowid


# --- step 4: the verify gate ------------------------------------------------------------------------

CAP = 2000                                         # characters in a reply (PLAN.md §3.3 step 5)
CHECK_TIMEOUT = 120


def verify(row, workdir, timeout: int = CHECK_TIMEOUT) -> str:
    """Runs the entry's check on the run's own copy (`workdir`). The check exits 1 where the cause is
    present and 0 where it is not. Returns `passed` (cause is here), `failed` (cause is not here) or
    `blocked` (the check could not give an answer: no check, no copy, a timeout, any other exit)."""
    if not row["check_cmd"] or not workdir or not Path(workdir).is_dir():
        return "blocked"
    try:
        code = gate.run_check(row["check_cmd"], Path(workdir), timeout)
    except OSError:
        return "blocked"
    return {1: "passed", 0: "failed"}.get(code, "blocked")


# --- step 5: the reply ------------------------------------------------------------------------------

def _clip(text: str, room: int) -> str:
    text = " ".join((text or "").split())
    return text if len(text) <= room else text[:max(room - 3, 0)].rstrip() + "..."


def warnings(row) -> list:
    """The do-not-apply lines: each failed approach and why it failed."""
    try:
        items = json.loads(row["failed_approaches"] or "[]")
    except ValueError:
        items = []
    return [(" ".join(str(i.get("approach", "")).split()), " ".join(str(i.get("why_failed", "")).split()))
            for i in items if isinstance(i, dict)]


def reply(ans: dict, row, outcome: str) -> str:
    """The reply, at most CAP characters: the cause, the fix and the do-not-apply warnings. The fix is
    printed only for a lead whose check found the cause here. Otherwise a short note says why not."""
    if ans["result"] == "not_recorded" or row is None:
        return "not recorded"
    eid = row["id"]
    if ans["result"] == "lead" and outcome == "failed":
        return ("lead %s: its check ran on this copy and the cause is not here, so no fix is shown. "
                "Treat the error as not recorded." % eid)[:CAP]
    if ans["result"] == "lead" and outcome == "blocked":
        return ("lead %s: its check could not run on this copy, so no fix is shown. "
                "Treat the error as not recorded." % eid)[:CAP]
    if ans["result"] == "lead":
        head = "lead %s: the check ran here and the cause is present." % eid
    else:
        if ans.get("changed"):
            head = ("candidate %s (suspect: %s changed here since it was checked): the fix is withheld until "
                    "its check is run again." % (eid, ", ".join(ans["changed"])))
        else:
            head = ("candidate %s (%s, not checked): it may fit, the fix is withheld until its check shows "
                    "the cause is here." % (eid, row["status"]))
    warn = warnings(row)
    warn_lines = ["- do not: %s (why: %s)" % (a, w) for a, w in warn]
    show_fix = ans["result"] == "lead" and outcome == "passed"
    # fixed shares: the cause and the fix get at most 600 and 700 characters, the warnings take the rest
    parts = [head, "cause: " + _clip(row["cause"], 600)]
    if show_fix:
        parts.append("fix: " + _clip(row["fix"], 700))
    used = sum(len(p) + 1 for p in parts)
    room = CAP - used
    if warn_lines and room > 0:
        parts.append("do not apply:")
        room -= len(parts[-1]) + 1
        each = max(room // len(warn_lines) - 1, 40)
        for line in warn_lines:
            line = _clip(line, each)
            if len(line) + 1 > room:
                break
            parts.append(line)
            room -= len(line) + 1
    return "\n".join(parts)[:CAP]


def lookup(db, raw: str, trigger: str, log_path=None, run="adhoc", arm="", stage="work", marks=None,
           workdir=None, check_timeout: int = CHECK_TIMEOUT) -> tuple:
    """One `mem lookup`. Returns (reply text, answer dict). A lead is verified first: its check runs
    on `workdir`, the run's own copy, and the fix is shown only if the cause is there."""
    if trigger not in TRIGGERS:
        raise store.StoreError("trigger must be one of: " + ", ".join(TRIGGERS))
    if not Path(db).is_file():
        raise store.StoreError("no store at %s" % db)
    con = store.connect(db, readonly=True)
    try:
        template = mask(raw)
        if template:
            ans = answer(con, template, marks, stale=fresh.stale_in(workdir))
        else:
            ans = {"result": "not_recorded", "entry_id": None, "coverage": 0.0, "margin": 0.0,
                   "exact": False, "tier": None, "ranked": [], "marks": marks or load_thresholds()}
        row = (con.execute("SELECT * FROM entries WHERE id = ?", (ans["entry_id"],)).fetchone()
               if ans["entry_id"] else None)
        outcome = "not_run"
        if ans["result"] == "lead":
            outcome = verify(row, workdir, check_timeout)
        text = reply(ans, row, outcome)
    finally:
        con.close()
    ans["template"] = template
    ans["check"] = outcome
    if log_path:
        lc = open_log(log_path)
        try:
            log(lc, run, arm, stage, trigger, gate.scrub_text(raw, {})[:20000], template, ans, len(text),
                check_outcome=outcome)
        finally:
            lc.close()
    return text, ans
