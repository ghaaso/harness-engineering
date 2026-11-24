#!/usr/bin/env -S uv run --quiet --script
# /// script
# requires-python = ">=3.12"
# ///
"""Builds the memory's store files (PLAN.md §7A, step 5). Each phase resumes: work already on disk is kept.

    scripts/build_store.py solve [--lanes N] [--only ID,..]  B1: Opus solves each teaching sibling from its symptom
                                                             alone; writes stores/teach/<id>.json
    scripts/build_store.py chain                             clinic-lite branch `teach`: v0, then per teaching
                                                             sibling its bug and Opus's fix; its tip is v0's code
    scripts/build_store.py teach [--lanes N]                 each lesson through the write gate (control pair on
                                                             the chain, Fable review) into stores/master.db
    scripts/build_store.py fillers [--lanes N] [--need N]    scripted filler entries into stores/master.db
    scripts/build_store.py stores                            memory-0/100/300/1000.db, nested, from master.db

Teaching siblings: the one `teach` sibling of each test and calibration family (25). Opus works in a temp folder
outside this repo (so no AGENTS.md reaches it), with the clean claude-config, no subagents, no MCP, and only
Bash/Read/Edit/Write/Grep/Glob. Its checkout is v0 with the bug, squashed into one commit, so git history doesn't
give the bug away; the hidden test is never in it. A solve counts when the hidden test and the whole suite pass.
"""

import argparse
import ast
import functools
import json
import os
import random
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(HERE / "memory"), str(HERE / "scripts")]
import mem  # noqa: E402
import plant  # noqa: E402

BANK, CLINIC, STORES = HERE / "bank", HERE / "clinic-lite", HERE / "stores"
TEACH = STORES / "teach"
PYTHON = str(CLINIC / ".venv/bin/python")
PYTEST = [PYTHON, "-m", "pytest", "-q", "-p", "no:cacheprovider"]
TOOLS = "Bash,Read,Edit,Write,Grep,Glob"
SOLVE_TIMEOUT = 45 * 60
SIZES = (0, 100, 300, 1000)
FILLERS = 1000  # a few over 1,000 - 25, so a refused one never leaves the biggest store short

LESSON = {
    "type": "object",
    "additionalProperties": False,
    "required": ["cause", "fix", "failed_approaches", "commit_message"],
    "properties": {
        "cause": {"type": "string"},
        "fix": {"type": "string"},
        "failed_approaches": {"type": "array", "items": {
            "type": "object", "additionalProperties": False, "required": ["approach", "why_failed"],
            "properties": {"approach": {"type": "string"}, "why_failed": {"type": "string"}}}},
        "commit_message": {"type": "string"},
    },
}

PROMPT = """You are fixing a bug in clinic-lite, a small clinic back office (Python 3.12, Postgres 17, Alembic, \
pytest), in the current folder.

A test run failed with this output:

<output>
{symptom}
</output>

The test that printed this is not in this checkout, but the same bug also makes tests in tests/ fail. Find the \
root cause and fix it in the application code. Run the tests with `.venv/bin/python -m pytest -q` (Postgres is \
running at 127.0.0.1:55432, and each test session makes its own database). Do not commit, do not install \
anything, do not weaken or delete tests, and leave no scratch files behind.

When the whole suite passes, finish with a lesson for a memory of solved problems, so that the next person who \
meets this error fixes it faster:
- cause: the root cause, in plain words, specific to this code
- fix: what you changed, and why that removes the cause
- failed_approaches: each approach you tried, or seriously considered, that did not work or would have been \
wrong here, and why. An empty list if there were none.
- commit_message: a one-line commit message for your fix
"""


def manifests() -> list[dict]:
    return [json.loads(p.read_text()) for p in sorted((BANK / "manifest").glob("*.json"))]


def teaching() -> list[dict]:
    """The teaching siblings, in a fixed order, each with its family's manifest fields."""
    return [{**s, "family": m["family"], "kind": m["kind"], "path": BANK / s["dir"]}
            for m in manifests() for s in m["siblings"] if s["role"] == "teach"]


def sh(*args, cwd=None, input=None) -> str:
    return subprocess.run(args, cwd=cwd, input=input, capture_output=True, text=True, check=True).stdout


def workspace(sibling: dict) -> Path:
    """v0 with the sibling's bug, as a one-commit repo in a temp folder outside this repo."""
    ws = Path(tempfile.mkdtemp(prefix=f"mb-teach-{sibling['id']}-"))
    archive = subprocess.run(["git", "-C", CLINIC, "archive", plant.BASE], capture_output=True, check=True).stdout
    subprocess.run(["tar", "-x", "-C", ws], input=archive, check=True)
    sh("git", "init", "-q", cwd=ws)
    sh("git", "apply", str(sibling["path"] / "bug.patch"), cwd=ws)
    (ws / ".git/info/exclude").write_text(".venv\n")  # a symlink: .gitignore's `.venv/` only matches folders
    (ws / ".venv").symlink_to(CLINIC / ".venv")
    sh("git", "add", "-A", cwd=ws)
    sh("git", "-c", "user.name=clinic", "-c", "user.email=clinic@localhost", "commit", "-qm", "clinic-lite", cwd=ws)
    return ws


