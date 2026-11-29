#!/usr/bin/env -S uv run --quiet --script
# /// script
# requires-python = ">=3.12"
# ///
"""Stack Overflow questions into lessons (PLAN.md §5c, step S2). Each phase resumes: work already on disk is kept.

    scripts/so_ingest.py lessons [--lanes 8] [--only ID,..]  draft and gate the sample into so/lessons.db
    scripts/so_ingest.py promote [--lanes 3] [--tries 10]    prove seeds that fit clinic-lite there, as recipes
    scripts/so_ingest.py stores                              stores/memory-<n>-so.db: memory-<n>.db plus so/lessons.db

The sample (frozen): QUOTA questions per tag of so_fetch's list (STACK + WITH_PYTHON), in a fixed pseudo-random order
(sha256 of the question id), the same on every run. The rarest tag fills first, and a question counts toward each of
its tags, so postgresql (61% of so/questions.db) can't crowd out the date, money and CSV tags that clinic-lite's
families are about. A later dump's questions can take earlier picks' places; lessons already stored stay stored.
    1. draft    Sonnet reads the title, tags, question and accepted answer (HTML tags dropped, each cut at
                BODY_CHARS) and fills the fixed form: cause and fix from the accepted answer, the approaches the asker
                says didn't work (later the do-not-apply warnings), or `usable: false` with why; and `fits`, whether
                the cause could happen in clinic-lite. It never writes the error: the symptom is the question's quoted
                error, word for word. Run like B1: the clean claude-config, a temp folder outside this repo, no tools.
    2. gate     mem.add: scrub, duplicates, review by Opus (never the author). There is no repo to re-run, so no
                control pair: the lesson is an unverified seed, which a lookup only ever shows as a candidate.
                provenance keeps the question and answer links, both authors and both licences (CC BY-SA).
    3. promote  for up to --tries seeds whose draft fits, in sample order: Opus (tools, a v0 copy in a temp folder
                outside this repo) writes the lesson as a one-sibling recipe of kind `stackoverflow` in plant.py's
                format and proves it with validate.py. Kept only if validate.py passes it here again, and its bug
                changes no line a bank sibling or teaching fix changes (build_store.bank_lines) and nothing inside a
                function (or module-level code) a held-out sibling's bug changes. Lines alone are not enough: the
                first promotion froze settings at import in reminders.send_time, with other lines than held-out
                settings-read-once-08, which freezes them in that same function; its lesson would have named that
                problem's site and cause. At v0, 14 of clinic_lite's 110 functions are free, and Opus is given that
                list. The bug is committed on the teach tip (kept by refs/so/<id>); control pair =
                (that commit, the tip), check = the recipe's hidden test, symptom = what that check prints at bad.
                Opus's clinic-lite wording of the lesson goes through the whole gate (Fable reviews it, as Opus wrote
                it); once stored verified, the seed is retired.
    4. stores   each stores/memory-<n>.db's events, then those of every lesson in so/lessons.db that isn't retired,
                rebuilt and left read-only; so/build.json lists them with their sha256.
Per question, so/lessons/<id>.json keeps the draft, its cost, the gate's result and the promotion. Everything stays
under so/ and in stores/*.db: gitignored, never shared (the dump's terms, STATE.md "Stack Overflow route").
"""

import argparse
import ast
import functools
import hashlib
import html
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(HERE / "memory"), str(HERE / "scripts")]
import build_store  # noqa: E402
import ingest  # noqa: E402
import mem  # noqa: E402
import plant  # noqa: E402
import so_fetch  # noqa: E402

