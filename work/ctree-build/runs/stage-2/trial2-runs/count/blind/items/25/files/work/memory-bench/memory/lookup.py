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


def answer(conn, raw_error: str, marks: dict = None, repo=None) -> dict:
    """The lookup's answer for an error text, from an open store. With `repo` (the run's own copy), a verified
    entry whose footprint files changed there is treated as suspect: never a lead, and nothing is saved."""
    marks = marks or load_marks()
    template = mask.mask(raw_error)
    found = _coverage(conn, template, search(conn, template))
    if repo:
        import upkeep
        for e in found:
            if e["status"] == "verified":
                changed = upkeep.footprint_changes(e["footprint"], repo)
                if changed:
                    e["status"], e["changed"] = "suspect", changed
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


def lookup_store(db, raw_error: str, marks: dict = None, repo=None) -> dict:
    """Open the store read-only (PLAN.md §3.6) and answer."""
    conn = store.connect(db, readonly=True)
    try:
        return answer(conn, raw_error, marks, repo)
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


# ---- steps 4 and 5: the verify gate and the reply ----

CAP = 2000  # characters in one reply: header, cause, fix and warnings all inside it
WARN_LINES = 4
WARN_CHARS = 220


def verify(entry, repo, timeout=600):
    """Step 4. Run the entry's check on the run's own copy (a copy of its working tree, as it is now).
    check_outcome, as the lookup log keeps it:
      passed   the check ran and found the cause here: the fix may be shown
      blocked  the check ran and the cause is not here: the fix is withheld
      failed   the check could not give an answer (no copy, broken, timed out): the fix is withheld
    Returns (outcome, a short reason)."""
    import gate  # here, so a lookup that never verifies does not load it
    if not repo:
        return "failed", "no copy of the project to check"
    code, tail = gate.run_check_tree(repo, entry["check_cmd"], timeout)
    if code == 1:
        return "passed", "its check finds the cause in this copy"
    if code == 0:
        return "blocked", "its check ran on this copy and did not find the cause"
    return "failed", "its check could not run (%s)" % (("exit %s" % code) if code is not None else tail.strip()[:80])


def _clip(text, n):
    text = " ".join((text or "").split())
    return text if len(text) <= n else text[:max(n - 1, 0)].rstrip() + "…"


def _warnings(entry):
    items = json.loads(entry["failed_approaches"] or "[]")
    lines = []
    for i in items:
        if i.get("why_failed"):
            lines.append("- do not: %s (it fails: %s)" % (_clip(i.get("approach"), 90), _clip(i["why_failed"], 110)))
        else:
            lines.append("- do not: %s" % _clip(i.get("approach"), 160))
    shown = [_clip(ln, WARN_CHARS) for ln in lines[:WARN_LINES]]
    if len(lines) > WARN_LINES:
        shown.append("- (+%d more: mem show %s)" % (len(lines) - WARN_LINES, entry["id"]))
    return shown


def build_reply(ans: dict, outcome: str, reason: str = "") -> str:
    """Step 5: at most CAP characters. The header and the do-not-apply warnings are never cut; the cause and
    the fix share what is left (the fix only when the check passed, or the gate is off for SM-g)."""
    e = ans["entry"]
    if ans["result"] == "not_recorded":
        return "not recorded"
    why = "exact template" if ans["exact"] else "similar text (coverage %.2f)" % ans["coverage"]
    note = {"verified": "", "suspect": "; suspect: its code changed" + (" (%s)" % ", ".join(e["changed"][:2]) if e.get("changed") else ""), "provisional": "; not reviewed"}.get(e["status"], "")
    if e["seed"]:
        note = "; unverified seed"
    fix = None
    if ans["result"] == "lead":
        head = "lead %s (%s%s)" % (e["id"], why, note)
        head += ": its check finds the cause in this copy." if outcome == "passed" else ": fix shown without a check (gate off)."
        fix = e["fix"]
    else:
        head = "candidate %s (%s%s)" % (e["id"], why, note)
        if outcome in ("blocked", "failed"):
            head += ": %s, so its fix is withheld." % reason
        else:
            head += ": not checked, so no fix is shown. Confirm the cause before acting."
    warns = _warnings(e)
    tail = ("\nDo not apply:\n" + "\n".join(warns)) if warns else ""
    room = max(CAP - len(head) - len(tail) - len("\nCause: ") - (len("\nFix: ") if fix else 0) - 1, 0)
    cause = " ".join(e["cause"].split())
    if fix:
        cause = _clip(cause, min(len(cause), 600, max(room // 3, 120), room))
        fix = _clip(fix, max(room - len(cause), 0))
    else:
        cause = _clip(cause, min(room, 900))
    out = head + "\nCause: " + cause + (("\nFix: " + fix) if fix else "") + tail
    return out[:CAP]


def respond(db, raw_error: str, *, repo=None, gate_on: bool = True, marks: dict = None, timeout: int = 600):
    """The whole lookup on a store file: answer, verify gate, reply. Returns (reply, answer, check_outcome).
    A lead whose check does not pass is shown as a candidate with no fix."""
    ans = lookup_store(db, raw_error, marks, repo)
    outcome, reason = "not_run", ""
    if ans["result"] == "lead" and gate_on:
        outcome, reason = verify(ans["entry"], repo, timeout)
        if outcome != "passed":
            ans["result"] = "candidate"
    return build_reply(ans, outcome, reason), ans, outcome
