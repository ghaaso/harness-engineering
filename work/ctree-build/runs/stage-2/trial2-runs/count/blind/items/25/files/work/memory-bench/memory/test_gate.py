"""P2: `mem add`, the write gate (PLAN.md §3.4). The m2 tests are measure M2: secrets removed, duplicates refused."""
import copy
import json
import os
import subprocess
import sys
from pathlib import Path

import pytest

import gate
import store

MEM = Path(__file__).resolve().parent / "mem.py"
CHECK = "grep -q 'x == 1' app.py && exit 1; exit 0"  # fires (exit 1) while the buggy line is there

# Fake secrets, built from pieces so no real-looking token sits in this file.
FAKES = {
    "aws": "AKIA" + "IOSFODNN7EXAMPLE",
    "github": "ghp_" + "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8",
    "anthropic": "sk-ant-" + "api03-abcdefghijklmnopqrstuvwxyz0123",
    "slack": "xoxb-" + "1234567890-abcdefghij",
    "jwt": "eyJhbGciOiJIUzI1NiJ9." + "eyJzdWIiOiIxMjM0NTYifQ." + "abcdefghijklmnop",
    "bearer": "Bearer " + "abcdefghijklmnopqrstuvwx1234",
    "url": "postgresql://admin:" + "hunter2hunter2" + "@db.example.com/clinic",
    "assigned": "api_key = " + "zx81QpLm0932",
    "pem": "-----BEGIN RSA PRIVATE KEY-----\nMIIEowIBAAKCAQEA7\nabcd\n-----END RSA PRIVATE KEY-----",
}
SECRET_VALUES = ["IOSFODNN7EXAMPLE", "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8", "abcdefghijklmnopqrstuvwxyz0123",
                 "1234567890-abcdefghij", "eyJzdWIiOiIxMjM0NTYifQ", "abcdefghijklmnopqrstuvwx1234",
                 "hunter2hunter2", "zx81QpLm0932", "MIIEowIBAAKCAQEA7"]


def git(repo, *args):
    return subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True, text=True).stdout.strip()


@pytest.fixture
def repo(tmp_path):
    r = tmp_path / "repo"
    r.mkdir()
    git(r, "init", "-q")
    git(r, "config", "user.email", "t@example.com")
    git(r, "config", "user.name", "t")
    (r / "app.py").write_text("x == 1\n")
    git(r, "add", ".")
    git(r, "commit", "-qm", "bad")
    bad = git(r, "rev-parse", "HEAD")
    (r / "app.py").write_text("x = 2\n")
    git(r, "commit", "-qam", "good")
    good = git(r, "rev-parse", "HEAD")
    return dict(path=r, bad=bad, good=good)


@pytest.fixture
def conn(tmp_path):
    c = store.init(tmp_path / "m.db")
    yield c
    c.close()


def entry(repo, **kw):
    e = dict(id="e1", symptom="E   ValueError: no slot for doctor 12 at line 40", cause="The day is cut in UTC.",
             fix="Cut the day in the clinic's zone.", author_model="haiku-5-5",
             failed_approaches=[{"approach": "call .astimezone()", "why_failed": "uses the process zone"}],
             check_cmd=CHECK, control_bad=repo["bad"], control_good=repo["good"], repo=str(repo["path"]),
             footprint=[{"path": "app.py"}], review={"reviewer": "opus-5-5", "verdict": "upheld", "notes": "tried"})
    e.update(kw)
    return e


def events(conn, entry_id=None):
    q = "SELECT entry_id, kind, body FROM events" + (" WHERE entry_id = ?" if entry_id else "") + " ORDER BY id"
    return conn.execute(q, (entry_id,) if entry_id else ()).fetchall()


# ---- the happy path ----