QUESTIONS = HERE / "so" / "questions.db"
STORE = HERE / "so" / "lessons.db"
LESSONS = HERE / "so" / "lessons"
RECIPES = HERE / "so" / "recipes"
STORES = HERE / "stores"
SONNET = ingest.SONNET
QUOTA, BODY_CHARS, TRIES = 30, 6000, 10
RECIPE_TIMEOUT = 30 * 60
TAGS = so_fetch.STACK + so_fetch.WITH_PYTHON
CLINIC_LITE = ("a small clinic back office in Python 3.12: plain SQL through psycopg 3 against Postgres 17 (no ORM), "
               "Alembic migrations, pytest tests, aware datetimes with zoneinfo (UTC in the database, each doctor's "
               "own zone for working hours), money as whole paise in an int, CSV imports with the csv module, input "
               "checks with re, and settings from CLINIC_* environment variables")

FORM = {**ingest.FORM, "required": ingest.FORM["required"] + ["fits"],
        "properties": {**ingest.FORM["properties"], "fits": {"type": "boolean"}}}

DRAFT = """Below is a Stack Overflow question that quotes an error, and its accepted answer. Write the lesson to \
store in a memory of solved coding problems, so that someone who later meets the same error is told its cause and \
fix, and warned off what did not work.

- cause: the root cause of the error, as the accepted answer explains it, in 1-3 sentences. Say it so it holds for \
anyone who meets this error, not only for the asker's own names.
- fix: the change the accepted answer gives, in 1-3 sentences.
- failed_approaches: each thing the asker says they tried that did not fix it, and why it failed (from the answer, \
if it says). Empty if none.
- usable: false when the question and answer don't give one cause and fix for the quoted error: the quoted text is \
not the error the question is about, the answer only works around it or answers something else, or the cause stays \
unclear. Then say why in why_not, and leave the other fields short.
- fits: true when this cause could happen in the code of clinic-lite, {clinic}. False when it needs something \
clinic-lite doesn't use (an ORM, Django, pandas, another database, a GUI, a web framework, Windows...).

Do not copy the error text: it is stored with the lesson word for word. Plain text, no Markdown.

Title: {title}
Tags: {tags}

The error, as the question quotes it:

{error}

The question:

{question}

The accepted answer (score {score}):

{answer}
"""

RECIPE_FORM = {
    "type": "object",
    "additionalProperties": False,
    "required": ["plantable", "why_not", "cause", "fix", "failed_approaches"],
    "properties": {"plantable": {"type": "boolean"}, "why_not": {"type": "string"},
                   **{k: ingest.FORM["properties"][k] for k in ("cause", "fix", "failed_approaches")}},
}

RECIPE = """You are proving a lesson from Stack Overflow on real code, by planting its cause as a bug in \
clinic-lite.

clinic-lite, in ./clinic-lite, is {clinic}. Its README lists the rules the code keeps. Run its tests with \
`cd clinic-lite && .venv/bin/python -m pytest -q` (Postgres is at 127.0.0.1:55432; each test session makes its own \
database).

The lesson, from {link}:

<error>
{error}
</error>
Cause: {cause}
Fix: {fix}
What did not work: {failed}

Write ./families/{family}.toml, a bug recipe in the format below, with: kind = "stackoverflow"; decoy = []; no \
`of`; exactly one [[sibling]] without teach. The bug must be this lesson's cause, planted where it is plausible in \
clinic-lite's code; the fix undoes it (leave [[fix]] out); the dead end is the tempting wrong fix, one the asker \
tried if one applies here. The hidden test must fail with the bug and pass without it, and its asserts and messages \
must not name the cause. The bug must also make at least one existing test in clinic-lite/tests fail. Other planted \
bugs use the rest of the code, so change only lines inside one of these functions, and no module-level code: \
{free}. Never change a line listed in ./bank-lines.txt either.

Prove the recipe with `{validate} families/{family}.toml`. It plants the recipe in a fresh copy of clinic-lite v0 and \
checks that the bug makes the hidden test and the whole suite fail, the fix makes the suite pass, and the dead end \
leaves the hidden test failing. Change the recipe until it prints "ok". Don't change ./clinic-lite for good: it is \
only for reading and trying things.

If this cause can't happen in clinic-lite's code (it needs a library, a database feature, a platform or a kind of \
code clinic-lite doesn't have), don't force it: set plantable to false and say why.

Finish with the lesson as it happens in clinic-lite:
- plantable, why_not
- cause: the root cause there, in plain words, specific to this code, in 1-3 sentences
- fix: what removes it there
- failed_approaches: the dead end and why it fails, and any of the lesson's own failed approaches that apply here

The recipe format (plant.py's documentation):

{spec}"""