def changes(ws: Path) -> tuple[str, dict]:
    """Opus's edits: the patch from the bugged commit, and each changed file's text after (None if deleted)."""
    sh("git", "add", "-A", cwd=ws)
    patch = sh("git", "diff", "--cached", "--no-color", cwd=ws)
    after = {}
    for path in sh("git", "diff", "--cached", "--name-only", "-z", cwd=ws).split("\0"):
        if path:
            after[path] = (ws / path).read_text() if (ws / path).is_file() else None
    return patch, after


def solve_one(sibling: dict) -> dict:
    out = TEACH / f"{sibling['id']}.json"
    record = json.loads(out.read_text()) if out.exists() else {"id": sibling["id"], "attempts": []}
    if record.get("solved") or len(record["attempts"]) >= 2:
        return record
    symptom = json.loads((sibling["path"] / "symptom.json").read_text())["traceback"]
    hidden = (sibling["path"] / "test_regression.py").read_text()
    ws = workspace(sibling)
    started = time.time()
    try:
        done = subprocess.run(
            ["claude", "-p", "--model", mem.OPUS, "--output-format", "json", "--json-schema", json.dumps(LESSON),
             "--tools", TOOLS, "--allowedTools", TOOLS, "--strict-mcp-config", "--disable-slash-commands"],
            input=PROMPT.format(symptom=symptom), cwd=ws, capture_output=True, text=True, timeout=SOLVE_TIMEOUT,
            env={**os.environ, "CLAUDE_CONFIG_DIR": str(mem.CONFIG)})
        try:
            reply = json.loads(done.stdout)
        except json.JSONDecodeError:
            reply = {"is_error": True, "result": (done.stdout + done.stderr)[-2000:]}
    except subprocess.TimeoutExpired:
        reply = {"is_error": True, "result": f"ran over {SOLVE_TIMEOUT} s"}
    patch, after = changes(ws)
    check = {"repo": str(CLINIC), "cmd": PYTEST + ["tests/test_regression.py"], "files": {"tests/test_regression.py": hidden}}
    hidden_exit = mem.run_check(check, tree=ws)[0] if patch else None
    suite_exit, suite_out = mem.run_check({"repo": str(CLINIC), "cmd": PYTEST}, tree=ws) if patch else (None, "")
    shutil.rmtree(ws)
    attempt = {
        "minutes": round((time.time() - started) / 60, 1),
        "session_id": reply.get("session_id"), "is_error": reply.get("is_error"), "num_turns": reply.get("num_turns"),
        "usage": reply.get("usage"), "model_usage": reply.get("modelUsage"), "cost_usd": reply.get("total_cost_usd"),
        "lesson": reply.get("structured_output"), "result": None if reply.get("structured_output") else reply.get("result"),
        "patch": patch, "after": after, "hidden_exit": hidden_exit, "suite_exit": suite_exit,
        "suite_tail": suite_out.strip().splitlines()[-1:] if suite_out else [],
    }
    record["attempts"].append(attempt)
    record["solved"] = bool(attempt["lesson"]) and hidden_exit == 0 and suite_exit == 0
    TEACH.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(record, indent=1) + "\n")
    print(f"{sibling['id']}: {'solved' if record['solved'] else 'NOT solved'} in {attempt['minutes']} min"
          f" (hidden exit {hidden_exit}, suite exit {suite_exit}, ${attempt['cost_usd']})", flush=True)
    return solve_one(sibling) if not record["solved"] else record


def solve(args) -> int:
    todo = [s for s in teaching() if not args.only or s["id"] in args.only.split(",")]
    with ThreadPoolExecutor(args.lanes) as pool:
        records = list(pool.map(solve_one, todo))
    unsolved = [r["id"] for r in records if not r.get("solved")]
    print(f"{len(records) - len(unsolved)} of {len(records)} solved" + (f"; not solved: {unsolved}" if unsolved else ""))
    return 1 if unsolved else 0


def merge(ours: str | None, base: str | None, theirs: str | None, what: str) -> str | None:
    """One file's 3-way merge (None: no file). Raises ValueError on a conflict."""
    if ours == base:
        return theirs
    if theirs in (base, ours):
        return ours
    if None in (ours, base, theirs):
        raise ValueError(f"{what}: an added or deleted file conflicts")
    with tempfile.TemporaryDirectory(prefix="mb-merge-") as tmp:
        names = []
        for name, text in (("ours", ours), ("base", base), ("theirs", theirs)):
            Path(tmp, name).write_text(text)
            names.append(str(Path(tmp, name)))
        done = subprocess.run(["git", "merge-file", "-p", *names], capture_output=True, text=True)
    if done.returncode:
        raise ValueError(f"{what}: the change conflicts with the code there")
    return done.stdout


