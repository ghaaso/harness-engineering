"""The memory store core (PLAN.md §3.1, §3.2, §3.5): one SQLite file, an append-only `events` table
as the record, and `entries` plus the trigram index rebuilt from it.

Only Python's built-in sqlite3 is used. Written to run on Python 3.9 and later.
"""
from __future__ import annotations

import hashlib
import json
import sqlite3
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCHEMA = HERE / "schema.sql"

# Event kinds, validated here so a new kind never needs a rebuild of the append-only table.
KINDS = ("recorded", "reviewed", "refuted", "suspect", "check_passed", "retired", "missed_lookup")

# Fields of a `recorded` event's body that become columns of `entries`.
TEXT_FIELDS = ("symptom", "template", "cause", "fix", "check_cmd", "control_bad", "control_good",
               "author_model")
JSON_FIELDS = ("failed_approaches", "footprint")

COLUMNS = ("id", "symptom", "template", "template_hash", "ambiguous", "cause", "fix",
           "failed_approaches", "check_cmd", "control_bad", "control_good", "footprint", "status",
           "author_model", "reviewer", "verdict")


class StoreError(Exception):
    pass


def template_hash(template: str) -> str:
    return hashlib.sha256(template.encode("utf-8")).hexdigest()


def connect(path, readonly: bool = False) -> sqlite3.Connection:
    """Opens the store. A read-only open (PLAN.md §3.6) can't add or change anything."""
    path = Path(path)
    if readonly:
        con = sqlite3.connect("file:%s?mode=ro" % path, uri=True, isolation_level=None)
    else:
        con = sqlite3.connect(str(path), isolation_level=None)
    con.row_factory = sqlite3.Row
    return con


def create(path) -> sqlite3.Connection:
    """Opens the store for writing, creating the file and its tables if they are missing
    (schema.sql is idempotent)."""
    con = connect(path)
    con.executescript(SCHEMA.read_text())
    return con


def append(con, entry_id, kind, actor=None, body=None, at=None) -> int:
    """Adds one row to `events` and returns its id. Rows are never changed afterwards."""
    if kind not in KINDS:
        raise StoreError("unknown event kind %r; known: %s" % (kind, ", ".join(KINDS)))
    if not entry_id:
        raise StoreError("an event needs an entry id")
    text = json.dumps(body or {}, sort_keys=True, ensure_ascii=False)
    if at is None:
        cur = con.execute("INSERT INTO events(entry_id, kind, actor, body) VALUES (?, ?, ?, ?)",
                          (entry_id, kind, actor, text))
    else:
        cur = con.execute("INSERT INTO events(at, entry_id, kind, actor, body) VALUES (?, ?, ?, ?, ?)",
                          (at, entry_id, kind, actor, text))
    return cur.lastrowid


def events(con, entry_id=None) -> list:
    if entry_id is None:
        return con.execute("SELECT * FROM events ORDER BY id").fetchall()
    return con.execute("SELECT * FROM events WHERE entry_id = ? ORDER BY id", (entry_id,)).fetchall()


def fold(rows) -> dict:
    """Replays events (in id order) into {entry_id: row dict}. Pure: this is the whole meaning of an entry.

    Status: a recorded entry is `provisional`. It is `verified` once its control pair has passed and a
    reviewer has upheld it. `suspect` sets it aside until a later `check_passed`. `retired` and
    `refuted` are final. Events about an entry that was never recorded are ignored.
    """
    state: dict = {}
    for ev in rows:
        eid, kind = ev["entry_id"], ev["kind"]
        body = json.loads(ev["body"])
        if kind == "recorded":
            if eid in state:                       # a second `recorded` never overwrites the first
                continue
            row = {"id": eid}
            for f in TEXT_FIELDS:
                row[f] = body.get(f)
            for f in JSON_FIELDS:
                row[f] = json.dumps(body.get(f) or [], sort_keys=True, ensure_ascii=False)
            row["template_hash"] = template_hash(row["template"] or "")
            row["ambiguous"] = 1 if body.get("ambiguous") else 0
            row["reviewer"] = None
            row["verdict"] = None
            row["_checked"] = False
            row["_upheld"] = False
            row["_suspect"] = False
            row["_final"] = False
            state[eid] = row
            continue
        row = state.get(eid)
        if row is None or row["_final"]:
            continue
        if kind == "check_passed":
            row["_checked"] = True
            row["_suspect"] = False
            if body.get("footprint"):              # a recheck on changed code carries the files' new hashes
                row["footprint"] = json.dumps(body["footprint"], sort_keys=True, ensure_ascii=False)
        elif kind == "reviewed":
            row["reviewer"] = body.get("reviewer") or ev["actor"]
            row["verdict"] = body.get("verdict")
            row["_upheld"] = body.get("verdict") == "upheld"
        elif kind == "refuted":
            row["reviewer"] = body.get("reviewer") or ev["actor"]
            row["verdict"] = "refuted"
            row["_upheld"] = False
            row["_final"] = True
        elif kind == "suspect":
            row["_suspect"] = True
        elif kind == "retired":
            row["_final"] = True
        # missed_lookup is a count only; it doesn't change the entry
    for row in state.values():
        if row["_final"]:
            row["status"] = "retired"
        elif row["_suspect"]:
            row["status"] = "suspect"
        elif row["_checked"] and row["_upheld"]:
            row["status"] = "verified"
        else:
            row["status"] = "provisional"
        for k in ("_checked", "_upheld", "_suspect", "_final"):
            del row[k]
    return state


def rebuild(con) -> dict:
    """`mem rebuild`: drops `entries` and the trigram index and rebuilds both from `events` alone.
    Rebuilding twice gives the same table. Returns counts."""
    state = fold(events(con))
    ignored = con.execute(
        "SELECT count(*) FROM events WHERE kind <> 'recorded' AND entry_id NOT IN "
        "(SELECT entry_id FROM events WHERE kind = 'recorded')").fetchone()[0]
    marks = ", ".join("?" for _ in COLUMNS)
    sql = "INSERT INTO entries(%s) VALUES (%s)" % (", ".join(COLUMNS), marks)
    con.execute("BEGIN IMMEDIATE")
    try:
        con.execute("DELETE FROM entries")
        for eid in sorted(state):
            con.execute(sql, [state[eid][c] for c in COLUMNS])
        con.execute("INSERT INTO entries_fts(entries_fts) VALUES ('rebuild')")
        con.execute("COMMIT")
    except BaseException:
        con.execute("ROLLBACK")
        raise
    by_status: dict = {}
    for row in state.values():
        by_status[row["status"]] = by_status.get(row["status"], 0) + 1
    return {"entries": len(state), "by_status": by_status, "ignored_events": ignored}
