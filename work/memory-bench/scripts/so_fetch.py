#!/usr/bin/env -S uv run --quiet --script
# /// script
# requires-python = ">=3.12"
# ///
"""Stack Overflow questions for this stack, from the official data dump on this Mac (PLAN.md §5c, step S1). No AI,
no network.

    scripts/so_fetch.py DUMP_DIR [--db so/questions.db]   read DUMP_DIR/Posts.xml, and Users.xml for authors' names
    scripts/so_fetch.py --report [--db ...]               counts per tag and the last run's funnel

Route (STATE.md, step S1): the API is out, because its terms bar collecting content to test or benchmark an AI tool.
Eashah downloads the dump by hand from their own profile's "Data dump access" page and ticks its box themselves,
then extracts Posts.xml and Users.xml into one folder (`7zz x <archive> -o<folder>`; `brew install sevenzip`).
The box says: non-commercial use, not for an employer, never passed on. So so/ and every store made from it stay on
this Mac and are never committed.

Kept: a question (PostTypeId 1) is kept when
    on this stack  a tag in STACK, or a tag in WITH_PYTHON together with `python` or a `python-3...` tag
    answered      it has an accepted answer, and that answer scores at least MIN_ANSWER_SCORE
    error quoted  a code span, code block or quote in its body holds an error (ERROR): a traceback, an exception line,
                  a Postgres ERROR/FATAL line, or pytest's E/FAILED lines; the first such block is kept word for word
Stored per question: id, link, title, tags, score, dates, the error, the question's body (its HTML, for the
approaches the asker says didn't work), the accepted answer (id, link, score, date, HTML body), each post's
licence (the dump's ContentLicense) and author (user id, display name, profile link).

Only new: a question already in the db is never stored again, so a re-run on the next quarter's dump adds only new
ones (the whole file is still read). Posts.xml is not in id order (in the 2026-10 dump's first 200,000 rows, 40,644
answers come before their question), so a second pass reads only the accepted answers the first pass missed; one
that never shows up is counted as "answer not found".
"""

import argparse
import html
import json
import re
import sqlite3
import sys
import xml.parsers.expat
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
DB = HERE / "so" / "questions.db"

# The tags, fixed in step S1. sqlalchemy is left out: clinic-lite has no ORM, and its Postgres errors come with the
# postgresql or psycopg2 tag anyway; alembic stands for the migration side.
STACK = ("postgresql", "psycopg2", "psycopg3", "psycopg", "alembic", "pytest")
WITH_PYTHON = ("datetime", "python-datetime", "timezone", "pytz", "zoneinfo", "dst", "timedelta", "decimal",
               "floating-point", "rounding", "csv", "regex", "python-re", "environment-variables")
MIN_ANSWER_SCORE = 3

TAG = re.compile(r"[^<>|]+")  # `<python><csv>` in older dumps, `|python|csv|` in newer ones
# shortcut: regexes over Stack Overflow's own sanitised post HTML, not a parser; fine for its few tags.
BLOCK = re.compile(r"<(code|blockquote)\b[^>]*>(.*?)</\1>", re.S)
ERROR = re.compile(r"Traceback \(most recent call last\)"          # a Python traceback
                   r"|^(?:E +)?\w*(?:Error|Exception):(?: |$)"      # ValueError: ..., E   KeyError: 'x'
                   r"|^(?:E +)?(?:[a-z_]\w*\.)+[A-Z]\w*: \S"       # psycopg2.errors.UniqueViolation: ..., _csv.Error: ...
                   r"|^(?:ERROR|FATAL): +\S"                       # Postgres messages, as psql prints them
                   r"|^E {2,}\S|^FAILED \S", re.M)                 # pytest's failure lines
SCHEMA = """
CREATE TABLE IF NOT EXISTS questions (id INTEGER PRIMARY KEY, record TEXT NOT NULL, fetched TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS runs (at TEXT NOT NULL, dump TEXT NOT NULL, funnel TEXT NOT NULL);
"""


def rows(path: Path):
    """Each <row>'s attributes, streamed: Posts.xml is about 100 GB."""
    got = []
    parser = xml.parsers.expat.ParserCreate()
    parser.StartElementHandler = lambda name, attrs: got.append(attrs) if name == "row" else None
    with path.open("rb") as f:
        while chunk := f.read(1 << 20):
            parser.Parse(chunk, False)
            yield from got
            got.clear()
        parser.Parse(b"", True)
        yield from got


def on_stack(tags: list[str]) -> bool:
    python = any(t == "python" or t.startswith("python-3") for t in tags)
    return any(t in STACK or (python and t in WITH_PYTHON) for t in tags)


def quoted_error(body: str) -> str | None:
    for block in BLOCK.finditer(body):
        text = html.unescape(re.sub(r"<[^>]+>", "", block[2])).strip()
        if ERROR.search(text):
            return text
    return None


