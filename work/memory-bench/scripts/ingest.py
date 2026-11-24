#!/usr/bin/env -S uv run --quiet --script
# /// script
# requires-python = ">=3.12"
# ///
"""Turn mined finds into lessons (PLAN.md §5b, step R2). Each find is done once; re-runs do only new ones.

    scripts/ingest.py [--index mined/index.db] [--store stores/sessions.db] [--lanes 4] [--only ID,..]

For each hard find in the mining index (scripts/mine.py) without a record in mined/lessons/<id>.json:
    1. draft   Sonnet reads the session from the first error to the pass (the find's `span`) and fills the fixed
               form: cause, fix, failed approaches (later the do-not-apply warnings), or `usable: false` with why.
               It never writes the error: the symptom is the find's first error, word for word. It runs like B1:
               the clean claude-config, a temp folder outside this repo, no tools.
    2. check   only when a commit followed the pass and is in a repo on this Mac. The check re-runs the runner parts
               of the first failing command as typed (runner_script: jest, vitest, tsc, eslint, pytest..., with their
               plain output filters; never cd, git, edits or anything else) in a `git archive` of the commit, with
               node_modules linked from the repo. It fires (exit 1) when the output shows a failure the way mine.py
               reads one (mine.FAIL_TEXT). bad = the commit's parent, good = the commit. It is kept only if at bad it
               fires with the symptom's own template, so it fires for this error and the lookup's verify gate can
               pass. Most errors never reached a commit (the fix came before the first commit), so most finds get none.
    3. gate    mem.add: scrub, duplicates, control pair, review by Opus (never the author). With a check that holds
               the lesson is verified; without one, or when the control pair fails, it is an unverified seed, which a
               lookup only ever shows as a candidate.
The store (stores/sessions.db, gitignored) holds every mined lesson; provenance.started lets R3 keep only those from
before its cut-off. The per-find record keeps the draft, its cost and the gate's result.
"""

import argparse
import json
import os
import re
import shlex
import sqlite3
import subprocess
import sys
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(HERE / "memory"), str(HERE / "scripts")]
import mem  # noqa: E402
import mine  # noqa: E402

INDEX = HERE / "mined" / "index.db"
LESSONS = HERE / "mined" / "lessons"
STORE = HERE / "stores" / "sessions.db"
SONNET = "claude-sonnet-5-5"
LINE_CHARS, SPAN_CHARS = 2000, 80_000  # per block, and for the whole excerpt Sonnet reads

FORM = {
    "type": "object",
    "additionalProperties": False,
    "required": ["usable", "why_not", "cause", "fix", "failed_approaches"],
    "properties": {
        "usable": {"type": "boolean"},
        "why_not": {"type": "string"},
        "cause": {"type": "string"},
        "fix": {"type": "string"},
        "failed_approaches": {"type": "array", "items": {
            "type": "object", "additionalProperties": False, "required": ["approach", "why_failed"],
            "properties": {"approach": {"type": "string"}, "why_failed": {"type": "string"}}}},
    },
}

DRAFT = """Below is part of a saved Claude Code session, from the moment a check first failed to the moment it \
passed. Write the lesson to store in a memory of solved problems, so that someone who later meets the same error is \
told its cause and fix, and warned off what did not work.

- cause: the root cause in this code, specific enough to act on (which file, value or rule), in 1-3 sentences.
- fix: the change that made the check pass, in 1-3 sentences, naming files and functions.
- failed_approaches: each change or attempt in the excerpt that did not fix it, and why it failed. Empty if none.
- usable: false when the excerpt shows no single cause and fix: the failure was not about the code (a flaky test, \
the environment, a tool error), several unrelated problems were fixed at once, or the fix is not in the excerpt. \
Then say why in why_not, and leave the other fields short.

Do not copy the error text: it is stored with the lesson word for word. Plain text, no Markdown.

Project: {project}.{commit}

The first error, as the check printed it:

{error}

The session excerpt (long blocks shortened):

{span}
"""

# --- 1. draft


def cut(text: str, limit: int = LINE_CHARS) -> str:
    return text if len(text) <= limit else text[:limit] + f" [... {len(text) - limit} more characters]"