def text(body: str, limit: int = BODY_CHARS) -> str:
    # shortcut: drops Stack Overflow's (sanitised) HTML tags by regex, like so_fetch.quoted_error; links lose their URLs.
    return ingest.cut(html.unescape(re.sub(r"<[^>]+>", "", body)).strip(), limit)


def sample(path: Path = QUESTIONS, quota: int = QUOTA) -> list[dict]:
    db = sqlite3.connect(path.resolve().as_uri() + "?mode=ro", uri=True)
    rows = sorted((json.loads(r) for (r,) in db.execute("SELECT record FROM questions")),
                  key=lambda r: hashlib.sha256(str(r["id"]).encode()).hexdigest())
    db.close()
    count = Counter(t for r in rows for t in r["tags"] if t in TAGS)
    picked, have = set(), Counter()
    for tag in sorted(TAGS, key=lambda t: (count[t], t)):
        for r in rows:
            if have[tag] >= quota:
                break
            if tag in r["tags"] and r["id"] not in picked:
                picked.add(r["id"])
                have.update(t for t in r["tags"] if t in TAGS)
    return [r for r in rows if r["id"] in picked]


# --- 1. draft, 2. gate


def draft(q: dict) -> dict:
    prompt = DRAFT.format(clinic=CLINIC_LITE, title=q["title"], tags=", ".join(q["tags"]), error=q["error"],
                          question=text(q["body"]), score=q["answer"]["score"], answer=text(q["answer"]["body"]))
    try:
        reply = mem.ask(SONNET, prompt, FORM)
    except subprocess.TimeoutExpired as error:
        reply = {"is_error": True, "result": str(error)[:500]}
    return {"model": SONNET, "lesson": reply.get("structured_output"), "usage": reply.get("usage"),
            "cost_usd": reply.get("total_cost_usd"), "prompt_chars": len(prompt),
            "error": None if reply.get("structured_output") else str(reply.get("result"))[:500]}


def provenance(q: dict) -> dict:
    a = q["answer"]
    return {"question": q["id"], "link": q["link"], "answer_link": a["link"], "title": q["title"], "tags": q["tags"],
            "score": q["score"], "answer_score": a["score"], "asked": q["created"], "answered": a["created"],
            "authors": [{"of": "question", **q["author"]}, {"of": "answer", **a["author"]}],
            "licence": {"question": q["licence"], "answer": a["licence"]}}


def lesson_one(q: dict, store: Path = STORE, write_draft=draft, review=mem.review) -> dict:
    path = LESSONS / f"{q['id']}.json"
    record = json.loads(path.read_text()) if path.exists() else {"id": q["id"]}
    if "gate" in record:
        return record
    if not (record.get("draft") or {}).get("lesson"):
        record["draft"] = write_draft(q)
    lesson = record["draft"]["lesson"]
    if lesson and not lesson["usable"]:
        record["gate"] = {"stored": False, "step": "draft", "reason": lesson["why_not"]}
    elif lesson:
        entry = {"symptom": q["error"], "cause": lesson["cause"], "fix": lesson["fix"],
                 "failed_approaches": lesson["failed_approaches"], "author_model": SONNET, "source": "stackoverflow",
                 "provenance": provenance(q)}
        db = mem.connect(store)
        try:
            record["gate"] = mem.add(db, entry, review=review)
        except (RuntimeError, ValueError, subprocess.TimeoutExpired) as error:  # no verdict: try again next run
            record["gate_error"] = str(error)[:500]
        finally:
            db.close()
    LESSONS.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(record, indent=1) + "\n")
    return record


