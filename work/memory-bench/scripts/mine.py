#!/usr/bin/env -S uv run --quiet --script
# /// script
# requires-python = ">=3.12"
# ///
"""Find solved hard problems in Claude Code's saved sessions (PLAN.md §5b, step R1). A script, no AI.

    scripts/mine.py [--root ~/.claude/projects] [--index mined/index.db]   read new or changed session files
    scripts/mine.py --report [--index ...]                                 the finds per project (reads nothing else)

A stream is one saved file: a session `<project>/<session>.jsonl`, or a helper's `<session>/subagents/agent-*.jsonl`.
Only real turns are read (`api-request-blob` records re-send old messages). Each Bash call is paired with its result:
    fail     marked is_error with "Exit code N", or exit 0 with a failed test, a traceback or a failed build in the
             output (FAIL_TEXT; `pytest ... | tail` exits with tail's 0)
    pass     exit 0 and none of those; behind a `| grep` filter, only if a success line shows (SUCCESS)
    neither  interrupted, in the background, refused (permission, hook, timeout), a final grep that matched nothing,
             or a command that switches code versions (git stash/checkout/restore...: a red check on purpose)
A check is what a command runs (check_key): its folder after any `cd`, and each runner command of the chain without
flags, redirects and output filters. Commands that only look at or move things (ls, cat, grep, git, curl...: INSPECT)
and ad-hoc scripts (heredocs, loops, python -c) are not checks. A solved problem: a check fails, fails again or not,
then passes. A pass ends a problem when it runs the same or wider targets (covers: `jest src/a` ends `jest
src/a/x.test.ts -t "name"`); a failure is a failed attempt of an open problem with the same runners whose check covers
it or is covered by it. A problem with no re-run for 3 hours (GAP) is dropped, not solved. It is hard (the PDF's
definition) when it has 2 or more failed attempts, a stronger model (haiku < sonnet < opus < fable) made a call
before it passed, or the check is a build (tsc counts). Every solved problem is kept; a find is a hard one.

Recorded per solved problem: project, stream, session, helper id, cwd, gitBranch, times; the first error word for
word (the full output, from tool-results/ when Claude Code moved it there); each failed attempt (its output, the
files edited and the other commands run before it); the command that passed and what changed just before it; the
first `git commit` that succeeded within 100 events after it in the check's repo, with its sha from the commit line
or a `git log --oneline` after it; and `span`, the stream's line numbers from the first error to the pass, so
ingest.py (R2) can read that part of the session. Text is scrubbed with the store's own secret rules (mem.scrub)
before it is written.

Never read (PLAN.md §5b): any stream holding the text "memory-bench", or whose parent session does. That is every
session that worked in work/memory-bench/ or on the memory-bench branch, so the planted bugs' fixes can't leak in.
The benchmark's own runs use their own CLAUDE_CONFIG_DIR and never appear under ~/.claude/projects.

The index (mined/index.db, gitignored, never leaves this Mac) remembers each file's size and mtime, so a re-run reads
only new or grown files; a grown file's finds are replaced, and find ids (stream + first error's line) stay stable.
"""

import argparse
import hashlib
import json
import re
import sqlite3
import sys
from collections import Counter, defaultdict
from datetime import datetime, timedelta, timezone
from functools import cache
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(HERE / "memory")]
import mem  # noqa: E402  (the store's secret scrubber and error-line finder)

ROOT = Path.home() / ".claude" / "projects"
INDEX = HERE / "mined" / "index.db"
SKIP_MARK = b"memory-bench"
SCHEMA = """
CREATE TABLE IF NOT EXISTS files (path TEXT PRIMARY KEY, project TEXT, size INTEGER, mtime_ns INTEGER,
    skipped TEXT, runs INTEGER, read_at TEXT);
CREATE TABLE IF NOT EXISTS finds (id TEXT PRIMARY KEY, path TEXT, project TEXT, started TEXT, hard INTEGER, body TEXT);
"""