def commit_files(repo: str, files: dict, message: str, n: int) -> str | None:
    """Writes each {path: text} (None deletes) and commits; None if that changes nothing. Fixed names and dates,
    so the same inputs give the same commits."""
    for path, text in files.items():
        file = Path(repo, path)
        if text is None:
            file.unlink(missing_ok=True)
        else:
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(text)
    sh("git", "add", "-A", cwd=repo)
    if not sh("git", "diff", "--cached", "--name-only", cwd=repo).strip():
        return None
    when = f"2026-03-01T{n // 60:02d}:{n % 60:02d}:00Z"  # n < 1,440
    env = {**os.environ, "GIT_AUTHOR_DATE": when, "GIT_COMMITTER_DATE": when}
    subprocess.run(["git", "-c", "user.name=clinic", "-c", "user.email=clinic@localhost", "commit", "-qm", message],
                   cwd=repo, env=env, check=True)
    return sh("git", "rev-parse", "HEAD", cwd=repo).strip()


def solved(sibling: dict) -> dict:
    """The solve that counts, with its latest lesson (a revision's, if the review sent it back)."""
    record = json.loads((TEACH / f"{sibling['id']}.json").read_text())
    if not record.get("solved"):
        sys.exit(f"{sibling['id']} is not solved; run `build_store.py solve` first")
    attempt = record["attempts"][-1]
    return {**attempt, "lesson": attempt["revisions"][-1]["lesson"] if attempt.get("revisions") else attempt["lesson"]}


REVISE = """You fixed a bug in clinic-lite (Python 3.12, Postgres 17) and wrote a lesson for a memory of solved \
problems. Before it is stored, a reviewer tried to refute it, and did:

<refutation>
{reason}
</refutation>

Rewrite the lesson so that it is correct. Keep what was right; change or drop what the reviewer showed to be wrong. \
A failed approach must be one that really fails or does harm here.

The error as it first appeared:
<output>
{symptom}
</output>

Your fix:
<diff>
{patch}
</diff>

Your lesson:
<lesson>
{lesson}
</lesson>
"""


def revise(sibling: dict, solve: dict, symptom: str, reason: str) -> dict:
    """Opus (the author, no tools) rewrites its refuted lesson; kept in the solve record as a revision."""
    with tempfile.TemporaryDirectory(prefix="mb-revise-") as cwd:
        done = subprocess.run(
            ["claude", "-p", "--model", mem.OPUS, "--output-format", "json", "--json-schema", json.dumps(LESSON),
             "--tools", "", "--strict-mcp-config", "--disable-slash-commands"],
            input=REVISE.format(reason=reason, symptom=symptom, patch=solve["patch"],
                                lesson=json.dumps(solve["lesson"], indent=1)),
            cwd=cwd, capture_output=True, text=True, timeout=900, env={**os.environ, "CLAUDE_CONFIG_DIR": str(mem.CONFIG)})
    reply = json.loads(done.stdout)
    if not reply.get("structured_output"):
        raise RuntimeError(f"{sibling['id']}: the revision gave no lesson: {str(reply.get('result'))[:300]}")
    path = TEACH / f"{sibling['id']}.json"
    record = json.loads(path.read_text())
    record["attempts"][-1].setdefault("revisions", []).append(
        {"reason": reason, "lesson": reply["structured_output"], "usage": reply.get("usage"),
         "model_usage": reply.get("modelUsage"), "cost_usd": reply.get("total_cost_usd")})
    path.write_text(json.dumps(record, indent=1) + "\n")
    return reply["structured_output"]


