"""Tests for the store core (step 4a): init, events, rebuild (P1) and the write gate (P2, measure M2)."""
import json
import sqlite3
import subprocess
import sys
from pathlib import Path

import pytest

import mem

MEM = Path(mem.__file__)


def git(repo, *a):
    return subprocess.run(["git", "-C", str(repo), *a], check=True, capture_output=True, text=True).stdout.strip()


@pytest.fixture
def repo(tmp_path):
    r = tmp_path / "repo"
    r.mkdir()
    git(r, "init", "-q")
    git(r, "config", "user.email", "t@example.com")
    git(r, "config", "user.name", "t")
    (r / "app.py").write_text("x = 1  # BUG\n")
    git(r, "add", ".")
    git(r, "commit", "-qm", "bad")
    bad = git(r, "rev-parse", "HEAD")
    (r / "app.py").write_text("x = 1\n")
    git(r, "commit", "-qam", "good")
    return dict(path=r, bad=bad, good=git(r, "rev-parse", "HEAD"))


@pytest.fixture
def store(tmp_path):
    p = tmp_path / "memory.db"
    mem.init_store(p)
    con = mem.open_store(p)
    yield con
    con.close()


def entry(repo, **kw):
    e = dict(symptom="AssertionError: 5 != 6 in test_total\nmore lines", cause="off by one in total",
             fix="use <= not <", check_cmd="! grep -q BUG app.py", control_bad=repo["bad"],
             control_good=repo["good"], footprint=["app.py"], author_model="sonnet",
             reviewer="opus", verdict="upheld")
    e.update(kw)
    return e


def count(con, table="events"):
    return con.execute("SELECT count(*) FROM %s" % table).fetchone()[0]


def status(con):
    return con.execute("SELECT status FROM entries").fetchone()[0]


# ---- P1: the store and its events

def test_init_creates_tables_and_fts(store):
    names = {r[0] for r in store.execute("SELECT name FROM sqlite_master")}
    assert {"events", "entries", "entries_fts"} <= names


def test_events_refuse_update_and_delete(store):
    mem.add_event(store, "e1", "recorded", {}, "t")
    for sql in ("UPDATE events SET kind='x'", "DELETE FROM events"):
        with pytest.raises(sqlite3.DatabaseError, match="append-only"):
            store.execute(sql)


def test_unknown_event_kind_is_refused(store):
    with pytest.raises(ValueError):
        mem.add_event(store, "e1", "invented", {})


def test_read_only_open_refuses_writes(tmp_path, store):
    store.close()
    ro = mem.open_store(tmp_path / "memory.db", write=False)
    with pytest.raises(sqlite3.OperationalError):
        ro.execute("INSERT INTO events(entry_id, kind) VALUES ('a','recorded')")


def test_rebuild_recreates_entries_from_events(repo, store):
    r = mem.add_entry(store, entry(repo), repo["path"])
    before = [tuple(x) for x in store.execute("SELECT * FROM entries ORDER BY id")]
    assert r["status"] == "verified" and len(before) == 1
    store.execute("DELETE FROM entries")
    assert count(store, "entries") == 0
    assert mem.rebuild(store) == 1
    assert [tuple(x) for x in store.execute("SELECT * FROM entries ORDER BY id")] == before


def test_rebuild_refills_the_trigram_index(repo, store):
    mem.add_entry(store, entry(repo), repo["path"])
    store.execute("DELETE FROM entries")
    mem.rebuild(store)
    hit = store.execute("SELECT rowid FROM entries_fts WHERE entries_fts MATCH ?", ('"off by one"',)).fetchall()
    assert len(hit) == 1


def test_rebuild_does_not_touch_events(repo, store):
    mem.add_entry(store, entry(repo), repo["path"])
    n = count(store)
    mem.rebuild(store)
    mem.rebuild(store)
    assert count(store) == n


def test_rebuild_status_follows_the_events(repo, store):
    r = mem.add_entry(store, entry(repo), repo["path"])
    mem.add_event(store, r["id"], "suspect", {"why": "footprint changed"}, "t")
    mem.rebuild(store)
    assert status(store) == "suspect"
    mem.add_event(store, r["id"], "check_passed", {}, "t")
    mem.rebuild(store)
    assert status(store) == "verified"
    mem.add_event(store, r["id"], "retired", {}, "t")
    mem.rebuild(store)
    assert status(store) == "retired"