RANK = {"haiku": 1, "sonnet": 2, "opus": 3, "fable": 4}  # shortcut: family only, opus-4-8 = opus-5-5; add versions if needed
EDITS = {"Edit", "Write", "MultiEdit", "NotebookEdit"}
INSPECT = set("""ls cat head tail grep egrep rg find fd wc sed awk echo printf git gh sleep ps pgrep which type test [ [[
stat file du df open pwd diff cmp jq sort uniq cut tr curl wget lsof kill pkill sqlite3 psql osascript tree readlink
realpath basename dirname shasum sha256sum md5 date true false tmux mkdir cp mv rm touch chmod ln tee xargs column
source exit set unset wait""".split())
# Heredocs, loops and one-liners (python -c, node -e) are ad-hoc scripts, not checks.
SCRIPTED = re.compile(r"<<|(?:^|[;&|\n]\s*)(?:for|while|until|if|case)\s|\b(?:python3?|node|ruby|perl) -[ce]\b")
QUOTED = re.compile(r"\"(?:\\.|[^\"\\])*\"|'[^']*'")
CHAIN = re.compile(r"\s*(?:&&|\|\||;|\n)\s*")
ASSIGN = re.compile(r"(?:export +)?([A-Za-z_]\w*)=(\S*)")
VAR = re.compile(r"\$\{?([A-Za-z_]\w*)\}?")
PREFIX = re.compile(r"^(?:export +|[A-Za-z_]\w*=\S* +|time +|nohup +|timeout \S+ +|env +|caffeinate(?: -\w+)* +)")
WRAPPER = re.compile(r"^(?:npx|bunx|pnpm exec|uv run|poetry run|python3? -m) +")
GREP_LAST = re.compile(r"\|\s*grep\b[^|]*$")
SUCCESS = re.compile(r"\b\d+ passed\b|\bPASS\b|^ok\s|✓|\b0 (?:errors?|failed|problems?)\b", re.M)
# Runs another version on purpose (a red check: undo the fix, see the test fail, put it back).
SWITCHES = re.compile(r"\bgit (?:-C \S+ )?(?:stash|checkout|switch|restore|revert|apply (?:-R|--reverse))\b")
BUILD = re.compile(r"\b(?:build|tsc|compile|xcodebuild|webpack|assemble\w*)\b")
FAIL_TEXT = re.compile(r"Traceback \(most recent call last\)|^=*\s*(?:\d+ \w+, )*\d+ (?:failed|errors?)\b.*\bin [\d.]+s\b"
                       r"|^FAILED \S|\berror TS\d+:|^npm ERR!|^error(?:\[E\d+\])?: |^\s*FAIL\s+\S"
                       r"|^\s*Tests?:?\s+.*\b\d+ failed|^\s*Test Files\s+\d+ failed|^make(?:\[\d+\])?: \*\*\*"
                       r"|✖ \d+ problems? \([1-9]\d* errors?|Build failed|BUILD FAILED|Failed to compile"
                       r"|Compilation failed", re.M)
COMMIT = re.compile(r"^\[(\S+)(?: \([^)]*\))? ([0-9a-f]{7,40})\] (.*)$", re.M)
LOGGED = re.compile(r"^()([0-9a-f]{7,40}) (.+)$", re.M)  # `git commit -q ... && git log --oneline -1`
EXIT = re.compile(r"Exit code (\d+)\n?")
GIT_DIR = re.compile(r"(?:^|[;&|(]\s*)cd\s+(\S+)|\bgit\s+-C\s+(\S+)")
HEADLINE = re.compile(r"error|Error|Exception|✕|×|FAIL|failed|^● (?!Console)|assert|panic:")
GAP = timedelta(hours=3)  # an open problem with no re-run for this long is dropped, not solved weeks later
COMMIT_WINDOW = 100  # shortcut: events after the pass; a later commit is other work. Raise if R2 misses fix commits


