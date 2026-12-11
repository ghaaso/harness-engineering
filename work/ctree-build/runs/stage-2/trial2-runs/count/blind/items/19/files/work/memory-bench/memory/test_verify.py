"""Tests for `mem lookup` steps 4 and 5: the verify gate, the do-not-apply warnings and the reply (M8).
Run: pytest memory/"""
import json
import sqlite3
import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lookup  # noqa: E402
import store  # noqa: E402

MEM = Path(__file__).resolve().parent / "mem.py"
TEMPLATE = "Conflict: slot <N> is taken by another visit"
QUERY = "E   Conflict: slot 17 is taken by another visit"
# the check exits 1 where the cause (the word BUG) is in mod.py, 0 where it is not
CHECK = "grep -q BUG mod.py && exit 1 || exit 0"
FIX = "take the doctor row lock before reading the slot"


def put(con, eid="a", template=TEMPLATE, check_cmd=CHECK, status="verified", failed=None, cause="two bookings race",
        fix=FIX):
    body = {"symptom": template, "template": template, "cause": cause, "fix": fix,
            "author_model": "claude-sonnet-5-5", "check_cmd": check_cmd, "control_bad": "x", "control_good": "y",
            "failed_approaches": failed if failed is not None else
            [{"approach": "add SKIP LOCKED", "why_failed": "it skips the row instead of waiting"}]}
    store.append(con, eid, "recorded", "t", body)
    if status in ("verified", "suspect"):
        store.append(con, eid, "check_passed", "t", {})
        store.append(con, eid, "reviewed", "r", {"reviewer": "claude-fable-5-2", "verdict": "upheld"})
    if status == "suspect":
        store.append(con, eid, "suspect", "t", {})


def make_store(tmp_path, **kw):
    db = tmp_path / "m.db"
    con = store.create(db)
    put(con, **kw)
    store.rebuild(con)
    con.close()
    return db


def copy_with(tmp_path, text, name="copy"):
    d = tmp_path / name
    d.mkdir()
    (d / "mod.py").write_text(text)
    return d


def ask(db, workdir, query=QUERY, log=None, **kw):
    return lookup.lookup(db, query, "retry", log_path=log, run="r", arm="SM", workdir=workdir, **kw)


def test_cause_present_shows_the_fix_and_the_warnings(tmp_path):
    db = make_store(tmp_path)
    text, ans = ask(db, copy_with(tmp_path, "x = 1  # BUG\n"))
    assert ans["result"] == "lead" and ans["check"] == "passed"
    assert FIX in text and "two bookings race" in text
    assert "do not apply" in text and "add SKIP LOCKED" in text and "skips the row" in text


def test_cause_absent_withholds_the_fix(tmp_path):
    """The twin case: same error text, but the stored cause is not in this copy."""
    db = make_store(tmp_path)
    text, ans = ask(db, copy_with(tmp_path, "x = 1  # fine\n"))
    assert ans["result"] == "lead" and ans["check"] == "failed"
    assert FIX not in text and "two bookings race" not in text
    assert "cause is not here" in text and "not recorded" in text


@pytest.mark.parametrize("why,cmd,make_dir", [
    ("no check", None, True),
    ("check exits 2", "exit 2", True),
    ("command not found", "no-such-command-xyz", True),
    ("no copy", CHECK, False),
])
def test_a_check_that_cannot_answer_blocks_the_fix(tmp_path, why, cmd, make_dir):
    db = make_store(tmp_path, check_cmd=cmd)
    workdir = copy_with(tmp_path, "BUG\n") if make_dir else tmp_path / "missing"
    text, ans = ask(db, workdir)
    assert ans["check"] == "blocked", why
    assert FIX not in text and "could not run" in text


def test_a_check_that_hangs_is_blocked_by_the_timeout(tmp_path):
    db = make_store(tmp_path, check_cmd="sleep 30")
    text, ans = ask(db, copy_with(tmp_path, "BUG"), check_timeout=1)
    assert ans["check"] == "blocked" and FIX not in text


