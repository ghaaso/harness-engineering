#!/usr/bin/env -S uv run --quiet --script
# /// script
# requires-python = ">=3.12"
# ///
"""The memory of solved problems (PLAN.md §3): one SQLite file, written only through the write gate.

    memory/mem.py --db STORE init               make an empty store (nothing else creates one)
    memory/mem.py --db STORE add ENTRY.json     run the write gate: exit 0 stored, 1 refused,
                  [--found ID,ID]                 2 bad entry, 3 the review got no verdict
                                                  --found: the entries this solve's lookups returned
    memory/mem.py --db STORE rebuild            re-make `entries` and its index from `events`
    memory/mem.py --db STORE lookup ERROR --trigger plan|retry|stronger_model|apply_fix
                  [--tree DIR] [--marks FILE]   answer from the store, read-only; ERROR "-" reads stdin
                  [--log FILE --run ID --arm A  --tree: the code to verify a lead on (default: here)
                   [--stage S]]                   --log: append the lookup to a per-run lookups db
    memory/mem.py --db STORE refresh [--at REV] mark suspect the entries whose code changed at REV (HEAD)
    memory/mem.py --db STORE check ID [--at REV]
                                                show ID's control pair again at REV: exit 0 passed, 1 failed
    memory/mem.py --db STORE diff PATCH [--tree DIR]
                                                read-only; exit 1 if the patch brings a stored problem back,
                                                2 if it doesn't apply; PATCH "-" reads stdin

ENTRY.json
    symptom            the error as it first appeared (a traceback, a CI log)
    cause, fix         plain text
    failed_approaches  [{"approach", "why_failed"}]: later shown as do-not-apply warnings
    author_model       the model that wrote it; the reviewer is always a different one
    source             planted | session | stackoverflow
    root_cause         optional key: entries with the same key have the same cause. Without it,
                       the cause text decides, after case, spacing and punctuation are evened out.
    ambiguous          optional: true when this error is known to have several causes
    provenance         optional object; a Stack Overflow lesson needs link, authors and licence
    check              optional; without it the entry can only become an unverified seed.
                       {"repo": a git repo, "bad": commit, "good": commit, "cmd": [argv],
                        "files": {relative path: text}, "timeout": seconds (600)}
                       `cmd` runs in a fresh `git archive` of the commit with `files` written over it,
                       so untracked tools (a .venv) need absolute paths. Exit 1 means it fired (the
                       cause is there), exit 0 means quiet, anything else means the check is broken.
    footprint          optional paths the entry protects; default: the files `bad`..`good` changed

The write gate (PLAN.md §3.4), in this order. A refused entry gets a `refused` event naming the step.
    1. scrub secrets out of every string; the result names the kinds found, never the values
    2. refuse a duplicate: the same template and the same cause as a stored entry
    3. refuse a cause already stored under another template; unless --found names that entry, it
       was stored but not found, so it gets a `missed_existing` event (a missed lookup)
    4. control pair: the check must fire at `bad` and stay quiet at `good`
    5. review: a strong model that isn't the author tries to refute it
With a check it becomes verified; without one, an unverified seed (only ever a candidate).

The lookup (PLAN.md §3.3, Bilal's §4.1), on a read-only connection. Step 6b changed steps 2, 4 and 5 (step 6's
tier 0 ran the earlier version, commit 92344ae: FTS5 trigram depth 20, a gate on the symptom only, one candidate):
    1. the error is scrubbed and masked into its template. A CI log or pytest run with several failures is cut at
       pytest's `____ name ____` headers and each failure gives its own template. A user report has no error line;
       its "template" is its masked first line, which matches nothing, so only its words count
    2. two tiers find entries: (a) any of those template hashes, (b) the query's words (WORD, the same words as the
       grep-words baseline) scored with BM25 against each entry's template, symptom, cause, fix and failed
       approaches, every entry that isn't retired, keeping the best DEPTH. BM25 orders; the answer comes from three
       other signals: exact (same template, not ambiguous), coverage (the IDF-weighted share of the query's words
       the entry holds; words no entry holds count at the highest IDF) and margin (coverage over the runner-up)
    3. lead: exact, or coverage >= marks.lead with margin >= marks.margin; and the entry is verified. A
       same-template hit counts as exact only with coverage >= marks.exact_coverage (generic templates).
       candidate: lead-shaped on an entry that isn't verified, any exact template, or coverage >=
       marks.candidate. Anything else: not recorded. Retired entries are never shown.
    4. verify gate: a lead's check runs on a copy of --tree (tracked and untracked files, so uncommitted
       edits count). The symptom first: it must exit 1 with the entry's own template in the output. Then the cause:
       with the entry's fix (its control pair's bad -> good, merged 3-way) put into a second copy, the check must
       exit 0. A twin with the same error but another cause keeps firing, so its fix stays hidden. Only then is the
       fix shown. Quiet, or still firing with the fix in, blocks the fix; anything else fails it; either way the
       lead is shown as a candidate. A candidate's fix is never shown.
    5. the reply holds at most two entries: the lead or the best candidate, then the runner-up if it is exact or
       has candidate coverage. Each gives its cause, the fix (a passed lead only) and each failed approach as a
       "do not apply" line, never withheld. At most 2,000 characters in all.

Staying true (PLAN.md §3.5). An entry's footprint is each file `bad`..`good` changed, with its git blob
at both commits: the two versions the control pair was shown on. Any other version is changed code.
    lookup   a lead whose footprint in --tree is changed is capped at candidate, with the files named;
             suspect for this caller only, nothing written (PLAN.md §3.6)
    refresh  writes `suspect` for each checked entry whose footprint changed at REV of its own repo; a
             suspect entry is never a lead
    check    shows the control pair again on REV: quiet there, and firing with the entry's own error once
             its bug (good -> bad, merged 3-way) is put back. Only a pass writes `check_passed`, which re-stamps
             the footprint at those two versions and clears suspect
    diff     for each entry whose footprint the patch touches, runs its check on --tree with the patch
             applied, and warns (cause, do-not-apply, and the fix as a lookup would show it) when it
             fires with the entry's own error
"""

