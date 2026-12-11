"""The write gate (PLAN.md 3.4): `add_entry` runs five steps in order; failing any one refuses the entry.

  1. scrub secrets          (never a refusal: the entry is stored with them replaced)
  2. refuse a duplicate     (same template and same cause as a live entry)
  3. refuse "already stored but not found"  (the same problem is stored, the writer's own lookup said
                            "not_recorded"); a `missed_lookup` event is added, which M3 counts
  4. the control pair       (the check must fire on the bad commit and stay quiet on the good one)
  5. review                 (a reviewer who is not the author must have upheld it)

Only after all five does the entry get its events: recorded, check_passed, reviewed. `rebuild`
turns those into status `verified`. A refusal adds no events, except two that are counted:
`missed_lookup` (step 3) and, when the reviewer refutes the entry, recorded + refuted (step 5, M4).

The entry (entry.json) holds: error (raw) or template, symptom (default: the scrubbed error), cause,
fix, failed_approaches [{approach, why_failed}], check_cmd, control_bad, control_good (commits in the
repo), footprint (paths, or {path}), author_model, reviewer, verdict ("upheld" or "refuted"), and
optionally id, source, ambiguous, lookup ("not_recorded", "candidate" or "lead": what the writer's
own `mem lookup` of the error returned before writing).
"""
from __future__ import annotations

import hashlib
import json
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

import mask
import store

REDACTED = "[REDACTED]"

_KEY = r"(?:pass(?:word|wd)?|pwd|secret|token|api[_-]?key|access[_-]?key|private[_-]?key|salt|dsn|auth(?:orization)?|credentials?)"
SECRET_PATTERNS = [
    re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----.*?(?:-----END [A-Z ]*PRIVATE KEY-----|\Z)", re.S),
    re.compile(r"\bAKIA[0-9A-Z]{16}\b"),
    re.compile(r"\bsk-[A-Za-z0-9_\-]{20,}"),
    re.compile(r"\bgh[pousr]_[A-Za-z0-9]{30,}"),
    re.compile(r"\bxox[abprs]-[A-Za-z0-9\-]{10,}"),
    re.compile(r"\bAIza[0-9A-Za-z_\-]{35}\b"),
    re.compile(r"\beyJ[A-Za-z0-9_\-]{8,}\.eyJ[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}"),
    re.compile(r"(?i)\bbearer\s+[A-Za-z0-9._~+/\-]{16,}=*"),
]
# scheme://user:password@host  -> keep the user and the host
_URL_CRED = re.compile(r"(\b[a-z][a-z0-9+.\-]*://[^\s:/@]+:)[^\s/@]+(@)", re.I)
# password=hunter2, "api_key": "abc", TOKEN: abc  -> keep the key, replace the value
_ASSIGN = re.compile(
    r"""(?i)(\b[\w\-]*%s[\w\-]*["']?\s*[:=]\s*)(["']?)(?!\[REDACTED\])([^\s"',;&)]{4,})(\2)""" % _KEY
)


class Refused(Exception):
    def __init__(self, step, reason):
        super().__init__(reason)
        self.step, self.reason = step, reason


def scrub(text):
    """Replace secrets in `text`. Returns (clean text, number of replacements)."""
    n = 0

    def sub(rx, repl, s):
        nonlocal n
        s, k = rx.subn(repl, s)
        n += k
        return s

    for rx in SECRET_PATTERNS:
        text = sub(rx, REDACTED, text)
    text = sub(_URL_CRED, lambda m: m.group(1) + REDACTED + m.group(2), text)
    text = sub(_ASSIGN, lambda m: m.group(1) + m.group(2) + REDACTED + m.group(4), text)
    return text, n


def scrub_value(v):
    """Scrub every string inside a JSON value. Returns (clean value, replacements)."""
    if isinstance(v, str):
        return scrub(v)
    if isinstance(v, list):
        out, n = [], 0
        for x in v:
            y, k = scrub_value(x)
            out.append(y)
            n += k
        return out, n
    if isinstance(v, dict):
        out, n = {}, 0
        for key, x in v.items():
            y, k = scrub_value(x)
            out[key] = y
            n += k
        return out, n
    return v, 0


def _norm(s):
    return " ".join((s or "").lower().split())


def _paths(footprint):
    return [f if isinstance(f, str) else f.get("path") for f in footprint or []]


def _tree_at(repo, commit, dest):
    """Check out `commit` of `repo` into `dest` without touching the repo (git archive | tar)."""
    arch = subprocess.run(["git", "-C", str(repo), "archive", "--format=tar", commit], capture_output=True)
    if arch.returncode != 0:
        raise Refused("control_pair", "cannot read commit %r in %s: %s" % (commit, repo, arch.stderr.decode().strip()))
    tar = subprocess.run(["tar", "-x", "-C", str(dest)], input=arch.stdout, capture_output=True)
    if tar.returncode != 0:
        raise Refused("control_pair", "cannot unpack commit %r: %s" % (commit, tar.stderr.decode().strip()))