def test_a_candidate_never_shows_the_fix_but_still_warns(tmp_path):
    db = make_store(tmp_path, status="provisional")
    text, ans = ask(db, copy_with(tmp_path, "BUG"))
    assert ans["result"] == "candidate" and ans["check"] == "not_run"
    assert FIX not in text and "withheld" in text
    assert "add SKIP LOCKED" in text and "two bookings race" in text


def test_a_suspect_entry_is_never_a_lead_even_when_its_check_would_pass(tmp_path):
    db = make_store(tmp_path, status="suspect")
    text, ans = ask(db, copy_with(tmp_path, "BUG"))
    assert ans["result"] == "candidate" and FIX not in text


def test_not_recorded_is_one_line_and_runs_no_check(tmp_path):
    db = make_store(tmp_path, check_cmd="touch ran.flag; exit 1")
    wd = copy_with(tmp_path, "BUG")
    text, ans = ask(db, wd, query="E   OverflowError: nothing alike here at all")
    assert text == "not recorded" and ans["check"] == "not_run"
    assert not (wd / "ran.flag").exists()


def test_the_check_runs_in_the_runs_copy_and_nowhere_else(tmp_path):
    db = make_store(tmp_path, check_cmd="pwd > where.txt; exit 1")
    wd = copy_with(tmp_path, "BUG")
    ask(db, wd)
    assert Path((wd / "where.txt").read_text().strip()).resolve() == wd.resolve()


def test_the_reply_is_at_most_2000_characters_and_keeps_the_warnings(tmp_path):
    many = [{"approach": "approach %d " % i + "x" * 300, "why_failed": "because " + "y" * 300} for i in range(6)]
    db = make_store(tmp_path, cause="c" * 3000, fix="f" * 3000, failed=many)
    text, ans = ask(db, copy_with(tmp_path, "BUG"))
    assert ans["check"] == "passed" and len(text) <= 2000
    assert "do not apply" in text and "approach 0" in text and text.count("- do not:") >= 2


def test_every_lookup_logs_the_check_outcome_and_the_reply_size(tmp_path):
    db = make_store(tmp_path)
    log = tmp_path / "lookups-r.db"
    texts = [ask(db, copy_with(tmp_path, "BUG", "c1"), log=log)[0],
             ask(db, copy_with(tmp_path, "ok", "c2"), log=log)[0],
             ask(db, tmp_path / "nowhere", log=log)[0],
             ask(db, tmp_path, query="E   KeyError: zzz", log=log)[0]]
    rows = sqlite3.connect(str(log)).execute(
        "SELECT result, entry_id, check_outcome, chars_returned FROM lookups ORDER BY id").fetchall()
    assert [r[:3] for r in rows] == [("lead", "a", "passed"), ("lead", "a", "failed"), ("lead", "a", "blocked"),
                                    ("not_recorded", None, "not_run")]
    assert [r[3] for r in rows] == [len(t) for t in texts]


def test_the_store_is_untouched_by_a_verified_lookup(tmp_path):
    db = make_store(tmp_path)
    before = db.read_bytes()
    ask(db, copy_with(tmp_path, "BUG"))
    assert db.read_bytes() == before


def test_cli_passes_the_workdir_and_prints_the_gated_reply(tmp_path):
    db = make_store(tmp_path)
    good, bad = copy_with(tmp_path, "BUG", "g"), copy_with(tmp_path, "fine", "b")
    run = lambda wd: subprocess.run([sys.executable, str(MEM), "--db", str(db), "lookup", QUERY, "--trigger",
                                     "apply_fix", "--workdir", str(wd)], capture_output=True, text=True)
    out = run(good)
    assert out.returncode == 0 and FIX in out.stdout
    out = run(bad)
    assert out.returncode == 0 and FIX not in out.stdout
    j = subprocess.run([sys.executable, str(MEM), "--db", str(db), "lookup", QUERY, "--trigger", "plan",
                        "--workdir", str(good), "--json"], capture_output=True, text=True)
    assert json.loads(j.stdout)["check"] == "passed"
