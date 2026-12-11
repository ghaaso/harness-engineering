"""Write gate tests. The m2_ tests are PLAN.md measure M2: secrets removed, duplicates refused."""
import json
import subprocess
import sys

import pytest

import gate
import mask
import store
from conftest import MEMORY

# Fake secrets, built from pieces so no scanner mistakes this file for a leak.
FAKE_SECRETS = {
    "aws": "AKIA" + "IOSFODNN7EXAMPLE",
    "openai": "sk-" + "proj-abcdefghijklmnopqrstuvwx1234",
    "github": "ghp_" + "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8",
    "slack": "xoxb-" + "123456789012-abcdefghijkl",
    "jwt": "eyJhbGciOiJIUzI1NiJ9." + "eyJzdWIiOiIxMjM0NTY3ODkwIn0." + "SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV",
    "google": "AIza" + "SyA1234567890abcdefghijklmnopqrstuv",
    "bearer": "Bearer " + "abcdefghijklmnop0123456789",
}


def git(repo, *args):
    return subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True, check=True).stdout.strip()


@pytest.fixture
def repo(tmp_path):
    """Two commits: `bad` has BUG in a.py, `good` does not. check.py exits 1 when it sees BUG."""
    r = tmp_path / "repo"
    r.mkdir()
    git(r, "init", "-q")
    git(r, "config", "user.email", "t@example.com")
    git(r, "config", "user.name", "t")
    (r / "check.py").write_text("import sys\nsys.exit(1 if 'BUG' in open('a.py').read() else 0)\n")
    (r / "a.py").write_text("x = 'BUG'\n")
    git(r, "add", ".")
    git(r, "commit", "-qm", "bad")
    bad = git(r, "rev-parse", "HEAD")
    (r / "a.py").write_text("x = 'ok'\n")
    git(r, "commit", "-qam", "good")
    return {"path": r, "bad": bad, "good": git(r, "rev-parse", "HEAD")}


@pytest.fixture
def entry(repo):
    return {
        "error": "AssertionError: Wed 04 Mar 00:00 is not one of the doctor's slots",
        "cause": "the local day is taken as the UTC day",
        "fix": "convert the day bounds to the doctor's zone",
        "failed_approaches": [{"approach": "astimezone()", "why_failed": "uses the process zone"}],
        "check_cmd": "python3 check.py",
        "control_bad": repo["bad"],
        "control_good": repo["good"],
        "footprint": ["a.py"],
        "author_model": "haiku",
        "reviewer": "opus",
        "verdict": "upheld",
    }


def add(con, entry, repo, **over):
    return gate.add_entry(con, dict(entry, **over), repo=repo["path"])


def events(con, kind=None):
    q = "SELECT * FROM events" + (" WHERE kind = ?" if kind else "")
    return con.execute(q, (kind,) if kind else ()).fetchall()


def test_a_good_entry_is_stored_verified(con, entry, repo):
    r = add(con, entry, repo)
    assert r["stored"] and r["status"] == "verified"
    row = con.execute("SELECT * FROM entries").fetchone()
    assert row["id"] == r["id"] and row["template"].startswith("AssertionError: <weekday> <n> <month> <time>")
    fp = json.loads(row["footprint"])
    assert fp[0]["path"] == "a.py" and len(fp[0]["sha256"]) == 64
    assert [e["kind"] for e in events(con)] == ["recorded", "check_passed", "reviewed"]


# --- step 1: secrets (M2) -------------------------------------------------------------------

@pytest.mark.parametrize("name", sorted(FAKE_SECRETS))
def test_m2_scrub_removes_a_planted_secret(name):
    secret = FAKE_SECRETS[name]
    clean, n = gate.scrub("failed with %s while connecting" % secret)
    assert secret not in clean and gate.REDACTED in clean and n >= 1


def test_m2_scrub_removes_credentials_in_urls_and_assignments():
    cases = [
        ("postgresql://postgres:hunter22@127.0.0.1:55432/db", "hunter22"),
        ("CLINIC_PIN_SALT=s3cr3tsalt!", "s3cr3tsalt"),
        ('{"api_key": "abcd1234efgh"}', "abcd1234efgh"),
        ("password: correct-horse", "correct-horse"),
        ("-----BEGIN RSA PRIVATE KEY-----\nMIIBOgIBAAJBAK\n-----END RSA PRIVATE KEY-----", "MIIBOgIBAAJBAK"),
    ]
    for text, secret in cases:
        clean, n = gate.scrub(text)
        assert secret not in clean and n >= 1, text


def test_m2_scrub_leaves_ordinary_text_alone():
    text = "AssertionError: 2026-03-04 is not a slot; the token was read before the password check"
    assert gate.scrub(text) == (text, 0)


