import json
import sqlite3
import subprocess
import sys

import pytest

import store
from conftest import MEMORY, record, recorded_body


def rows(con, table="entries"):
    return [dict(r) for r in con.execute("SELECT * FROM %s ORDER BY 1" % table)]


def test_init_makes_tables_and_is_repeatable(db):
    store.init(db)  # a second init changes nothing and does not fail
    con = store.connect(db)
    names = {r[0] for r in con.execute("SELECT name FROM sqlite_master")}
    assert {"events", "entries", "entries_fts", "events_no_update", "events_no_delete"} <= names


def test_events_refuse_update_and_delete(con):
    store.append_event(con, "e1", "recorded", "x", recorded_body())
    con.commit()
    with pytest.raises(sqlite3.DatabaseError, match="append-only"):
        con.execute("UPDATE events SET kind = 'retired'")
    with pytest.raises(sqlite3.DatabaseError, match="append-only"):
        con.execute("DELETE FROM events")


def test_unknown_event_kind_and_bad_body_are_refused(con):
    with pytest.raises(store.StoreError):
        store.append_event(con, "e1", "deleted", "x", {})
    with pytest.raises(sqlite3.IntegrityError):  # body must be JSON (schema CHECK)
        con.execute("INSERT INTO events(entry_id, kind, body) VALUES ('e1', 'recorded', 'nope')")


def test_readonly_store_refuses_writes(db):
    ro = store.connect(db, readonly=True)
    with pytest.raises(sqlite3.OperationalError, match="readonly"):
        ro.execute("INSERT INTO events(entry_id, kind) VALUES ('e1', 'recorded')")
    with pytest.raises(store.StoreError):
        store.connect(db.parent / "missing.db", readonly=True)


def test_rebuild_makes_entries_from_events(con):
    record(con, "e1")
    assert store.rebuild(con) == 1
    (e,) = rows(con)
    assert e["id"] == "e1" and e["status"] == "verified" and e["ambiguous"] == 0
    assert e["author_model"] == "haiku" and e["reviewer"] == "opus" and e["verdict"] == "upheld"


def test_rebuild_twice_changes_nothing(con):
    record(con, "e1")
    record(con, "e2", template_hash="h2", cause="another cause")
    store.rebuild(con)
    first = rows(con)
    store.rebuild(con)
    assert rows(con) == first


def test_rebuild_drops_rows_that_are_not_in_events(con):
    record(con, "e1")
    store.rebuild(con)
    with con:  # entries is derived, so a hand-made row must not survive a rebuild
        con.execute(
            "INSERT INTO entries(id, symptom, template, template_hash, cause, fix) "
            "VALUES ('ghost', 's', 't', 'hx', 'c', 'f')"
        )
    store.rebuild(con)
    assert [r["id"] for r in rows(con)] == ["e1"]


def test_rebuild_from_an_empty_entries_table_gives_the_same_rows(con):
    record(con, "e1")
    store.rebuild(con)
    before = rows(con)
    with con:
        con.execute("DELETE FROM entries")
    store.rebuild(con)
    assert rows(con) == before


def test_rebuild_refills_the_trigram_index(con):
    record(con, "e1", cause="the weekday was read in UTC")
    store.rebuild(con)
    assert len(con.execute("SELECT rowid FROM entries_fts WHERE entries_fts MATCH 'weekday'").fetchall()) == 1
    with con:
        con.execute("DELETE FROM entries")
    store.rebuild(con)
    assert len(con.execute("SELECT rowid FROM entries_fts WHERE entries_fts MATCH 'weekday'").fetchall()) == 1
    assert con.execute("SELECT rowid FROM entries_fts WHERE entries_fts MATCH 'zebra'").fetchall() == []


@pytest.mark.parametrize(
    "events, status",
    [
        (["recorded"], "provisional"),
        (["recorded", "check_passed"], "provisional"),  # no review yet
        (["recorded", "reviewed"], "provisional"),  # no passed check
        (["recorded", "check_passed", "reviewed"], "verified"),
        (["recorded", "check_passed", "reviewed", "suspect"], "suspect"),
        (["recorded", "check_passed", "reviewed", "suspect", "check_passed"], "verified"),
        (["recorded", "check_passed", "reviewed", "retired"], "retired"),
        (["recorded", "check_passed", "reviewed", "retired", "check_passed"], "retired"),
        (["recorded", "check_passed", "refuted"], "retired"),
    ],
)
def test_rebuild_status_follows_the_events(con, events, status):
    bodies = {"reviewed": {"reviewer": "opus", "verdict": "upheld"}, "refuted": {"reviewer": "opus"}}
    with con:
        for kind in events:
            body = recorded_body() if kind == "recorded" else bodies.get(kind, {})
            store.append_event(con, "e1", kind, "haiku" if kind == "recorded" else "mem", body)
    store.rebuild(con)
    assert rows(con)[0]["status"] == status


def test_rebuild_never_verifies_a_review_by_the_author(con):
    record(con, "e1", author="opus", reviewer="opus")
    store.rebuild(con)
    assert rows(con)[0]["status"] == "provisional"


def test_rebuild_never_verifies_a_refuted_entry(con):
    record(con, "e1", verdict="refuted")
    store.rebuild(con)
    assert rows(con)[0]["status"] == "provisional"


def test_rebuild_flags_one_template_with_two_causes_as_ambiguous(con):
    record(con, "e1")
    record(con, "e2", cause="a different cause")
    record(con, "e3", template_hash="h9", template="other")
    store.rebuild(con)
    flags = {r["id"]: r["ambiguous"] for r in rows(con)}
    assert flags == {"e1": 1, "e2": 1, "e3": 0}
    with con:
        store.append_event(con, "e2", "retired", "mem", {})
    store.rebuild(con)  # a retired entry no longer makes its sibling ambiguous
    assert {r["id"]: r["ambiguous"] for r in rows(con)}["e1"] == 0


def test_rebuild_ignores_events_about_an_unrecorded_entry(con):
    with con:
        store.append_event(con, "ghost", "suspect", "mem", {})
    assert store.rebuild(con) == 0


def test_rebuild_refuses_a_recorded_event_with_no_cause(con):
    with con:
        store.append_event(con, "e1", "recorded", "x", recorded_body(cause=None))
    with pytest.raises(store.StoreError, match="cause"):
        store.rebuild(con)
    assert rows(con) == []  # nothing half-written


def mem(db, *args):
    return subprocess.run(
        [sys.executable, str(MEMORY / "mem.py"), "--store", str(db), *args], capture_output=True, text=True
    )


def test_cli_help_lists_rebuild():
    out = subprocess.run([sys.executable, str(MEMORY / "mem.py"), "--help"], capture_output=True, text=True)
    assert out.returncode == 0 and "rebuild" in out.stdout


def test_cli_event_then_rebuild(tmp_path):
    db = tmp_path / "m.db"
    assert mem(db, "init").returncode == 0
    body = json.dumps(recorded_body())
    assert mem(db, "event", "e1", "recorded", "--actor", "haiku", "--body", body).returncode == 0
    assert mem(db, "event", "e1", "check_passed").returncode == 0
    r = mem(db, "rebuild")
    assert r.returncode == 0 and json.loads(r.stdout) == {"rebuilt": 1}
    con = store.connect(db, readonly=True)
    assert con.execute("SELECT status FROM entries").fetchone()[0] == "provisional"


def test_cli_without_a_store_is_a_usage_error():
    out = subprocess.run(
        [sys.executable, str(MEMORY / "mem.py"), "rebuild"], capture_output=True, text=True, env={"PATH": ""}
    )
    assert out.returncode == 2 and "no store" in out.stderr
