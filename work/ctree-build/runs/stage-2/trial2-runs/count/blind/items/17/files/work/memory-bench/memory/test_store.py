"""Tests for the store core: schema, events, `mem rebuild`. Run: pytest memory/"""
import json
import sqlite3
import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import store  # noqa: E402

MEM = Path(__file__).resolve().parent / "mem.py"


def recorded(**over):
    body = {"symptom": "AssertionError: 12 != 13", "template": "AssertionError: <N> != <N>",
            "cause": "off by one", "fix": "use <=", "author_model": "claude-sonnet-5-5",
            "failed_approaches": [{"approach": "retry", "why_failed": "same result"}],
            "footprint": [{"path": "a.py", "sha256": "ab"}]}
    body.update(over)
    return body


@pytest.fixture
def con(tmp_path):
    c = store.create(tmp_path / "m.db")
    yield c
    c.close()


def verify(con, eid, reviewer="claude-fable-5-2"):
    store.append(con, eid, "check_passed", "mem", {})
    store.append(con, eid, "reviewed", reviewer, {"reviewer": reviewer, "verdict": "upheld"})


def test_create_is_idempotent_and_has_tables(tmp_path):
    for _ in range(2):
        c = store.create(tmp_path / "m.db")
    names = {r[0] for r in c.execute("SELECT name FROM sqlite_master")}
    assert {"events", "entries", "entries_fts", "events_no_update", "events_no_delete"} <= names


def test_events_are_append_only(con):
    eid = store.append(con, "e1", "recorded", "t", recorded())
    with pytest.raises(sqlite3.DatabaseError, match="append-only"):
        con.execute("UPDATE events SET kind = 'retired' WHERE id = ?", (eid,))
    with pytest.raises(sqlite3.DatabaseError, match="append-only"):
        con.execute("DELETE FROM events")
    assert len(store.events(con)) == 1


def test_unknown_event_kind_is_refused(con):
    with pytest.raises(store.StoreError):
        store.append(con, "e1", "banana")
    with pytest.raises(store.StoreError):
        store.append(con, "", "recorded")


def test_read_only_open_refuses_writes(tmp_path):
    store.create(tmp_path / "m.db").close()
    ro = store.connect(tmp_path / "m.db", readonly=True)
    with pytest.raises(sqlite3.OperationalError):
        store.append(ro, "e1", "recorded", "t", recorded())


def test_rebuild_makes_entries_from_events(con):
    store.append(con, "e1", "recorded", "t", recorded())
    out = store.rebuild(con)
    assert out["entries"] == 1 and out["by_status"] == {"provisional": 1}
    row = con.execute("SELECT * FROM entries WHERE id = 'e1'").fetchone()
    assert row["template_hash"] == store.template_hash("AssertionError: <N> != <N>")
    assert json.loads(row["failed_approaches"])[0]["approach"] == "retry"
    assert row["status"] == "provisional" and row["ambiguous"] == 0


def test_rebuild_status_follows_events(con):
    for e in ("a", "b", "c", "d"):
        store.append(con, e, "recorded", "t", recorded(template="T " + e))
    verify(con, "a")
    verify(con, "b")
    store.append(con, "b", "suspect", "mem", {})
    verify(con, "c")
    store.append(con, "c", "suspect", "mem", {})
    store.append(con, "c", "check_passed", "mem", {})
    store.append(con, "d", "refuted", "x", {"reviewer": "x"})
    store.rebuild(con)
    got = {r["id"]: r["status"] for r in con.execute("SELECT id, status FROM entries")}
    assert got == {"a": "verified", "b": "suspect", "c": "verified", "d": "retired"}


def test_rebuild_refuted_never_verified_and_retired_is_final(con):
    store.append(con, "a", "recorded", "t", recorded())
    store.append(con, "a", "check_passed", "mem", {})
    store.append(con, "a", "refuted", "r", {"reviewer": "r"})
    verify(con, "a")
    store.rebuild(con)
    assert con.execute("SELECT status FROM entries").fetchone()[0] == "retired"


def test_rebuild_unreviewed_check_is_not_verified(con):
    store.append(con, "a", "recorded", "t", recorded())
    store.append(con, "a", "check_passed", "mem", {})
    store.append(con, "a", "reviewed", "r", {"reviewer": "r", "verdict": "doubtful"})
    store.rebuild(con)
    assert con.execute("SELECT status FROM entries").fetchone()[0] == "provisional"


def snapshot(con):
    return ([tuple(r) for r in con.execute("SELECT * FROM entries ORDER BY id")],
            [tuple(r) for r in con.execute("SELECT rowid FROM entries_fts WHERE entries_fts MATCH 'off'")])


def test_rebuild_twice_gives_same_table(con):
    store.append(con, "a", "recorded", "t", recorded(cause="off by one in the range"))
    verify(con, "a")
    store.rebuild(con)
    first = snapshot(con)
    store.rebuild(con)
    assert snapshot(con) == first


def test_rebuild_repairs_a_damaged_entries_table(con):
    store.append(con, "a", "recorded", "t", recorded(cause="stale row returned"))
    store.rebuild(con)
    good = snapshot(con)
    con.execute("UPDATE entries SET fix = 'garbage', status = 'verified'")
    con.execute("INSERT INTO entries(id, symptom, template, template_hash, cause, fix) "
                "VALUES ('ghost', 's', 't', 'h', 'c', 'f')")
    store.rebuild(con)
    assert snapshot(con) == good
    assert con.execute("SELECT count(*) FROM entries WHERE id = 'ghost'").fetchone()[0] == 0


def test_rebuild_refills_the_trigram_index(con):
    store.append(con, "a", "recorded", "t", recorded(cause="timezone dropped from the slot"))
    store.append(con, "b", "recorded", "t", recorded(template="other", cause="a missing lock"))
    store.rebuild(con)
    hits = [r[0] for r in con.execute(
        "SELECT e.id FROM entries_fts JOIN entries e ON e.rowid = entries_fts.rowid "
        "WHERE entries_fts MATCH 'timezone'")]
    assert hits == ["a"]
    # a retired entry's text is still indexed; lookup filters by status. Rebuild only mirrors entries.
    store.append(con, "a", "retired", "t", {})
    store.rebuild(con)
    assert con.execute("SELECT status FROM entries WHERE id = 'a'").fetchone()[0] == "retired"


def test_rebuild_ignores_events_of_unknown_entries_and_second_recorded(con):
    store.append(con, "ghost", "suspect", "t", {})
    store.append(con, "a", "recorded", "t", recorded(cause="first"))
    store.append(con, "a", "recorded", "t", recorded(cause="second"))
    out = store.rebuild(con)
    assert out["entries"] == 1 and out["ignored_events"] == 1
    assert con.execute("SELECT cause FROM entries").fetchone()[0] == "first"


def run_mem(*args, db=None):
    cmd = [sys.executable, str(MEM)] + (["--db", str(db)] if db else []) + list(args)
    return subprocess.run(cmd, capture_output=True, text=True)


def test_mem_help_lists_rebuild():
    out = run_mem("--help")
    assert out.returncode == 0 and "rebuild" in out.stdout


def test_mem_rebuild_command(tmp_path):
    db = tmp_path / "m.db"
    assert run_mem("init", db=db).returncode == 0
    c = store.connect(db)
    store.append(c, "a", "recorded", "t", recorded())
    c.close()
    out = run_mem("rebuild", db=db)
    assert out.returncode == 0, out.stderr
    assert json.loads(out.stdout)["entries"] == 1
    assert store.connect(db, readonly=True).execute("SELECT count(*) FROM entries").fetchone()[0] == 1