def test_rebuild_ignores_events_of_entries_never_recorded(store):
    mem.add_event(store, "ghost", "suspect", {}, "t")
    assert mem.rebuild(store) == 0


def test_cli_init_rebuild_and_help(tmp_path):
    db = tmp_path / "s.db"

    def run(*a):
        return subprocess.run([sys.executable, str(MEM), "--db", str(db), *a], capture_output=True, text=True)

    assert run("init").returncode == 0
    p = run("rebuild")
    assert p.returncode == 0 and "rebuilt 0 entries" in p.stdout
    h = run("--help").stdout
    assert "rebuild" in h and "add" in h
    none = subprocess.run([sys.executable, str(MEM), "--db", str(tmp_path / "none.db"), "rebuild"],
                          capture_output=True)
    assert none.returncode == 2


# ---- P2: the write gate (M2 and the other four steps)

FAKE_SECRETS = [
    "AKIAABCDEFGHIJKLMNOP",
    "ghp_" + "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5",
    "sk-" + "proj1234567890abcdefXYZ",
    "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dBjftJeZ4CVPmB92K27uhbUJU1p1r",
    "Bearer abcdefghijklmnop1234567890",
    "-----BEGIN RSA PRIVATE KEY-----\nMIIEowIBAAKCAQEA\n-----END RSA PRIVATE KEY-----",
]


@pytest.mark.parametrize("secret", FAKE_SECRETS)
def test_m2_secret_is_scrubbed_everywhere(repo, store, secret):
    e = entry(repo, symptom="Error while calling api with %s here" % secret,
              fix="set it to %s" % secret,
              failed_approaches=[dict(approach="tried %s" % secret, why_failed="no")])
    r = mem.add_entry(store, e, repo["path"])
    assert r["scrubbed"] >= 3
    dump = json.dumps([tuple(x) for x in store.execute("SELECT * FROM events")]) + \
        json.dumps([tuple(x) for x in store.execute("SELECT * FROM entries")])
    core = secret.split("\n")[1] if "\n" in secret else secret
    assert core not in dump and "[REDACTED]" in dump


def test_m2_assignment_and_url_password_scrubbed(repo, store):
    e = entry(repo, symptom="connect failed: postgresql://app:hunter2pass@db:5432/x password=Sup3rSecret",
              cause="PIN: 482913 was logged")
    mem.add_entry(store, e, repo["path"])
    row = store.execute("SELECT symptom, cause FROM entries").fetchone()
    assert "hunter2pass" not in row[0] and "Sup3rSecret" not in row[0] and "482913" not in row[1]
    assert "postgresql://app:[REDACTED]@db:5432/x" in row[0]


def test_m2_clean_text_is_not_changed(repo, store):
    r = mem.add_entry(store, entry(repo), repo["path"])
    assert r["scrubbed"] == 0
    assert store.execute("SELECT cause FROM entries").fetchone()[0] == "off by one in total"


def test_m2_duplicate_is_refused_and_counted(repo, store):
    mem.add_entry(store, entry(repo), repo["path"])
    with pytest.raises(mem.GateRefused) as ei:
        mem.add_entry(store, entry(repo, cause="Off  by one in TOTAL", fix="other fix"), repo["path"])
    assert ei.value.gate == "duplicate"
    assert count(store, "entries") == 1
    assert store.execute("SELECT count(*) FROM events WHERE kind='refused'").fetchone()[0] == 1


def test_m2_duplicate_found_after_scrubbing(repo, store):
    mem.add_entry(store, entry(repo, cause="key [REDACTED] leaked"), repo["path"])
    with pytest.raises(mem.GateRefused) as ei:
        mem.add_entry(store, entry(repo, cause="key sk-" + "abcdefghijklmnopqrstu leaked"), repo["path"])
    assert ei.value.gate == "duplicate"


def test_same_template_with_another_cause_is_allowed(repo, store):
    mem.add_entry(store, entry(repo), repo["path"])
    mem.add_entry(store, entry(repo, cause="a different cause", fix="a different fix"), repo["path"])
    assert count(store, "entries") == 2