def test_add_verifies_an_entry_that_passes_all_five_steps(conn, repo):
    r = gate.add(conn, entry(repo))
    assert r == {"ok": True, "id": "e1", "status": "verified", "scrubbed": 0}
    row = conn.execute("SELECT * FROM entries WHERE id = 'e1'").fetchone()
    assert (row["status"], row["reviewer"], row["verdict"], row["author_model"]) == ("verified", "opus-5-5", "upheld", "haiku-5-5")
    assert row["template"] == "ValueError: no slot for doctor <n> at line <n>"
    assert [e["kind"] for e in events(conn)] == ["recorded", "check_passed", "reviewed"]
    fp = json.loads(row["footprint"])
    assert fp[0]["path"] == "app.py" and len(fp[0]["sha256"]) == 64, "the footprint hash is taken from the good commit"
    assert json.loads(row["failed_approaches"])[0]["why_failed"] == "uses the process zone"
    assert conn.execute("SELECT COUNT(*) FROM entries_fts WHERE entries_fts MATCH 'cut in UTC'").fetchone()[0] == 1


def test_add_stores_the_events_so_that_rebuild_gives_the_same_entry(conn, repo):
    gate.add(conn, entry(repo))
    before = [tuple(r) for r in conn.execute("SELECT * FROM entries")]
    store.rebuild(conn)
    assert [tuple(r) for r in conn.execute("SELECT * FROM entries")] == before


# ---- M2: secrets removed ----

@pytest.mark.parametrize("name", sorted(FAKES))
def test_m2_secret_is_scrubbed_from_every_field_and_event(conn, repo, name):
    fake = FAKES[name]
    e = entry(repo, symptom="E   ValueError: login failed with %s" % fake, cause="Config held %s" % fake,
              fix="Moved %s to the environment" % fake,
              failed_approaches=[{"approach": "kept %s" % fake, "why_failed": "leaks"}],
              source_info={"note": fake})
    r = gate.add(conn, e)
    assert r["ok"] and r["scrubbed"] >= 5, r
    blob = json.dumps([tuple(x) for x in conn.execute("SELECT * FROM events")]) + \
        json.dumps([tuple(x) for x in conn.execute("SELECT * FROM entries")])
    for value in SECRET_VALUES:
        assert value not in blob
    assert "[REDACTED:" in blob


def test_m2_all_fake_secrets_at_once_leave_none_in_the_database_file(conn, repo, tmp_path):
    text = " ".join(FAKES.values())
    gate.add(conn, entry(repo, cause="Found: " + text, symptom="E   KeyError: " + text))
    conn.close()
    raw = (tmp_path / "m.db").read_bytes().decode("latin-1")
    for value in SECRET_VALUES:
        assert value not in raw


def test_m2_scrubbing_leaves_ordinary_text_alone(conn, repo):
    plain = ("The PIN lock counts 5 wrong tries; the token_version column is an int; see "
             "postgresql://postgres@127.0.0.1:55432/clinic and password: str in staff.py")
    r = gate.add(conn, entry(repo, cause=plain))
    assert r["ok"] and r["scrubbed"] == 0
    assert conn.execute("SELECT cause FROM entries").fetchone()[0] == plain


def test_m2_scrub_is_idempotent_and_counts():
    once, n = gate.scrub_text("key AKIA" + "IOSFODNN7EXAMPLE and password=hunter22hunter")
    assert n == 2
    assert gate.scrub_text(once) == (once, 0)


def test_m2_a_secret_in_a_refusal_message_never_shows(conn, repo):
    e = entry(repo, check_cmd="exit 7  # " + FAKES["github"])
    r = gate.add(conn, e)
    assert not r["ok"] and r["refused_at"] == "control_pair"
    assert "a1B2c3D4" not in json.dumps(r)


# ---- M2: duplicates refused ----

def test_m2_duplicate_same_template_and_cause_is_refused(conn, repo):
    assert gate.add(conn, entry(repo))["ok"]
    again = entry(repo, id="e2", symptom="E   ValueError: no slot for doctor 99 at line 7",
                  cause="  the day is CUT in utc. ", fix="another wording of the fix")
    r = gate.add(conn, again)
    assert (r["ok"], r["refused_at"]) == (False, "duplicate")
    assert "e1" in r["reason"]
    assert conn.execute("SELECT COUNT(*) FROM entries").fetchone()[0] == 1
    assert len(events(conn)) == 3, "a refusal adds no events"


def test_m2_same_id_is_refused(conn, repo):
    gate.add(conn, entry(repo))
    r = gate.add(conn, entry(repo, symptom="E   KeyError: 'a'", cause="other"))
    assert r["refused_at"] == "duplicate"


