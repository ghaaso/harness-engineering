"""`mem lookup` (PLAN.md 3.3): the template, two search tiers, the answer, and the per-run log.

Nothing here writes to the store: a lookup opens it read-only. What a run does write goes to its own
`lookups-<run>.db` (lookups.sql), which `report.py` merges later.

  1. mask the error into a template (mask.template_of), and hash it
  2. tier (a) every live entry with that template hash;  tier (b) an FTS5 trigram search over
     template, symptom and cause, ordered by BM25. BM25 only orders hits, it is never a threshold.
  3. answer from three signals that do not use the raw score:
       exact    the template hash matches (an ambiguous template never counts on its own)
       coverage the summed IDF of the query's terms the entry holds, over the summed IDF of all of
                them (a term in no entry counts at the highest IDF, so unknown words pull it down)
       margin   coverage of the top entry minus the runner-up's
     lead       a verified entry that matches exactly and is not ambiguous, or coverage >= theta_lead
                with margin >= mu;   candidate: any other live entry that matches exactly, or has
                coverage >= theta_cand, or a lead-shaped hit on an entry that is not verified
                (a suspect or provisional entry is never a lead);   otherwise "not recorded".
     The marks start at the design's values (0.5, 0.3, 0.2); step 6 tunes them on the calibration
     families only and freezes them in thresholds.json, which this module reads if it exists.
"""
from __future__ import annotations

import json
import math
import re
import sqlite3
from pathlib import Path

import gate
import mask
import refresh
import store

HERE = Path(__file__).resolve().parent
THRESHOLDS_FILE = HERE.parent / "thresholds.json"
DEFAULT_THRESHOLDS = {"theta_lead": 0.5, "theta_cand": 0.3, "mu": 0.2}
TRIGGERS = ("plan", "retry", "stronger_model", "apply_fix")
DEPTH = 20  # hits looked at (design 4.1 step 4)
# A query of one or two common words ("assert", "KeyError") would otherwise cover 100% of any entry that
# holds them. The denominator counts at least this many terms at the highest IDF.
MIN_TERMS = 3

_WORD = re.compile(r"[a-z0-9]{3,}")
_PLACEHOLDER = re.compile(r"<[a-z]+>")


def load_thresholds(path=None):
    """The marks: from `path` (or thresholds.json beside memory/ once step 6 has made it), else the defaults."""
    marks = dict(DEFAULT_THRESHOLDS)
    p = Path(path) if path else THRESHOLDS_FILE
    if p.is_file():
        try:
            data = json.loads(p.read_text())
        except ValueError as e:
            raise store.StoreError("cannot read thresholds %s: %s" % (p, e))
        for k in marks:
            if k in data:
                marks[k] = float(data[k])
    elif path:
        raise store.StoreError("no thresholds file at %s" % p)
    return marks


def terms(text):
    """Distinct lowercase words of 3+ characters; placeholders (<n>, <str>) carry no meaning."""
    return sorted(set(_WORD.findall(_PLACEHOLDER.sub(" ", text.lower()).replace("_", " "))))


def _entry_terms(row):
    return set(_WORD.findall(" ".join((row["template"], row["symptom"], row["cause"])).lower().replace("_", " ")))


def _fts_query(query_terms):
    # Quoted, so a word can never be read as FTS syntax; fragments under 4 characters are all noise.
    words = ['"%s"' % t for t in query_terms if len(t) >= 4]
    return " OR ".join(words)