def post(row: dict, kind: str) -> dict:
    uid = row.get("OwnerUserId")
    return {"id": int(row["Id"]), "link": f"https://stackoverflow.com/{kind}/{row['Id']}",
            "score": int(row.get("Score", 0)), "created": row.get("CreationDate"), "body": row.get("Body", ""),
            "licence": row.get("ContentLicense"),
            "author": {"user_id": int(uid) if uid else None, "name": row.get("OwnerDisplayName"),
                       "link": f"https://stackoverflow.com/users/{uid}" if uid else None}}


def connect(path: Path) -> sqlite3.Connection:
    path.parent.mkdir(parents=True, exist_ok=True)
    db = sqlite3.connect(path)
    db.executescript(SCHEMA)
    return db


def fetch(dump: Path, db: sqlite3.Connection) -> Counter:
    posts = dump / "Posts.xml"
    if not posts.is_file():
        sys.exit(f"{posts} not found: extract Posts.xml (and Users.xml) from the dump into {dump} first")
    known = {i for (i,) in db.execute("SELECT id FROM questions")}
    funnel, waiting, found, latest = Counter(), {}, [], ""

    def answered(row: dict) -> bool:
        if row.get("PostTypeId") != "2" or not (question := waiting.pop(row["Id"], None)):
            return False
        if int(row.get("Score", 0)) >= MIN_ANSWER_SCORE:
            funnel["answer scores enough (kept)"] += 1
            if question["id"] not in known:
                found.append(question | {"answer": post(row, "a")})
        return True

    for row in rows(posts):
        funnel["rows"] += 1
        latest = max(latest, row.get("CreationDate", ""))
        if row.get("PostTypeId") == "1":
            funnel["questions"] += 1
            tags = TAG.findall(row.get("Tags", ""))
            if not on_stack(tags):
                continue
            funnel["on this stack"] += 1
            if not row.get("AcceptedAnswerId"):
                continue
            funnel["accepted answer"] += 1
            error = quoted_error(row.get("Body", ""))
            if not error:
                continue
            funnel["error quoted"] += 1
            waiting[row["AcceptedAnswerId"]] = post(row, "q") | {
                "title": row.get("Title"), "tags": tags, "last_activity": row.get("LastActivityDate"), "error": error}
        else:
            answered(row)
    if waiting:
        for row in rows(posts):
            if answered(row):
                funnel["answer before its question"] += 1
    funnel["answer not found"] = len(waiting)
    funnel["new"] = len(found)
    name_authors(dump / "Users.xml", found)
    at = datetime.now(timezone.utc).isoformat(timespec="seconds")
    with db:
        db.executemany("INSERT INTO questions VALUES (?, ?, ?)", [(q["id"], json.dumps(q), at) for q in found])
        db.execute("INSERT INTO runs VALUES (?, ?, ?)", (at, f"{dump} (posts up to {latest[:10]})", json.dumps(funnel)))
    return funnel


def name_authors(users: Path, found: list[dict]) -> None:
    """Fill each author's display name from Users.xml; without it, the user id and profile link still credit them."""
    authors = [p["author"] for q in found for p in (q, q["answer"]) if p["author"]["user_id"]]
    if not users.is_file() or not authors:
        return
    wanted = {a["user_id"] for a in authors}
    names = {int(r["Id"]): r.get("DisplayName") for r in rows(users) if int(r["Id"]) in wanted}
    for a in authors:
        a["name"] = names.get(a["user_id"], a["name"])


def report(db: sqlite3.Connection) -> str:
    records = [json.loads(r) for (r,) in db.execute("SELECT record FROM questions")]
    tags, licences = Counter(), Counter()
    for q in records:
        tags.update(t for t in q["tags"] if t in STACK + WITH_PYTHON)
        licences.update(str(p["licence"]) for p in (q, q["answer"]))
    out = [f"{len(records)} questions stored"]
    if last := db.execute("SELECT at, dump, funnel FROM runs ORDER BY rowid DESC LIMIT 1").fetchone():
        out.append(f"last run {last[0]}, dump {last[1]}:")
        out += [f"  {n:>10,}  {k}" for k, n in json.loads(last[2]).items()]
    out.append(f"per tag (a question counts under each of its tags; {MIN_ANSWER_SCORE}+ answer score):")
    out += [f"  {tags[t]:>10,}  {t}" for t in STACK + WITH_PYTHON]
    out.append("licences (questions and answers): " + (", ".join(f"{k} {n:,}" for k, n in licences.most_common()) or "none"))
    return "\n".join(out)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("dump", nargs="?", type=Path, help="folder holding the dump's Posts.xml (and Users.xml)")
    ap.add_argument("--db", type=Path, default=DB)
    ap.add_argument("--report", action="store_true")
    args = ap.parse_args()
    if not args.report and not args.dump:
        ap.error("give DUMP_DIR, or --report")
    db = connect(args.db)
    if not args.report:
        fetch(args.dump.expanduser(), db)
    print(report(db))


if __name__ == "__main__":
    main()