def test_m2_same_template_with_a_different_cause_is_not_a_duplicate_but_is_ambiguous(conn, repo):
    gate.add(conn, entry(repo))
    r = gate.add(conn, entry(repo, id="e2", cause="The slot table was not refreshed.", fix="Refresh it."))
    assert r["ok"]
    assert [x[0] for x in conn.execute("SELECT ambiguous FROM entries ORDER BY id")] == [1, 1]


def test_m2_a_retired_entry_can_be_added_again(conn, repo):
    gate.add(conn, entry(repo))
    store.append_event(conn, "e1", "retired", {})
    store.refresh_entry(conn, "e1")
    assert gate.add(conn, entry(repo))["ok"]


# ---- step 3: already stored but not found ----

def test_already_stored_under_another_template_is_refused_and_counts_a_missed_lookup(conn, repo):
    gate.add(conn, entry(repo))
    r = gate.add(conn, entry(repo, id="e2", symptom="E   AssertionError: expected 3 slots, got 2"))
    assert (r["ok"], r["refused_at"], r["missed_lookup"]) == (False, "already_stored", "e1")
    missed = [e for e in events(conn, "e1") if e["kind"] == "missed_lookup"]
    assert len(missed) == 1 and json.loads(missed[0]["body"])["wanted_id"] == "e2"
    assert conn.execute("SELECT COUNT(*) FROM entries").fetchone()[0] == 1
    store.rebuild(conn)
    assert conn.execute("SELECT status FROM entries").fetchone()[0] == "verified", "a missed lookup changes nothing else"


# ---- step 4: the control pair ----

def test_control_pair_check_that_stays_quiet_on_the_bad_commit_is_refused(conn, repo):
    r = gate.add(conn, entry(repo, check_cmd="exit 0"))
    assert (r["ok"], r["refused_at"]) == (False, "control_pair")
    assert "must fire" in r["reason"]
    assert events(conn) == []


def test_control_pair_check_that_fires_on_the_good_commit_is_refused(conn, repo):
    r = gate.add(conn, entry(repo, check_cmd="exit 1"))
    assert r["refused_at"] == "control_pair" and "stay quiet" in r["reason"]


def test_control_pair_a_crashing_check_is_not_a_fire(conn, repo):
    r = gate.add(conn, entry(repo, check_cmd="exit 2"))
    assert r["refused_at"] == "control_pair" and "got 2" in r["reason"]


def test_control_pair_flipped_commits_are_refused(conn, repo):
    r = gate.add(conn, entry(repo, control_bad=repo["good"], control_good=repo["bad"]))
    assert r["refused_at"] == "control_pair"


def test_control_pair_missing_pieces_and_unknown_commit_are_refused(conn, repo):
    assert gate.add(conn, entry(repo, check_cmd=None))["refused_at"] == "control_pair"
    r = gate.add(conn, entry(repo, control_bad="0" * 40))
    assert r["refused_at"] == "control_pair" and "git archive" in r["reason"]


def test_control_pair_timeout_is_refused(conn, repo):
    r = gate.add(conn, entry(repo, check_cmd="sleep 5"), timeout=1)
    assert r["refused_at"] == "control_pair" and "timed out" in r["reason"]


def test_control_pair_runs_on_a_copy_and_leaves_the_repo_alone(conn, repo):
    before = git(repo["path"], "status", "--porcelain=v1", "--ignored")
    gate.add(conn, entry(repo, check_cmd="touch made-by-check; " + CHECK))
    assert git(repo["path"], "status", "--porcelain=v1", "--ignored") == before
    assert not (repo["path"] / "made-by-check").exists()


def test_control_pair_footprint_file_missing_from_the_good_commit_is_refused(conn, repo):
    r = gate.add(conn, entry(repo, footprint=[{"path": "nope.py"}]))
    assert r["refused_at"] == "control_pair" and "nope.py" in r["reason"]


# ---- step 5: the reviewer ----

