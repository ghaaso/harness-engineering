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
"""

import argparse
import hashlib
import json
import os
import re
import sqlite3
import subprocess
import sys
import tempfile
from collections import Counter
from contextlib import contextmanager
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCHEMA = (HERE / "schema.sql").read_text()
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


def error_line(text: str) -> str:
    lines = [CI_STAMP.sub("", ANSI.sub("", line)).rstrip() for line in text.splitlines()]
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


def run_check(check: dict, commit: str) -> tuple[int | None, str]:
    """Runs the check on a fresh export of `commit`. Returns its exit code (None if it couldn't run) and output tail."""
    with tempfile.TemporaryDirectory(prefix="mem-check-") as tmp:
        tree = subprocess.run(["git", "-C", check["repo"], "archive", commit], capture_output=True)
        if tree.returncode:
            return None, tree.stderr.decode(errors="replace").strip()
        subprocess.run(["tar", "-x", "-C", tmp], input=tree.stdout, check=True)
        for rel, text in check.get("files", {}).items():
            path = Path(tmp, rel)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        try:
            done = subprocess.run(check["cmd"], cwd=tmp, env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1"},
                                  capture_output=True, text=True, timeout=check.get("timeout", 600))
        except subprocess.TimeoutExpired:
            return None, f"ran over {check.get('timeout', 600)} s"
        except OSError as error:
            return None, str(error)
    return done.returncode, (done.stdout + done.stderr)[-1500:]


REVIEW = """You review a lesson before it is stored in a memory of solved coding problems. Another \
model wrote it after solving the problem. Try to refute it. Refute it if the cause does not explain \
the symptom, if the fix does not remove that cause or would do harm, if a failed approach would in \
fact have worked, or if the check could fire or stay quiet for a reason other than this cause. \
Uphold it only if you find nothing wrong.

Reply with one line: UPHELD, or REFUTED: and the reason.

"""


def ask(model: str, prompt: str) -> dict:
    # Run from a temp folder with the clean config, so no AGENTS.md, memory or MCP server steers the reply.
    with tempfile.TemporaryDirectory(prefix="mem-review-") as cwd:
        done = subprocess.run(
            ["claude", "-p", "--model", model, "--output-format", "json", "--tools", "",
             "--strict-mcp-config", "--no-session-persistence", "--disable-slash-commands"],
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


def connect(path: Path, create: bool = False) -> sqlite3.Connection:
    """Opens a store for writing. Only `create` may make the file, so a wrong path fails loudly."""
    db = sqlite3.connect(Path(path).resolve().as_uri() + ("?mode=rwc" if create else "?mode=rw"),
                         uri=True, isolation_level=None, timeout=30)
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
        footprint = [{"path": p, "blob": subprocess.run(["git", "-C", repo, "rev-parse", "-q", "--verify", f"{good}:{p}"],
                                                        capture_output=True, text=True).stdout.strip() or None}
                     for p in paths]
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
        append(db, entry_id, "reviewed", model, {"verdict": "upheld", "reason": verdict["reason"], "usage": verdict["usage"]})
        fold(db, [entry_id])
    status = db.execute("SELECT status FROM entries WHERE id = ?", (entry_id,)).fetchone()[0]
    return {**result, "stored": True, "status": status}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--db", type=Path, required=True)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("init")
    add_cmd = sub.add_parser("add")
    add_cmd.add_argument("entry", type=Path)
    add_cmd.add_argument("--found", default="", help="comma-separated entry ids this solve's lookups returned")
    sub.add_parser("rebuild")
    args = parser.parse_args(argv)

    if args.command == "init":
        connect(args.db, create=True)
        print(f"made {args.db}")
        return 0
    try:
        db = connect(args.db)
    except sqlite3.OperationalError as error:
        sys.exit(f"{args.db}: {error}. Make a store with init first.")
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
