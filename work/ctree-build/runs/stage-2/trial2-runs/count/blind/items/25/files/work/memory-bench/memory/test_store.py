"""P1: the store core, the append-only record and `mem rebuild` (PLAN.md §3.2, §3.5)."""
import json
import os
import sqlite3
import subprocess
import sys
from pathlib import Path

import pytest

import mask
import store

MEM = Path(__file__).resolve().parent / "mem.py"


def recorded(entry_id, **kw):
    body = dict(symptom="E ValueError: bad value 12", cause="cause of " + entry_id, fix="fix of " + entry_id,
                template="ValueError: bad value <n>", author_model="haiku", failed_approaches=[
                    {"approach": "wrap in try", "why_failed": "hides it"}])
    body.update(kw)
    body["template_hash"] = mask.template_hash(body["template"])
    return body


@pytest.fixture
def conn(tmp_path):
    c = store.init(tmp_path / "m.db")
    yield c
    c.close()


def put(conn, entry_id, kind="recorded", actor="t", **kw):
    body = recorded(entry_id, **kw) if kind == "recorded" else kw
    store.append_event(conn, entry_id, kind, body, actor)


def dump(conn):
    rows = [tuple(r) for r in conn.execute("SELECT * FROM entries ORDER BY id")]
    fts = [tuple(r) for r in conn.execute(
        "SELECT e.id FROM entries e WHERE e.rowid IN (SELECT rowid FROM entries_fts WHERE entries_fts MATCH 'bad') "
        "ORDER BY e.id")]
    return rows, fts


def test_init_makes_the_tables_and_is_safe_twice(tmp_path):
    store.init(tmp_path / "m.db").close()
    c = store.init(tmp_path / "m.db")
    names = {r[0] for r in c.execute("SELECT name FROM sqlite_master")}
    assert {"events", "entries", "entries_fts", "events_no_update", "events_no_delete"} <= names


def test_events_are_append_only(conn):
    put(conn, "a")
    with pytest.raises(sqlite3.DatabaseError, match="append-only"):
        conn.execute("UPDATE events SET kind = 'retired'")
    with pytest.raises(sqlite3.DatabaseError, match="append-only"):
        conn.execute("DELETE FROM events")
    with pytest.raises(sqlite3.DatabaseError, match="append-only"):
        conn.execute("INSERT OR REPLACE INTO events (id, entry_id, kind) VALUES (1, 'a', 'retired')")
    assert conn.execute("SELECT COUNT(*) FROM events").fetchone()[0] == 1


def test_unknown_event_kind_is_refused(conn):
    with pytest.raises(ValueError):
        store.append_event(conn, "a", "forgotten", {})
    with pytest.raises(sqlite3.DatabaseError):
        store.append_event(conn, "a", "recorded", {}) and conn.execute(
            "INSERT INTO events (entry_id, kind, body) VALUES ('a', 'recorded', 'not json')")


def test_rebuild_makes_entries_from_events_alone(conn):
    put(conn, "a")
    put(conn, "b", template="KeyError: <str>", symptom="KeyError: 'x'")
    assert conn.execute("SELECT COUNT(*) FROM entries").fetchone()[0] == 0   # nothing derived yet
    assert store.rebuild(conn) == 2
    a = conn.execute("SELECT * FROM entries WHERE id = 'a'").fetchone()
    assert (a["cause"], a["status"], a["author_model"]) == ("cause of a", "provisional", "haiku")
    assert json.loads(a["failed_approaches"])[0]["why_failed"] == "hides it"


def test_rebuild_twice_gives_the_same_entries_and_index(conn):
    for i in "abc":
        put(conn, i)
    put(conn, "a", "check_passed")
    put(conn, "a", "reviewed", reviewer="opus", verdict="upheld")
    store.rebuild(conn)
    first = dump(conn)
    store.rebuild(conn)
    assert dump(conn) == first


def test_rebuild_restores_lost_entries_and_index(conn):
    put(conn, "a")
    store.rebuild(conn)
    before = dump(conn)
    conn.execute("DELETE FROM entries")
    conn.execute("INSERT INTO entries_fts(entries_fts) VALUES ('delete-all')")
    store.rebuild(conn)
    assert dump(conn) == before
    assert before[1], "the full-text index finds the entry"


def test_rebuild_never_changes_events(conn):
    put(conn, "a")
    put(conn, "a", "suspect")
    rows = [tuple(r) for r in conn.execute("SELECT * FROM events")]
    store.rebuild(conn)
    assert [tuple(r) for r in conn.execute("SELECT * FROM events")] == rows