def lessons(args) -> int:
    if not args.store.exists():
        mem.connect(args.store, create=True).close()
    only = set(filter(None, args.only.split(",")))
    todo = [q for q in sample() if not only or str(q["id"]) in only]
    with ThreadPoolExecutor(args.lanes) as pool:
        records = list(pool.map(lambda q: lesson_one(q, args.store), todo))
    for r in records:
        g = r.get("gate")
        if not g or not g["stored"]:
            print(f"{r['id']}: " + (f"refused at {g['step']}: {g['reason'][:200]}" if g else
                                    f"not done: {r.get('gate_error') or r['draft'].get('error')}"), flush=True)
    print(summary(records))
    return 0 if all("gate" in r for r in records) else 1


def summary(records: list[dict]) -> str:
    tally = Counter()
    for r in records:
        g, lesson = r.get("gate"), (r.get("draft") or {}).get("lesson")
        tally["drafted"] += bool(lesson)
        tally["fits clinic-lite"] += bool(lesson and lesson["usable"] and lesson["fits"])
        tally[("stored " + g["status"]) if g and g["stored"] else f"refused at {g['step']}" if g else "not done"] += 1
        p = r.get("promotion")
        if p:
            tally["promotion " + ("stored" if p.get("stored") else "tried")] += 1
    cost = sum((r.get("draft") or {}).get("cost_usd") or 0 for r in records)
    return f"{len(records)} questions: " + ", ".join(f"{k} {v}" for k, v in sorted(tally.items())) + \
        f"; drafting ${cost:.2f}"


# --- 3. promote


def workspace(family: str) -> Path:
    """A temp folder outside this repo: clinic-lite/ (v0, with the venv linked), families/, bank-lines.txt."""
    ws = Path(tempfile.mkdtemp(prefix=f"mb-{family}-"))
    (ws / "clinic-lite").mkdir()
    (ws / "families").mkdir()
    archive = subprocess.run(["git", "-C", plant.CLINIC, "archive", plant.BASE], capture_output=True, check=True).stdout
    subprocess.run(["tar", "-x", "-C", ws / "clinic-lite"], input=archive, check=True)
    (ws / "clinic-lite" / ".venv").symlink_to(plant.CLINIC / ".venv")
    (ws / "bank-lines.txt").write_text("\n".join(sorted(build_store.bank_lines())) + "\n")
    return ws


def write_recipe(q: dict, lesson: dict, family: str, ws: Path) -> dict:
    failed = "; ".join(f"{a['approach']} ({a['why_failed']})" for a in lesson["failed_approaches"]) or "nothing recorded"
    prompt = RECIPE.format(clinic=CLINIC_LITE, link=q["link"], error=q["error"], cause=lesson["cause"], fix=lesson["fix"],
                           failed=failed, family=family, validate=HERE / "scripts" / "validate.py",
                           free=", ".join(f"{path} {name}()" for path, name in free_functions()),
                           spec=plant.__doc__.split("\nWrites, under")[0].strip())
    started = time.time()
    try:
        done = subprocess.run(
            ["claude", "-p", "--model", mem.OPUS, "--output-format", "json", "--json-schema", json.dumps(RECIPE_FORM),
             "--tools", build_store.TOOLS, "--allowedTools", build_store.TOOLS, "--strict-mcp-config",
             "--disable-slash-commands"],
            input=prompt, cwd=ws, capture_output=True, text=True, timeout=RECIPE_TIMEOUT,
            env={**os.environ, "CLAUDE_CONFIG_DIR": str(mem.CONFIG)})
        reply = json.loads(done.stdout)
    except (subprocess.TimeoutExpired, json.JSONDecodeError) as error:
        reply = {"is_error": True, "result": str(error)[-1000:]}
    return {"minutes": round((time.time() - started) / 60, 1), "session_id": reply.get("session_id"),
            "num_turns": reply.get("num_turns"), "usage": reply.get("usage"), "cost_usd": reply.get("total_cost_usd"),
            "lesson": reply.get("structured_output"),
            "error": None if reply.get("structured_output") else str(reply.get("result"))[-1000:]}