def search(con, template, thash, marks, repo=None):
    """Tiers (a) and (b), then the three signals. Returns ranked hits (best first), each a dict.

    A hit: id, status, ambiguous, exact, coverage, margin (filled for the top hit), bm25_rank.
    With `repo`, an entry whose footprint files differ in that copy is suspect for this lookup (not saved).
    """
    rows = con.execute("SELECT rowid, * FROM entries WHERE status != 'retired'").fetchall()
    by_id = {r["id"]: r for r in rows}
    exact_ids = {r["id"] for r in rows if r["template_hash"] == thash}
    bm25_rank = {}
    fts = _fts_query(terms(template))
    if fts and rows:
        try:
            hits = con.execute(
                "SELECT e.id FROM entries_fts f JOIN entries e ON e.rowid = f.rowid "
                "WHERE entries_fts MATCH ? AND e.status != 'retired' ORDER BY bm25(entries_fts), e.id LIMIT ?",
                (fts, DEPTH),
            ).fetchall()
        except sqlite3.OperationalError:
            hits = []  # an index that is empty or not built: tier (b) finds nothing, tier (a) still works
        for i, h in enumerate(hits):
            bm25_rank[h["id"]] = i
    pool = sorted(exact_ids | set(bm25_rank))
    q_terms = terms(template)
    n = len(rows)
    df = {t: 0 for t in q_terms}
    held = {r["id"]: _entry_terms(r) for r in rows}
    for toks in held.values():
        for t in q_terms:
            if t in toks:
                df[t] += 1
    # BM25's IDF, always positive; a term in no entry (df 0) gets the largest value.
    idf = {t: math.log(1.0 + (n - df[t] + 0.5) / (df[t] + 0.5)) for t in q_terms}
    total = max(sum(idf.values()), MIN_TERMS * math.log(1.0 + (n + 0.5) / 0.5))
    out = []
    for eid in pool:
        r = by_id[eid]
        if eid in exact_ids:
            cov = 1.0  # the same template holds every term of the query, by construction
        else:
            cov = sum(idf[t] for t in q_terms if t in held[eid]) / total
        out.append({
            "id": eid, "status": refresh.run_status(r, repo), "ambiguous": bool(r["ambiguous"]),
            "exact": eid in exact_ids, "coverage": round(cov, 4),
            "bm25_rank": bm25_rank.get(eid, DEPTH + 1),
        })
    # strong exact hits first, then coverage, then the best BM25 rank, then the id (ties are common)
    out.sort(key=lambda h: (-(h["exact"] and not h["ambiguous"]), -h["coverage"], h["bm25_rank"], h["id"]))
    for i, h in enumerate(out):
        nxt = max((o["coverage"] for j, o in enumerate(out) if j != i), default=0.0)
        h["margin"] = round(h["coverage"] - nxt, 4) if i == 0 else None
    return out


def classify(hit, marks):
    """lead, candidate or None for one hit (the top one carries its margin)."""
    strong_exact = hit["exact"] and not hit["ambiguous"]
    # An exact hit's coverage is 1.0 by construction, so it is no evidence: an ambiguous exact hit
    # (one template, several causes) cannot reach lead through coverage either.
    lead_shaped = strong_exact or (
        not hit["exact"] and hit["coverage"] >= marks["theta_lead"] and (hit["margin"] or 0.0) >= marks["mu"]
    )
    if lead_shaped and hit["status"] == "verified":
        return "lead"
    if lead_shaped or hit["exact"] or hit["coverage"] >= marks["theta_cand"]:
        return "candidate"
    return None


def lookup(con, raw_error, trigger, marks=None, repo=None):
    """Steps 1 to 3. Returns {result, entry_id, template, template_hash, coverage, margin, exact, hits}."""
    if trigger not in TRIGGERS:
        raise store.StoreError("unknown trigger %r (expected one of %s)" % (trigger, ", ".join(TRIGGERS)))
    marks = marks or load_thresholds()
    template = mask.template_of(raw_error)
    thash = mask.template_hash(template)
    hits = search(con, template, thash, marks, repo)
    result, top = "not_recorded", None
    if hits:
        kind = classify(hits[0], marks)
        if kind:
            result, top = kind, hits[0]
        else:
            # the top hit may fail on margin while a later exact hit is a candidate: look down the list
            for h in hits[1:]:
                if h["exact"] or h["coverage"] >= marks["theta_cand"]:
                    result, top = "candidate", h
                    break
    return {
        "result": result,
        "entry_id": top["id"] if top else None,
        "status": top["status"] if top else None,
        "exact": bool(top and top["exact"]),
        "coverage": top["coverage"] if top else (hits[0]["coverage"] if hits else 0.0),
        "margin": hits[0]["margin"] if hits else None,
        "template": template,
        "template_hash": thash,
        "trigger": trigger,
        "hits": hits,
    }


# --- steps 4 and 5: the verify gate and the reply ----------------------------------------------------

CAP = 2000  # characters in a reply, the header and the warnings included (PLAN.md 3.3 step 5)
NOT_RECORDED = "not recorded"

# check_outcome as the log (lookups.sql) and measure M8 count it:
#   passed   the check ran on the run's own copy and found the cause (exit 1: the same code as on control_bad)
#   failed   the check ran and stayed quiet (exit 0): the cause is not here, so the fix is not shown
#   blocked  the check could not give an answer (no copy given, no check, a timeout, any other exit code)
#   not_run  no check was tried: the answer was not a lead
CHECK_OUTCOMES = ("passed", "failed", "blocked", "not_run")