def test_rebuild_status_follows_the_events(conn):
    put(conn, "a")
    store.rebuild(conn)
    status = lambda: conn.execute("SELECT status FROM entries WHERE id='a'").fetchone()[0]  # noqa: E731
    assert status() == "provisional"
    put(conn, "a", "check_passed")
    store.rebuild(conn)
    assert status() == "provisional", "a passed check alone is not enough"
    put(conn, "a", "reviewed", reviewer="opus", verdict="upheld")
    store.rebuild(conn)
    assert status() == "verified"
    put(conn, "a", "suspect")
    store.rebuild(conn)
    assert status() == "suspect"
    put(conn, "a", "check_passed")
    store.rebuild(conn)
    assert status() == "verified", "a passed check brings a suspect entry back"
    put(conn, "a", "retired")
    put(conn, "a", "check_passed")
    store.rebuild(conn)
    assert status() == "retired", "retired stays retired"


def test_rebuild_refuted_entry_is_never_verified(conn):
    put(conn, "a")
    put(conn, "a", "check_passed")
    put(conn, "a", "refuted", reviewer="opus")
    put(conn, "a", "reviewed", reviewer="opus", verdict="upheld")
    store.rebuild(conn)
    assert conn.execute("SELECT status, verdict FROM entries").fetchone()[:] == ("retired", "refuted")


def test_rebuild_seed_never_becomes_verified(conn):
    put(conn, "a", seed=1, source="stackoverflow", source_info={"link": "x"})
    put(conn, "a", "check_passed")
    put(conn, "a", "reviewed", reviewer="opus", verdict="upheld")
    store.rebuild(conn)
    row = conn.execute("SELECT status, seed, source FROM entries").fetchone()
    assert tuple(row) == ("provisional", 1, "stackoverflow")


def test_rebuild_marks_a_template_with_two_causes_ambiguous(conn):
    put(conn, "a")
    put(conn, "b", cause="a different cause")
    put(conn, "c", template="OtherError", symptom="OtherError")
    store.rebuild(conn)
    amb = dict(conn.execute("SELECT id, ambiguous FROM entries").fetchall())
    assert amb == {"a": 1, "b": 1, "c": 0}
    put(conn, "b", "retired")
    store.rebuild(conn)
    assert dict(conn.execute("SELECT id, ambiguous FROM entries").fetchall())["a"] == 0


def test_refresh_entry_matches_rebuild(conn):
    put(conn, "a")
    store.refresh_entry(conn, "a")
    put(conn, "b", cause="other")
    store.refresh_entry(conn, "b")
    put(conn, "a", "check_passed")
    put(conn, "a", "reviewed", reviewer="opus", verdict="upheld")
    store.refresh_entry(conn, "a")
    one_by_one = dump(conn)
    store.rebuild(conn)
    assert dump(conn) == one_by_one


def test_rebuild_the_index_finds_trigram_parts(conn):
    put(conn, "a", symptom="E ValueError: bad value 12")
    store.rebuild(conn)
    hit = conn.execute("SELECT id FROM entries WHERE rowid IN (SELECT rowid FROM entries_fts "
                       "WHERE entries_fts MATCH 'alueErr')").fetchall()
    assert [r[0] for r in hit] == ["a"]


def test_read_only_store_refuses_writes(tmp_path):
    store.init(tmp_path / "m.db").close()
    ro = store.connect(tmp_path / "m.db", readonly=True)
    with pytest.raises(sqlite3.OperationalError, match="readonly"):
        store.append_event(ro, "a", "retired", {})


def test_mask_gives_one_template_for_the_same_error(tmp_path):
    a = mask.mask("E   ValueError: no slot at 2026-03-29T01:30:00 in /x/y/app.py line 12")
    b = mask.mask("ValueError: no slot at 2026-10-25T01:30:00 in /tmp/q/z/app.py line 99")
    assert a == b == "ValueError: no slot at <time> in <path> line <n>"


# ---- the command line ----

def run(db, *args, check=True):
    p = subprocess.run([sys.executable, str(MEM), "--db", str(db), *args], capture_output=True, text=True,
                       env={**os.environ, "MEM_DB": ""})
    if check:
        assert p.returncode == 0, p.stderr
    return p


def test_cli_help_lists_init_rebuild_and_event():
    out = run("x.db", "--help").stdout
    for word in ("init", "rebuild", "event"):
        assert word in out


def test_cli_init_rebuild_and_show(tmp_path):
    db = tmp_path / "m.db"
    run(db, "init")
    c = store.connect(db)
    put(c, "a")
    c.close()
    assert "rebuilt 1 entries" in run(db, "rebuild").stdout
    assert json.loads(run(db, "show", "a").stdout)["cause"] == "cause of a"
    assert run(db, "show", "nope", check=False).returncode == 1


def test_cli_event_updates_the_entry_and_refuses_recorded(tmp_path):
    db = tmp_path / "m.db"
    run(db, "init")
    c = store.connect(db)
    put(c, "a")
    store.refresh_entry(c, "a")
    c.close()
    run(db, "event", "a", "retired", "--body", '{"why": "gone"}')
    assert json.loads(run(db, "show", "a").stdout)["status"] == "retired"
    assert run(db, "event", "a", "recorded", check=False).returncode != 0