@functools.cache
def defs(path: str) -> tuple | None:
    """v0's functions in a Python file as (first line, last line, dotted name); None for other files."""
    text = plant.base_text(path)
    if text is None or not path.endswith(".py"):
        return None
    out = []

    def walk(node, prefix):
        for n in ast.iter_child_nodes(node):
            if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                if not isinstance(n, ast.ClassDef):
                    out.append((n.lineno, n.end_lineno, prefix + n.name))
                walk(n, prefix + n.name + ".")

    walk(ast.parse(text), "")
    return tuple(out)


def scope(path: str, n: int) -> str:
    """The innermost v0 function around line n, "<module>" outside every function, "<file>" if not Python."""
    found = defs(path)
    if found is None:
        return "<file>"
    return max([d for d in found if d[0] <= n <= d[1]], default=(0, 0, "<module>"))[2]


def scopes(patch: str) -> set[tuple[str, str]]:
    """(path, scope) of every v0 line a patch from v0 removes and of every line it adds: an unindented added line is
    module-level code, an indented one belongs where the line above it (in v0) is."""
    out, path, old = set(), None, 0
    for line in patch.splitlines():
        if line.startswith("+++ "):
            path = line[6:]
        elif line.startswith("--- "):
            continue
        elif m := re.match(r"@@ -(\d+)", line):
            old = int(m[1])
        elif line.startswith("-"):
            out.add((path, scope(path, old)))
            old += 1
        elif line.startswith("+") and line[1:].strip():
            top = not line[1].isspace() and defs(path) is not None
            out.add((path, "<module>" if top else scope(path, old - 1)))
        elif line.startswith(" "):
            old += 1
    return out


@functools.cache
def held_out_scopes() -> frozenset:
    return frozenset(s for m in build_store.manifests() for sib in m["siblings"] if sib["role"] != "teach"
                     for s in scopes((build_store.BANK / sib["dir"] / "bug.patch").read_text()))


def free_functions() -> list[tuple[str, str]]:
    paths = subprocess.run(["git", "-C", plant.CLINIC, "ls-tree", "-r", "--name-only", plant.BASE], capture_output=True,
                           text=True, check=True).stdout.split()
    return sorted((p, name) for p in paths if p.startswith("clinic_lite/") and p.endswith(".py")
                  for _, _, name in defs(p) or () if (p, name) not in held_out_scopes())


def changed_lines(patch: str) -> set[str]:
    return {line[1:].strip() for line in patch.splitlines()
            if line[:1] in "+-" and not line.startswith(("+++", "---")) and line[1:].strip()}


def commit_bug(head: str, files: dict, ref: str) -> str:
    """A commit on top of head with the files ({path: text}), kept by ref; clinic-lite's checkout is untouched."""
    with tempfile.TemporaryDirectory(prefix="mb-index-") as tmp:
        env = {**os.environ, "GIT_INDEX_FILE": str(Path(tmp, "index")), "GIT_AUTHOR_DATE": "2026-03-03T00:00:00Z",
               "GIT_COMMITTER_DATE": "2026-03-03T00:00:00Z", "GIT_AUTHOR_NAME": "clinic", "GIT_COMMITTER_NAME": "clinic",
               "GIT_AUTHOR_EMAIL": "clinic@localhost", "GIT_COMMITTER_EMAIL": "clinic@localhost"}

        def git(*args, input=None):
            return subprocess.run(["git", "-C", str(plant.CLINIC), *args], input=input, env=env, capture_output=True,
                                  text=True, check=True).stdout.strip()

        git("read-tree", head)
        for path, body in sorted(files.items()):
            blob = git("hash-object", "-w", "--stdin", input=body)
            git("update-index", "--add", "--cacheinfo", f"100644,{blob},{path}")
        commit = git("commit-tree", git("write-tree"), "-p", head, "-m", f"Plant {ref.rsplit('/', 1)[-1]}")
        git("update-ref", ref, commit)
    return commit