def test_m2_secrets_never_reach_the_record(con, entry, repo):
    secret = FAKE_SECRETS["github"]
    r = add(con, entry, repo, error="auth failed using %s" % secret, fix="rotate; was password=hunter2xyz")
    assert r["stored"] and r["scrubbed"] >= 2
    everything = json.dumps([dict(e) for e in events(con)]) + json.dumps([dict(e) for e in con.execute("SELECT * FROM entries")])
    assert secret not in everything and "hunter2xyz" not in everything


def test_m2_a_secret_only_in_the_symptom_still_gives_one_entry(con, entry, repo):
    a = add(con, entry, repo, error="boom " + FAKE_SECRETS["aws"])
    b = add(con, entry, repo, error="boom " + FAKE_SECRETS["aws"])  # same again: a duplicate
    assert a["stored"] and not b["stored"] and b["step"] == "duplicate"


# --- step 2: duplicates (M2) -----------------------------------------------------------------

def test_m2_duplicate_is_refused(con, entry, repo):
    assert add(con, entry, repo)["stored"]
    r = add(con, entry, repo)
    assert not r["stored"] and r["step"] == "duplicate"
    assert len(con.execute("SELECT 1 FROM entries").fetchall()) == 1
    assert len(events(con, "recorded")) == 1


def test_m2_duplicate_ignores_case_whitespace_and_the_numbers_in_the_error(con, entry, repo):
    assert add(con, entry, repo)["stored"]
    r = add(
        con, entry, repo,
        error="AssertionError: Fri 06 Mar 09:30 is not one of the doctor's slots",
        cause="  The local day is taken as the   UTC day ",
    )
    assert not r["stored"] and r["step"] == "duplicate"


def test_m2_same_template_with_another_cause_is_stored_and_both_are_ambiguous(con, entry, repo):
    assert add(con, entry, repo)["stored"]
    r = add(con, entry, repo, cause="the zone of the clinic is used where the doctor's is needed", check_cmd="python3 check.py ")
    assert r["stored"]
    assert [x["ambiguous"] for x in con.execute("SELECT ambiguous FROM entries")] == [1, 1]


def test_m2_a_retired_entry_does_not_block_its_replacement(con, entry, repo):
    first = add(con, entry, repo)
    with con:
        store.append_event(con, first["id"], "retired", "mem", {})
    store.rebuild(con)
    assert add(con, entry, repo)["stored"] is False  # same id: the record already holds it
    assert add(con, entry, repo, id="e-new")["stored"]


# --- step 3: stored but not found ------------------------------------------------------------

def test_a_problem_that_is_stored_but_was_not_found_is_refused_and_counted(con, entry, repo):
    first = add(con, entry, repo)
    r = add(con, entry, repo, cause="same bug, different words", lookup="not_recorded")
    assert not r["stored"] and r["step"] == "stored_not_found" and first["id"] in r["reason"]
    (missed,) = events(con, "missed_lookup")
    assert missed["entry_id"] == first["id"]


def test_the_stored_but_not_found_check_needs_the_writers_lookup_to_have_missed(con, entry, repo):
    add(con, entry, repo)
    r = add(con, entry, repo, cause="same bug, different words", lookup="candidate")
    assert r["stored"] and not events(con, "missed_lookup")


# --- step 4: the control pair ----------------------------------------------------------------

def test_control_pair_good_commit_that_fires_is_refused(con, entry, repo):
    r = add(con, entry, repo, control_good=repo["bad"])
    assert not r["stored"] and r["step"] == "control_pair" and "good commit" in r["reason"]


def test_control_pair_bad_commit_that_stays_quiet_is_refused(con, entry, repo):
    r = add(con, entry, repo, control_bad=repo["good"])
    assert not r["stored"] and r["step"] == "control_pair" and "quiet" in r["reason"]


def test_control_pair_a_check_that_crashes_is_not_a_fire(con, entry, repo):
    r = add(con, entry, repo, check_cmd="python3 nonexistent.py")  # exit 2 on both
    assert not r["stored"] and "exit 2" in r["reason"]


def test_control_pair_unknown_commit_and_missing_footprint_file(con, entry, repo):
    assert add(con, entry, repo, control_bad="0" * 40)["step"] == "control_pair"
    r = add(con, entry, repo, footprint=["nope.py"])
    assert r["step"] == "control_pair" and "nope.py" in r["reason"]
    assert add(con, entry, repo, footprint=["../outside.py"])["step"] == "control_pair"


def test_control_pair_timeout(con, entry, repo):
    r = gate.add_entry(con, dict(entry, check_cmd="python3 -c 'import time; time.sleep(5)'"), repo=repo["path"], timeout=1)
    assert not r["stored"] and "timed out" in r["reason"]


def test_control_pair_needs_a_repo(con, entry):
    r = gate.add_entry(con, entry, repo=None)
    assert not r["stored"] and r["step"] == "control_pair"