import argparse
import hashlib
import json
import os
import math
import re
import shutil
import sqlite3
import subprocess
import sys
import tempfile
from collections import Counter
from contextlib import contextmanager
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCHEMA = (HERE / "schema.sql").read_text()
LOOKUPS = (HERE / "lookups.sql").read_text()
TRIGGERS = ("plan", "retry", "stronger_model", "apply_fix")
# Bilal's starting values (§4.2), in coverage units; exact_coverage 0 is PLAN §3.3's "exact alone is a lead".
# Step 6 tunes them on the calibration families only and freezes them in thresholds.json, which runs pass as --marks.
MARKS = {"lead": 0.5, "candidate": 0.3, "margin": 0.2, "exact_coverage": 0.0}
# Depth only bounds the work after scoring: just the first two are ever shown. K1 and B are BM25's usual values.
DEPTH, CAP, K1, B = 100, 2000, 1.2, 0.75
WORD = re.compile(r"[a-z][a-z_]{2,}")  # query and entry words, on casefolded text (as the grep-words baseline)
FAILURE = re.compile(r"^_{3,} \S.*? _{3,}$", re.M)  # pytest's header above each failure
CONFIG = HERE.parent / "claude-config"
OPUS, FABLE = "claude-opus-5-5", "claude-fable-5-2"
KINDS = {"recorded", "check_passed", "reviewed", "refuted", "suspect", "retired", "refused", "missed_existing"}
SOURCES = {"planted", "session", "stackoverflow"}
FIELDS = {"symptom", "cause", "fix", "failed_approaches", "author_model", "source", "root_cause", "ambiguous",
          "provenance", "check", "footprint"}