def span_text(path: str, start: int, end: int, limit: int = SPAN_CHARS) -> str:
    """The stream's real turns between lines start and end: what was said, each tool call and each result."""
    parts = []
    with open(path, errors="replace") as fh:
        for n, line in enumerate(fh, 1):
            if n > end:
                break
            if n < start or ('"assistant"' not in line and '"user"' not in line):
                continue
            rec = json.loads(line)
            msg = rec.get("message")
            if rec.get("type") not in ("assistant", "user") or not isinstance(msg, dict):
                continue
            content = msg.get("content")
            if isinstance(content, str):
                parts.append(f"[{rec['type']}] {cut(content)}")
                continue
            for b in content if isinstance(content, list) else []:
                kind = b.get("type") if isinstance(b, dict) else None
                if kind == "text":
                    parts.append(f"[{rec['type']}] {cut(b.get('text', ''))}")
                elif kind == "tool_use":
                    parts.append(f"[{b.get('name')}] {cut(json.dumps(b.get('input'), ensure_ascii=False))}")
                elif kind == "tool_result":
                    parts.append(f"[result{' error' if b.get('is_error') else ''}] {cut(mine.text_of(b.get('content')))}")
    text = "\n".join(parts)
    if len(text) > limit:  # the first error is at the start and the fix just before the pass, at the end
        head = limit * 3 // 10
        text = text[:head] + f"\n[... {len(text) - limit} characters left out ...]\n" + text[-(limit - head):]
    return mem.scrub(text, Counter(), mem.secret_env())


def draft(find: dict) -> dict:
    commit = f" After the pass this commit was made: {find['commit']['subject']}" if find.get("commit") else ""
    prompt = DRAFT.format(project=find["project"], commit=commit, error=find["first_error"]["output"],
                          span=span_text(find["path"], *find["span"]))
    with tempfile.TemporaryDirectory(prefix="mb-ingest-") as cwd:
        try:
            done = subprocess.run(
                ["claude", "-p", "--model", SONNET, "--output-format", "json", "--json-schema", json.dumps(FORM),
                 "--tools", "", "--strict-mcp-config", "--disable-slash-commands", "--no-session-persistence"],
                input=prompt, cwd=cwd, capture_output=True, text=True, timeout=900,
                env={**os.environ, "CLAUDE_CONFIG_DIR": str(mem.CONFIG)})
            reply = json.loads(done.stdout)
        except (subprocess.TimeoutExpired, json.JSONDecodeError) as error:
            reply = {"is_error": True, "result": str(error)[:500]}
    return {"model": SONNET, "lesson": reply.get("structured_output"), "usage": reply.get("usage"),
            "cost_usd": reply.get("total_cost_usd"), "prompt_chars": len(prompt),
            "error": None if reply.get("structured_output") else str(reply.get("result"))[:500]}


# --- 2. check

RUNNERS = {"jest", "vitest", "tsc", "eslint", "pytest", "mypy", "ruff"}
FILTERS = {"grep", "egrep", "head", "tail", "sort", "uniq", "wc", "cut", "tr"}
PUNCT = set("();<>|&")
WRAP = """import re, subprocess, sys
done = subprocess.run(["bash", "-c", sys.argv[1]], capture_output=True, text=True)
out = done.stdout + done.stderr
sys.stdout.write(out)
sys.exit(1 if re.search(sys.argv[2], out, re.M) else 0)"""


def runner(words: list[str]) -> str | None:
    """The test or build runner a command's words start, through npx, uv run or python -m wrappers."""
    rest = list(words)
    while rest:
        name = rest[0].rsplit("/", 1)[-1]
        if name in RUNNERS:
            return name
        if name in ("npx", "bunx") or rest[:2] == ["uv", "run"] or re.fullmatch(r"python[\d.]*", name):
            rest = rest[2:] if name == "uv" else rest[1:]
            while rest and rest[0].startswith("-") and rest[0] != "-m":
                rest = rest[2:] if rest[0] == "--with" else rest[1:]
            if rest and rest[0] == "-m":
                rest = rest[1:]
            continue
        return None
    return None


