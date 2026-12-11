"""The write gate (PLAN.md §3.4): `mem add entry.json`.

Five steps, in order. An entry that fails one is refused and nothing of it is stored (a refusal at step 3
adds one `missed_lookup` event to the entry that should have been found). Only after all five are the
events `recorded`, `check_passed` and `reviewed` written, in one transaction, and the entry is `verified`.

    1. scrub secrets          2. refuse a duplicate        3. refuse an already stored cause
    4. control pair           5. a reviewer who is not the author tries to refute it

Steps 4 and 5 need the outside world, so they are passed in: the repository holding the control commits,
and a reviewer (a function, or a command that reads the entry as JSON on stdin and prints
{"reviewer": "<model>", "verdict": "upheld" | "refuted", "reason": "..."}).
"""
from __future__ import annotations

import hashlib
import io
import json
import re
import subprocess
import tarfile
import tempfile
from pathlib import Path

import store

REQUIRED = ("symptom", "template", "cause", "fix", "author_model")
OPTIONAL = ("id", "check_cmd", "control_bad", "control_good", "footprint", "failed_approaches",
            "ambiguous", "source")
STEPS = {1: "scrub", 2: "duplicate", 3: "already_stored", 4: "control_pair", 5: "review"}
REDACTED = "[REDACTED]"

# --- step 1: secrets --------------------------------------------------------------------------------

