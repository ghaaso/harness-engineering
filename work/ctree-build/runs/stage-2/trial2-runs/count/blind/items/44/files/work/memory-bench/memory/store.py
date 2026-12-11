"""The memory store (PLAN.md §3.2): one SQLite file. `events` is the record; `entries` is derived from it."""
from __future__ import annotations

import json
import sqlite3
from pathlib import Path

HERE = Path(__file__).resolve().parent
KINDS = ("recorded", "check_passed", "reviewed", "refuted", "suspect", "retired", "missed_lookup")
# The fields a `recorded` event carries into `entries`.
FIELDS = ("symptom", "template", "template_hash", "ambiguous", "cause", "fix", "failed_approaches", "check_cmd",
          "control_bad", "control_good", "footprint", "author_model", "seed", "source", "source_info")
JSON_FIELDS = ("failed_approaches", "footprint", "source_info")
COLUMNS = ("id",) + FIELDS + ("status", "reviewer", "verdict")


def connect(path, readonly: bool = False) -> sqlite3.Connection:
    """Open a store. Read-only is `mode=ro`, so a write is refused by SQLite itself (PLAN.md §3.6)."""
    if readonly:
        conn = sqlite3.connect("file:%s?mode=ro" % Path(path).resolve(), uri=True)
    else:
        conn = sqlite3.connect(str(path), isolation_level=None)  # explicit transactions
    conn.row_factory = sqlite3.Row
    return conn


def init(path) -> sqlite3.Connection:
    """Create the store file from schema.sql (safe on an existing store: everything is IF NOT EXISTS)."""
    conn = connect(path)
    conn.executescript((HERE / "schema.sql").read_text())
    return conn


def append_event(conn, entry_id: str, kind: str, body: dict, actor: str = None) -> int:
    if kind not in KINDS:
        raise ValueError("unknown event kind %r (one of %s)" % (kind, ", ".join(KINDS)))
    cur = conn.execute("INSERT INTO events (entry_id, kind, actor, body) VALUES (?, ?, ?, ?)",
                       (entry_id, kind, actor, json.dumps(body, sort_keys=True)))
    return cur.lastrowid


def fold(events) -> dict:
    """The entry's row from its events, in order; None if it was never recorded.

    recorded -> provisional. Verified needs a passed check AND an upheld review (a seed never gets there).
    suspect and retired hold it back; a passed check after suspect brings it back."""
    row, checked, upheld = None, False, False
    for ev in events:
        kind, body = ev["kind"], json.loads(ev["body"])
        if kind == "recorded":
            row = {f: body.get(f) for f in FIELDS}
            row.update(id=ev["entry_id"], status="provisional", reviewer=None, verdict=None)
            checked = upheld = False
        elif row is None or row["status"] == "retired":
            continue
        elif kind == "check_passed":
            checked = True
            if body.get("footprint"):  # a re-run check re-baselines what the entry protects
                row["footprint"] = body["footprint"]
            if row["status"] == "suspect" and upheld:
                row["status"] = "verified"
        elif kind == "reviewed":
            row["reviewer"], row["verdict"] = body.get("reviewer"), body.get("verdict")
            upheld = row["verdict"] == "upheld"
        elif kind == "refuted":
            row["reviewer"], row["verdict"], row["status"] = body.get("reviewer"), "refuted", "retired"
        elif kind == "suspect":
            if row["status"] == "verified":
                row["status"] = "suspect"
        elif kind == "retired":
            row["status"] = "retired"
        if row["status"] == "provisional" and checked and upheld and not row["seed"]:
            row["status"] = "verified"
    if row is not None:
        for f in JSON_FIELDS:
            empty = {} if f == "source_info" else []
            row[f] = json.dumps(row[f] if row[f] is not None else empty, sort_keys=True)
        row["ambiguous"] = int(bool(row["ambiguous"]))
        row["seed"] = int(bool(row["seed"]))
        row["source"] = row["source"] or "planted"
    return row


def _events_of(conn, entry_id):
    return conn.execute("SELECT kind, body, entry_id FROM events WHERE entry_id = ? ORDER BY id", (entry_id,)).fetchall()


def _fts_delete(conn, old):
    conn.execute("INSERT INTO entries_fts(entries_fts, rowid, template, symptom, cause) VALUES ('delete', ?, ?, ?, ?)",
                 (old["rowid"], old["template"], old["symptom"], old["cause"]))


def _fts_insert(conn, entry_id):
    new = conn.execute("SELECT rowid, template, symptom, cause FROM entries WHERE id = ?", (entry_id,)).fetchone()
    conn.execute("INSERT INTO entries_fts(rowid, template, symptom, cause) VALUES (?, ?, ?, ?)", tuple(new))


def norm(s):
    return " ".join((s or "").casefold().split())


def _ambiguity(conn, template_hash):
    """Derived: a template is ambiguous when live entries under it disagree on the cause (or an entry said so)."""
    rows = conn.execute("SELECT id, cause FROM entries WHERE template_hash = ? AND status != 'retired'",
                        (template_hash,)).fetchall()
    several = len({norm(r["cause"]) for r in rows}) > 1
    for r in rows:
        said = any(json.loads(e["body"]).get("ambiguous") for e in _events_of(conn, r["id"]) if e["kind"] == "recorded")
        conn.execute("UPDATE entries SET ambiguous = ? WHERE id = ?", (int(several or said), r["id"]))


def _insert_row(conn, row):
    conn.execute("INSERT INTO entries (%s) VALUES (%s)" % (", ".join(COLUMNS), ", ".join("?" * len(COLUMNS))),
                 [row[c] for c in COLUMNS])


def refresh_entry(conn, entry_id: str) -> None:
    """Bring one entry's row, its index rows and its template's ambiguity up to date from its events.
    The same result as `rebuild`, without redoing everything. Call inside a transaction."""
    old = conn.execute("SELECT rowid, * FROM entries WHERE id = ?", (entry_id,)).fetchone()
    hashes = set()
    if old is not None:
        _fts_delete(conn, old)
        conn.execute("DELETE FROM entries WHERE id = ?", (entry_id,))
        hashes.add(old["template_hash"])
    row = fold(_events_of(conn, entry_id))
    if row is not None:
        _insert_row(conn, row)
        hashes.add(row["template_hash"])
    for h in hashes:
        _ambiguity(conn, h)
    if row is not None:
        _fts_insert(conn, entry_id)


def rebuild(conn) -> int:
    """`mem rebuild`: drop every row of `entries` and its indexes and rebuild them from `events` alone.
    Returns the number of entries."""
    conn.execute("BEGIN IMMEDIATE")
    try:
        conn.execute("DELETE FROM entries")
        ids = [r[0] for r in conn.execute("SELECT entry_id, MIN(id) m FROM events GROUP BY entry_id ORDER BY m")]
        for entry_id in ids:
            row = fold(_events_of(conn, entry_id))
            if row is not None:
                _insert_row(conn, row)
        for (h,) in conn.execute("SELECT DISTINCT template_hash FROM entries").fetchall():
            _ambiguity(conn, h)
        conn.execute("INSERT INTO entries_fts(entries_fts) VALUES ('rebuild')")
        n = conn.execute("SELECT COUNT(*) FROM entries").fetchone()[0]
        conn.execute("COMMIT")
        return n
    except BaseException:
        conn.execute("ROLLBACK")
        raise