def chain(args) -> int:
    """Branch `teach` of clinic-lite, which runs start from (7a): from v0, per teaching sibling a commit with its
    bug, a commit with Opus's fix under Opus's message, a `Tidy` commit that puts v0's text back when Opus wrote the
    fix differently, and a `Drop` commit for a file the bug added (a new migration 0007, which every migration
    sibling also adds). Decoys are left out. So the tip is exactly v0's code, the decoys of different families never
    pile up, and every bank patch made on v0 applies there. Each control pair is (bug, fix or tidy): its good side
    is v0's code, which is what each footprint finds at the tip, except for a dropped file."""
    pairs = {}
    with tempfile.TemporaryDirectory(prefix="mb-chain-") as repo:
        sh("git", "clone", "-q", "--no-checkout", str(CLINIC), repo)
        sh("git", "checkout", "-q", "-B", "teach", plant.BASE, cwd=repo)
        v0 = plant.base_text
        for n, s in enumerate(teaching()):
            spec = plant.load(BANK / "families" / f"{s['family']}.toml")
            slots = spec["sibling"][int(s["id"].rsplit("-", 1)[1]) - 1].get("slots", {})
            decoyed = plant.apply({}, spec["decoy"], slots, s["id"])
            planted = plant.apply(decoyed, spec["bug"], slots, s["id"])
            fixed = plant.apply(planted, spec["fix"], slots, s["id"]) if "fix" in spec else decoyed
            solve = solved(s)

            def undecoy(state: dict) -> dict:
                return {p: merge(t, decoyed[p], v0(p), f"{s['id']} {p}") if p in decoyed else t for p, t in state.items()}

            bug, opus = undecoy(planted), undecoy(solve["after"])
            target = {p: undecoy(fixed).get(p, v0(p)) for p in bug.keys() | opus.keys()}
            for p in target:  # the invariant this chain keeps: the tip is v0's code
                here = Path(repo, p).read_text() if Path(repo, p).is_file() else None
                if here != v0(p):
                    raise ValueError(f"{s['id']}: {p} at the tip is no longer v0's code")
            bad = commit_files(repo, bug, f"Change {', '.join(sorted(p for p in bug if bug[p] != v0(p)))}", 4 * n + 1)
            good = commit_files(repo, opus, solve["lesson"]["commit_message"], 4 * n + 2)
            tidy = commit_files(repo, target, f"Tidy {', '.join(sorted(p for p in target if target[p] != opus.get(p, bug.get(p))))}", 4 * n + 3)
            added = sorted(p for p, t in target.items() if v0(p) is None and t is not None)
            commit_files(repo, dict.fromkeys(added), f"Drop {', '.join(added)}", 4 * n + 4)
            if not (bad and good):
                raise ValueError(f"{s['id']}: its bug or its fix changes nothing on the chain")
            pairs[s["id"]] = {"bad": bad, "good": tidy or good, "fix": good}
            print(f"{s['id']}: bad {bad[:12]}, fix {good[:12]}" + (f", tidy {tidy[:12]}" if tidy else ""), flush=True)
        sh("git", "push", "-q", "--force", "origin", "teach", cwd=repo)
        head = sh("git", "rev-parse", "HEAD", cwd=repo).strip()
        drift = sh("git", "diff", "--name-only", plant.BASE, "HEAD", cwd=repo).split()
        # Runs start from this tip, so every other sibling's bug, made on v0, must still apply here.
        others = [s for m in manifests() for s in m["siblings"] if s["role"] != "teach"]
        refused = [s["id"] for s in others if subprocess.run(
            ["git", "apply", "--check", str(BANK / s["dir"] / "bug.patch")], cwd=repo, capture_output=True).returncode]
    (TEACH / "chain.json").write_text(json.dumps({"branch": "teach", "head": head, "differs_from_v0": drift,
                                                  "pairs": pairs, "bugs_that_do_not_apply_at_head": refused}, indent=1) + "\n")
    print(f"teach {head[:12]}: {len(pairs)} control pairs; differs from v0 only in {drift}; {len(others) - len(refused)}"
          f" of {len(others)} other siblings' bugs apply there" + (f"; not: {refused}" if refused else ""))
    return 1 if refused else 0


def master() -> Path:
    path = STORES / "master.db"
    if not path.exists():
        mem.connect(path, create=True).close()
    return path


def teach(args) -> int:
    """The B1 write gate for each Opus lesson: scrub, duplicates, control pair on its `teach` commits, review by
    Fable (never the author). Then reports which footprints are not the checked version at the tip of `teach`."""
    head = json.loads((TEACH / "chain.json").read_text())
    path = master()

    def one(s: dict) -> dict:
        db = mem.connect(path)
        try:
            if db.execute("SELECT 1 FROM entries WHERE cause_key = ?", (s["family"],)).fetchone():
                return {"sibling": s["id"], "stored": True, "status": "stored before"}
            solve, pair = solved(s), head["pairs"][s["id"]]
            check = {"repo": str(CLINIC), "bad": pair["bad"], "good": pair["good"], "timeout": 300,
                     "cmd": PYTEST + ["tests/test_regression.py"],
                     "files": {"tests/test_regression.py": (s["path"] / "test_regression.py").read_text()}}
            # The symptom as the check itself prints it, so the verify gate's template comparison holds.
            symptom = mem.run_check(check, pair["bad"])[1]
            lesson = solve["lesson"]
            entry = {"symptom": symptom, "cause": lesson["cause"], "fix": lesson["fix"],
                     "failed_approaches": lesson["failed_approaches"], "author_model": mem.OPUS, "source": "planted",
                     "root_cause": s["family"], "check": check,
                     "provenance": {"sibling": s["id"], "solve_session": solve["session_id"]}}
            result = mem.add(db, entry)
            if not result["stored"] and result["step"] == "review" and not solve.get("revisions"):
                # One revision, as a new entry through the whole gate: the author rewrites it given the refutation.
                lesson = revise(s, solve, symptom, result["reason"])
                entry.update(cause=lesson["cause"], fix=lesson["fix"], failed_approaches=lesson["failed_approaches"])
                result = {**mem.add(db, entry), "revised": True}
            return {"sibling": s["id"], **result}
        finally:
            db.close()

    with ThreadPoolExecutor(args.lanes) as pool:
        results = list(pool.map(one, teaching()))
    for r in results:
        print(f"{r['sibling']}: " + (r.get("status", "") if r["stored"] else f"REFUSED at {r['step']}: {r['reason'][:300]}"))
    db = mem.connect(path)
    rows = db.execute("SELECT id, footprint FROM entries WHERE author_model = ? AND status != 'retired'", (mem.OPUS,)).fetchall()
    stale = {i: mem.drift(json.loads(fp), repo=str(CLINIC), rev=head["head"]) for i, fp in rows}
    stale = {i: paths for i, paths in stale.items() if paths}
    print(f"{sum(r['stored'] for r in results)} of {len(results)} lessons stored; at the teach tip "
          f"{head['head'][:12]}, {len(rows) - len(stale)} of {len(rows)} footprints are the checked version"
          + (f"; changed there: {stale}" if stale else ""))
    return 0 if all(r["stored"] for r in results) else 1