_PATTERNS = (
    ("private_key", re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----.*?(?:-----END [A-Z ]*PRIVATE KEY-----|\Z)",
                               re.S)),
    ("aws_key", re.compile(r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b")),
    ("api_key", re.compile(r"\bsk-(?:ant-)?[A-Za-z0-9_-]{20,}")),
    ("github_token", re.compile(r"\b(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,})")),
    ("slack_token", re.compile(r"\bxox[abprs]-[A-Za-z0-9-]{10,}")),
    ("google_key", re.compile(r"\bAIza[0-9A-Za-z_-]{35}\b")),
    ("jwt", re.compile(r"\beyJ[A-Za-z0-9_-]{8,}\.eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{4,}")),
    ("bearer", re.compile(r"(?i)(\bbearer\s+)[A-Za-z0-9._~+/=-]{16,}")),
)
# scheme://user:password@host: keep the rest, drop the password
_URL_PASSWORD = re.compile(r"(\b[a-zA-Z][a-zA-Z0-9+.-]*://[^\s:/@]+:)([^\s@/]+)(@)")
# password=..., "api_key": "...", SECRET_TOKEN: ...
_ASSIGNED = re.compile(
    r"(?i)(\b[A-Za-z0-9_.-]*(?:password|passwd|pwd|secret|token|api[_-]?key|apikey|credential)"
    r"[A-Za-z0-9_.-]*[\"']?\s*[:=]\s*[\"']?)([^\s\"',;&)]{6,})")


def scrub_text(text: str, found: dict) -> str:
    def note(kind):
        found[kind] = found.get(kind, 0) + 1

    for kind, rx in _PATTERNS:
        if kind == "bearer":
            text = rx.sub(lambda m: (note(kind), m.group(1) + REDACTED)[1], text)
        else:
            text = rx.sub(lambda m: (note(kind), REDACTED)[1], text)
    text = _URL_PASSWORD.sub(lambda m: (note("url_password"), m.group(1) + REDACTED + m.group(3))[1], text)

    def assigned(m):
        value = m.group(2)
        if value == REDACTED or not (any(c.isdigit() for c in value) or len(value) >= 12):
            return m.group(0)                      # "token: expired" is prose, not a secret
        note("assigned_secret")
        return m.group(1) + REDACTED
    return _ASSIGNED.sub(assigned, text)


def scrub(value, found: dict):
    """Scrubs every string in a JSON-like value; counts what it removed by kind in `found`."""
    if isinstance(value, str):
        return scrub_text(value, found)
    if isinstance(value, list):
        return [scrub(v, found) for v in value]
    if isinstance(value, dict):
        return {k: scrub(v, found) for k, v in value.items()}
    return value


# --- steps 2 and 3: duplicates ----------------------------------------------------------------------

def norm(text: str) -> str:
    return " ".join((text or "").lower().split())


def stored(con) -> dict:
    """The entries as the events say they are (not the `entries` table, which may be out of date)."""
    return {k: v for k, v in store.fold(store.events(con)).items() if v["status"] != "retired"}


def find_same_cause(con, entry: dict):
    """Step 3's default finder: a stored entry with this entry's cause but another template, which
    a lookup by template would not have found. Returns its id, or None."""
    want = norm(entry["cause"])
    for eid, row in sorted(stored(con).items()):
        if norm(row["cause"]) == want and row["template"] != entry["template"]:
            return eid
    return None


# --- step 4: the control pair -----------------------------------------------------------------------

def export(repo, rev: str, dest: Path) -> None:
    done = subprocess.run(["git", "-C", str(repo), "archive", "--format=tar", rev],
                          capture_output=True)
    if done.returncode:
        raise store.StoreError("git archive %s failed: %s" % (rev, done.stderr.decode(errors="replace").strip()))
    with tarfile.open(fileobj=io.BytesIO(done.stdout)) as tar:
        try:
            tar.extractall(dest, filter="data")
        except TypeError:                          # Python before 3.12 has no extraction filters
            tar.extractall(dest)


def run_check(cmd: str, cwd: Path, timeout: int) -> int:
    """Exit code of the check: 1 means it fires, 0 means it stays quiet. Anything else is a broken check."""
    try:
        return subprocess.run(cmd, shell=True, cwd=str(cwd), capture_output=True, timeout=timeout).returncode
    except subprocess.TimeoutExpired:
        return 124


def control_pair(entry: dict, repo, timeout: int = 600):
    """Returns (ok, reason, footprint). The check must fire on control_bad and stay quiet on control_good.
    A footprint path without a hash is hashed from control_good's tree."""
    for field in ("check_cmd", "control_bad", "control_good"):
        if not entry.get(field):
            return False, "no %s: an entry without a control pair can't be checked" % field, None
    if repo is None:
        return False, "no repository given for the control commits (--repo)", None
    with tempfile.TemporaryDirectory(prefix="mem-bad-") as bad, tempfile.TemporaryDirectory(prefix="mem-good-") as good:
        try:
            export(repo, entry["control_bad"], Path(bad))
            export(repo, entry["control_good"], Path(good))
        except store.StoreError as e:
            return False, str(e), None
        got_bad = run_check(entry["check_cmd"], Path(bad), timeout)
        got_good = run_check(entry["check_cmd"], Path(good), timeout)
        if got_bad != 1 or got_good != 0:
            return False, ("the check must exit 1 on control_bad and 0 on control_good; "
                           "it exited %d and %d" % (got_bad, got_good)), None
        footprint = []
        for item in entry.get("footprint") or []:
            item = {"path": item} if isinstance(item, str) else dict(item)
            path = Path(item.get("path", ""))
            if not item.get("path") or path.is_absolute() or ".." in path.parts:
                return False, "footprint path %r must be relative to the repository" % item.get("path"), None
            if not item.get("sha256"):
                target = Path(good) / path
                if not target.is_file():
                    return False, "footprint file %s is not in control_good" % path, None
                item["sha256"] = hashlib.sha256(target.read_bytes()).hexdigest()
            footprint.append(item)
    return True, "", footprint


# --- step 5: the reviewer ---------------------------------------------------------------------------

def command_reviewer(cmd: str, timeout: int = 900):
    def review(entry: dict) -> dict:
        done = subprocess.run(cmd, shell=True, input=json.dumps(entry), capture_output=True, text=True,
                              timeout=timeout)
        if done.returncode:
            raise store.StoreError("the reviewer command failed: " + done.stderr.strip()[-300:])
        try:
            return json.loads(done.stdout)
        except ValueError:
            raise store.StoreError("the reviewer command did not print JSON")
    return review


# --- the gate ---------------------------------------------------------------------------------------

def refuse(step: int, reason: str, **more) -> dict:
    out = {"ok": False, "refused_at": step, "step": STEPS[step], "reason": reason}
    out.update(more)
    return out


def validate(entry) -> str:
    if not isinstance(entry, dict):
        return "entry.json must hold one JSON object"
    missing = [f for f in REQUIRED if not isinstance(entry.get(f), str) or not entry[f].strip()]
    if missing:
        return "missing or empty: " + ", ".join(missing)
    extra = sorted(set(entry) - set(REQUIRED) - set(OPTIONAL))
    if extra:
        return "unknown fields: " + ", ".join(extra)
    fa = entry.get("failed_approaches", [])
    if not isinstance(fa, list) or not all(isinstance(x, dict) and x.get("approach") and x.get("why_failed")
                                           for x in fa):
        return "failed_approaches must be a list of {approach, why_failed}"
    return ""


def add(con, entry, repo=None, reviewer=None, actor="mem", timeout: int = 600, finder=None) -> dict:
    """Runs the write gate. Returns {"ok": True, "id", "status": "verified", ...} or a refusal
    {"ok": False, "refused_at": n, "step": name, "reason"}."""
    problem = validate(entry)
    if problem:
        return {"ok": False, "refused_at": 0, "step": "format", "reason": problem}
    # 1. scrub
    found: dict = {}
    entry = scrub(entry, found)
    entry.setdefault("failed_approaches", [])
    eid = entry.get("id") or "e-" + hashlib.sha256(
        (entry["template"] + "\n" + norm(entry["cause"])).encode()).hexdigest()[:10]
    if not entry.get("id"):                        # a retired entry's id is never reused
        taken = {r["entry_id"] for r in store.events(con) if r["kind"] == "recorded"}
        base, n = eid, 1
        while eid in taken:
            n += 1
            eid = "%s-%d" % (base, n)
    entry["id"] = eid
    # 2. duplicate: same template and same cause
    current = stored(con)
    for oid, row in sorted(current.items()):
        if oid == eid or (row["template_hash"] == store.template_hash(entry["template"])
                          and norm(row["cause"]) == norm(entry["cause"])):
            return refuse(2, "duplicate of %s" % oid, duplicate_of=oid, scrubbed=found)
    # 3. already stored, but a lookup by this template would not have found it
    hit = (finder or find_same_cause)(con, entry)
    if hit:
        store.append(con, hit, "missed_lookup", actor, {"template": entry["template"], "symptom": entry["symptom"]})
        return refuse(3, "this cause is already stored as %s, under another template" % hit,
                      missed_lookup=hit, scrubbed=found)
    # 4. control pair
    ok, reason, footprint = control_pair(entry, repo, timeout)
    if not ok:
        return refuse(4, reason, scrubbed=found)
    entry["footprint"] = footprint
    # 5. a reviewer who is not the author
    if reviewer is None:
        return refuse(5, "no reviewer is configured (--reviewer-cmd or MEM_REVIEWER_CMD)", scrubbed=found)
    verdict = reviewer({k: v for k, v in entry.items()})
    who = (verdict or {}).get("reviewer")
    if not who:
        return refuse(5, "the reviewer did not name itself", scrubbed=found)
    if norm(who) == norm(entry["author_model"]):
        return refuse(5, "the reviewer %s is the author" % who, scrubbed=found)
    if verdict.get("verdict") != "upheld":
        return refuse(5, "refuted by %s: %s" % (who, verdict.get("reason", "")), refuted=True, scrubbed=found)
    # all five passed: write the three events together
    body = {k: entry.get(k) for k in store.TEXT_FIELDS + store.JSON_FIELDS}
    body["ambiguous"] = bool(entry.get("ambiguous"))
    body["source"] = entry.get("source", "session")
    body["scrubbed"] = found
    con.execute("BEGIN IMMEDIATE")
    try:
        store.append(con, eid, "recorded", actor, body)
        store.append(con, eid, "check_passed", actor, {"control_bad": entry["control_bad"],
                                                         "control_good": entry["control_good"]})
        store.append(con, eid, "reviewed", who, {"reviewer": who, "verdict": "upheld",
                                                  "reason": verdict.get("reason", "")})
        con.execute("COMMIT")
    except BaseException:
        con.execute("ROLLBACK")
        raise
    store.rebuild(con)
    return {"ok": True, "id": eid, "status": "verified", "reviewer": who, "scrubbed": found}