def prove(spec_path: Path, forbidden: set[str]) -> tuple[dict | None, str]:
    """(the recipe's bug files and hidden test, "proven") or (None, why not)."""
    if not spec_path.exists():
        return None, "no recipe written"
    try:
        spec = plant.load(spec_path)
    except plant.SpecError as error:
        return None, f"spec refused: {error}"
    if spec["kind"] != "stackoverflow" or spec["decoy"] or len(spec["sibling"]) != 1 or "fix" in spec:
        return None, "not a one-sibling stackoverflow recipe without decoy or [[fix]]"
    done = subprocess.run([str(HERE / "scripts" / "validate.py"), str(spec_path)], capture_output=True, text=True)
    if done.returncode:
        return None, "validate.py failed: " + (done.stdout + done.stderr).strip()[-600:]
    folder = spec_path.parent.parent / "siblings" / spec["id"] / "01"
    bug = (folder / "bug.patch").read_text()
    if clash := changed_lines(bug) & forbidden:
        return None, f"the bug changes {len(clash)} line(s) a bank sibling or teaching fix changes: {sorted(clash)[0][:120]!r}"
    if clash := scopes(bug) & held_out_scopes():
        return None, "the bug changes code where a held-out sibling's bug is: " + ", ".join(f"{p} {s}" for p, s in sorted(clash))
    slots = spec["sibling"][0].get("slots", {})
    return {"files": plant.apply({}, spec["bug"], slots, spec["id"]),
            "test": (folder / "test_regression.py").read_text()}, "proven"


def promote_one(record: dict, q: dict, head: str, forbidden: set[str], store: Path = STORE,
                recipe=write_recipe, review=mem.review) -> dict:
    """Tries once per question; record["promotion"] keeps the outcome."""
    family = f"so-{q['id']}"
    ws = workspace(family)
    try:
        p = record["promotion"] = {"recipe": recipe(q, record["draft"]["lesson"], family, ws)}
        lesson = p["recipe"]["lesson"]
        if not lesson or not lesson["plantable"]:
            p["why_not"] = (lesson or {}).get("why_not") or p["recipe"]["error"]
            return record
        RECIPES.joinpath("families").mkdir(parents=True, exist_ok=True)
        spec_path = ws / "families" / f"{family}.toml"
        if spec_path.exists():
            shutil.copy(spec_path, RECIPES / "families" / spec_path.name)
        proven, why = prove(spec_path, forbidden)
        if not proven:
            p["why_not"] = why
            return record
        bad = commit_bug(head, proven["files"], f"refs/so/{family}")
        check = {"repo": str(plant.CLINIC), "bad": bad, "good": head, "timeout": 300,
                 "cmd": build_store.PYTEST + ["tests/test_regression.py"],
                 "files": {"tests/test_regression.py": proven["test"]}}
        entry = {"symptom": mem.run_check(check, bad)[1], "cause": lesson["cause"], "fix": lesson["fix"],
                 "failed_approaches": lesson["failed_approaches"], "author_model": mem.OPUS, "source": "stackoverflow",
                 "check": check, "provenance": {**provenance(q), "recipe": family, "seed": record["gate"]["id"],
                                                "so_error": q["error"]}}
        db = mem.connect(store)
        try:
            p.update(mem.add(db, entry, review=review))
            if p["stored"]:
                with mem.write(db):
                    mem.append(db, record["gate"]["id"], "retired", "so_ingest", {"reason": f"promoted to {p['id']}"})
                    mem.fold(db, [record["gate"]["id"]])
        finally:
            db.close()
        return record
    finally:
        shutil.rmtree(ws, ignore_errors=True)
        (LESSONS / f"{q['id']}.json").write_text(json.dumps(record, indent=1) + "\n")


