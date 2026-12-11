"""Tests for the write gate and `mem add` (PLAN.md §3.4; measure M2: secrets removed, duplicates refused).
Run: pytest memory/"""
import hashlib
import json
import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gate  # noqa: E402
import store  # noqa: E402

MEM = Path(__file__).resolve().parent / "mem.py"
CHECK = "if grep -q BUG app.py; then exit 1; fi"

# Fake secrets, built from pieces so no scanner mistakes this file for a leak.
FAKE = {
    "aws_key": "AKIA" + "IOSFODNN7EXAMPLE",
    "api_key": "sk-" + "ant-api03-" + "A1b2C3d4E5f6G7h8I9j0",
    "github_token": "ghp_" + "a1B2c3D4e5F6g7H8i9J0k1L2m3N4",
    "slack_token": "xoxb-" + "1234567890-abcdefghij",
    "jwt": "eyJ" + "hbGciOiJIUzI1NiJ9." + "eyJ" + "zdWIiOiIxMjM0NTY3ODkwIn0." + "abc123XYZ_-",
    "private_key": "-----BEGIN RSA PRIVATE KEY-----\nMIIEowIBAAKCAQEA\n-----END RSA PRIVATE KEY-----",
}


def git(repo, *args):
    return subprocess.run(["git", "-C", str(repo)] + list(args), capture_output=True, text=True, check=True).stdout.strip()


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
    (r / "app.py").write_text("x = 2\n")
    git(r, "commit", "-qam", "good")
    return {"path": r, "bad": bad, "good": git(r, "rev-parse", "HEAD")}


@pytest.fixture
def con(tmp_path):
    c = store.create(tmp_path / "m.db")
    yield c
    c.close()


def entry(repo, **over):
    e = {"symptom": "AssertionError: 12 != 13 in slots()", "template": "AssertionError: <N> != <N> in <F>()",
         "cause": "range stops one short", "fix": "make the end inclusive", "author_model": "claude-sonnet-5-5",
         "check_cmd": CHECK, "control_bad": repo["bad"], "control_good": repo["good"],
         "footprint": ["app.py"],
         "failed_approaches": [{"approach": "widen the range", "why_failed": "books a closed slot"}]}
    e.update(over)
    return e


def upheld(entry):
    return {"reviewer": "claude-fable-5-2", "verdict": "upheld", "reason": "tried to refute, couldn't"}


def add(con, repo, e, reviewer=upheld, **kw):
    return gate.add(con, e, repo=repo["path"], reviewer=reviewer, **kw)


def n_events(con):
    return con.execute("SELECT count(*) FROM events").fetchone()[0]


# --- the whole path ---------------------------------------------------------------------------------

def test_add_runs_the_five_steps_and_verifies(con, repo):
    out = add(con, repo, entry(repo))
    assert out["ok"] and out["status"] == "verified" and out["reviewer"] == "claude-fable-5-2"
    row = con.execute("SELECT * FROM entries").fetchone()
    assert row["status"] == "verified" and row["reviewer"] == "claude-fable-5-2" and row["verdict"] == "upheld"
    assert [r["kind"] for r in store.events(con)] == ["recorded", "check_passed", "reviewed"]
    fp = json.loads(row["footprint"])
    assert fp == [{"path": "app.py", "sha256": hashlib.sha256(b"x = 2\n").hexdigest()}]
    assert json.loads(row["failed_approaches"])[0]["why_failed"] == "books a closed slot"


def test_add_is_found_by_rebuild_from_events_alone(con, repo):
    add(con, repo, entry(repo))
    before = [tuple(r) for r in con.execute("SELECT * FROM entries")]
    store.rebuild(con)
    assert [tuple(r) for r in con.execute("SELECT * FROM entries")] == before


# --- step 1, M2: secrets are removed ----------------------------------------------------------------