def test_already_stored_under_another_template_counts_a_missed_lookup(repo, store):
    first = mem.add_entry(store, entry(repo), repo["path"])
    with pytest.raises(mem.GateRefused) as ei:
        mem.add_entry(store, entry(repo, symptom="ValueError: totally different words"), repo["path"])
    assert ei.value.gate == "already_stored"
    missed = store.execute("SELECT entry_id FROM events WHERE kind='missed_lookup'").fetchall()
    assert [m[0] for m in missed] == [first["id"]]
    assert count(store, "entries") == 1


def test_control_pair_check_quiet_on_bad_is_refused(repo, store):
    with pytest.raises(mem.GateRefused) as ei:
        mem.add_entry(store, entry(repo, check_cmd="true"), repo["path"])
    assert ei.value.gate == "control_pair" and "known-bad" in ei.value.reason
    assert count(store, "entries") == 0


def test_control_pair_check_firing_on_good_is_refused(repo, store):
    with pytest.raises(mem.GateRefused) as ei:
        mem.add_entry(store, entry(repo, check_cmd="false"), repo["path"])
    assert ei.value.gate == "control_pair" and "known-good" in ei.value.reason


def test_control_pair_unknown_commit_is_refused(repo, store):
    with pytest.raises(mem.GateRefused) as ei:
        mem.add_entry(store, entry(repo, control_bad="0" * 40), repo["path"])
    assert ei.value.gate == "control_pair"


def test_footprint_hashes_come_from_the_good_commit(repo, store):
    mem.add_entry(store, entry(repo), repo["path"])
    fp = json.loads(store.execute("SELECT footprint FROM entries").fetchone()[0])
    assert fp == [dict(path="app.py", sha256=mem.file_sha256(repo["path"], repo["good"], "app.py"))]


def test_footprint_file_missing_is_refused(repo, store):
    with pytest.raises(mem.GateRefused) as ei:
        mem.add_entry(store, entry(repo, footprint=["nope.py"]), repo["path"])
    assert ei.value.gate == "footprint"


@pytest.mark.parametrize("kw,why", [(dict(reviewer="sonnet"), "author"), (dict(reviewer=None), "verdict"),
                                    (dict(verdict="maybe"), "verdict")])
def test_reviewer_must_be_another_model_with_a_verdict(repo, store, kw, why):
    with pytest.raises(mem.GateRefused) as ei:
        mem.add_entry(store, entry(repo, **kw), repo["path"])
    assert ei.value.gate == "review" and why in ei.value.reason
    assert count(store, "entries") == 0


def test_refuted_entry_is_never_verified(repo, store):
    r = mem.add_entry(store, entry(repo, verdict="refuted", review_note="cause is not shown"), repo["path"])
    assert r["status"] == "retired"
    assert store.execute("SELECT count(*) FROM events WHERE kind='refuted'").fetchone()[0] == 1
    assert store.execute("SELECT count(*) FROM entries WHERE status='verified'").fetchone()[0] == 0


def test_missing_field_is_refused(repo, store):
    e = entry(repo)
    del e["fix"]
    with pytest.raises(mem.GateRefused) as ei:
        mem.add_entry(store, e, repo["path"])
    assert ei.value.gate == "shape"


def test_verified_entry_has_all_steps_in_events(repo, store):
    r = mem.add_entry(store, entry(repo), repo["path"])
    kinds = [k[0] for k in store.execute("SELECT kind FROM events WHERE entry_id=? ORDER BY id", (r["id"],))]
    assert kinds == ["recorded", "check_passed", "reviewed"]
    row = store.execute("SELECT status, reviewer, verdict, template_hash FROM entries").fetchone()
    assert (row[0], row[1], row[2]) == ("verified", "opus", "upheld") and len(row[3]) == 64


def test_cli_add_exit_codes(repo, tmp_path):
    db = tmp_path / "s.db"
    mem.init_store(db)
    good, dup = tmp_path / "e.json", tmp_path / "dup.json"
    good.write_text(json.dumps(entry(repo)))
    dup.write_text(json.dumps(entry(repo)))

    def run(f):
        return subprocess.run([sys.executable, str(MEM), "--db", str(db), "add", str(f),
                               "--repo", str(repo["path"])], capture_output=True, text=True)

    p = run(good)
    assert p.returncode == 0 and p.stdout.startswith("verified e-")
    p = run(dup)
    assert p.returncode == 1 and "refused at duplicate" in p.stderr
    assert run(tmp_path / "missing.json").returncode == 2
