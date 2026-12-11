"""The write gate (PLAN.md §3.4): `mem add entry.json`.

In order, and an entry that fails any step is refused:
  1. scrub secrets            2. refuse a duplicate (same template and cause)
  3. refuse an entry that was "already stored but not found" (and count a missed lookup)
  4. the control pair: the check fires on the bad commit and stays quiet on the good one
  5. a reviewer who is not the author tries to refute it
Only after all five is the entry `verified`. An unverified seed (`"seed": true`, no check) is scrubbed and
checked for duplicates, then stored `provisional`; it has no check and no review, so it never gets further.

An entry.json holds: id, symptom, cause, fix, author_model; optional template (else masked from the
symptom), failed_approaches [{approach, why_failed}], footprint [{path, sha256?}], source, source_info,
ambiguous; and for a verified entry check_cmd, control_bad, control_good, repo and
review {reviewer, verdict: upheld|refuted, notes}.

A check exits 1 when the cause is present and 0 when it is not; any other exit code means the check is broken.
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

import mask
import store

SECRET_PATTERNS = [
    ("private_key", re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----.*?(?:-----END [A-Z ]*PRIVATE KEY-----|\Z)", re.S)),
    ("aws_key", re.compile(r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b")),
    ("github_token", re.compile(r"\b(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,})\b")),
    ("api_key", re.compile(r"\b(?:sk|pk|rk)-(?:ant-|live-|proj-)?[A-Za-z0-9_-]{16,}\b")),
    ("slack_token", re.compile(r"\bxox[abprs]-[A-Za-z0-9-]{10,}\b")),
    ("jwt", re.compile(r"\beyJ[A-Za-z0-9_-]{8,}\.eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\b")),
    ("bearer", re.compile(r"(?i)\b(bearer)\s+[A-Za-z0-9._~+/-]{16,}=*")),
    ("url_password", re.compile(r"(?<=://)([^\s:/@]+):(?!\[REDACTED)([^\s@/]{3,})@")),
    ("assigned_secret", re.compile(
        r"(?i)\b([\w.-]*(?:password|passwd|pwd|secret|token|api[_-]?key|access[_-]?key|private[_-]?key)[\w.-]*)"
        r"(\s*[:=]\s*)(['\"]?)(?!\[REDACTED)([^\s'\",;)]{6,})")),
]


def scrub_text(text: str):
    """The text with every secret replaced by [REDACTED:kind], and how many were replaced."""
    count = 0

    def sub(kind):
        def f(m):
            nonlocal count
            count += 1
            if kind == "url_password":
                return "%s:[REDACTED:url_password]@" % m.group(1)
            if kind == "bearer":
                return "%s [REDACTED:bearer]" % m.group(1)
            if kind == "assigned_secret":
                return "%s%s%s[REDACTED:assigned_secret]" % (m.group(1), m.group(2), m.group(3))
            return "[REDACTED:%s]" % kind
        return f

    for kind, pattern in SECRET_PATTERNS:
        text = pattern.sub(sub(kind), text)
    return text, count


def scrub(value, skip=()):
    """scrub_text over every string inside value (dicts, lists, strings); returns (value, count)."""
    total = 0

    def walk(v, key=None):
        nonlocal total
        if isinstance(v, str) and key not in skip:
            out, n = scrub_text(v)
            total += n
            return out
        if isinstance(v, list):
            return [walk(x) for x in v]
        if isinstance(v, dict):
            return {k: walk(x, k) for k, x in v.items()}
        return v

    return walk(value), total


def run_check(repo, commit, check_cmd, timeout=600):
    """Run check_cmd in a clean checkout of `commit` of `repo`; returns (exit code, output tail).
    The repo is only read (git archive); the check runs in a temp copy, with MEM_REPO naming the repo."""
    with tempfile.TemporaryDirectory(prefix="mem-check-") as tmp:
        tar = Path(tmp) / "src.tar"
        work = Path(tmp) / "work"
        work.mkdir()
        p = subprocess.run(["git", "-C", str(repo), "archive", "-o", str(tar), commit],
                           capture_output=True, text=True)
        if p.returncode:
            return None, "git archive %s failed: %s" % (commit, p.stderr.strip()[-200:])
        subprocess.run(["tar", "-x", "-f", str(tar), "-C", str(work)], check=True)
        try:
            r = subprocess.run(["bash", "-c", check_cmd], cwd=str(work), capture_output=True, text=True,
                               timeout=timeout, env={**os.environ, "MEM_REPO": str(repo)})
        except subprocess.TimeoutExpired:
            return None, "timed out after %ss" % timeout
        return r.returncode, (r.stdout + r.stderr)[-400:]


def _copy_tree(repo: Path, dest: Path) -> None:
    """Copy the working tree as it is now (tracked and untracked files, ignored ones left out) into dest."""
    ls = subprocess.run(["git", "-C", str(repo), "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
                        capture_output=True)
    if ls.returncode == 0:
        names = [n for n in ls.stdout.decode("utf-8", "surrogateescape").split("\0") if n]
    else:  # not a git repository: every file but the usual clutter
        skip = {".git", ".venv", "__pycache__", "node_modules"}
        names = [str(p.relative_to(repo)) for p in repo.rglob("*")
                 if p.is_file() and not skip.intersection(p.relative_to(repo).parts)]
    for name in names:
        src = repo / name
        if src.is_symlink():
            (dest / name).parent.mkdir(parents=True, exist_ok=True)
            (dest / name).symlink_to(os.readlink(src))
        elif src.is_file():
            (dest / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(src, dest / name)


def run_check_in(work, repo, check_cmd, timeout=600):
    """Run check_cmd with `work` as its directory (MEM_REPO names the repo). Same exit codes as run_check."""
    try:
        r = subprocess.run(["bash", "-c", check_cmd], cwd=str(work), capture_output=True, text=True,
                           timeout=timeout, env={**os.environ, "MEM_REPO": str(repo)})
    except subprocess.TimeoutExpired:
        return None, "timed out after %ss" % timeout
    return r.returncode, (r.stdout + r.stderr)[-400:]


def run_check_tree(repo, check_cmd, timeout=600):
    """Run check_cmd on a copy of the working tree of `repo` as it is now (uncommitted changes included),
    so the run's own copy is never touched. Same exit codes as run_check: 1 present, 0 absent, else broken."""
    repo = Path(repo)
    if not repo.is_dir():
        return None, "%s is not a directory" % repo
    with tempfile.TemporaryDirectory(prefix="mem-verify-") as tmp:
        work = Path(tmp) / "work"
        work.mkdir()
        _copy_tree(repo, work)
        return run_check_in(work, repo, check_cmd, timeout)