def check_key(cmd: str, cwd: str) -> tuple[str, tuple] | None:
    """The check a command runs, as (key, (folder, parts)), or None when it only looks at or moves things.

    Each part is one runner command of the chain: (runner, its plain words, its paths), without flags, redirects and
    output filters. So `cd app && ls; npx jest --ci src/a 2>&1 | grep Tests:` and `npx jest src/a | tail` are one
    check, and `jest src/a` covers `jest src/a/x.test.ts -t "name"` (see covers).
    shortcut: chains split on && || ; after quoted text is hashed, not by a real shell parser.
    """
    if SCRIPTED.search(cmd):
        return None
    # A quoted word stays (unquoted); quoted text with spaces or shell signs becomes a short hash, so its && and |
    # don't split the chain but `-k "a or b"` and `-k "a or c"` stay apart.
    cmd = QUOTED.sub(lambda m: m[0][1:-1] if re.fullmatch(r"[\w./@:=+,$~-]*", m[0][1:-1])
                     else "q" + hashlib.sha256(m[0].encode()).hexdigest()[:6], cmd.replace("\\\n", " "))
    where, parts, shown, names = cwd or "/", [], [], {}
    for seg in CHAIN.split(cmd.strip()):
        seg = VAR.sub(lambda m: names.get(m[1], m[0]), seg.split("|")[0].strip(" ()"))
        if m := ASSIGN.fullmatch(seg):
            names[m[1]] = m[2]
            continue
        while (shorter := PREFIX.sub("", seg, count=1)) != seg:
            seg = shorter
        if seg.startswith("cd "):
            where = str(Path(where, seg[3:].strip()))
            continue
        words = seg.split()
        seg = WRAPPER.sub("", " ".join(words[:1] and [words[0].rsplit("/", 1)[-1], *words[1:]]))
        words = [w for w in seg.split() if not w.startswith("-") and ">" not in w]
        if not words or words[0] in INSPECT:
            continue
        paths = tuple(sorted({re.sub(r"^\./|/(?:\.\.\.)?$", "", w) for w in words[1:] if is_path(w)} - {"", "."}))
        args = frozenset(w for w in words[1:] if not is_path(w))
        parts.append((words[0], args, paths))
        shown.append(" ".join(words))
    return (f"{where} :: {' && '.join(shown)}", (where, tuple(parts))) if parts else None


def runners(check: tuple) -> list[str]:
    return [part[0] for part in check[1]]


def is_path(word: str) -> bool:
    # shortcut: a bare folder name is a path only if it is a usual test folder; add names if R2 finds checks split
    return "/" in word or bool(re.search(r"\.[A-Za-z]{1,5}$", word)) or word in {"tests", "test", "src", "spec", "e2e"}


def covers(wide: tuple, narrow: tuple) -> bool:
    """Does a pass of check `wide` show that check `narrow` passes too? Same folder, and each of narrow's runner
    commands is run by wide with no extra plain words (a test name, a script) and over the same or wider paths."""
    if wide[0] != narrow[0]:
        return False

    def part(w, n):
        under = all(any(x == y or x.startswith(y + "/") for y in w[2]) for x in n[2])
        return w[0] == n[0] and w[1] <= n[1] and (not w[2] or (bool(n[2]) and under))
    return all(any(part(w, n) for w in wide[1]) for n in narrow[1])


def text_of(content) -> str:
    if isinstance(content, str):
        return content
    return "\n".join(b.get("text", "") for b in content or [] if isinstance(b, dict) and b.get("type") == "text")


def outcome(cmd: str, block: dict, tur) -> tuple[str, int, str] | None:
    """(fail|pass, exit code, output), or None when the result says nothing about the check."""
    out = text_of(block.get("content"))
    if SWITCHES.search(cmd):
        return None
    if isinstance(tur, dict):
        if tur.get("interrupted") or tur.get("backgroundTaskId"):
            return None
        moved = tur.get("persistedOutputPath")
        if moved and Path(moved).is_file():
            out = Path(moved).read_text(errors="replace")
    if block.get("is_error"):
        m = EXIT.match(out)
        if not m:
            return None  # refused, cancelled, timed out: no exit code to read
        code, out = int(m[1]), out[m.end():]
        if code == 1 and GREP_LAST.search(cmd):
            return None  # the final grep matched nothing (`grep -c "error TS"` prints 0 and exits 1)
        return "fail", code, out
    if FAIL_TEXT.search(out):
        return "fail", 0, out
    if re.search(r"\|\s*grep\b", CHAIN.split(cmd.strip())[-1]) and not SUCCESS.search(out):
        return None  # a grep filter can hide the failure, so a pass needs a success line
    return "pass", 0, out