@pytest.mark.parametrize("kind", sorted(FAKE))
def test_m2_secret_is_scrubbed_from_everything_stored(con, repo, kind):
    secret = FAKE[kind]
    e = entry(repo, symptom="boom with %s in the log" % secret, fix="rotate %s" % secret,
              failed_approaches=[{"approach": "paste %s" % secret, "why_failed": "leaks"}])
    seen = []
    out = add(con, repo, e, reviewer=lambda x: (seen.append(json.dumps(x)), upheld(x))[1])
    assert out["ok"] and out["scrubbed"].get(kind) == 3
    everything = json.dumps([tuple(r) for r in con.execute("SELECT * FROM events")]) + \
        json.dumps([tuple(r) for r in con.execute("SELECT * FROM entries")]) + "".join(seen)
    assert secret.split("\n")[1 if kind == "private_key" else 0] not in everything
    assert gate.REDACTED in everything


def test_m2_assigned_and_url_secrets(con, repo):
    e = entry(repo, symptom="connect postgresql://app:hunter2hunter2@db.local/x failed; PASSWORD=Sup3rS3cret!",
              cause='config had "api_key": "abcd1234efgh" and Authorization: Bearer abcdefghijklmnopqrstuvwxyz0123')
    assert add(con, repo, e)["ok"]
    text = json.dumps([tuple(r) for r in con.execute("SELECT * FROM events")])
    for leaked in ("hunter2hunter2", "Sup3rS3cret", "abcd1234efgh", "abcdefghijklmnopqrstuvwxyz0123"):
        assert leaked not in text
    assert "postgresql://app:[REDACTED]@db.local/x" in con.execute("SELECT symptom FROM entries").fetchone()[0]


def test_m2_prose_and_clean_text_are_left_alone(con, repo):
    e = entry(repo, symptom="token: expired, token_version = 3, password check ran, postgresql://postgres@127.0.0.1:55432/x",
              cause="no secrets here, just a range")
    out = add(con, repo, e)
    assert out["ok"] and out["scrubbed"] == {}
    assert con.execute("SELECT symptom FROM entries").fetchone()[0] == e["symptom"]


def test_m2_scrub_happens_before_duplicate_check(con, repo):
    a = entry(repo, symptom="s " + FAKE["aws_key"], template="T <N> " + FAKE["aws_key"])
    b = entry(repo, symptom="s " + FAKE["aws_key"][:-1] + "Z", template="T <N> " + FAKE["aws_key"][:-1] + "Z")
    assert add(con, repo, a)["ok"]
    out = add(con, repo, b)
    assert not out["ok"] and out["step"] == "duplicate"


# --- step 2, M2: duplicates are refused -------------------------------------------------------------

def test_m2_duplicate_is_refused_and_stores_nothing(con, repo):
    first = add(con, repo, entry(repo))["id"]
    n = n_events(con)
    again = entry(repo, symptom="another wording", cause="  Range   stops ONE short ", fix="other fix")
    out = add(con, repo, again)
    assert not out["ok"] and out["refused_at"] == 2 and out["duplicate_of"] == first
    assert n_events(con) == n


def test_m2_same_id_is_refused(con, repo):
    assert add(con, repo, entry(repo, id="fam-1"))["ok"]
    out = add(con, repo, entry(repo, id="fam-1", template="other <N>", cause="other"))
    assert not out["ok"] and out["step"] == "duplicate"


def test_same_template_other_cause_is_allowed(con, repo):
    assert add(con, repo, entry(repo))["ok"]
    out = add(con, repo, entry(repo, cause="the zone is dropped", ambiguous=True))
    assert out["ok"]
    assert con.execute("SELECT count(*) FROM entries").fetchone()[0] == 2
    assert con.execute("SELECT count(*) FROM entries WHERE ambiguous = 1").fetchone()[0] == 1


def test_a_retired_entry_does_not_block_its_replacement(con, repo):
    first = add(con, repo, entry(repo))["id"]
    store.append(con, first, "retired", "t", {})
    out = add(con, repo, entry(repo))
    assert out["ok"] and out["id"] == first + "-2"
    store.rebuild(con)
    got = {r["id"]: r["status"] for r in con.execute("SELECT id, status FROM entries")}
    assert got == {first: "retired", first + "-2": "verified"}