def verify(entry, repo, timeout=300):
    """Step 4: run the entry's own check on the run's copy of the code. Returns (outcome, reason)."""
    if not entry["check_cmd"]:
        return "blocked", "the entry has no check"
    if not repo or not Path(repo).is_dir():
        return "blocked", "no copy of the code to run the check on (pass --repo)"
    code = gate.run_check(entry["check_cmd"], repo, timeout)
    if code is None:
        return "blocked", "the check timed out"
    if code == 1:
        return "passed", "the check found the cause in this copy"
    if code == 0:
        return "failed", "the check stayed quiet: the cause is not in this copy"
    return "blocked", "the check broke (exit %d, not 0 or 1)" % code


def _clip(text, n):
    text = " ".join((text or "").split())
    return text if len(text) <= n else text[: max(n - 3, 0)].rstrip() + "..."


def _warnings(entry):
    out = []
    for fa in json.loads(entry["failed_approaches"] or "[]"):
        if isinstance(fa, dict):
            out.append((fa.get("approach", ""), fa.get("why_failed", "")))
        else:
            out.append((str(fa), ""))
    return [(a, w) for a, w in out if a]


def build_reply(entry, kind, outcome=None):
    """Step 5: at most CAP characters. A lead (check passed) gives cause, fix and the do-not-apply
    warnings; a candidate gives the cause as a possibility and the check to run, never the fix."""
    if kind == "candidate":
        head = "candidate %s (%s; not confirmed here, so no fix is shown)" % (entry["id"], entry["status"])
        for cause_n, check_n in ((900, 300), (500, 200), (250, 120), (100, 60)):
            parts = [head, "possible cause: " + _clip(entry["cause"], cause_n)]
            if entry["check_cmd"]:
                parts.append("check it with: " + _clip(entry["check_cmd"], check_n))
            text = "\n".join(parts)
            if len(text) <= CAP:
                return text
        return text[:CAP]
    warns = _warnings(entry)
    head = "lead %s (its check found the cause in this copy)" % entry["id"]
    for cause_n, fix_n, warn_n, why_n in ((800, 900, 4, 300), (500, 600, 4, 200), (300, 400, 3, 150), (200, 250, 2, 100), (120, 150, 1, 80)):
        parts = [head, "cause: " + _clip(entry["cause"], cause_n), "fix: " + _clip(entry["fix"], fix_n)]
        if warns:
            parts.append("do not apply:")
            for approach, why in warns[:warn_n]:
                parts.append("- %s%s" % (_clip(approach, why_n), (": " + _clip(why, why_n)) if why else ""))
            if len(warns) > warn_n:
                parts.append("(%d more do-not-apply warnings not shown)" % (len(warns) - warn_n))
        text = "\n".join(parts)
        if len(text) <= CAP:
            return text
    return text[:CAP]


def answer(con, raw_error, trigger, marks=None, repo=None, timeout=300):
    """Steps 1 to 5. Adds to lookup()'s result: check_outcome, reason, shown (what the AI sees) and reply.

    `result` stays the match-level answer (M7); `shown` is the answer after the gate. They differ for a
    lead whose check did not find the cause: that is result "lead", shown "not_recorded" (M8, and
    measure P3, which is counted on what is shown).
    """
    res = lookup(con, raw_error, trigger, marks, repo)
    res["check_outcome"], res["reason"], res["shown"] = "not_run", "", res["result"]
    entry = None
    if res["entry_id"]:
        entry = dict(con.execute("SELECT * FROM entries WHERE id = ?", (res["entry_id"],)).fetchone())
        entry["status"] = res["status"]  # what this lookup worked out, which may be suspect (3.6)
    if res["result"] == "lead":
        res["check_outcome"], res["reason"] = verify(entry, repo, timeout)
        if res["check_outcome"] != "passed":
            res["shown"] = "not_recorded"
    if res["shown"] == "not_recorded":
        res["reply"] = NOT_RECORDED
    else:
        res["reply"] = build_reply(entry, res["shown"], res["check_outcome"])
    return res


# --- the per-run log ----------------------------------------------------------------------------

LOOKUPS_SQL = HERE / "lookups.sql"


def open_log(path):
    con = sqlite3.connect(str(path))
    con.executescript(LOOKUPS_SQL.read_text())
    return con


def log_lookup(log_con, run, arm, stage, res, raw_error, reply):
    """Append one row to the run's lookup log. `score` is the top coverage, never a raw BM25 value;
    tokens_returned stays NULL (not counted)."""
    with log_con:
        log_con.execute(
            "INSERT INTO lookups(run, arm, stage, trigger_point, raw_error, template, result, entry_id, score,"
            " check_outcome, chars_returned) VALUES (?,?,?,?,?,?,?,?,?,?,?)",
            (run, arm, stage, res["trigger"], gate.scrub(raw_error)[0], res["template"], res["result"], res["entry_id"],
             res["coverage"], res.get("check_outcome", "not_run"), len(reply)),
        )