def test_review_by_the_author_is_refused(conn, repo):
    e = entry(repo)
    e["review"]["reviewer"] = " Haiku-5-5 "
    r = gate.add(conn, e)
    assert (r["ok"], r["refused_at"]) == (False, "review")
    assert events(conn) == []


def test_review_missing_or_malformed_is_refused(conn, repo):
    assert gate.add(conn, entry(repo, review=None))["refused_at"] == "review"
    assert gate.add(conn, entry(repo, review={"reviewer": "opus", "verdict": "maybe"}))["refused_at"] == "review"


def test_review_refuted_entry_is_counted_and_never_verified(conn, repo):
    e = entry(repo)
    e["review"]["verdict"] = "refuted"
    r = gate.add(conn, e)
    assert (r["ok"], r["refused_at"], r["refuted"]) == (False, "review", True)
    assert [x["kind"] for x in events(conn)] == ["recorded", "check_passed", "refuted"]
    assert conn.execute("SELECT status, verdict FROM entries").fetchone()[:] == ("retired", "refuted")
    assert gate.add(conn, entry(repo))["ok"], "the same lesson can come back, better argued"


# ---- seeds and input ----

def test_seed_is_stored_provisional_without_a_check_and_never_verified(conn, repo):
    seed = dict(id="so1", symptom="E   KeyError: 'x'", cause="c", fix="f", author_model="sonnet-5-5", seed=True,
                source="stackoverflow", source_info={"link": "https://example.com/q/1", "licence": "CC BY-SA 4.0"})
    r = gate.add(conn, seed)
    assert (r["ok"], r["status"]) == (True, "provisional")
    row = conn.execute("SELECT seed, source, check_cmd, status FROM entries").fetchone()
    assert tuple(row) == (1, "stackoverflow", None, "provisional")
    store.rebuild(conn)
    assert conn.execute("SELECT status FROM entries").fetchone()[0] == "provisional"


def test_seed_still_goes_through_scrub_and_duplicate(conn, repo):
    seed = dict(id="so1", symptom="E   KeyError: 'x'", cause="c " + FAKES["aws"], fix="f", author_model="s", seed=True)
    assert gate.add(conn, seed)["scrubbed"] == 1
    assert gate.add(conn, dict(seed, id="so2"))["refused_at"] == "duplicate"


@pytest.mark.parametrize("missing", ["id", "symptom", "cause", "fix", "author_model"])
def test_input_missing_required_field_is_refused(conn, repo, missing):
    e = entry(repo)
    del e[missing]
    assert gate.add(conn, e)["refused_at"] == "input"


def test_add_is_all_or_nothing_when_the_store_is_read_only(tmp_path, repo):
    store.init(tmp_path / "ro.db").close()
    ro = store.connect(tmp_path / "ro.db", readonly=True)
    with pytest.raises(Exception):
        gate.add(ro, entry(repo))


# ---- the command line ----

def run(db, *args, check=False):
    return subprocess.run([sys.executable, str(MEM), "--db", str(db), *args], capture_output=True, text=True)


def test_cli_help_lists_add_and_rebuild():
    out = run("x.db", "--help").stdout
    assert "add" in out and "rebuild" in out


def test_cli_add_prints_the_result_and_sets_the_exit_code(tmp_path, repo):
    db = tmp_path / "m.db"
    assert run(db, "init").returncode == 0
    f = tmp_path / "entry.json"
    f.write_text(json.dumps(entry(repo)))
    p = run(db, "add", str(f))
    assert p.returncode == 0 and json.loads(p.stdout)["status"] == "verified"
    p = run(db, "add", str(f))
    assert p.returncode == 1 and json.loads(p.stdout)["refused_at"] == "duplicate"
    assert json.loads(run(db, "show", "e1").stdout)["status"] == "verified"
    assert "rebuilt 1 entries" in run(db, "rebuild").stdout


def test_cli_add_takes_the_repo_from_the_option(tmp_path, repo):
    db = tmp_path / "m.db"
    run(db, "init")
    e = entry(repo)
    del e["repo"]
    f = tmp_path / "entry.json"
    f.write_text(json.dumps(e))
    assert run(db, "add", str(f)).returncode == 1
    assert run(db, "add", str(f), "--repo", str(repo["path"])).returncode == 0