# --- Fillers (PLAN.md §7A: written by script at zero tokens; Bilal's question 7). Each is a real bug: one small
# change to clinic-lite at the `teach` tip that makes an existing test fail. Its symptom is that test's output, its
# check that test, its control pair the change against the tip. Never a bank problem: no filler touches a line any
# bank sibling (or teaching fix) changes, and its kind of change is none of the 65 families' causes (no comparison
# flips, and/or swaps, missing guards, row locks, None checks, zones, units, argument swaps...). In tests, only
# setup code changes (helpers, fixtures, data), never an assert. Not reviewed: the stub reviewer answers as "none".

SQL = re.compile(r"\b(?:SELECT|UPDATE|INSERT|DELETE)\b")
# Names that would turn a wrong-variable change into a family's cause (zones, clocks, stale rows, cursors,
# settings, swapped ends, swapped arguments).
RISKY = re.compile(r"tz|zone|now|clock|row|cur|result|setting|start|end|before|after|old|new|first|last|param|arg|value", re.I)
WORDS = {
    "arith": "an amount is {verb} where it should be {other}",
    "constant": "a constant is {new} where the rule needs {old}",
    "flag": "a flag is {new} where it needs to be {old}",
    "minmax": "it takes the {new}() where it needs the {old}()",
    "abs": "it lost its abs(), so a negative difference stays negative",
    "first_last": "it picks the last item where it needs the first",
    "sign": "a minus sign was dropped, so the value has the wrong sign",
    "order": "the query sorts the wrong way round, so rows come back in the opposite order",
    "distinct": "the query lost its DISTINCT, so the same row can come back more than once",
    "join": "the query uses an inner JOIN where a LEFT JOIN is needed, so rows with no match are dropped",
    "aggregate": "the query uses {new}() where {old}() is meant",
    "wrong_variable": "it uses `{new}` where `{old}` is meant",
}
STUB_REVIEW = {"verdict": "upheld", "model": "none", "usage": None,
               "reason": "filler written by script at zero tokens; not reviewed (PLAN.md §7A, Bilal's question 7)"}


def bank_lines() -> set[str]:
    """Every line a bank patch or a teaching fix adds or removes, stripped: no filler may sit on one."""
    texts = [p.read_text() for p in (BANK / "siblings").glob("*/*/*.patch")]
    texts += [a["patch"] for p in TEACH.glob("*-??.json") for a in json.loads(p.read_text())["attempts"]]
    return {line[1:].strip() for t in texts for line in t.splitlines()
            if line[:1] in "+-" and not line.startswith(("+++", "---")) and line[1:].strip()}


