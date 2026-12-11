"""`mem lookup` steps 4 and 5 (PLAN.md 3.3): the verify gate, the do-not-apply warnings, the reply.

Tests with `m8_` in the name are measure M8: the fix is shown only if the entry's check finds the
cause in the run's own copy, and every outcome (passed, failed, blocked, not_run) is counted in the log.
"""
import json
import os
import sqlite3
import subprocess
import sys

import pytest

import lookup
import store
from conftest import MEMORY
from test_lookup import ERR, record

MEM = str(MEMORY / "mem.py")
CHECK = "python3 check.py"  # exits 1 when a.py holds BUG (as in test_gate's control pair)
FIX = "Convert with the doctor's own zone before taking the date."
APPROACHES = [
    {"approach": "call .astimezone() with no zone", "why_failed": "it uses the machine's zone, and servers run in UTC"},
    {"approach": "AT TIME ZONE in SQL", "why_failed": "a Tokyo doctor keeps their own day"},
]


def make_copy(path, has_bug):
    """A run's own copy of the code: check.py fires iff a.py holds BUG."""
    path.mkdir(exist_ok=True)
    (path / "check.py").write_text("import sys\nsys.exit(1 if 'BUG' in open('a.py').read() else 0)\n")
    (path / "a.py").write_text("x = 'BUG'\n" if has_bug else "x = 'ok'\n")
    return path


@pytest.fixture
def lead_store(con):
    record(con, "e1", ERR, "The day is read off a UTC instant.", fix=FIX, check_cmd=CHECK, failed_approaches=APPROACHES)
    return con


def ask(con, repo, error=ERR, timeout=60):
    return lookup.answer(con, error, "apply_fix", repo=repo, timeout=timeout)


# --- the gate ------------------------------------------------------------------------------------

def test_m8_the_fix_is_shown_when_the_check_finds_the_cause(lead_store, tmp_path):
    res = ask(lead_store, make_copy(tmp_path / "run", has_bug=True))
    assert (res["result"], res["check_outcome"], res["shown"]) == ("lead", "passed", "lead")
    assert FIX in res["reply"] and "The day is read off a UTC instant." in res["reply"]


def test_m8_the_fix_is_not_shown_when_the_cause_is_not_there(lead_store, tmp_path):
    res = ask(lead_store, make_copy(tmp_path / "run", has_bug=False))
    assert (res["result"], res["check_outcome"], res["shown"]) == ("lead", "failed", "not_recorded")
    assert res["reply"] == "not recorded"
    assert FIX not in json.dumps(res["reply"])


def test_m8_a_check_that_cannot_answer_blocks_the_fix(lead_store, tmp_path, con):
    cases = {
        "no copy": None,
        "copy is not a folder": tmp_path / "missing",
    }
    for why, repo in cases.items():
        res = ask(lead_store, repo)
        assert (res["check_outcome"], res["shown"], res["reply"]) == ("blocked", "not_recorded", "not recorded"), why
    # a check that breaks (exit 2), is not found (127) or hangs is also blocked, never "passed"
    for n, cmd in enumerate(["exit 2", "no-such-command-xyz", "sleep 5"]):
        err = "ValueError: broken thing %d here in the thing zz%d" % (n, n)
        record(con, "x%d" % n, err, "c%d" % n, check_cmd=cmd)
        res = lookup.answer(con, err, "retry", repo=make_copy(tmp_path / ("r%d" % n), True), timeout=1)
        assert res["check_outcome"] == "blocked" and res["reply"] == "not recorded", cmd


def test_m8_an_entry_without_a_check_is_blocked(con, tmp_path):
    record(con, "e1", ERR, "c", check_cmd="")
    res = ask(con, make_copy(tmp_path / "run", True))
    assert res["check_outcome"] == "blocked" and res["shown"] == "not_recorded"


def test_a_candidate_never_runs_a_check_and_never_shows_a_fix(con, tmp_path):
    record(con, "e1", ERR, "The day is read off a UTC instant.", fix=FIX, check_cmd=CHECK, verified=False, failed_approaches=APPROACHES)
    res = ask(con, make_copy(tmp_path / "run", has_bug=True))
    assert (res["result"], res["check_outcome"], res["shown"]) == ("candidate", "not_run", "candidate")
    assert FIX not in res["reply"] and "do not apply" not in res["reply"]
    assert "possible cause: The day is read off a UTC instant." in res["reply"] and CHECK in res["reply"]


def test_a_suspect_entry_is_a_candidate_until_its_check_has_passed_again(lead_store, tmp_path):
    with lead_store:
        store.append_event(lead_store, "e1", "suspect", "mem", {})
    store.rebuild(lead_store)
    res = ask(lead_store, make_copy(tmp_path / "run", True))
    assert (res["shown"], res["check_outcome"]) == ("candidate", "not_run") and FIX not in res["reply"]
    with lead_store:
        store.append_event(lead_store, "e1", "check_passed", "mem", {})
    store.rebuild(lead_store)
    # check_passed alone does not make it verified again, but the entry was verified before: status is back
    assert ask(lead_store, make_copy(tmp_path / "run2", True))["shown"] == "lead"