def at(ev: dict) -> datetime | None:
    return datetime.fromisoformat(ev["time"]) if ev.get("time") else None


def headline(output: str) -> str:
    """The output's first line that looks like the failure, for the report (ingest reads the whole output)."""
    lines = [line.strip() for line in mem.canonical(output).splitlines() if line.strip()]
    return next((line for line in lines if HEADLINE.search(line)), mem.error_line(output))


def model_rank(model: str | None) -> int:
    return next((r for name, r in RANK.items() if name in (model or "")), 0)


def events_of(path: Path) -> tuple[list[dict], dict]:
    """The stream's Bash calls and edits, in order, plus its session facts."""
    events, calls, facts = [], {}, {}
    with path.open(errors="replace") as fh:
        for line_no, line in enumerate(fh, 1):
            if '"tool_use"' not in line and '"tool_result"' not in line:
                continue
            rec = json.loads(line)
            msg = rec.get("message")
            # Only real turns: `api-request-blob` records re-send old messages, with their tool results, as copies.
            if rec.get("type") not in ("assistant", "user") or not isinstance(msg, dict) \
                    or not isinstance(msg.get("content"), list):
                continue
            for key in ("sessionId", "agentId"):
                facts.setdefault(key, rec.get(key))
            where = {"line": line_no, "time": rec.get("timestamp"), "cwd": rec.get("cwd"), "branch": rec.get("gitBranch")}
            for block in msg["content"]:
                if not isinstance(block, dict):
                    continue
                if block.get("type") == "tool_use":
                    inp = block.get("input") or {}
                    if block.get("name") == "Bash" and isinstance(inp.get("command"), str):
                        calls[block.get("id")] = {**where, "command": inp["command"], "model": msg.get("model")}
                    elif block.get("name") in EDITS:
                        events.append({**where, "kind": "edit", "file": inp.get("file_path") or inp.get("notebook_path")})
                elif block.get("type") == "tool_result" and block.get("tool_use_id") in calls:
                    call = calls.pop(block["tool_use_id"])
                    result = outcome(call["command"], block, rec.get("toolUseResult"))
                    key, check = check_key(call["command"], call["cwd"]) or (None, None)
                    ev = {**call, "kind": "bash", "line": line_no, "time": rec.get("timestamp") or call["time"], "key": key,
                          "check": check}
                    if result:
                        ev["outcome"], ev["exit"], ev["output"] = result
                    events.append(ev)
    return events, facts


def between(events: list[dict], start: int, end: int) -> dict:
    """What happened after event `start` and before event `end`: files edited, other commands run."""
    edited, commands = [], []
    for ev in events[start + 1:end]:
        if ev["kind"] == "edit" and ev["file"] not in edited:
            edited.append(ev["file"])
        elif ev["kind"] == "bash":
            commands.append(ev["command"][:300])
    return {"edited": edited, "commands": commands[:20]}  # shortcut: 20 commands; ingest reads the span for the rest


def same_tree(a: str, b: str) -> bool:
    return a == b or a.startswith(b.rstrip("/") + "/") or b.startswith(a.rstrip("/") + "/")