def promote(args) -> int:
    head = json.loads((build_store.TEACH / "chain.json").read_text())["head"]
    forbidden = build_store.bank_lines()
    records = [(q, json.loads(p.read_text())) for q in sample() if (p := LESSONS / f"{q['id']}.json").exists()]
    seeds = [(q, r) for q, r in records if (r.get("gate") or {}).get("status") == "unverified_seed" and r["draft"]["lesson"]["fits"]]
    tried = sum("promotion" in r for _, r in seeds)
    todo = [(q, r) for q, r in seeds if "promotion" not in r][:max(0, args.tries - tried)]
    with ThreadPoolExecutor(args.lanes) as pool:
        done = list(pool.map(lambda qr: promote_one(qr[1], qr[0], head, forbidden, args.store), todo))
    for r in done:
        p = r["promotion"]
        print(f"{r['id']}: " + (f"promoted, {p['status']} {p['id']}" if p.get("stored") else
                                f"refused at {p['step']}: {p['reason'][:200]}" if "step" in p else
                                f"not promoted: {p['why_not'][:300]}"), flush=True)
    every = [r for _, r in seeds]
    print(f"{len(seeds)} seeds fit clinic-lite; {sum('promotion' in r for r in every)} tried, "
          f"{sum(bool(r.get('promotion', {}).get('stored')) for r in every)} promoted; recipes $"
          f"{sum((r.get('promotion', {}).get('recipe') or {}).get('cost_usd') or 0 for r in every):.2f}")
    return 0


# --- 4. stores


def stores(args) -> int:
    so = mem.connect(args.store, read_only=True)
    ids = [i for (i,) in so.execute("SELECT id FROM entries WHERE status != 'retired' ORDER BY id")]
    so_rows = so.execute(f"SELECT at, entry_id, kind, actor, body FROM events WHERE entry_id IN"
                         f" ({','.join('?' * len(ids))}) ORDER BY id", ids).fetchall() if ids else []
    report = {"so_store": str(args.store.relative_to(HERE)), "so_entries": ids, "stores": {}}
    for size in build_store.SIZES:
        base = mem.connect(STORES / f"memory-{size}.db", read_only=True)
        rows = base.execute("SELECT at, entry_id, kind, actor, body FROM events ORDER BY id").fetchall()
        want = base.execute("SELECT count(*) FROM entries").fetchone()[0] + len(ids)
        base.close()
        path = STORES / f"memory-{size}-so.db"
        if path.exists():
            path.chmod(0o644)
            path.unlink()
        db = mem.connect(path, create=True)
        with mem.write(db):
            db.executemany("INSERT INTO events (at, entry_id, kind, actor, body) VALUES (?, ?, ?, ?, ?)", rows + so_rows)
        mem.rebuild(db)
        status = {f"{s} {st}": n for s, st, n in db.execute(
            "SELECT source, status, count(*) FROM entries GROUP BY 1, 2 ORDER BY 1, 2")}
        n = db.execute("SELECT count(*) FROM entries").fetchone()[0]
        db.execute("VACUUM")
        db.close()
        path.chmod(0o444)
        if n != want:
            print(f"{path.name}: {n} entries, want {want}")
            return 1
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        report["stores"][path.name] = {"entries": n, "by_source_status": status, "sha256": digest}
        print(f"{path.name}: {n} entries ({', '.join(f'{k} {v}' for k, v in status.items())}), sha256 {digest[:16]}")
    (HERE / "so" / "build.json").write_text(json.dumps(report, indent=1) + "\n")
    return 0


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--store", type=Path, default=STORE)
    sub = parser.add_subparsers(dest="phase", required=True)
    p = sub.add_parser("lessons")
    p.add_argument("--lanes", type=int, default=8)
    p.add_argument("--only", default="", help="comma-separated question ids")
    p = sub.add_parser("promote")
    p.add_argument("--lanes", type=int, default=3)
    p.add_argument("--tries", type=int, default=TRIES, help="promotion attempts in all, over every run")
    sub.add_parser("stores")
    args = parser.parse_args(argv)
    return {"lessons": lessons, "promote": promote, "stores": stores}[args.phase](args)


if __name__ == "__main__":
    sys.exit(main())