def mutants(path: str, text: str) -> list[dict]:
    """The filler changes one file allows: [{op, func, line, start, end, new, old}] as character spans."""
    tree, lines = ast.parse(text), text.splitlines(keepends=True)
    offsets = [0]
    for line in lines:
        offsets.append(offsets[-1] + len(line))

    def at(line: int, col: int) -> int:  # ast columns count UTF-8 bytes
        return offsets[line - 1] + len(lines[line - 1].encode()[:col].decode())

    def span(node) -> tuple[int, int]:
        return at(node.lineno, node.col_offset), at(node.end_lineno, node.end_col_offset)

    funcs = [f for f in ast.walk(tree) if isinstance(f, (ast.FunctionDef, ast.AsyncFunctionDef))]
    skip = set()  # in tests, nothing inside an assert or a pytest.raises
    if path.startswith("tests/"):
        for n in ast.walk(tree):
            if isinstance(n, ast.Assert) or (isinstance(n, ast.With) and "raises" in ast.unparse(n.items[0])):
                skip |= {id(x) for x in ast.walk(n.test if isinstance(n, ast.Assert) else n.items[0].context_expr)}
    out = []

    def add(op, node, start, end, new, old, func=None):
        if id(node) in skip:
            return
        owner = func or max((f for f in funcs if f.lineno <= node.lineno <= f.end_lineno), key=lambda f: f.lineno, default=None)
        out.append({"op": op, "func": owner.name if owner else "<module>", "line": node.lineno, "start": start,
                    "end": end, "new": new, "old": old})

    for f in funcs:  # wrong variable: a local read where an earlier local (or a parameter) of the function is used
        params = [a.arg for a in f.args.args + f.args.kwonlyargs if a.arg not in ("conn", "self") and not RISKY.search(a.arg)]
        stores = {}
        for n in ast.walk(f):
            if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store) and not RISKY.search(n.id):
                stores.setdefault(n.id, n.lineno)
        returned = {id(x) for r in ast.walk(f) if isinstance(r, ast.Return) and r.value for x in ast.walk(r.value)}
        for n in ast.walk(f):
            if (isinstance(n, ast.Name) and isinstance(n.ctx, ast.Load) and id(n) not in returned and n.id != "conn"
                    and (n.id in stores or n.id in params) and not RISKY.search(n.id)):
                others = [v for v, line in sorted(stores.items(), key=lambda kv: -kv[1]) if line < n.lineno and v != n.id]
                for new in (others + [p for p in params if p != n.id])[:2]:
                    add("wrong_variable", n, *span(n), new, n.id, func=f)
    for n in ast.walk(tree):
        if isinstance(n, (ast.BinOp, ast.AugAssign)) and isinstance(n.op, (ast.Add, ast.Sub)):
            left, right = (n.left, n.right) if isinstance(n, ast.BinOp) else (n.target, n.value)
            a, b = span(left)[1], span(right)[0]
            sign = "+" if isinstance(n.op, ast.Add) else "-"
            if text[a:b].count(sign) == 1:
                i = a + text[a:b].index(sign)
                add("arith", n, i, i + 1, "-" if sign == "+" else "+", sign)
        elif isinstance(n, ast.Constant) and type(n.value) is int and n.value not in (0, 1):
            for new in (n.value + 1, n.value - 1):
                add("constant", n, *span(n), str(new), str(n.value))
        elif isinstance(n, ast.Constant) and type(n.value) is bool:
            add("flag", n, *span(n), str(not n.value), str(n.value))
        elif isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id in ("min", "max"):
            a = span(n.func)[0]
            add("minmax", n, a, a + 3, {"min": "max", "max": "min"}[n.func.id], n.func.id)
        elif isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == "abs" and len(n.args) == 1:
            inner = span(n.args[0])
            add("abs", n, *span(n), "(" + text[inner[0]:inner[1]] + ")", "abs")
        elif isinstance(n, ast.Subscript) and isinstance(n.slice, ast.Constant) and type(n.slice.value) is int and n.slice.value == 0:
            add("first_last", n, *span(n.slice), "-1", "0")
        elif isinstance(n, ast.UnaryOp) and isinstance(n.op, ast.USub) and not isinstance(n.operand, ast.Constant):
            a = span(n)[0]
            add("sign", n, a, a + 1, "", "-")
        elif isinstance(n, ast.Constant) and isinstance(n.value, str) and SQL.search(n.value):
            a, b = span(n)
            seg = text[a:b]
            for m in re.finditer(r"ORDER BY ([\w.]+)( DESC| ASC)?", seg):
                if m.group(2):
                    add("order", n, a + m.start(2), a + m.end(2), "" if m.group(2) == " DESC" else " DESC", m.group(2))
                else:
                    add("order", n, a + m.end(1), a + m.end(1), " DESC", "")
            for m in re.finditer(r"\bDISTINCT ", seg):
                add("distinct", n, a + m.start(), a + m.end(), "", "DISTINCT ")
            for m in re.finditer(r"\bLEFT JOIN\b", seg):
                add("join", n, a + m.start(), a + m.end(), "JOIN", "LEFT JOIN")
            for m in re.finditer(r"\b(sum|max|min)\(", seg, re.I):
                new = {"sum": "max", "max": "min", "min": "max"}[m.group(1).lower()]
                add("aggregate", n, a + m.start(1), a + m.end(1), new.upper() if m.group(1).isupper() else new, m.group(1))
    return out


def filler_candidates(head: str) -> list[dict]:
    """Every allowed change at `head`, as {key, path, op, func, line, old_line, new_line, text}, in a fixed order."""
    banned, seen, out = bank_lines(), set(), []
    paths = [p for p in sh("git", "-C", str(CLINIC), "ls-tree", "-r", "--name-only", head).split()
             if p.endswith(".py") and p.startswith(("clinic_lite/", "tests/"))]
    for path in paths:
        text = sh("git", "-C", str(CLINIC), "show", f"{head}:{path}")
        lines = text.splitlines()
        for m in mutants(path, text):
            changed = text[:m["start"]] + m["new"] + text[m["end"]:]
            row = text.count("\n", 0, m["start"])
            old_line = lines[row].strip()
            new_line = changed.splitlines()[row].strip()
            if old_line in banned or changed in seen or (path.startswith("tests/") and m["func"] == "<module>"):
                continue  # module level in tests is mostly expected values (parametrize tables), not setup
            seen.add(changed)
            out.append({**{k: m[k] for k in ("op", "func", "new", "old")}, "path": path, "line": row + 1,
                        "old_line": old_line, "new_line": new_line, "text": changed})
    for n, c in enumerate(out):
        c["key"] = f"{Path(c['path']).stem}-{c['func'].strip('_<>')}-{c['op'].replace('_', '-')}-{n}"
    return out