def commit_after(events: list[dict], start: int, folder: str) -> dict | None:
    """The first commit that succeeded soon after the pass, in the check's repo (same folder, above or below it)."""
    for n, ev in enumerate(events[start + 1:start + 1 + COMMIT_WINDOW], 1):
        if ev["kind"] == "bash" and "git commit" in ev["command"] and ev.get("outcome") == "pass":
            where = ev["cwd"] or "/"
            for m in GIT_DIR.finditer(ev["command"]):
                where = str(Path(where, (m[1] or m[2]).strip("'\"")))
            m = COMMIT.search(ev["output"]) or ("git log" in ev["command"] and LOGGED.search(ev["output"]))
            if same_tree(where, folder) and m:
                return {"sha": m[2], "branch": m[1] or None, "subject": m[3], "line": ev["line"], "time": ev["time"],
                        "folder": where, "calls_after": n}
    return None


def solved(events: list[dict]) -> list[dict]:
    """Each problem: a check fails, maybe fails again, then passes (the rules are in the module docstring)."""
    open_, episodes = [], []
    for i, ev in enumerate(events):
        if ev["kind"] != "bash" or not ev["check"] or "outcome" not in ev:
            continue
        if now := at(ev):
            open_ = [f for f in open_ if not (last := at(events[f[-1]])) or now - last <= GAP]
        if ev["outcome"] == "fail":
            mine = next((fails for fails in open_ if runners(events[fails[0]]["check"]) == runners(ev["check"])
                         and (covers(events[fails[0]]["check"], ev["check"])
                              or covers(ev["check"], events[fails[0]]["check"]))), None)
            mine.append(i) if mine else open_.append([i])
        else:
            for fails in [f for f in open_ if covers(ev["check"], events[f[0]]["check"])]:
                open_.remove(fails)
                episodes.append((events[fails[0]]["key"], fails, i))
    finds = []
    for key, fails, done in sorted(episodes, key=lambda e: e[1][0]):
        first, last = events[fails[0]], events[done]
        attempts = [{"line": events[i]["line"], "time": events[i]["time"], "exit": events[i]["exit"],
                     "output": events[i]["output"], **between(events, prev, i)} for prev, i in zip(fails, fails[1:])]
        models = list(dict.fromkeys(ev["model"] for ev in events[fails[0]:done + 1] if ev.get("model")))
        hard = [reason for reason, yes in (
            ("attempts", len(attempts) >= 2),
            ("stronger_model", max(map(model_rank, models), default=0) > model_rank(first["model"])),
            ("build", bool(BUILD.search(key)))) if yes]
        finds.append({
            "cwd": first["cwd"], "git_branch": first["branch"], "started": first["time"], "solved": last["time"],
            "check": key, "hard": hard, "models": models, "span": [first["line"], last["line"]],
            "first_error": {"line": first["line"], "time": first["time"], "command": first["command"],
                            "exit": first["exit"], "output": first["output"]},
            "failed_attempts": attempts,
            "passed": {"line": last["line"], "time": last["time"], "command": last["command"],
                       **between(events, fails[-1], done)},
            "commit": commit_after(events, done, first["check"][0])})
    return finds


@cache
def holds_mark(path: Path) -> bool:
    return path.is_file() and SKIP_MARK in path.read_bytes()


def connect(index: Path) -> sqlite3.Connection:
    index.parent.mkdir(parents=True, exist_ok=True)
    db = sqlite3.connect(index)
    db.executescript(SCHEMA)
    return db