def runner_script(command: str) -> str | None:
    """The runner parts of a shell command as a bash script that is safe to run in a copy: env assignments, and each
    pipeline whose command is a test or build runner, with stderr merged and its plain output filters (FILTERS) kept.
    cd, git, edits and every other command are dropped. None if no runner is left.
    shortcut: shlex, not a real shell parser; a quoted lone `|`, or a `$VAR` or `$(...)` in a runner's arguments, comes out wrong,
    which makes the check not fire, so the find becomes a seed."""
    lex = shlex.shlex(command.replace("\\\n", " ").replace("\n", " ; "), posix=True, punctuation_chars=True)
    lex.whitespace_split = True
    try:
        tokens = list(lex)
    except ValueError:  # unbalanced quotes
        return None
    statements, stages, skip = [], [[]], False
    for tok in tokens:
        if skip:
            skip = False
        elif set(tok) <= PUNCT and ("<" in tok or ">" in tok):  # a redirect: drop it, its target, and an fd before it
            if stages[-1] and stages[-1][-1].isdigit():
                stages[-1].pop()
            skip = True
        elif tok in ("|", "|&"):
            stages.append([])
        elif set(tok) <= PUNCT:  # && || ; & and parentheses end a statement
            statements.append(stages)
            stages = [[]]
        else:
            stages[-1].append(tok)
    statements.append(stages)

    lines = []
    for stages in statements:
        words = stages[0]
        while words:
            if m := re.fullmatch(r"([A-Za-z_]\w*)=(.*)", words[0], re.S):
                value = re.sub(r'(["\\`])', r"\\\1", m[2])
                lines.append(f'export {m[1]}="{value}"')
                words = words[1:]
            elif words[0] in ("export", "time", "env", "nohup", "command", "caffeinate") or words[0].startswith("-"):
                words = words[1:]
            elif words[0] == "timeout":
                words = words[2:]
            else:
                break
        if not runner(words):
            continue
        pipeline = [shlex.join(words) + " 2>&1"]
        for stage in stages[1:]:
            if not stage or stage[0] not in FILTERS:
                break
            pipeline.append(shlex.join(stage))
        lines.append(" | ".join(pipeline))
    return "\n".join(lines) if any(not line.startswith("export ") for line in lines) else None


def repo_of(sha: str, folders: list[str]) -> tuple[str, str] | tuple[None, None]:
    """The first folder's repo that holds the commit (a removed worktree's commits live on in its main repo)."""
    for folder in folders:
        if not folder or not Path(folder).is_dir():
            continue
        top = subprocess.run(["git", "-C", folder, "rev-parse", "--show-toplevel"], capture_output=True, text=True).stdout.strip()
        full = top and subprocess.run(["git", "-C", top, "rev-parse", "-q", "--verify", f"{sha}^{{commit}}"],
                                      capture_output=True, text=True).stdout.strip()
        if full:
            return top, full
    return None, None


def control(find: dict) -> tuple[dict | None, str]:
    """The check for the write gate's control pair, or None and why there is none."""
    commit = find.get("commit")
    if not commit:
        return None, "no commit after the pass"
    folder = find["check"].split(" :: ")[0]
    repo, good = repo_of(commit["sha"], [commit["folder"], find["cwd"], folder])
    if not repo:
        return None, f"commit {commit['sha']} is in no repo on this Mac"
    bad = subprocess.run(["git", "-C", repo, "rev-parse", "-q", "--verify", f"{good}^"], capture_output=True, text=True).stdout.strip()
    script = runner_script(find["first_error"]["command"])
    if not bad or not script:
        return None, "the fix commit has no parent" if not bad else "the first failing command runs no test or build runner"
    prelude = f"ln -s {shlex.quote(repo + '/node_modules')} node_modules\n" if Path(repo, "node_modules").is_dir() else ""
    rel = os.path.relpath(folder, commit["folder"])
    if rel != "." and not rel.startswith(".."):  # the check ran below the folder the commit was made in
        prelude += f"cd {shlex.quote(rel)} || exit 3\n"
    check = {"repo": repo, "bad": bad, "good": good, "timeout": 900,
             "cmd": ["python3", "-c", WRAP, prelude + script, mine.FAIL_TEXT.pattern]}
    code, out = mem.run_check(check, bad)
    want = mem.template(find["first_error"]["output"])
    if code == 1 and mem.template(out) == want:
        return check, "control pair checked"
    what = "does not fire" if code == 0 else f"fires with another error ({mem.template(out)[:150]})" if code == 1 \
        else f"does not run ({out.strip()[-150:]})"
    return None, f"at the fix commit's parent {bad[:12]} the check {what}"