FIRST_FAILED = re.compile(r"^FAILED (.+?)(?: - |$)", re.M)  # a parametrized id can hold spaces
NOT_A_BUG = re.compile(r"^E?\s*(?:NameError|UnboundLocalError|SyntaxError|IndentationError|ImportError|ModuleNotFoundError)\b", re.M)


@functools.cache
def blob_at_head(head: str, path: str) -> bool:
    return mem.blob_at(str(CLINIC), head, path) is not None


def kill(candidate: dict, head: str) -> dict:
    """Runs with -x, on head plus the change, the changed file's tests: a test file itself, a module's
    tests/test_<module>.py, else the whole suite. Killed: a test failed on an assertion or a real error, not on a
    broken import or name. A change only another module's tests catch is skipped: there are enough."""
    own = f"tests/test_{Path(candidate['path']).stem}.py"
    target = ([candidate["path"]] if candidate["path"].startswith("tests/test_")
              else [own] if blob_at_head(head, own) else [])
    code, out = mem.run_check({"repo": str(CLINIC), "cmd": PYTEST + ["-x"] + target,
                               "files": {candidate["path"]: candidate["text"]}, "timeout": 300}, head)
    node = FIRST_FAILED.search(out)
    killed = code == 1 and node is not None and not NOT_A_BUG.search(out) and "ERROR " not in out
    return {"key": candidate["key"], "killed": killed, "node": node[1] if node and killed else None}


def commit_change(candidate: dict, head: str) -> str:
    """A commit on top of head with the change, kept by refs/fillers/<key>; CLINIC's checkout and index are untouched."""
    with tempfile.TemporaryDirectory(prefix="mb-index-") as tmp:
        env = {**os.environ, "GIT_INDEX_FILE": str(Path(tmp, "index")), "GIT_AUTHOR_DATE": "2026-03-02T00:00:00Z",
               "GIT_COMMITTER_DATE": "2026-03-02T00:00:00Z", "GIT_AUTHOR_NAME": "clinic", "GIT_COMMITTER_NAME": "clinic",
               "GIT_AUTHOR_EMAIL": "clinic@localhost", "GIT_COMMITTER_EMAIL": "clinic@localhost"}

        def git(*args, input=None):
            return subprocess.run(["git", "-C", str(CLINIC), *args], input=input, env=env, capture_output=True,
                                  text=True, check=True).stdout.strip()

        git("read-tree", head)
        blob = git("hash-object", "-w", "--stdin", input=candidate["text"])
        git("update-index", "--cacheinfo", f"100644,{blob},{candidate['path']}")
        commit = git("commit-tree", git("write-tree"), "-p", head, "-m", f"Change {candidate['path']}")
        git("update-ref", f"refs/fillers/{candidate['key']}", commit)
    return commit


def filler_entry(candidate: dict, node: str, bad: str, head: str) -> dict:
    c = candidate
    words = WORDS[c["op"]].format(new=c["new"].strip() or "nothing", old=c["old"].strip() or "nothing",
                                  verb="taken away" if c["new"] == "-" else "added",
                                  other="added" if c["new"] == "-" else "taken away")
    check = {"repo": str(CLINIC), "bad": bad, "good": head, "cmd": PYTEST + [node], "timeout": 300}
    return {
        "symptom": mem.run_check(check, bad)[1],
        "cause": f"In `{c['func']}()` ({c['path']}), {words}: the line reads `{c['new_line']}`.",
        "fix": f"Put the line in `{c['func']}()` ({c['path']}) back to `{c['old_line']}`.",
        "failed_approaches": [], "author_model": "script", "source": "planted", "root_cause": c["key"], "check": check,
        "provenance": {"filler": {"op": c["op"], "path": c["path"], "line": c["line"], "node": node}},
    }