def mine(root: Path, index: Path) -> Counter:
    db, tally, env = connect(index), Counter(), mem.secret_env()
    for path in sorted(root.glob("*/*.jsonl")) + sorted(root.glob("*/*/subagents/*.jsonl")):
        st = path.stat()
        if db.execute("SELECT 1 FROM files WHERE path = ? AND size = ? AND mtime_ns = ?",
                      (str(path), st.st_size, st.st_mtime_ns)).fetchone():
            tally["unchanged"] += 1
            continue
        project = path.relative_to(root).parts[0]
        parent = path.parent.parent.with_suffix(".jsonl") if path.parent.name == "subagents" else None
        skipped = "memory-bench" if holds_mark(path) or (parent and holds_mark(parent)) else None
        events, facts = ([], {}) if skipped else events_of(path)
        finds = [] if skipped else solved(events)
        with db:
            db.execute("DELETE FROM finds WHERE path = ?", (str(path),))
            for find in finds:
                body = mem.scrub_all({"id": None, "project": project, "path": str(path),
                                      "session_id": facts.get("sessionId"), "agent": facts.get("agentId"), **find},
                                     tally, env)
                body["id"] = hashlib.sha256(f"{path}:{find['span'][0]}".encode()).hexdigest()[:12]
                db.execute("INSERT INTO finds VALUES (?, ?, ?, ?, ?, ?)", (body["id"], str(path), project,
                           find["started"], int(bool(find["hard"])), json.dumps(body)))
            db.execute("INSERT OR REPLACE INTO files VALUES (?, ?, ?, ?, ?, ?, ?)",
                       (str(path), project, st.st_size, st.st_mtime_ns, skipped,
                        sum(1 for e in events if "outcome" in e), datetime.now(timezone.utc).isoformat()))
        tally["skipped" if skipped else "read"] += 1
        tally["solved"] += len(finds)
        tally["hard"] += sum(1 for f in finds if f["hard"])
    return tally


def report(index: Path) -> str:
    db = connect(index)
    lines = []
    files = {p: (n, s) for p, n, s in db.execute(
        "SELECT project, sum(skipped IS NULL), sum(skipped IS NOT NULL) FROM files GROUP BY project")}
    rows = [json.loads(b) for (b,) in db.execute("SELECT body FROM finds ORDER BY project, started")]
    by_project = defaultdict(list)
    for row in rows:
        by_project[row["project"]].append(row)
    head = f"{'project':<44} {'read':>5} {'skip':>5} {'solved':>6} {'hard':>5} {'2+try':>5} {'model':>5} {'build':>5} {'commit':>6}"
    lines += [head, "-" * len(head)]
    for project, (read, skip) in sorted(files.items()):
        finds = [r for r in by_project[project] if r["hard"]]
        count = Counter(reason for r in finds for reason in r["hard"])
        lines.append(f"{project[:44]:<44} {read:>5} {skip:>5} {len(by_project[project]):>6} {len(finds):>5} "
                     f"{count['attempts']:>5} {count['stronger_model']:>5} {count['build']:>5} "
                     f"{sum(1 for r in finds if r['commit']):>6}")
    lines.append("read/skip: session files (with helpers) read or skipped as memory-bench; solved: fail then pass of one "
                 "check; hard: 2+ failed attempts, a stronger model, or a build; commit: a hard find with a commit after it")
    for project, found in by_project.items():
        found = [r for r in found if r["hard"]]
        if not found:
            continue
        lines += ["", f"{project}: {len(found)} hard finds"]
        for r in found:
            who = r["session_id"][:8] + (f"/{r['agent'][:8]}" if r["agent"] else "")
            commit = r["commit"]["sha"][:9] if r["commit"] else "-"
            error = headline(r["first_error"]["output"])
            lines += [f"  {r['id']}  {(r['started'] or '')[:16]}  {who:<17} {len(r['failed_attempts'])} failed  "
                      f"[{','.join(r['hard'])}]  commit {commit}",
                      f"      check: {r['check'].split(' :: ')[-1][:110]}",
                      f"      error: {error[:110]}"]
    return "\n".join(lines)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--root", type=Path, default=ROOT)
    ap.add_argument("--index", type=Path, default=INDEX)
    ap.add_argument("--report", action="store_true", help="print the finds per project; reads no session file")
    args = ap.parse_args()
    if args.report:
        print(report(args.index))
        return
    t = mine(args.root, args.index)
    secrets = sum(v for k, v in t.items() if k not in {"unchanged", "read", "skipped", "solved", "hard"})
    print(f"read {t['read']} files, skipped {t['skipped']} (memory-bench), {t['unchanged']} unchanged; "
          f"{t['solved']} solved problems, {t['hard']} hard; {secrets} secrets scrubbed -> {args.index}")


if __name__ == "__main__":
    main()