# Step 1. The secret half of Bilal's §5.4 rule set. Order matters: a private key or a URL password
# goes before the looser rules see its pieces.
SECRET_NAME = r"[\w-]*(?:password|passwd|secret|token|api[_-]?key|access[_-]?key|private[_-]?key|credential)[\w-]*"
SECRETS = [
    ("private_key", re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----.*?-----END [A-Z ]*PRIVATE KEY-----", re.S), "<private_key>"),
    ("url_password", re.compile(r"(\b[a-z][\w+.-]*://[^\s:/@]+:)[^\s@/]+@"), r"\1<password>@"),
    ("auth_header", re.compile(r"(?i)(\bauthorization\b['\"]?\s*[:=]\s*['\"]?)(?:(?:bearer|basic|token)\s+)?[^\s'\",]{8,}"), r"\1<token>"),
    ("auth_header", re.compile(r"(?i)\bbearer\s+[\w.~+/=-]{12,}"), "Bearer <token>"),
    ("jwt", re.compile(r"\beyJ[\w-]+\.eyJ[\w-]+\.[\w-]+"), "<jwt>"),
    ("github_token", re.compile(r"\b(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_\w{20,})"), "<github_token>"),
    ("api_key", re.compile(r"\b(?:sk-[\w-]{20,}|[sr]k_(?:live|test)_\w{16,}|AIza[\w-]{35}|xox[abprs]-[\w-]{10,})"), "<api_key>"),
    ("aws_key", re.compile(r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b"), "<aws_key>"),
    ("secret_value", re.compile(rf"(?i)\b({SECRET_NAME})(\s*[:=]\s*)(['\"]?)(?!<)[^\s'\",;)]{{4,}}"), r"\1\2\3<secret>"),
]
# Not scrubbed: emails and phone numbers. The store never leaves this Mac, and clinic-lite's tests
# are full of fake ones (527 hits in the bank), which would rewrite the checks the gate runs.

# The template: the first error line, masked so the same error from another file or with other
# values still matches (PLAN.md §3.3 step 1). Step 4b's lookup uses the same function.
ANSI = re.compile(r"\x1b\[[0-9;?]*[A-Za-z]")
CI_STAMP = re.compile(r"^\d{4}-\d\d-\d\dT[\d:.]+Z ")
ERROR_LINE = re.compile(r"(?:[A-Za-z_][\w.]*: \S|assert\b|[A-Za-z_][\w.]*(?:Error|Exception)\b)")
MASKS = [
    (re.compile(r"\b\d{4}-\d\d-\d\d(?:[T ]\d\d:\d\d(?::\d\d(?:\.\d+)?)?(?:Z|[+-]\d\d:?\d\d)?)?"), "<ts>"),
    (re.compile(r"\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b", re.I), "<uuid>"),
    (re.compile(r"\b(?:0x[0-9a-f]+|(?=[0-9a-f]*\d)[0-9a-f]{7,})\b", re.I), "<hex>"),
    (re.compile(r"(?<!\w)'[^'\n]*'(?!\w)|\"[^\"\n]*\""), "<str>"),
    (re.compile(r"[\w.~-]*(?:/[\w.@~+-]+)+"), "<path>"),
    (re.compile(r"\b\d{1,2}:\d\d(?::\d\d)?\b"), "<time>"),
    (re.compile(r"\b(?:Mon|Tue|Wed|Thu|Fri|Sat|Sun|Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[a-z]*\b"), "<date>"),
    (re.compile(r"\b\d[\d,]*(?:\.\d+)?\b"), "<n>"),
]


def sha(text: str) -> str:
    return hashlib.sha256(text.encode()).hexdigest()


def scrub(text: str, found: Counter, env_values: dict[str, str] | None = None) -> str:
    # Values of secret-named environment variables, redacted wherever they appear (§5.4's exact-value rule).
    for value in (env_values or {}):
        if value in text:
            found["env_value"] += text.count(value)
            text = text.replace(value, "<env_secret>")
    for kind, pattern, replacement in SECRETS:
        text, n = pattern.subn(replacement, text)
        found[kind] += n
    return text


def secret_env() -> dict[str, str]:
    return {v: n for n, v in os.environ.items() if len(v) >= 8 and re.fullmatch(SECRET_NAME, n, re.I)}


def scrub_all(value, found: Counter, env_values: dict[str, str]):
    if isinstance(value, str):
        return scrub(value, found, env_values)
    if isinstance(value, list):
        return [scrub_all(v, found, env_values) for v in value]
    if isinstance(value, dict):
        return {k: scrub_all(v, found, env_values) for k, v in value.items()}
    return value


def canonical(text: str) -> str:
    return "\n".join(CI_STAMP.sub("", ANSI.sub("", line)).rstrip() for line in text.splitlines())


def error_line(text: str) -> str:
    lines = canonical(text).splitlines()
    pytest_e = [line[1:].strip() for line in lines if line.startswith("E ")]
    for line in pytest_e:
        if ERROR_LINE.match(line):
            return line
    plain = [line.strip() for line in lines if line.strip()]
    for line in reversed(plain):  # a plain Python traceback ends with its exception
        if re.match(r"[A-Za-z_][\w.]*(?:Error|Exception|Warning|Exit)\b", line):
            return line
    return (pytest_e + plain + [""])[0]


def template(text: str) -> str:
    line = re.sub(r"^(?:[a-z_]\w*\.)+(?=[A-Z])", "", error_line(text))  # clinic_lite.errors.X -> X
    for pattern, placeholder in MASKS:
        line = pattern.sub(placeholder, line)
    return " ".join(line.split())


def cause_key(entry: dict) -> str:
    if entry.get("root_cause"):
        return entry["root_cause"]
    # shortcut: two writers' wordings of one cause only match when a root_cause key is given; fine
    # while planted entries carry their family, revisit when mined lessons (R2) need it.
    return "text:" + sha(" ".join(re.sub(r"[^\w\s]", " ", entry["cause"].casefold()).split()))[:16]


def validate(entry: dict) -> None:
    def need(ok: bool, message: str) -> None:
        if not ok:
            raise ValueError(message)

    def relative(path) -> bool:
        return isinstance(path, str) and bool(path) and not Path(path).is_absolute() and ".." not in Path(path).parts

    need(isinstance(entry, dict), "an entry is a JSON object")
    need(not entry.keys() - FIELDS, f"unknown fields: {sorted(entry.keys() - FIELDS)}")
    for key in ("symptom", "cause", "fix", "author_model"):
        need(isinstance(entry.get(key), str) and entry[key].strip() != "", f"{key} must be a non-empty string")
    need(entry.get("source") in SOURCES, f"source must be one of {sorted(SOURCES)}")
    failed = entry.get("failed_approaches", [])
    need(isinstance(failed, list) and all(
        isinstance(a, dict) and a.keys() == {"approach", "why_failed"} and all(isinstance(v, str) for v in a.values())
        for a in failed), "failed_approaches must be a list of {approach, why_failed}")
    need(entry.get("root_cause") is None or isinstance(entry["root_cause"], str), "root_cause must be a string")
    need(isinstance(entry.get("ambiguous", False), bool), "ambiguous must be true or false")
    provenance = entry.get("provenance", {})
    need(isinstance(provenance, dict), "provenance must be an object")
    if entry["source"] == "stackoverflow":
        need(all(provenance.get(k) for k in ("link", "authors", "licence")),
             "a Stack Overflow lesson keeps its link, authors and licence in provenance")
    need(all(relative(p) for p in entry.get("footprint", [])), "footprint must be relative paths")
    check = entry.get("check")
    if check is not None:
        need(isinstance(check, dict) and {"repo", "bad", "good", "cmd"} <= check.keys()
             and not check.keys() - {"repo", "bad", "good", "cmd", "files", "timeout"},
             "check needs repo, bad, good and cmd, and may add files and timeout")
        need(Path(check["repo"]).is_dir(), f"check repo {check['repo']} is not a folder")
        need(isinstance(check["cmd"], list) and check["cmd"] and all(isinstance(a, str) for a in check["cmd"]),
             "check cmd must be a list of strings")
        files = check.get("files", {})
        need(isinstance(files, dict) and all(relative(p) and isinstance(t, str) for p, t in files.items()),
             "check files must map relative paths to text")
        need(isinstance(check.get("timeout", 600), int) and check.get("timeout", 600) > 0, "check timeout must be seconds")


def git(repo: str, *args: str) -> str:
    return subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True, check=True).stdout


def blob_at(repo: str, rev: str, path: str) -> str | None:
    return subprocess.run(["git", "-C", repo, "rev-parse", "-q", "--verify", f"{rev}:{path}"],
                          capture_output=True, text=True).stdout.strip() or None


def blob_id(path: Path) -> str | None:
    """The git blob id of a file's bytes; None if there is no file."""
    # shortcut: raw bytes, like `git hash-object --no-filters` in a sha1 repo; a repo with clean filters
    # or autocrlf would need `git hash-object --path`. clinic-lite has neither.
    if not path.is_file():
        return None
    data = path.read_bytes()
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def drift(footprint: list[dict], tree=None, repo: str | None = None, rev: str | None = None) -> list[str]:
    """The footprint paths that are neither version the control pair was shown on (its good or bad
    blob): in the files of working tree `tree`, so uncommitted edits count, or at `rev` of `repo`."""
    now = (lambda p: blob_id(Path(tree, p))) if tree is not None else (lambda p: blob_at(repo, rev, p))
    return [f["path"] for f in footprint if now(f["path"]) not in (f["good"], f["bad"])]


class NoRun(Exception):
    """The code to check could not be made: no such commit, not a git tree, or the patch doesn't apply."""


@contextmanager
def copy_of(check: dict, commit: str | None = None, tree=None, patch: str | None = None):
    """A temp folder holding `commit` of check["repo"], or the tracked and untracked (non-ignored) files of
    working tree `tree`, which is never written to; then `patch` applied, then check["files"] written over."""
    with tempfile.TemporaryDirectory(prefix="mem-check-") as tmp:
        if tree is None:
            archive = subprocess.run(["git", "-C", check["repo"], "archive", commit], capture_output=True)
            if archive.returncode:
                raise NoRun(archive.stderr.decode(errors="replace").strip())
            subprocess.run(["tar", "-x", "-C", tmp], input=archive.stdout, check=True)
        else:
            listed = subprocess.run(["git", "-C", tree, "ls-files", "-z", "-co", "--exclude-standard"], capture_output=True)
            if listed.returncode:
                raise NoRun(listed.stderr.decode(errors="replace").strip())
            for rel in filter(None, os.fsdecode(listed.stdout).split("\0")):
                if Path(tree, rel).is_file():  # a tracked file deleted in the tree is listed too
                    Path(tmp, rel).parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(Path(tree, rel), Path(tmp, rel))
        if patch:
            # The ceiling stops git finding a repo above the temp folder, which would make it skip the paths.
            done = subprocess.run(["git", "apply", "-"], cwd=tmp, input=patch.encode(), capture_output=True,
                                  env={**os.environ, "GIT_CEILING_DIRECTORIES": str(Path(tmp).resolve().parent)})
            if done.returncode:
                raise NoRun("the patch does not apply: " + done.stderr.decode(errors="replace").strip())
        for rel, text in check.get("files", {}).items():
            path = Path(tmp, rel)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        yield Path(tmp)


def run_in(check: dict, folder: Path) -> tuple[int | None, str]:
    try:
        done = subprocess.run(check["cmd"], cwd=folder, env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1"},
                              capture_output=True, text=True, timeout=check.get("timeout", 600))
    except subprocess.TimeoutExpired:
        return None, f"ran over {check.get('timeout', 600)} s"
    except OSError as error:
        return None, str(error)
    return done.returncode, done.stdout + done.stderr


def run_check(check: dict, commit: str | None = None, tree=None, patch: str | None = None) -> tuple[int | None, str]:
    """Runs the check on copy_of(...). Returns its exit code (None if it couldn't run) and its output."""
    try:
        with copy_of(check, commit, tree, patch) as folder:
            return run_in(check, folder)
    except NoRun as error:
        return None, str(error)


REVIEW = """You review a lesson before it is stored in a memory of solved coding problems. Another \
model wrote it after solving the problem. Try to refute it. Refute it if the cause does not explain \
the symptom, if the fix does not remove that cause or would do harm, if a failed approach would in \
fact have worked, or if the check could fire or stay quiet for a reason other than this cause. \
Uphold it only if you find nothing wrong.

Reply with one line: UPHELD, or REFUTED: and the reason.

"""


def ask(model: str, prompt: str, schema: dict | None = None) -> dict:
    # Run from a temp folder with the clean config, so no AGENTS.md, memory or MCP server steers the reply.
    with tempfile.TemporaryDirectory(prefix="mem-review-") as cwd:
        done = subprocess.run(
            ["claude", "-p", "--model", model, "--output-format", "json", "--tools", "",
             "--strict-mcp-config", "--no-session-persistence", "--disable-slash-commands"]
            + (["--json-schema", json.dumps(schema)] if schema else []),
            input=prompt, cwd=cwd, env={**os.environ, "CLAUDE_CONFIG_DIR": str(CONFIG)},
            capture_output=True, text=True, timeout=900,
        )
    try:
        return json.loads(done.stdout)
    except json.JSONDecodeError:
        return {"is_error": True, "result": (done.stdout + done.stderr).strip()}


def review(entry: dict, diff: str, model: str) -> dict:
    """Step 5. Returns {verdict: upheld | refuted | None, reason, model, usage}."""
    lesson = {k: entry[k] for k in ("symptom", "cause", "fix", "failed_approaches") if k in entry}
    if entry.get("check"):
        lesson["check"] = {"cmd": entry["check"]["cmd"], "files": entry["check"].get("files", {}),
                           "rule": "exit 1 (fires) at the commit with the bug, exit 0 at the fixed commit"}
    prompt = REVIEW + json.dumps(lesson, indent=2)
    if diff:
        prompt += "\n\nThe fix, as a diff from the commit with the bug to the fixed commit:\n\n" + diff[:40_000]
    reply = ask(model, prompt)
    text = (reply.get("result") or "").strip()
    first = next((line.strip() for line in text.splitlines() if line.strip()), "")
    verdict = None
    if not reply.get("is_error") and first.upper().startswith("UPHELD"):
        verdict = "upheld"
    elif not reply.get("is_error") and first.upper().startswith("REFUTED"):
        verdict = "refuted"
    reason = (first.partition(":")[2].strip() if verdict == "refuted" else first) or text[:500]
    return {"verdict": verdict, "reason": reason, "model": model, "usage": reply.get("usage")}


def connect(path: Path, create: bool = False, read_only: bool = False) -> sqlite3.Connection:
    """Opens a store for writing, or read-only for lookups. Only `create` may make the file, so a
    wrong path fails loudly."""
    mode = "rwc" if create else "ro" if read_only else "rw"
    db = sqlite3.connect(Path(path).resolve().as_uri() + f"?mode={mode}", uri=True, isolation_level=None, timeout=30)
    if create:
        db.executescript(SCHEMA)
    return db


@contextmanager
def write(db: sqlite3.Connection):
    db.execute("BEGIN IMMEDIATE")
    try:
        yield
    except BaseException:
        db.execute("ROLLBACK")
        raise
    db.execute("COMMIT")


def append(db: sqlite3.Connection, entry_id: str, kind: str, actor: str | None, body: dict) -> None:
    if kind not in KINDS:
        raise ValueError(f"unknown event kind {kind}")
    db.execute("INSERT INTO events (entry_id, kind, actor, body) VALUES (?, ?, ?, ?)",
               (entry_id, kind, actor, json.dumps(body, sort_keys=True)))


def fold(db: sqlite3.Connection, ids: list[str] | None = None) -> int:
    """Re-derives the `entries` rows of these ids (all, if None) from their events. Call inside write()."""
    where = f" WHERE entry_id IN ({','.join('?' * len(ids))})" if ids is not None else ""
    state: dict[str, dict] = {}
    for entry_id, kind, actor, body in db.execute(
            f"SELECT entry_id, kind, actor, body FROM events{where} ORDER BY id", ids or []):
        body = json.loads(body)
        if kind == "recorded":
            state[entry_id] = {"entry": body["entry"], "footprint": body["footprint"],
                               "checked": False, "reviewer": None, "verdict": None, "flag": None}
            continue
        s = state.get(entry_id)
        if s is None:  # refused, or events for an id that was never recorded
            continue
        if kind == "check_passed":
            s["checked"] = True
            s["footprint"] = body.get("footprint", s["footprint"])  # mem check re-stamps it on the new code
            if s["flag"] == "suspect":
                s["flag"] = None
        elif kind == "reviewed":
            s["reviewer"], s["verdict"] = actor, body["verdict"]
        elif kind == "suspect" and s["flag"] != "retired":
            s["flag"] = "suspect"
        elif kind in ("refuted", "retired"):
            s["flag"] = "retired"
            s["verdict"] = "refuted" if kind == "refuted" else s["verdict"]

    if ids is not None:
        db.execute(f"DELETE FROM entries WHERE id IN ({','.join('?' * len(ids))})", ids)
    for entry_id, s in state.items():
        e, check = s["entry"], s["entry"].get("check")
        if s["flag"]:
            status = s["flag"]
        elif s["verdict"] != "upheld" or (check and not s["checked"]):
            status = "provisional"
        else:
            status = "verified" if check else "unverified_seed"
        tmpl = template(e["symptom"])
        db.execute(
            "INSERT INTO entries (id, symptom, template, template_hash, ambiguous, cause, cause_key, fix,"
            " failed_approaches, check_spec, control_bad, control_good, footprint, status, source, provenance,"
            " author_model, reviewer, verdict) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            (entry_id, e["symptom"], tmpl, sha(tmpl), int(e.get("ambiguous", False)), e["cause"], cause_key(e), e["fix"],
             json.dumps(e.get("failed_approaches", [])),
             json.dumps({k: v for k, v in check.items() if k not in ("bad", "good")}) if check else None,
             check and check["bad"], check and check["good"], json.dumps(s["footprint"]), status, e["source"],
             json.dumps(e.get("provenance", {})), e["author_model"], s["reviewer"], s["verdict"]))
    # One error known to have several causes is ambiguous for good, even after one entry retires.
    db.execute("UPDATE entries SET ambiguous = 1 WHERE ambiguous = 0 AND EXISTS (SELECT 1 FROM entries o"
               " WHERE o.template_hash = entries.template_hash AND o.cause_key != entries.cause_key)")
    return len(state)


def rebuild(db: sqlite3.Connection) -> int:
    db.executescript("BEGIN IMMEDIATE; DROP TABLE IF EXISTS entries_fts; DROP TABLE IF EXISTS entries;" + SCHEMA)
    try:
        n = fold(db)
    except BaseException:
        db.execute("ROLLBACK")
        raise
    db.execute("COMMIT")
    return n


def same_cause(db: sqlite3.Connection, entry: dict, found: set[str]) -> tuple[str, str, str] | None:
    """Steps 2 and 3: (step, reason, existing id) if a stored entry already holds this cause."""
    tmpl_hash = sha(template(entry["symptom"]))
    rows = db.execute("SELECT id, template_hash FROM entries WHERE cause_key = ? AND status != 'retired' ORDER BY id",
                      (cause_key(entry),)).fetchall()
    for other, other_hash in rows:
        if other_hash == tmpl_hash:
            return "duplicate", f"{other} already holds this error and this cause", other
    for other, _ in rows:
        if other in found:
            return "found", f"{other} already holds this cause, and this solve's lookups returned it", other
    if rows:
        return "missed_existing", f"{rows[0][0]} already holds this cause under another error, and wasn't found", rows[0][0]
    return None


def add(db: sqlite3.Connection, raw: dict, found: set[str] = frozenset(), review=review) -> dict:
    """The write gate. Returns {id, stored, scrubbed, and step and reason if refused}. Raises ValueError
    for a malformed entry and RuntimeError when the review gives no verdict; neither writes anything."""
    validate(raw)
    kinds: Counter = Counter()
    entry = scrub_all(raw, kinds, secret_env())
    slug = re.sub(r"[^a-z0-9]+", "-", (entry.get("root_cause") or "entry").lower()).strip("-")[:40] or "entry"
    entry_id = f"{slug}-{sha(json.dumps(entry, sort_keys=True, ensure_ascii=False))[:8]}"
    result = {"id": entry_id, "scrubbed": {k: n for k, n in sorted(kinds.items()) if n}}

    def refuse(step: str, reason: str, other: str | None = None, **extra) -> dict:
        append(db, entry_id, "refused", "mem", {"step": step, "reason": reason, "scrubbed": result["scrubbed"], **extra})
        if step == "missed_existing":
            append(db, other, "missed_existing", "mem", {"by": entry_id, "template": template(entry["symptom"])})
        return {**result, "stored": False, "step": step, "reason": reason}

    clash = same_cause(db, entry, found)
    if clash:
        with write(db):
            return refuse(*clash)

    check, footprint, diff, ran = entry.get("check"), [], "", {}
    if check:
        for side, want in (("bad", 1), ("good", 0)):
            code, out = run_check(check, check[side])
            ran[side] = code
            if code != want:
                what = "fire (exit 1)" if want else "stay quiet (exit 0)"
                with write(db):
                    return refuse("control_pair", f"the check should {what} at {side} {check[side][:12]}, "
                                  f"got {'no run' if code is None else f'exit {code}'}: {out[-600:]}")
        repo, bad, good = check["repo"], check["bad"], check["good"]
        paths = entry.get("footprint") or git(repo, "diff", "--name-only", bad, good).split()
        footprint = [{"path": p, "good": blob_at(repo, good, p), "bad": blob_at(repo, bad, p)} for p in paths]
        diff = scrub(git(repo, "diff", bad, good), Counter(), secret_env())

    model = FABLE if entry["author_model"] == OPUS else OPUS
    verdict = review(entry, diff, model)
    if verdict["verdict"] is None:
        raise RuntimeError(f"the review by {model} gave no verdict: {verdict['reason'][:300]}")

    with write(db):
        clash = same_cause(db, entry, found)  # another writer may have stored it during the check
        if clash:
            return refuse(*clash)
        if verdict["verdict"] == "refuted":
            return refuse("review", f"{model}: {verdict['reason']}", usage=verdict["usage"])
        append(db, entry_id, "recorded", entry["author_model"], {"entry": entry, "footprint": footprint})
        if check:
            append(db, entry_id, "check_passed", "mem", {"bad": check["bad"], "good": check["good"], "exit": ran})
        # The actor is who really reviewed: build_store's script-written fillers pass a stub that answers as "none".
        append(db, entry_id, "reviewed", verdict.get("model") or model,
               {"verdict": "upheld", "reason": verdict["reason"], "usage": verdict["usage"]})
        fold(db, [entry_id])
    status = db.execute("SELECT status FROM entries WHERE id = ?", (entry_id,)).fetchone()[0]
    return {**result, "stored": True, "status": status}


def words_of(text: str) -> list[str]:
    return WORD.findall(canonical(text).casefold())


def blocks(text: str) -> list[str]:
    """The failures of a CI log or pytest run, each with its own error line; any other text is one block."""
    text = canonical(text)
    heads = [m.start() for m in FAILURE.finditer(text)]
    return [text[a:b] for a, b in zip(heads, heads[1:] + [len(text)])] if len(heads) > 1 else [text]


# Each entry's words, by entry id: mem.add makes the id from a hash of the entry, so an id's text never changes.
_TERMS: dict[str, tuple[Counter, int]] = {}
_STATS: dict[tuple, tuple] = {}


def term_index(db: sqlite3.Connection) -> tuple:
    """(postings word -> [(id, count)], idf, length per id, mean length, n) over the entries that aren't retired."""
    ids = tuple(i for (i,) in db.execute("SELECT id FROM entries WHERE status != 'retired' ORDER BY id"))
    if ids in _STATS:
        return _STATS[ids]
    todo = [i for i in ids if i not in _TERMS]
    for start in range(0, len(todo), 500):
        chunk = todo[start:start + 500]
        for entry_id, *texts, failed in db.execute(
                "SELECT id, template, symptom, cause, fix, failed_approaches FROM entries"
                f" WHERE id IN ({','.join('?' * len(chunk))})", chunk):
            words = words_of("\n".join(texts + [f"{a['approach']}\n{a['why_failed']}" for a in json.loads(failed)]))
            _TERMS[entry_id] = (Counter(words), len(words))
    postings, length = {}, {}
    for i in ids:
        tf, length[i] = _TERMS[i]
        for word, count in tf.items():
            postings.setdefault(word, []).append((i, count))
    n = len(ids)
    idf = {w: math.log((n - len(p) + 0.5) / (len(p) + 0.5) + 1) for w, p in postings.items()}
    if len(_STATS) >= 16:  # a few stores at once (tier0 scores 8): enough
        _STATS.clear()
    _STATS[ids] = (postings, idf, length, sum(length.values()) / n if n else 0.0, n)
    return _STATS[ids]


def gate(hit: dict, tree) -> str:
    """Step 4: passed (the cause is in `tree`), blocked (it isn't), failed (the check can't tell), not_run."""
    if tree is None or not hit["check"]:
        return "not_run"
    code, out = run_check(hit["check"], tree=tree)
    # Exit 1 alone can be a crash (a missing module also exits 1), so the output must show this error.
    if code != 1 or template(out) != hit["template"]:
        return "blocked" if code == 0 else "failed"
    # The symptom is there; now the cause: the entry's own fix must clear it. put_back merges a change, here bad -> good.
    try:
        with copy_of(hit["check"], tree=tree) as folder:
            for f in hit["footprint"]:
                put_back(hit["check"]["repo"], hit["bad"], hit["good"], f["path"], folder / f["path"])
            code, _ = run_in(hit["check"], folder)
    except NoRun:  # the fix conflicts with this code, so it is not the stored problem
        return "blocked"
    return "passed" if code == 0 and hit["footprint"] else "blocked" if code in (0, 1) else "failed"


def render(blocks: list) -> str:
    return "\n\n".join("\n".join([head] + [f"{label}: {text}" for label, text in fields]) for head, fields in blocks)


def fit(blocks: list, cap: int = CAP) -> str:
    """Cuts the longest fields to one even share until the reply fits in `cap` characters, so every
    do-not-apply line keeps its start; headers are never cut."""
    fields = [f for _, fs in blocks for f in fs]
    left = cap - len(render(blocks)) + sum(len(f[1]) for f in fields)
    lengths = sorted(len(f[1]) for f in fields)
    for i, n in enumerate(lengths):
        if n * (len(lengths) - i) > left:  # these fields can't all stay whole
            share = max(1, left // (len(lengths) - i))
            for f in fields:
                if len(f[1]) > share:
                    f[1] = f[1][:share - 1].rstrip() + "…"
            break
        left -= n
    return render(blocks)


def search(db: sqlite3.Connection, query: str) -> tuple[str, list[dict]]:
    """Steps 1-2: the query's template, and every entry either tier finds with its signals, unordered.
    The marks play no part here, so step 6's tuning searches once and decides many times."""
    tmpl = template(query)
    hashes = {sha(template(b)) for b in blocks(query)}
    postings, idf, length, mean, n = term_index(db)
    top_idf = math.log((n + 0.5) / 0.5 + 1)
    words = set(words_of(query))
    weights = {w: idf.get(w, top_idf) for w in words}
    total = sum(weights.values())
    score, held = Counter(), Counter()
    for w in words:
        for i, count in postings.get(w, ()):
            score[i] += idf[w] * count * (K1 + 1) / (count + K1 * (1 - B + B * length[i] / mean))
            held[i] += weights[w]
    chosen = {i for i, _ in sorted(score.items(), key=lambda x: (-x[1], x[0]))[:DEPTH]}
    chosen |= {i for (i,) in db.execute(f"SELECT id FROM entries WHERE status != 'retired' AND template_hash IN"
                                        f" ({','.join('?' * len(hashes))})", sorted(hashes))}
    hits = []
    for entry_id, tmpl_hash, ambiguous, status, etmpl, cause, fix, failed, spec, bad, good, footprint in db.execute(
            "SELECT id, template_hash, ambiguous, status, template, cause, fix, failed_approaches, check_spec, control_bad,"
            f" control_good, footprint FROM entries WHERE id IN ({','.join('?' * len(chosen))})", sorted(chosen)):
        hits.append({"id": entry_id, "same_template": tmpl_hash in hashes, "ambiguous": bool(ambiguous),
                     "status": status, "coverage": held[entry_id] / total if total else 0.0, "rank": -score[entry_id],
                     "template": etmpl, "cause": cause, "fix": fix, "failed": json.loads(failed),
                     "check": json.loads(spec) if spec else None, "bad": bad, "good": good, "footprint": json.loads(footprint)})
    return tmpl, hits


def order(hits: list[dict], marks: dict) -> list[dict]:
    """Bilal's order: strong exact hits, other exact hits, then BM25, then coverage, then id.
    A same-template hit counts as exact only if it also holds marks["exact_coverage"] of the query."""
    floor = marks.get("exact_coverage", 0.0)
    for h in hits:
        h["exact"] = h["same_template"] and h["coverage"] >= floor
        h["strong"] = h["exact"] and not h["ambiguous"]
    return sorted(hits, key=lambda h: (not h["strong"], not h["exact"], h["rank"], -h["coverage"], h["id"]))


def second(runner_up: dict | None, marks: dict) -> bool:
    """Step 5: the runner-up is shown too (cause and do-not-apply only) when it is exact or has candidate coverage."""
    return bool(runner_up and (runner_up["exact"] or runner_up["coverage"] >= marks["candidate"]))


def decide(top: dict | None, runner_up: dict | None, marks: dict) -> str:
    """Step 3, before the verify gate: lead, candidate or not_recorded (M7)."""
    if not top:
        return "not_recorded"
    margin = top["coverage"] - (runner_up["coverage"] if runner_up else 0.0)
    lead_shaped = top["strong"] or (top["coverage"] >= marks["lead"] and margin >= marks["margin"])
    if lead_shaped and top["status"] == "verified":
        return "lead"
    if lead_shaped or top["exact"] or top["coverage"] >= marks["candidate"]:
        return "candidate"
    return "not_recorded"


def lookup(db: sqlite3.Connection, error: str, trigger: str, tree=None, marks: dict = MARKS) -> dict:
    """PLAN.md §3.3. Returns {query, template, match, result, check, shown, coverage, ranked, text}:
    match is the class before the verify gate (M7), check the gate's outcome (M8), result what was shown."""
    if trigger not in TRIGGERS:
        raise ValueError(f"trigger must be one of {TRIGGERS}")
    query = scrub(error, Counter(), secret_env())
    tmpl, hits = search(db, query)
    hits = order(hits, marks)
    top, runner_up = (hits + [None, None])[:2]
    match = decide(top, runner_up, marks)
    # Suspect for this caller only, never saved (PLAN.md §3.6): its code here is neither checked version.
    # shortcut: so a held-out bug in a footprint file caps the entry for that run; Bilal's inject-control
    # on the caller's tree (§5.2) could lift that, worth it once checks cover more than their own site.
    stale = drift(top["footprint"], tree=tree) if match == "lead" and tree is not None else []
    if stale:
        match = "candidate"
    check = gate(top, tree) if match == "lead" else "not_run"

    def block(hit: dict, head: str, with_fix: bool) -> list:
        fields = [["cause", hit["cause"]]] + [["fix", hit["fix"]]] * with_fix
        return [head, fields + [["do not apply", f"{a['approach']}: {a['why_failed']}"] for a in hit["failed"]]]

    runner = [runner_up] * second(runner_up, marks)
    if match == "lead" and check == "passed":
        result = "lead"
        shown = [top] + runner
        parts = [block(top, f"lead {top['id']}: its check fired on your code and its fix cleared it, so this cause is here", True)]
    elif match != "not_recorded":
        result = "candidate"
        why = {"blocked": "its check did not show this cause on your code (quiet there, or still failing with its fix in)",
               "failed": "its check could not tell on your code", "not_run": "its check was not run"}[check]
        if match == "candidate":
            why = ("it is not checked against code" if top["status"] == "unverified_seed"
                   else f"its code changed since it was checked ({', '.join(stale)})" if stale
                   else "its code changed since it was checked" if top["status"] == "suspect"
                   else "it is not verified yet" if top["status"] != "verified"
                   else "same error, but it has more than one known cause" if top["exact"] and not top["strong"]
                   else "same error, but not a sure match" if top["exact"] else "similar text only")
        shown, parts = [top] + runner, [block(top, f"candidate {top['id']}: {why}; its fix is withheld", False)]
    else:
        result, shown, parts = "not_recorded", [], [["not recorded: no stored problem matches this error", []]]
    parts += [block(h, f"candidate {h['id']}: a weaker match; its fix is withheld", False) for h in shown[1:]]
    return {"query": query, "template": tmpl, "match": match, "result": result, "check": check, "stale": stale,
            "shown": [h["id"] for h in shown],
            "coverage": top["coverage"] if top else None,
            "ranked": [(h["id"], h["exact"], round(h["coverage"], 4)) for h in hits], "text": fit(parts)}


def log_lookup(path: Path, run: str, arm: str, stage: str, trigger: str, answer: dict) -> None:
    """Appends one row to the run's own lookups-<run>.db (PLAN.md §3.2); the store stays read-only."""
    db = sqlite3.connect(Path(path).resolve().as_uri() + "?mode=rwc", uri=True, isolation_level=None, timeout=30)
    db.executescript(LOOKUPS)
    shown = answer["shown"] + [None, None]
    db.execute("INSERT INTO lookups (run, arm, stage, trigger_point, raw_error, template, match, result, entry_id,"
               " second_entry_id, score, check_outcome, chars_returned) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
               (run, arm, stage, trigger, answer["query"], answer["template"], answer["match"], answer["result"],
                shown[0], shown[1], answer["coverage"], answer["check"], len(answer["text"])))
    db.close()


def refresh(db: sqlite3.Connection, rev: str = "HEAD") -> list[dict]:
    """mem refresh (P4, M10): a `suspect` event for each checked entry whose footprint at `rev` of its own
    repo is neither checked version. Returns [{id, changed, at}] for the entries it marked."""
    rows = db.execute("SELECT id, check_spec, footprint FROM entries WHERE status NOT IN ('retired', 'suspect')"
                      " AND check_spec IS NOT NULL AND footprint != '[]' ORDER BY id").fetchall()
    commits, marked = {}, []
    for entry_id, spec, footprint in rows:
        repo = json.loads(spec)["repo"]
        if repo not in commits:  # a missing repo or rev raises, so a typo never marks everything suspect
            commits[repo] = git(repo, "rev-parse", "--verify", f"{rev}^{{commit}}").strip()
        changed = drift(json.loads(footprint), repo=repo, rev=commits[repo])
        if changed:
            marked.append({"id": entry_id, "changed": changed, "at": commits[repo]})
    if marked:
        with write(db):
            for m in marked:
                append(db, m["id"], "suspect", "mem", {"changed": m["changed"], "at": m["at"]})
            fold(db, [m["id"] for m in marked])
    return marked


def put_back(repo: str, good: str, bad: str, path: str, file: Path) -> None:
    """Merges the change good -> bad of `path` into `file` (a 3-way `git merge-file`), so the bug comes
    back into code that has moved on. Raises NoRun when it conflicts with that code."""
    # shortcut: a path missing at a commit merges as an empty file, so a bug that deletes a file leaves it
    # empty; no planted bug does that.
    with tempfile.TemporaryDirectory(prefix="mem-merge-") as tmp:
        base, other = Path(tmp, "base"), Path(tmp, "other")
        for dest, commit in ((base, good), (other, bad)):
            dest.write_bytes(subprocess.run(["git", "-C", repo, "show", f"{commit}:{path}"], capture_output=True).stdout)
        file.touch()
        if subprocess.run(["git", "merge-file", "-q", str(file), str(base), str(other)], capture_output=True).returncode:
            raise NoRun(f"its change to {path} conflicts with the code there")


def recheck(db: sqlite3.Connection, entry_id: str, rev: str = "HEAD") -> dict:
    """mem check (M10): shows the control pair again on the code at `rev` of the entry's repo. The check
    must stay quiet there, and fire with the entry's own error once its bug (good -> bad, merged 3-way) is put
    back. A pass writes `check_passed` with the footprint re-stamped at those two versions, which clears
    suspect; a fail writes nothing. Returns {id, passed, reason}."""
    row = db.execute("SELECT check_spec, control_bad, control_good, footprint, template, status FROM entries"
                     " WHERE id = ?", (entry_id,)).fetchone()
    if row is None or row[0] is None or row[5] == "retired":
        raise ValueError(f"{entry_id}: " + ("no such entry" if row is None else "it is retired" if row[5] == "retired"
                                            else "it has no check, so it stays an unverified seed"))
    spec, bad, good, footprint, tmpl, _ = row
    check = json.loads(spec)
    commit = git(check["repo"], "rev-parse", "--verify", f"{rev}^{{commit}}").strip()
    paths = [f["path"] for f in json.loads(footprint)]

    def fail(reason: str) -> dict:
        return {"id": entry_id, "passed": False, "reason": reason}

    code, out = run_check(check, commit)
    if code != 0:
        return fail(f"the check should stay quiet at {commit[:12]}, got {'no run' if code is None else f'exit {code}'}: {out[-600:]}")
    try:
        with copy_of(check, commit) as folder:
            for p in paths:
                put_back(check["repo"], good, bad, p, folder / p)
            code, out = run_in(check, folder)
            bad_blobs = {p: blob_id(folder / p) for p in paths}
    except NoRun as error:
        return fail(f"its bug can't be put back at {commit[:12]}: {error}")
    if code != 1 or template(out) != tmpl:
        return fail(f"with its bug put back at {commit[:12]} the check should fire with {tmpl!r}, "
                    f"got {'no run' if code is None else f'exit {code}'}: {template(out)!r}")
    stamped = [{"path": p, "good": blob_at(check["repo"], commit, p), "bad": bad_blobs[p]} for p in paths]
    with write(db):
        append(db, entry_id, "check_passed", "mem", {"at": commit, "exit": {"good": 0, "bad": 1}, "footprint": stamped})
        fold(db, [entry_id])
    return {"id": entry_id, "passed": True, "reason": f"the control pair flips at {commit[:12]}"}


PATCH_PATH = re.compile(r"^(?:---|\+\+\+) [ab]/(.+?)\t?$", re.M)  # shortcut: misses git's quoted paths (spaces, non-ASCII)


def diff(db: sqlite3.Connection, patch: str, tree) -> dict:
    """mem diff (M6), read-only: for each entry whose footprint the patch touches, runs its check on a copy
    of `tree` with the patch applied, and warns when it fires with the entry's own error. The fix shows as
    a lookup would show it: only for a verified entry whose footprint there is a checked version.
    Returns {touched, warned, text}; raises ValueError if the patch doesn't apply to the tree."""
    applies = subprocess.run(["git", "-C", str(tree), "apply", "--check", "-"], input=patch.encode(), capture_output=True)
    if applies.returncode:
        raise ValueError(f"the patch does not apply to {tree}: {applies.stderr.decode(errors='replace').strip()}")
    changed = set(PATCH_PATH.findall(patch))
    touched, warned, blocks = [], [], []
    for entry_id, status, footprint, spec, tmpl, cause, fix, failed in db.execute(
            "SELECT id, status, footprint, check_spec, template, cause, fix, failed_approaches FROM entries"
            " WHERE status != 'retired' AND check_spec IS NOT NULL ORDER BY id"):
        footprint, check = json.loads(footprint), json.loads(spec)
        paths = sorted(changed & {f["path"] for f in footprint})
        if not paths:
            continue
        touched.append(entry_id)
        try:
            with copy_of(check, tree=tree, patch=patch) as folder:
                code, out = run_in(check, folder)
                stale = drift(footprint, tree=folder)
        except NoRun:
            continue
        if code == 1 and template(out) == tmpl:
            warned.append(entry_id)
            withheld = ("its code changed since it was checked" if stale or status == "suspect"
                        else "it is not verified yet" if status != "verified" else "")
            blocks.append([f"warning {entry_id}: this change touches {', '.join(paths)}, and its check fires on the result"
                           + (f"; {withheld}, so its fix is withheld" if withheld else ""),
                           [["cause", cause]] + [["fix", fix]] * (not withheld) +
                           [["do not apply", f"{a['approach']}: {a['why_failed']}"] for a in json.loads(failed)]])
    text = fit(blocks) if blocks else "no warning: this change brings back no stored problem"
    return {"touched": touched, "warned": warned, "text": text}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--db", type=Path, required=True)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("init")
    add_cmd = sub.add_parser("add")
    add_cmd.add_argument("entry", type=Path)
    add_cmd.add_argument("--found", default="", help="comma-separated entry ids this solve's lookups returned")
    sub.add_parser("rebuild")
    look = sub.add_parser("lookup")
    look.add_argument("error", help='the error as it appeared; "-" reads it from stdin')
    look.add_argument("--trigger", required=True, choices=TRIGGERS)
    look.add_argument("--tree", default=".", help="the code a lead's check is verified on (default: here)")
    look.add_argument("--marks", type=Path, help="a JSON file with lead, candidate and margin (thresholds.json)")
    look.add_argument("--log", type=Path, help="the run's lookups db; needs --run and --arm")
    look.add_argument("--run")
    look.add_argument("--arm")
    look.add_argument("--stage", choices=("plan", "admit", "work", "check", "learn"),
                      help="default: plan for the plan trigger, else work")
    sub.add_parser("refresh").add_argument("--at", default="HEAD", help="the commit to compare with (default: HEAD)")
    recheck_cmd = sub.add_parser("check")
    recheck_cmd.add_argument("id")
    recheck_cmd.add_argument("--at", default="HEAD", help="the commit to show the control pair on (default: HEAD)")
    diff_cmd = sub.add_parser("diff")
    diff_cmd.add_argument("patch", type=Path, help='a patch as `git diff` prints it; "-" reads stdin')
    diff_cmd.add_argument("--tree", default=".", help="the code the patch applies to (default: here)")
    args = parser.parse_args(argv)
    if args.command == "lookup" and args.log and not (args.run and args.arm):
        parser.error("--log needs --run and --arm")

    if args.command == "init":
        connect(args.db, create=True)
        print(f"made {args.db}")
        return 0
    try:
        db = connect(args.db, read_only=args.command in ("lookup", "diff"))
    except sqlite3.OperationalError as error:
        sys.exit(f"{args.db}: {error}. Make a store with init first.")
    try:
        if args.command == "refresh":
            marked = refresh(db, args.at)
            for m in marked:
                print(f"suspect {m['id']}: {', '.join(m['changed'])} changed at {m['at'][:12]}")
            print(f"marked {len(marked)} entries suspect")
            return 0
        if args.command == "check":
            result = recheck(db, args.id, args.at)
            print(("passed" if result["passed"] else "failed") + f" {args.id}: {result['reason']}")
            return 0 if result["passed"] else 1
        if args.command == "diff":
            answer = diff(db, sys.stdin.read() if str(args.patch) == "-" else args.patch.read_text(), args.tree)
            print(answer["text"])
            return 1 if answer["warned"] else 0
    except (ValueError, subprocess.CalledProcessError) as error:
        print(getattr(error, "stderr", None) or error, file=sys.stderr)
        return 2
    if args.command == "lookup":
        marks = MARKS
        if args.marks:
            data = json.loads(args.marks.read_text())
            marks = {k: float(data[k]) for k in MARKS}
        answer = lookup(db, sys.stdin.read() if args.error == "-" else args.error, args.trigger, args.tree, marks)
        if args.log:
            log_lookup(args.log, args.run, args.arm, args.stage or ("plan" if args.trigger == "plan" else "work"),
                       args.trigger, answer)
        print(answer["text"])
        return 0
    if args.command == "rebuild":
        n = rebuild(db)
        print(f"rebuilt {n} entries from {db.execute('SELECT count(*) FROM events').fetchone()[0]} events")
        return 0
    try:
        result = add(db, json.loads(args.entry.read_text()), set(filter(None, args.found.split(","))))
    except ValueError as error:
        print(f"bad entry: {error}", file=sys.stderr)
        return 2
    except RuntimeError as error:
        print(error, file=sys.stderr)
        return 3
    print(json.dumps(result, indent=2))
    return 0 if result["stored"] else 1


if __name__ == "__main__":
    sys.exit(main())