def test_control_pair_leaves_the_repo_untouched(con, entry, repo):
    before = git(repo["path"], "status", "--porcelain") + git(repo["path"], "rev-parse", "HEAD")
    add(con, entry, repo)
    assert git(repo["path"], "status", "--porcelain") + git(repo["path"], "rev-parse", "HEAD") == before


# --- step 5: the reviewer --------------------------------------------------------------------

def test_the_author_cannot_review_their_own_entry(con, entry, repo):
    r = add(con, entry, repo, reviewer="haiku")
    assert not r["stored"] and r["step"] == "review" and "author" in r["reason"]
    assert con.execute("SELECT 1 FROM entries").fetchall() == []


def test_no_reviewer_or_no_upheld_verdict_is_refused(con, entry, repo):
    assert add(con, entry, repo, reviewer=None)["step"] == "review"
    assert add(con, entry, repo, verdict="unsure")["step"] == "review"


def test_a_refuted_entry_is_recorded_as_refuted_and_never_verified(con, entry, repo):
    r = add(con, entry, repo, verdict="refuted")
    assert not r["stored"] and r["step"] == "review"
    assert [e["kind"] for e in events(con)] == ["recorded", "refuted"]
    (row,) = con.execute("SELECT status, verdict FROM entries").fetchall()
    assert row["status"] == "retired" and row["verdict"] == "refuted"
    again = add(con, entry, repo)  # the same claim has the same id, and the record holds it as refuted
    assert not again["stored"] and again["step"] == "duplicate"
    assert add(con, entry, repo, cause="a reworked cause")["stored"]  # a changed claim is a new entry


# --- the entry itself ------------------------------------------------------------------------

@pytest.mark.parametrize("field", ["cause", "fix", "check_cmd", "control_bad", "control_good", "footprint", "author_model"])
def test_an_entry_missing_a_field_is_refused_before_anything_runs(con, entry, repo, field):
    e = {k: v for k, v in entry.items() if k != field}
    r = gate.add_entry(con, e, repo=repo["path"])
    assert not r["stored"] and r["step"] == "invalid" and field in r["reason"]
    assert events(con) == []


def test_an_entry_needs_an_error_or_a_template(con, entry, repo):
    e = {k: v for k, v in entry.items() if k != "error"}
    assert add(con, e, repo)["step"] == "invalid"
    assert add(con, e, repo, template="AssertionError: <date> is not a slot")["stored"]


# --- the mask --------------------------------------------------------------------------------

@pytest.mark.parametrize(
    "raw, template",
    [
        ("KeyError: 'doctor_id' at /Users/x/app/db.py line 42", "KeyError: <str> at <path> line <n>"),
        ("Conflict: slot 2026-03-04T09:30:00+05:00 taken", "Conflict: slot <ts> taken"),
        ("invoice 7f3a9c2e41b8 not found", "invoice <hex> not found"),
        ("retry 3 of 5  took 0.25s", "retry <n> of <n> took <n>s"),
        ("col utf8 and psycopg3 stay", "col utf8 and psycopg3 stay"),
    ],
)
def test_mask_turns_values_into_placeholders(raw, template):
    assert mask.mask(raw) == template


def test_mask_gives_the_same_template_for_the_same_error_from_another_place():
    a = mask.mask("ValueError: invalid literal for int() with base 10: 'abc' (/a/b/c.py:10)")
    b = mask.mask("ValueError: invalid literal for int() with base 10: 'x9' (/q/r.py:99)")
    assert a == b and mask.template_hash(a) == mask.template_hash(b)


# --- the CLI ---------------------------------------------------------------------------------

def mem(db, *args):
    return subprocess.run([sys.executable, str(MEMORY / "mem.py"), "--store", str(db), *args], capture_output=True, text=True)


def test_cli_help_lists_add_and_rebuild():
    out = subprocess.run([sys.executable, str(MEMORY / "mem.py"), "--help"], capture_output=True, text=True).stdout
    assert "add" in out and "rebuild" in out


def test_cli_add_stores_then_refuses_the_duplicate(db, entry, repo, tmp_path):
    f = tmp_path / "entry.json"
    f.write_text(json.dumps(entry))
    first = mem(db, "add", str(f), "--repo", str(repo["path"]))
    assert first.returncode == 0 and json.loads(first.stdout)["stored"]
    second = mem(db, "add", str(f), "--repo", str(repo["path"]))
    assert second.returncode == 1 and json.loads(second.stdout)["step"] == "duplicate"
    assert mem(db, "rebuild").returncode == 0
    con = store.connect(db, readonly=True)
    assert con.execute("SELECT status FROM entries").fetchone()[0] == "verified"


def test_cli_add_with_a_bad_file_is_a_usage_error(db, tmp_path):
    bad = tmp_path / "bad.json"
    bad.write_text("not json")
    assert mem(db, "add", str(bad)).returncode == 2
    assert mem(db, "add", str(tmp_path / "missing.json")).returncode == 2