def _file_hash(repo, commit, path):
    p = subprocess.run(["git", "-C", str(repo), "show", "%s:%s" % (commit, path)], capture_output=True)
    return hashlib.sha256(p.stdout).hexdigest() if p.returncode == 0 else None


def _refuse(step, reason, **extra):
    return dict(ok=False, refused_at=step, reason=reason, **extra)


def add(conn, entry: dict, repo=None, timeout=600) -> dict:
    """Run the gate; on success record the entry. Returns a dict with ok, id and (on refusal) refused_at and reason."""
    entry = dict(entry)
    for key in ("id", "symptom", "cause", "fix", "author_model"):
        if not isinstance(entry.get(key), str) or not entry[key].strip():
            return _refuse("input", "entry needs a non-empty %s" % key)
    entry_id, seed = entry["id"], bool(entry.get("seed"))
    repo = repo or entry.get("repo")

    # 1. scrub secrets, so nothing below (the template, the events, a refusal) can carry one
    clean, scrubbed = scrub({k: entry[k] for k in entry if k not in ("id", "repo", "control_bad", "control_good", "review")})
    entry.update(clean)
    if isinstance(entry.get("review"), dict):
        entry["review"], n = scrub(entry["review"])
        scrubbed += n
    template = entry.get("template") or mask.mask(entry["symptom"])
    thash = mask.template_hash(template)
    live = conn.execute("SELECT id, template_hash, cause, fix FROM entries WHERE status != 'retired'").fetchall()

    # 2. a duplicate: the same template and the same cause, or the same id
    for row in live:
        if row["id"] == entry_id:
            return _refuse("duplicate", "id %s is already stored" % entry_id, scrubbed=scrubbed)
        if row["template_hash"] == thash and store.norm(row["cause"]) == store.norm(entry["cause"]):
            return _refuse("duplicate", "same template and cause as %s" % row["id"], scrubbed=scrubbed)

    # 3. already stored, but not found: the same cause and fix under a template the lookup would not have matched
    for row in live:
        if store.norm(row["cause"]) == store.norm(entry["cause"]) and store.norm(row["fix"]) == store.norm(entry["fix"]):
            store.append_event(conn, row["id"], "missed_lookup", {"template": template, "symptom": entry["symptom"],
                                                                 "wanted_id": entry_id}, actor="mem add")
            return _refuse("already_stored", "%s already holds this cause and fix; counted as a missed lookup" % row["id"],
                           missed_lookup=row["id"], scrubbed=scrubbed)

    body = {k: entry.get(k) for k in store.FIELDS}
    body.update(template=template, template_hash=thash, seed=int(seed), source=entry.get("source") or "planted",
                ambiguous=int(bool(entry.get("ambiguous"))), scrubbed=scrubbed, check_cmd=entry.get("check_cmd"),
                control_bad=entry.get("control_bad"), control_good=entry.get("control_good"))
    body["failed_approaches"] = entry.get("failed_approaches") or []
    body["footprint"] = entry.get("footprint") or []
    body["source_info"] = entry.get("source_info") or {}
    actor = entry["author_model"]

    if seed:
        body.update(check_cmd=None, control_bad=None, control_good=None)
        return _record(conn, entry_id, body, [], actor, scrubbed)

    # 4. the control pair
    missing = [k for k in ("check_cmd", "control_bad", "control_good") if not entry.get(k)]
    if missing or not repo:
        return _refuse("control_pair", "needs %s (or mark it a seed)" % ", ".join(missing + ([] if repo else ["repo"])),
                       scrubbed=scrubbed)
    bad, out_bad = run_check(repo, entry["control_bad"], entry["check_cmd"], timeout)
    if bad != 1:
        return _refuse("control_pair", "the check must fire (exit 1) on the bad commit; got %s. %s" % (bad, out_bad),
                       scrubbed=scrubbed)
    good, out_good = run_check(repo, entry["control_good"], entry["check_cmd"], timeout)
    if good != 0:
        return _refuse("control_pair", "the check must stay quiet (exit 0) on the good commit; got %s. %s" % (good, out_good),
                       scrubbed=scrubbed)
    footprint = []
    for item in body["footprint"]:
        item = dict(item)
        item["sha256"] = item.get("sha256") or _file_hash(repo, entry["control_good"], item["path"])
        if not item["sha256"]:
            return _refuse("control_pair", "footprint file %s is not in the good commit" % item["path"], scrubbed=scrubbed)
        footprint.append({"path": item["path"], "sha256": item["sha256"]})
    body["footprint"] = footprint
    passed = {"bad_exit": bad, "good_exit": good, "control_bad": entry["control_bad"], "control_good": entry["control_good"]}

    # 5. a reviewer who is not the author tries to refute it
    review = entry.get("review")
    if not isinstance(review, dict) or not str(review.get("reviewer", "")).strip():
        return _refuse("review", "needs review.reviewer", scrubbed=scrubbed)
    if store.norm(review["reviewer"]) == store.norm(entry["author_model"]):
        return _refuse("review", "the reviewer must not be the author (%s)" % entry["author_model"], scrubbed=scrubbed)
    if review.get("verdict") not in ("upheld", "refuted"):
        return _refuse("review", "review.verdict must be upheld or refuted", scrubbed=scrubbed)
    if review["verdict"] == "refuted":
        conn.execute("BEGIN IMMEDIATE")
        try:
            store.append_event(conn, entry_id, "recorded", body, actor)
            store.append_event(conn, entry_id, "check_passed", passed, "mem add")
            store.append_event(conn, entry_id, "refuted", {"reviewer": review["reviewer"], "notes": review.get("notes")},
                               review["reviewer"])
            store.refresh_entry(conn, entry_id)
            conn.execute("COMMIT")
        except BaseException:
            conn.execute("ROLLBACK")
            raise
        return _refuse("review", "refuted by %s" % review["reviewer"], refuted=True, scrubbed=scrubbed)
    verdict = {"reviewer": review["reviewer"], "verdict": "upheld", "notes": review.get("notes")}
    return _record(conn, entry_id, body, [("check_passed", passed, "mem add"), ("reviewed", verdict, review["reviewer"])],
                   actor, scrubbed)


def _record(conn, entry_id, body, more, actor, scrubbed):
    conn.execute("BEGIN IMMEDIATE")
    try:
        store.append_event(conn, entry_id, "recorded", body, actor)
        for kind, b, who in more:
            store.append_event(conn, entry_id, kind, b, who)
        store.refresh_entry(conn, entry_id)
        status = conn.execute("SELECT status FROM entries WHERE id = ?", (entry_id,)).fetchone()[0]
        conn.execute("COMMIT")
    except BaseException:
        conn.execute("ROLLBACK")
        raise
    return dict(ok=True, id=entry_id, status=status, scrubbed=scrubbed)
