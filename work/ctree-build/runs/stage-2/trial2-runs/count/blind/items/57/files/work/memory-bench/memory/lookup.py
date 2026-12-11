"""`mem lookup` (PLAN.md §3.3): mask the error, search in two tiers, answer lead / candidate / not recorded.

The answer never uses the raw BM25 score (it depends on what else is stored; it only orders results).
It comes from three score-free signals (design 4.1 step 4):
  * an exact template hit;
  * coverage: the summed IDF of the query's words that the entry has, over the summed IDF of all the
    query's words (a word no entry has stays in the denominator at the highest IDF);
  * margin: the entry's coverage minus the best other entry's coverage.

  lead       a verified entry (it has a check; a seed, a suspect or an unreviewed entry never is one) with an
             exact template that is not ambiguous, or coverage >= theta_lead with margin >= mu.
  candidate  coverage >= theta_cand, or any exact template hit, or a lead-shaped hit on an entry that may not lead.
  not recorded  nothing else.

The marks are the design's starting values; `thresholds.json` (written only by step 6, never here) replaces them.
"""
from __future__ import annotations

import json
import math
import os
import sqlite3
from pathlib import Path

import mask
import store

HERE = Path(__file__).resolve().parent
START_MARKS = {"theta_lead": 0.5, "theta_cand": 0.3, "mu": 0.2}
DEPTH = 20  # entries kept from the full-text tier
MIN_TERMS = 3  # a query with fewer words than this is padded with unknown words (see _coverage)
TRIGGERS = ("plan", "retry", "stronger_model", "apply_fix")


def load_marks(path=None) -> dict:
    """The marks in force: the starting values, then any key in thresholds.json (path, $MEM_THRESHOLDS or
    work/memory-bench/thresholds.json, if it exists)."""
    marks = dict(START_MARKS)
    path = path or os.environ.get("MEM_THRESHOLDS") or HERE.parent / "thresholds.json"
    path = Path(path)
    if path.is_file():
        data = json.loads(path.read_text())
        for k in marks:
            if k in data:
                marks[k] = float(data[k])
    return marks


def _idf(n_docs, df):
    return math.log(1 + (n_docs - df + 0.5) / (df + 0.5))


def _fts_query(terms):
    return " OR ".join('"%s"' % t for t in terms)


def _entry_terms(row):
    return set(mask.terms(row["template"])) | set(mask.terms(row["cause"]))


def search(conn, template: str, depth: int = DEPTH) -> list:
    """Both tiers. Returns the entries found (retired ones never), each as a dict of its row plus
    `exact` (tier a: same template hash) and `bm25` (tier b rank, None if the full-text tier did not find it)."""
    thash = mask.template_hash(template)
    found = {}
    for r in conn.execute("SELECT * FROM entries WHERE template_hash = ? AND status != 'retired' ORDER BY id", (thash,)):
        found[r["id"]] = dict(r, exact=True, bm25=None)
    terms = mask.terms(template)
    if terms:
        rows = conn.execute(
            "SELECT e.*, bm25(entries_fts) AS rank FROM entries_fts JOIN entries e ON e.rowid = entries_fts.rowid "
            "WHERE entries_fts MATCH ? AND e.status != 'retired' ORDER BY rank, e.id LIMIT ?",
            (_fts_query(terms), depth)).fetchall()
        for r in rows:
            d = dict(r)
            rank = d.pop("rank")
            if d["id"] in found:
                found[d["id"]]["bm25"] = rank
            else:
                found[d["id"]] = dict(d, exact=False, bm25=rank)
    return list(found.values())


def _coverage(conn, template, found):
    """Set `coverage` on each found entry. IDF is over every live entry in the store."""
    q = mask.terms(template)
    n = conn.execute("SELECT COUNT(*) FROM entries WHERE status != 'retired'").fetchone()[0]
    df = {t: 0 for t in q}
    for r in conn.execute("SELECT template, cause FROM entries WHERE status != 'retired'"):
        have = _entry_terms(r)
        for t in q:
            df[t] += t in have
    weight = {t: _idf(n, df[t]) for t in q}
    # A word no entry has stays in the denominator at the highest IDF; a query of one or two words
    # ("assert <n> == <n>") is padded with such words, so a single common word cannot cover it.
    total = sum(weight.values()) + max(0, MIN_TERMS - len(q)) * _idf(n, 0)
    for e in found:
        if e["exact"]:
            e["coverage"] = 1.0  # by construction: coverage adds nothing to an exact template
            continue
        have = _entry_terms(e)
        e["coverage"] = (sum(weight[t] for t in q if t in have) / total) if total else 0.0
    return found


def _may_lead(e):
    return e["status"] == "verified" and not e["seed"] and bool(e["check_cmd"])


def answer(conn, raw_error: str, marks: dict = None) -> dict:
    """The lookup's answer for an error text, from an open store."""
    marks = marks or load_marks()
    template = mask.mask(raw_error)
    found = _coverage(conn, template, search(conn, template))
    found.sort(key=lambda e: (not e["exact"], -e["coverage"], e["bm25"] if e["bm25"] is not None else 0.0, e["id"]))
    for e in found:
        others = [o["coverage"] for o in found if o is not e]
        e["margin"] = e["coverage"] - (max(others) if others else 0.0)
        e["lead_shaped"] = (e["exact"] and not e["ambiguous"]) or (
            e["coverage"] >= marks["theta_lead"] and e["margin"] >= marks["mu"])
    pick, result = None, "not_recorded"
    lead = next((e for e in found if e["lead_shaped"] and _may_lead(e)), None)
    if lead:
        pick, result = lead, "lead"
    else:
        cand = next((e for e in found if e["exact"] or e["lead_shaped"] or e["coverage"] >= marks["theta_cand"]), None)
        if cand:
            pick, result = cand, "candidate"
    return {"result": result, "template": template, "template_hash": mask.template_hash(template),
            "entry": pick, "exact": bool(pick and pick["exact"]),
            "coverage": pick["coverage"] if pick else None, "margin": pick["margin"] if pick else None,
            "found": [e["id"] for e in found], "marks": marks}


def lookup_store(db, raw_error: str, marks: dict = None) -> dict:
    """Open the store read-only (PLAN.md §3.6) and answer."""
    conn = store.connect(db, readonly=True)
    try:
        return answer(conn, raw_error, marks)
    finally:
        conn.close()


def log(path, *, run, arm, stage, trigger, raw_error, ans, chars, check_outcome="not_run", tokens=None):
    """Append one row to this run's lookup log (lookups-<run>.db, created from lookups.sql)."""
    if trigger not in TRIGGERS:
        raise ValueError("trigger must be one of %s" % ", ".join(TRIGGERS))
    conn = sqlite3.connect(str(path), isolation_level=None)
    try:
        conn.executescript((HERE / "lookups.sql").read_text())
        entry = ans["entry"]
        conn.execute(
            "INSERT INTO lookups (run, arm, stage, trigger_point, raw_error, template, result, entry_id, score, "
            "check_outcome, chars_returned, tokens_returned) VALUES (?,?,?,?,?,?,?,?,?,?,?,?)",
            (run, arm, stage, trigger, raw_error, ans["template"], ans["result"], entry["id"] if entry else None,
             ans["coverage"], check_outcome, chars, tokens))
    finally:
        conn.close()