# --- step 3: already stored, but not found ----------------------------------------------------------

def test_already_stored_under_another_template_is_refused_and_counted(con, repo):
    first = add(con, repo, entry(repo))["id"]
    n = n_events(con)
    out = add(con, repo, entry(repo, template="IndexError: <N> in <F>()", symptom="IndexError: 5"))
    assert not out["ok"] and out["refused_at"] == 3 and out["missed_lookup"] == first
    ev = store.events(con)
    assert len(ev) == n + 1 and ev[-1]["kind"] == "missed_lookup" and ev[-1]["entry_id"] == first
    store.rebuild(con)
    assert con.execute("SELECT count(*) FROM entries").fetchone()[0] == 1


def test_step_3_finder_can_be_replaced(con, repo):
    add(con, repo, entry(repo))
    out = add(con, repo, entry(repo, template="IndexError: <N>", symptom="x"), finder=lambda c, e: None)
    assert out["ok"]


# --- step 4: the control pair -----------------------------------------------------------------------

def test_control_pair_check_firing_on_both_is_refused(con, repo):
    out = add(con, repo, entry(repo, check_cmd="exit 1"))
    assert not out["ok"] and out["refused_at"] == 4 and "exited 1 and 1" in out["reason"]
    assert n_events(con) == 0


def test_control_pair_check_quiet_on_both_is_refused(con, repo):
    out = add(con, repo, entry(repo, check_cmd="exit 0"))
    assert not out["ok"] and out["refused_at"] == 4 and "exited 0 and 0" in out["reason"]


def test_control_pair_swapped_commits_are_refused(con, repo):
    out = add(con, repo, entry(repo, control_bad=repo["good"], control_good=repo["bad"]))
    assert not out["ok"] and out["refused_at"] == 4


def test_control_pair_broken_check_is_not_a_firing_check(con, repo):
    out = add(con, repo, entry(repo, check_cmd="exit 2"))
    assert not out["ok"] and out["refused_at"] == 4


@pytest.mark.parametrize("field", ["check_cmd", "control_bad", "control_good"])
def test_control_pair_missing_part_is_refused(con, repo, field):
    e = entry(repo)
    del e[field]
    out = add(con, repo, e)
    assert not out["ok"] and out["refused_at"] == 4 and field in out["reason"]


def test_control_pair_unknown_commit_and_missing_repo(con, repo):
    assert add(con, repo, entry(repo, control_bad="deadbeef" * 5))["refused_at"] == 4
    assert gate.add(con, entry(repo), repo=None, reviewer=upheld)["refused_at"] == 4


def test_footprint_must_exist_and_stay_inside_the_repo(con, repo):
    assert add(con, repo, entry(repo, footprint=["nope.py"]))["refused_at"] == 4
    assert add(con, repo, entry(repo, footprint=["../etc/passwd"]))["refused_at"] == 4
    assert add(con, repo, entry(repo, footprint=["/etc/passwd"]))["refused_at"] == 4


# --- step 5: the reviewer ---------------------------------------------------------------------------

def test_reviewer_who_is_the_author_is_refused(con, repo):
    out = add(con, repo, entry(repo), reviewer=lambda e: {"reviewer": "Claude-Sonnet-5-5", "verdict": "upheld"})
    assert not out["ok"] and out["refused_at"] == 5 and "is the author" in out["reason"]
    assert n_events(con) == 0


def test_refuted_entry_is_refused_and_never_verified(con, repo):
    out = add(con, repo, entry(repo), reviewer=lambda e: {"reviewer": "claude-fable-5-2", "verdict": "refuted",
                                                          "reason": "the check passes for the wrong reason"})
    assert not out["ok"] and out["refused_at"] == 5 and out["refuted"]
    store.rebuild(con)
    assert con.execute("SELECT count(*) FROM entries WHERE status = 'verified'").fetchone()[0] == 0