def test_not_recorded_runs_nothing(lead_store, tmp_path):
    res = ask(lead_store, make_copy(tmp_path / "run", True), error="ZeroDivisionError: integer division by zero")
    assert (res["shown"], res["check_outcome"], res["reply"]) == ("not_recorded", "not_run", "not recorded")


def test_the_check_runs_in_the_copy_it_is_given(lead_store, tmp_path):
    bug, ok = make_copy(tmp_path / "bug", True), make_copy(tmp_path / "ok", False)
    assert ask(lead_store, bug)["check_outcome"] == "passed"
    assert ask(lead_store, ok)["check_outcome"] == "failed"


# --- the reply -----------------------------------------------------------------------------------

def test_the_reply_lists_the_do_not_apply_warnings(lead_store, tmp_path):
    reply = ask(lead_store, make_copy(tmp_path / "run", True))["reply"]
    assert "do not apply:" in reply
    assert "- call .astimezone() with no zone: it uses the machine's zone, and servers run in UTC" in reply
    assert "- AT TIME ZONE in SQL: a Tokyo doctor keeps their own day" in reply


def test_a_reply_never_passes_2000_characters(con, tmp_path):
    big = "word " * 3000
    many = [{"approach": "approach %d %s" % (i, big), "why_failed": "why %d %s" % (i, big)} for i in range(30)]
    record(con, "e1", ERR, big, fix=big, check_cmd=CHECK, failed_approaches=many)
    res = ask(con, make_copy(tmp_path / "run", True))
    assert res["shown"] == "lead" and len(res["reply"]) <= lookup.CAP == 2000
    assert res["reply"].startswith("lead e1") and "cause: " in res["reply"] and "fix: " in res["reply"]
    assert "do not apply:" in res["reply"]


def test_a_candidate_reply_is_capped_too(con):
    record(con, "e1", ERR, "x " * 5000, verified=False, check_cmd="y " * 5000)
    assert len(lookup.answer(con, ERR, "plan")["reply"]) <= 2000


def test_a_short_entry_is_not_cut(lead_store, tmp_path):
    reply = ask(lead_store, make_copy(tmp_path / "run", True))["reply"]
    assert "..." not in reply and len(reply) < 600


# --- the CLI and the log -------------------------------------------------------------------------

def mem(*args, cwd=None):
    env = {k: v for k, v in os.environ.items() if not k.startswith("MEM_")}
    return subprocess.run([sys.executable, MEM, *args], capture_output=True, text=True, env=env, cwd=cwd)


def test_m8_the_log_counts_every_check_outcome(db, con, tmp_path):
    record(con, "e1", ERR, "The day is read off a UTC instant.", fix=FIX, check_cmd=CHECK)
    con.close()
    log = tmp_path / "lookups-r1.db"
    bug, ok = make_copy(tmp_path / "bug", True), make_copy(tmp_path / "ok", False)
    base = ["--store", str(db), "lookup"]
    tail = ["--trigger", "apply_fix", "--log", str(log), "--run", "r1", "--arm", "SM"]
    shown = [
        mem(*base, ERR, *tail, "--repo", str(bug)),
        mem(*base, ERR, *tail, "--repo", str(ok)),
        mem(*base, ERR, *tail, "--repo", str(tmp_path / "nowhere")),
        mem(*base, "ZeroDivisionError: integer division by zero", *tail, "--repo", str(bug)),
    ]
    assert [r.returncode for r in shown] == [0, 0, 0, 0]
    assert FIX in shown[0].stdout
    assert all(FIX not in r.stdout and r.stdout.strip() == "not recorded" for r in shown[1:])
    rows = sqlite3.connect(log).execute("SELECT result, check_outcome, chars_returned FROM lookups ORDER BY id").fetchall()
    assert [r[:2] for r in rows] == [("lead", "passed"), ("lead", "failed"), ("lead", "blocked"), ("not_recorded", "not_run")]
    assert rows[0][2] == len(shown[0].stdout.rstrip("\n")) and rows[1][2] == len("not recorded")


def test_the_repo_defaults_to_the_current_folder(db, con, tmp_path):
    record(con, "e1", ERR, "c", fix=FIX, check_cmd=CHECK)
    con.close()
    r = mem("--store", str(db), "lookup", ERR, "--trigger", "plan", cwd=str(make_copy(tmp_path / "run", True)))
    assert FIX in r.stdout


def test_lookup_changes_nothing_in_the_store_even_with_a_check(db, con, tmp_path):
    record(con, "e1", ERR, "c", fix=FIX, check_cmd=CHECK)
    con.close()
    before = db.read_bytes()
    mem("--store", str(db), "lookup", ERR, "--trigger", "plan", "--repo", str(make_copy(tmp_path / "run", True)))
    assert db.read_bytes() == before


def test_help_lists_lookup_with_its_gate():
    out = mem("--help").stdout
    assert "lookup" in out and "check" in out
    assert "--repo" in mem("lookup", "--help").stdout