def fillers(args) -> int:
    head = json.loads((TEACH / "chain.json").read_text())["head"]
    path, log = master(), STORES / "fillers.jsonl"
    done = {r["key"]: r for r in map(json.loads, log.read_text().splitlines())} if log.exists() else {}
    candidates = filler_candidates(head)
    random.Random(7).shuffle(candidates)  # the same order on every build
    # Changes to the app come first, so the smaller stores hold only those; test setup changes top up the biggest.
    candidates.sort(key=lambda c: c["path"].startswith("tests/"))
    by_key = {c["key"]: c for c in candidates}
    stored = lambda: sum(1 for r in done.values() if r.get("entry"))
    lock = threading.Lock()

    def one(c: dict) -> None:
        if c["key"] in done or stored() >= args.need:
            return
        r = kill(c, head)
        if r["killed"]:
            db = mem.connect(path)
            try:
                result = mem.add(db, filler_entry(c, r["node"], commit_change(c, head), head),
                                 review=lambda entry, diff, model: dict(STUB_REVIEW))
            finally:
                db.close()
            r["entry"] = result["id"] if result["stored"] else None
            r["refused"] = None if result["stored"] else f"{result['step']}: {result['reason'][:200]}"
        r.update({k: c[k] for k in ("op", "path", "line", "func")})
        with lock:
            done[c["key"]] = r
            with open(log, "a") as f:
                f.write(json.dumps(r) + "\n")

    with ThreadPoolExecutor(args.lanes) as pool:
        list(pool.map(one, candidates))
    tried = [done[c["key"]] for c in candidates if c["key"] in done]
    killed = [r for r in tried if r["killed"]]
    print(f"{len(candidates)} candidate changes, {len(tried)} tried, {len(killed)} killed, {stored()} stored;"
          f" refused: {sum(1 for r in killed if not r.get('entry'))}")
    return 0 if stored() >= args.need else 1


def stores(args) -> int:
    """memory-<n>.db for n in SIZES: the 25 teaching entries (coverage 100%), then fillers in the build's fixed order,
    so each file holds every entry of the smaller ones. A store is made only from master.db's own events (the gate
    ran once there), copied with their times and rebuilt; it is left read-only. stores/build.json lists them."""
    src = mem.connect(master(), read_only=True)
    teach_ids = [i for (i,) in src.execute(
        "SELECT id FROM entries WHERE author_model = ? AND status = 'verified' ORDER BY id", (mem.OPUS,))]
    head = json.loads((TEACH / "chain.json").read_text())["head"]
    log = STORES / "fillers.jsonl"
    done = {r["key"]: r for r in map(json.loads, log.read_text().splitlines())} if log.exists() else {}
    candidates = filler_candidates(head)
    random.Random(7).shuffle(candidates)
    candidates.sort(key=lambda c: c["path"].startswith("tests/"))
    filler_ids = [done[c["key"]]["entry"] for c in candidates if done.get(c["key"], {}).get("entry")]
    if len(teach_ids) != len(teaching()) or len(teach_ids) + len(filler_ids) < max(SIZES):
        print(f"not enough entries: {len(teach_ids)} teaching (want {len(teaching())}), {len(filler_ids)} fillers")
        return 1
    order = teach_ids + filler_ids
    report = {"teach_head": head, "stores": {}}
    for size in SIZES:
        ids, path = order[:size], STORES / f"memory-{size}.db"
        if path.exists():
            path.chmod(0o644)
            path.unlink()
        db = mem.connect(path, create=True)
        rows = src.execute(f"SELECT at, entry_id, kind, actor, body FROM events WHERE entry_id IN"
                           f" ({','.join('?' * len(ids))}) ORDER BY id", ids).fetchall() if ids else []
        with mem.write(db):
            db.executemany("INSERT INTO events (at, entry_id, kind, actor, body) VALUES (?, ?, ?, ?, ?)", rows)
        mem.rebuild(db)
        status = dict(db.execute("SELECT status, count(*) FROM entries GROUP BY 1").fetchall())
        reviewers = dict(db.execute("SELECT reviewer, count(*) FROM entries GROUP BY 1").fetchall())
        n = db.execute("SELECT count(*) FROM entries").fetchone()[0]
        db.execute("VACUUM")
        db.close()
        path.chmod(0o444)
        if n != size or status.get("verified", 0) != size:
            print(f"{path.name}: {n} entries, {status}; want {size} verified")
            return 1
        digest = subprocess.run(["shasum", "-a", "256", str(path)], capture_output=True, text=True).stdout.split()[0]
        report["stores"][path.name] = {"entries": n, "teaching": min(size, len(teach_ids)),
                                       "fillers": max(0, size - len(teach_ids)), "reviewers": reviewers,
                                       "sha256": digest, "ids": ids}
        print(f"{path.name}: {n} entries ({min(size, len(teach_ids))} teaching, {max(0, size - len(teach_ids))} fillers),"
              f" all verified, sha256 {digest[:16]}")
    (STORES / "build.json").write_text(json.dumps(report, indent=1) + "\n")
    return 0


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="phase", required=True)
    p = sub.add_parser("solve")
    p.add_argument("--lanes", type=int, default=3)
    p.add_argument("--only")
    sub.add_parser("chain")
    p = sub.add_parser("teach")
    p.add_argument("--lanes", type=int, default=3)
    p = sub.add_parser("fillers")
    p.add_argument("--lanes", type=int, default=6)
    p.add_argument("--need", type=int, default=FILLERS)
    sub.add_parser("stores")
    args = parser.parse_args(argv)
    return {"solve": solve, "chain": chain, "teach": teach, "fillers": fillers, "stores": stores}[args.phase](args)


if __name__ == "__main__":
    sys.exit(main())