def test_no_reviewer_or_anonymous_reviewer_is_refused(con, repo):
    assert gate.add(con, entry(repo), repo=repo["path"], reviewer=None)["refused_at"] == 5
    assert add(con, repo, entry(repo), reviewer=lambda e: {"verdict": "upheld"})["refused_at"] == 5
    assert n_events(con) == 0


def test_reviewer_sees_the_scrubbed_entry(con, repo):
    seen = []
    add(con, repo, entry(repo, fix="use " + FAKE["github_token"]),
        reviewer=lambda e: (seen.append(e), upheld(e))[1])
    assert FAKE["github_token"] not in json.dumps(seen)


# --- order and format -------------------------------------------------------------------------------

def test_steps_run_in_order(con, repo):
    add(con, repo, entry(repo))
    # a duplicate whose control pair is also broken is refused at step 2, not 4
    assert add(con, repo, entry(repo, check_cmd="exit 0"))["refused_at"] == 2
    # a step-3 hit with a broken check is refused at 3, not 4
    assert add(con, repo, entry(repo, template="Other <N>", check_cmd="exit 0"))["refused_at"] == 3
    # a good entry with a bad reviewer is refused at 5 only after 4 passed
    assert add(con, repo, entry(repo, cause="new cause", template="New <N>"),
               reviewer=lambda e: {"reviewer": "claude-sonnet-5-5", "verdict": "upheld"})["refused_at"] == 5


@pytest.mark.parametrize("bad", [{"symptom": ""}, {"cause": 5}, {"colour": "red"},
                                 {"failed_approaches": [{"approach": "x"}]}])
def test_malformed_entry_is_refused(con, repo, bad):
    out = add(con, repo, entry(repo, **bad))
    assert not out["ok"] and out["step"] == "format"
    assert add(con, repo, ["not", "an", "object"])["step"] == "format"


# --- the command line -------------------------------------------------------------------------------

def mem(*args, **kw):
    return subprocess.run([sys.executable, str(MEM)] + list(args), capture_output=True, text=True, **kw)


def test_mem_help_lists_add_and_rebuild():
    out = mem("--help")
    assert out.returncode == 0 and "add" in out.stdout and "rebuild" in out.stdout


def test_mem_add_command(tmp_path, repo):
    db = tmp_path / "cli.db"
    path = tmp_path / "entry.json"
    path.write_text(json.dumps(entry(repo, fix="rotate " + FAKE["slack_token"])))
    reviewer = "echo '{\"reviewer\": \"claude-fable-5-2\", \"verdict\": \"upheld\"}'"
    out = mem("--db", str(db), "add", str(path), "--repo", str(repo["path"]), "--reviewer-cmd", reviewer)
    assert out.returncode == 0, out.stdout + out.stderr
    res = json.loads(out.stdout)
    assert res["ok"] and res["status"] == "verified"
    con = store.connect(db, readonly=True)
    assert con.execute("SELECT status FROM entries").fetchone()[0] == "verified"
    assert FAKE["slack_token"] not in json.dumps([tuple(r) for r in con.execute("SELECT * FROM events")])
    # the same file again is a duplicate: exit 1, a refusal on stdout
    again = mem("--db", str(db), "add", str(path), "--repo", str(repo["path"]), "--reviewer-cmd", reviewer)
    assert again.returncode == 1 and json.loads(again.stdout)["step"] == "duplicate"


def test_mem_add_unreadable_file_and_failing_reviewer(tmp_path, repo):
    assert mem("--db", str(tmp_path / "x.db"), "add", str(tmp_path / "missing.json")).returncode == 2
    path = tmp_path / "entry.json"
    path.write_text(json.dumps(entry(repo)))
    out = mem("--db", str(tmp_path / "x.db"), "add", str(path), "--repo", str(repo["path"]),
              "--reviewer-cmd", "exit 3")
    assert out.returncode == 1 and "reviewer command failed" in out.stderr