def run_check(cmd, tree, timeout):
    """Run a check in `tree`. Returns its exit code (None if it timed out). 0 quiet, 1 fires."""
    try:
        r = subprocess.run(cmd, shell=True, cwd=str(tree), capture_output=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return None
    return r.returncode


def control_pair(repo, entry, timeout=300):
    """Step 4. Returns (footprint with sha256 taken at control_good, {bad: code, good: code})."""
    if not repo:
        raise Refused("control_pair", "no repository to run the control pair in (pass --repo)")
    codes, footprint = {}, []
    for which in ("control_bad", "control_good"):
        tmp = Path(tempfile.mkdtemp(prefix="mem-control-"))
        try:
            _tree_at(repo, entry[which], tmp)
            codes[which] = run_check(entry["check_cmd"], tmp, timeout)
            if which == "control_good":
                for p in _paths(entry["footprint"]):
                    f = (tmp / p).resolve()
                    if tmp.resolve() not in f.parents or not f.is_file():
                        raise Refused("control_pair", "footprint file %r is not in commit %s" % (p, entry[which]))
                    footprint.append({"path": p, "sha256": hashlib.sha256(f.read_bytes()).hexdigest()})
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
    if codes["control_bad"] == 1 and codes["control_good"] == 0:
        return footprint, {"bad": codes["control_bad"], "good": codes["control_good"]}
    if codes["control_bad"] is None or codes["control_good"] is None:
        why = "the check timed out"
    elif codes["control_bad"] == 0:
        why = "the check stayed quiet on the bad commit (exit 0)"
    elif codes["control_bad"] != 1:
        why = "the check broke on the bad commit (exit %s, not 1)" % codes["control_bad"]
    else:
        why = "the check fired on the good commit (exit %s)" % codes["control_good"]
    raise Refused("control_pair", why)


REQUIRED = ("cause", "fix", "check_cmd", "control_bad", "control_good", "footprint", "author_model")


def _validate(entry):
    missing = [k for k in REQUIRED if not entry.get(k)]
    if not (entry.get("error") or entry.get("template")):
        missing.append("error or template")
    if missing:
        raise Refused("invalid", "entry.json lacks: %s" % ", ".join(missing))
    if not isinstance(entry["footprint"], list) or not all(_paths(entry["footprint"])):
        raise Refused("invalid", "footprint must be a list of paths")
    if not isinstance(entry.get("failed_approaches", []), list):
        raise Refused("invalid", "failed_approaches must be a list")


def add_entry(con, entry, repo=None, timeout=300):
    """Run the gate on `entry` (a dict). Returns a result dict; it never raises for a refusal.

    {"stored": True, "id", "status", "scrubbed": n}  or  {"stored": False, "step", "reason", "scrubbed": n}
    """
    scrubbed = 0
    try:
        _validate(entry)
        # 1. scrub
        entry, scrubbed = scrub_value(entry)
        template = entry.get("template") or mask.template_of(entry["error"])
        thash = mask.template_hash(template)
        eid = entry.get("id") or "e-" + hashlib.sha256((thash + "|" + _norm(entry["cause"])).encode()).hexdigest()[:10]
        live = [r for r in con.execute("SELECT * FROM entries WHERE status != 'retired'")]
        if con.execute("SELECT 1 FROM events WHERE entry_id = ? AND kind = 'recorded'", (eid,)).fetchone():
            raise Refused("duplicate", "id %s is already recorded" % eid)
        # 2. duplicate
        for r in live:
            if r["template_hash"] == thash and _norm(r["cause"]) == _norm(entry["cause"]):
                raise Refused("duplicate", "same template and cause as %s" % r["id"])
        # 3. already stored but not found
        if entry.get("lookup") == "not_recorded":
            mine = sorted(_paths(entry["footprint"]))
            for r in live:
                if (
                    r["template_hash"] == thash
                    and r["check_cmd"] == entry["check_cmd"]
                    and sorted(_paths(json.loads(r["footprint"]))) == mine
                ):
                    with con:
                        store.append_event(con, r["id"], "missed_lookup", entry["author_model"], {"new_entry": eid})
                    raise Refused("stored_not_found", "%s already stores this problem; the lookup missed it" % r["id"])
        # 4. control pair
        footprint, codes = control_pair(repo, entry, timeout)
        # 5. review
        reviewer, verdict = entry.get("reviewer"), entry.get("verdict")
        body = {
            "symptom": entry.get("symptom") or entry.get("error") or template,
            "template": template,
            "template_hash": thash,
            "ambiguous": bool(entry.get("ambiguous", False)),
            "cause": entry["cause"],
            "fix": entry["fix"],
            "failed_approaches": entry.get("failed_approaches", []),
            "check_cmd": entry["check_cmd"],
            "control_bad": entry["control_bad"],
            "control_good": entry["control_good"],
            "footprint": footprint,
            "author_model": entry["author_model"],
            "source": entry.get("source", "planted"),
        }
        if verdict == "refuted" and reviewer and reviewer != entry["author_model"]:
            with con:
                store.append_event(con, eid, "recorded", entry["author_model"], body)
                store.append_event(con, eid, "refuted", reviewer, {"reviewer": reviewer, "notes": entry.get("review_notes", "")})
            store.rebuild(con)
            raise Refused("review", "the reviewer %s refuted it" % reviewer)
        if not reviewer:
            raise Refused("review", "no reviewer")
        if reviewer == entry["author_model"]:
            raise Refused("review", "the reviewer is the author (%s)" % reviewer)
        if verdict != "upheld":
            raise Refused("review", "verdict is %r, not 'upheld'" % verdict)
        with con:
            store.append_event(con, eid, "recorded", entry["author_model"], body)
            store.append_event(con, eid, "check_passed", "mem", codes)
            store.append_event(con, eid, "reviewed", reviewer, {"reviewer": reviewer, "verdict": "upheld", "notes": entry.get("review_notes", "")})
        store.rebuild(con)
        status = con.execute("SELECT status FROM entries WHERE id = ?", (eid,)).fetchone()[0]
        return {"stored": True, "id": eid, "status": status, "scrubbed": scrubbed}
    except Refused as e:
        return {"stored": False, "step": e.step, "reason": e.reason, "scrubbed": scrubbed}