# --- 3. gate


def provenance(find: dict) -> dict:
    return {"find": find["id"], "project": find["project"], "session_id": find["session_id"], "agent": find["agent"],
            "started": find["started"], "solved": find["solved"], "check": find["check"], "hard": find["hard"],
            "commit": find["commit"] and find["commit"]["sha"]}


def gate(db: sqlite3.Connection, find: dict, lesson: dict, review=mem.review) -> dict:
    entry = {"symptom": find["first_error"]["output"], "cause": lesson["cause"], "fix": lesson["fix"],
             "failed_approaches": lesson["failed_approaches"], "author_model": SONNET, "source": "session",
             "provenance": provenance(find)}
    check, why = control(find)
    if check:
        result = mem.add(db, {**entry, "check": check}, review=review)
        if result["stored"] or result["step"] != "control_pair":
            return {**result, "check": why}
        why = f"control pair refused: {result['reason'][:300]}"
    return {**mem.add(db, entry, review=review), "check": why}


def ingest_one(find: dict, store: Path, write_draft=draft, review=mem.review) -> dict:
    path = LESSONS / f"{find['id']}.json"
    record = json.loads(path.read_text()) if path.exists() else {"id": find["id"]}
    if "gate" in record:
        return record
    if not (record.get("draft") or {}).get("lesson"):
        record["draft"] = write_draft(find)
    lesson = record["draft"]["lesson"]
    if lesson and not lesson["usable"]:
        record["gate"] = {"stored": False, "step": "draft", "reason": lesson["why_not"]}
    elif lesson:
        db = mem.connect(store)
        try:
            record["gate"] = gate(db, find, lesson, review)
        except (RuntimeError, ValueError) as error:  # no verdict, or a malformed entry: try again next run
            record["gate_error"] = str(error)[:500]
        finally:
            db.close()
    LESSONS.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(record, indent=1) + "\n")
    return record


def finds(index: Path, only: set[str]) -> list[dict]:
    db = sqlite3.connect(index.resolve().as_uri() + "?mode=ro", uri=True)
    rows = [json.loads(b) for (b,) in db.execute("SELECT body FROM finds WHERE hard = 1 ORDER BY started")]
    return [r for r in rows if not only or r["id"] in only]


def summary(records: list[dict]) -> str:
    tally = Counter()
    for r in records:
        g = r.get("gate")
        tally["drafted"] += bool((r.get("draft") or {}).get("lesson"))
        tally[("stored " + g["status"]) if g and g["stored"] else f"refused at {g['step']}" if g else "not done"] += 1
        tally["with a control pair"] += bool(g and g["stored"] and g.get("check") == "control pair checked")
    cost = sum((r.get("draft") or {}).get("cost_usd") or 0 for r in records)
    return f"{len(records)} finds: " + ", ".join(f"{k} {v}" for k, v in sorted(tally.items())) + f"; drafting ${cost:.2f}"


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--index", type=Path, default=INDEX)
    ap.add_argument("--store", type=Path, default=STORE)
    ap.add_argument("--lanes", type=int, default=4)
    ap.add_argument("--only", default="", help="comma-separated find ids")
    args = ap.parse_args(argv)
    if not args.store.exists():
        mem.connect(args.store, create=True).close()
    todo = finds(args.index, set(filter(None, args.only.split(","))))
    with ThreadPoolExecutor(args.lanes) as pool:
        records = list(pool.map(lambda f: ingest_one(f, args.store), todo))
    for r in records:
        g = r.get("gate")
        print(f"{r['id']}: " + (f"stored {g['status']} ({g['check']})" if g and g["stored"] else
                                f"refused at {g['step']}: {g['reason'][:200]}" if g else
                                f"not done: {r.get('gate_error') or r['draft'].get('error')}"), flush=True)
    print(summary(records))
    return 0 if all("gate" in r for r in records) else 1


if __name__ == "__main__":
    sys.exit(main())
