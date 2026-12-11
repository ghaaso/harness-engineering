"""The memory store (PLAN.md 3.1, 3.2, 3.5, 3.6): one SQLite file, Python's built-in sqlite3.

`events` is the record: rows are only added (triggers in schema.sql refuse UPDATE and DELETE).
`entries` and `entries_fts` are derived: `rebuild` replays `events` and rewrites both.
Runs 3.9+ (the system Python) as well as 3.12.
"""
from __future__ import annotations

import json
import sqlite3
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCHEMA = HERE / "schema.sql"

# What `mem` accepts as an event kind (schema.sql leaves the column free so kinds can be added
# without rebuilding an append-only table).
EVENT_KINDS = ("recorded", "reviewed", "refuted", "suspect", "check_passed", "retired", "missed_lookup")

# Fields a `recorded` event body carries, with the value an entry gets when the body omits it.
ENTRY_FIELDS = {
    "symptom": None,
    "template": None,
    "template_hash": None,
    "cause": None,
    "fix": None,
    "failed_approaches": [],
    "check_cmd": None,
    "control_bad": None,
    "control_good": None,
    "footprint": [],
    "author_model": None,
    "reviewer": None,
    "verdict": None,
    "source": "planted",
}
JSON_FIELDS = ("failed_approaches", "footprint")


class StoreError(Exception):
    pass


def connect(path, readonly=False):
    """Open the store. Benchmark runs pass readonly=True: SQLite then refuses every write."""
    path = Path(path)
    if readonly:
        if not path.exists():
            raise StoreError("no store at %s" % path)
        con = sqlite3.connect("file:%s?mode=ro" % path.as_posix(), uri=True)
    else:
        con = sqlite3.connect(str(path))
    con.row_factory = sqlite3.Row
    return con


def init(path):
    """Create the store (or bring an existing one up to date; every statement is IF NOT EXISTS)."""
    con = connect(path)
    try:
        con.executescript(SCHEMA.read_text())
        con.commit()
    finally:
        con.close()


def append_event(con, entry_id, kind, actor=None, body=None):
    """Add one row to `events`. Returns its id. The only write path to the record."""
    if kind not in EVENT_KINDS:
        raise StoreError("unknown event kind %r (expected one of %s)" % (kind, ", ".join(EVENT_KINDS)))
    if not entry_id:
        raise StoreError("an event needs an entry id")
    body = {} if body is None else body
    cur = con.execute(
        "INSERT INTO events(entry_id, kind, actor, body) VALUES (?, ?, ?, ?)",
        (entry_id, kind, actor, json.dumps(body, sort_keys=True)),
    )
    return cur.lastrowid


def _status(st):
    if st["retired"]:
        return "retired"
    if st["suspect"]:
        return "suspect"
    if st["checked"] and st["verdict"] == "upheld" and st["reviewer"] and st["reviewer"] != st["author_model"]:
        return "verified"
    return "provisional"


def replay(rows):
    """Fold events (in id order) into {entry_id: state}. Pure: no database access.

    Each state holds the entry fields plus flags. Status is recomputed after every event:
      retired (a `retired` event, or a `refuted` one)  >  suspect  >  verified  >  provisional.
    verified needs a passed check, a reviewer who is not the author, and the verdict "upheld".
    A `check_passed` event clears `suspect`; a new `recorded` event for a live id is ignored.
    """
    states = {}
    for r in rows:
        eid, kind, actor = r["entry_id"], r["kind"], r["actor"]
        body = json.loads(r["body"])
        st = states.get(eid)
        if kind == "recorded":
            if st is not None:
                continue
            st = {"id": eid, "checked": False, "suspect": False, "retired": False}
            for f, default in ENTRY_FIELDS.items():
                st[f] = body.get(f, default)
            st["ambiguous_declared"] = bool(body.get("ambiguous", False))
            if not st["author_model"]:
                st["author_model"] = actor
            states[eid] = st
        elif st is None:
            continue  # an event about an entry that was never recorded changes nothing
        elif kind == "reviewed":
            st["reviewer"] = body.get("reviewer", actor)
            st["verdict"] = body.get("verdict")
        elif kind == "refuted":
            st["reviewer"] = body.get("reviewer", actor)
            st["verdict"] = "refuted"
            st["retired"] = True
        elif kind == "check_passed":
            st["checked"] = True
            st["suspect"] = False
            if body.get("footprint"):  # a re-check on changed code takes that copy's file hashes
                st["footprint"] = body["footprint"]
        elif kind == "suspect":
            st["suspect"] = True
        elif kind == "retired":
            st["retired"] = True
        # missed_lookup is counted from `events` directly and changes no entry
        st["status"] = _status(st)
    for st in states.values():
        st["status"] = _status(st)
    return states


def rebuild(con):
    """Rebuild `entries` and `entries_fts` from `events`. Returns the number of entries.

    Deterministic: the same events always give the same rows, so running it twice changes nothing.
    `ambiguous` is declared by the entry or derived: two live entries (not retired) that share a
    template hash with different causes are both ambiguous.
    """
    rows = con.execute("SELECT entry_id, kind, actor, body FROM events ORDER BY id").fetchall()
    states = replay(rows)
    by_hash = {}
    for st in states.values():
        if not st["retired"] and st["template_hash"]:
            by_hash.setdefault(st["template_hash"], set()).add(st["cause"])
    with con:
        con.execute("DELETE FROM entries")
        for eid in sorted(states):
            st = states[eid]
            missing = [f for f in ("symptom", "template", "template_hash", "cause", "fix") if not st[f]]
            if missing:
                raise StoreError("entry %s has no %s in its recorded event" % (eid, ", ".join(missing)))
            ambiguous = st["ambiguous_declared"] or len(by_hash.get(st["template_hash"], ())) > 1
            con.execute(
                "INSERT INTO entries(id, symptom, template, template_hash, ambiguous, cause, fix,"
                " failed_approaches, check_cmd, control_bad, control_good, footprint, status,"
                " author_model, reviewer, verdict) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                (
                    eid, st["symptom"], st["template"], st["template_hash"], int(ambiguous),
                    st["cause"], st["fix"], json.dumps(st["failed_approaches"]), st["check_cmd"],
                    st["control_bad"], st["control_good"], json.dumps(st["footprint"]), st["status"],
                    st["author_model"], st["reviewer"], st["verdict"],
                ),
            )
        con.execute("INSERT INTO entries_fts(entries_fts) VALUES ('rebuild')")
    return len(states)
