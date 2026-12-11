"""Tests for the verify gate, the do-not-apply warnings and the reply (step 4b, place P4; measure M8).

A lead's check runs in the run's own copy of the code. The fix is shown only if the check finds the cause there.
"""
import json
import sqlite3

import pytest

import mem
from test_lookup import put, run_mem, store  # noqa: F401  (store is a fixture)

Q = "E   TypeError: x is None\n"
CHECK = "! grep -q BUG app.py"          # exit 1 (it fires) where app.py still has the BUG marker


@pytest.fixture
def trees(tmp_path):
    """The run's own copy, once with the cause in it and once without."""
    has, lacks = tmp_path / "has", tmp_path / "lacks"
    for d, text in ((has, "x = 1  # BUG\n"), (lacks, "x = 1\n")):
        d.mkdir()
        (d / "app.py").write_text(text)
    return has, lacks


def gated(store, tree, **kw):
    put(store, "e1", Q, cause="the BUG marker is left in app.py", fix="delete the marker", check_cmd=CHECK, **kw)
    return mem.answer(store, Q, tree=tree)


# ---------------------------------------------------------------- M8: check first, fix only if the cause is there

def test_m8_check_finds_the_cause_so_the_fix_is_shown(store, trees):
    ans = gated(store, trees[0])
    assert (ans["result"], ans["check_outcome"]) == ("lead", "passed")
    assert "fix: delete the marker" in ans["reply"] and "cause: the BUG marker" in ans["reply"]


def test_m8_check_finds_no_cause_so_the_fix_is_blocked(store, trees):
    ans = gated(store, trees[1])
    assert (ans["result"], ans["check_outcome"]) == ("lead", "blocked")
    assert "delete the marker" not in ans["reply"] and "NOT there" in ans["reply"]


def test_m8_no_copy_means_the_check_does_not_run_and_the_fix_is_hidden(store):
    ans = gated(store, None)
    assert (ans["result"], ans["check_outcome"]) == ("lead", "not_run")
    assert "delete the marker" not in ans["reply"]


@pytest.mark.parametrize("cmd", ["exit 127", "sleep 5", "/no/such/command"])
def test_m8_a_check_that_cannot_run_hides_the_fix(store, trees, cmd):
    put(store, "e1", Q, fix="delete the marker", check_cmd=cmd)
    ans = mem.answer(store, Q, tree=trees[0], timeout=1)
    assert ans["check_outcome"] == "failed" and "delete the marker" not in ans["reply"]


def test_m8_a_tree_that_does_not_exist_is_a_failed_check(store, tmp_path):
    ans = gated(store, tmp_path / "gone")
    assert ans["check_outcome"] == "failed" and "delete the marker" not in ans["reply"]


def test_m8_an_entry_without_a_check_cannot_be_shown(store, trees):
    put(store, "e1", Q, fix="delete the marker", check_cmd="")
    ans = mem.answer(store, Q, tree=trees[0])
    assert ans["check_outcome"] == "failed" and "delete the marker" not in ans["reply"]


def test_m8_a_candidate_never_shows_its_fix_even_when_its_check_would_pass(store, trees):
    ans = gated(store, trees[0], ambiguous=1)
    assert ans["result"] == "candidate" and ans["check_outcome"] == "not_run"
    assert "delete the marker" not in ans["reply"] and CHECK in ans["reply"]


def test_m8_not_recorded_replies_in_one_line_and_runs_nothing(store, trees):
    put(store, "e1", Q, check_cmd="touch ran.txt")
    ans = mem.answer(store, "E   ZeroDivisionError: division by zero\n", tree=trees[0])
    assert ans["reply"] == "not recorded" and not (trees[0] / "ran.txt").exists()


def test_m8_the_check_runs_in_the_given_copy_and_nowhere_else(store, trees):
    put(store, "e1", Q, check_cmd="touch ran.txt; false")
    mem.answer(store, Q, tree=trees[0])
    assert (trees[0] / "ran.txt").exists() and not (trees[1] / "ran.txt").exists()


def test_m8_the_fix_is_shown_on_exactly_the_copy_that_has_the_cause(store, trees):
    put(store, "e1", Q, fix="delete the marker", check_cmd=CHECK)
    shown = ["delete the marker" in mem.answer(store, Q, tree=t)["reply"] for t in trees]
    assert shown == [True, False]


def test_m8_outcomes_are_counted_in_the_run_log(tmp_path, store, trees):
    put(store, "e1", Q, cause="c", fix="f", check_cmd=CHECK)
    store.close()
    db, log = tmp_path / "memory.db", tmp_path / "lookups-r.db"
    for tree in (trees[0], trees[1], None):
        args = ["lookup", Q.strip(), "--log", str(log), "--run", "r"] + (["--tree", str(tree)] if tree else [])
        assert run_mem(*args, db=db).returncode == 0
    run_mem("lookup", "E   ZeroDivisionError: x", "--log", str(log), "--run", "r", db=db)
    got = [r[0] for r in sqlite3.connect(log).execute("SELECT check_outcome FROM lookups ORDER BY id")]
    assert got == ["passed", "blocked", "not_run", "not_run"]


def test_m8_cli_json_carries_the_reply_and_outcome(tmp_path, store, trees):
    put(store, "e1", Q, fix="delete the marker", check_cmd=CHECK)
    store.close()
    r = run_mem("lookup", Q.strip(), "--tree", str(trees[0]), "--json", db=tmp_path / "memory.db")
    got = json.loads(r.stdout)
    assert got["check_outcome"] == "passed" and "delete the marker" in got["reply"]


# ---------------------------------------------------------------- do-not-apply warnings

DNA = [{"approach": "wrap the call in try/except", "why_failed": "it hides the error and the row stays wrong"},
       {"approach": "add a retry", "why_failed": "the second attempt hits the same state"}]


def test_p4_warnings_come_with_the_lead_and_say_why_each_failed(store, trees):
    ans = gated(store, trees[0], failed=DNA)
    lines = [l for l in ans["reply"].splitlines() if l.startswith("do not apply")]
    assert len(lines) == 2 and "wrap the call in try/except" in lines[0] and "hides the error" in lines[0]


def test_p4_warnings_are_not_withheld_when_the_fix_is(store, trees):
    ans = gated(store, trees[1], failed=DNA)
    assert ans["check_outcome"] == "blocked"
    assert "add a retry" in ans["reply"] and "wrap the call in try/except" in ans["reply"]


def test_p4_an_entry_with_no_warnings_prints_none(store, trees):
    assert "do not apply" not in gated(store, trees[0])["reply"]


# ---------------------------------------------------------------- the 2,000-character cap

def test_p4_reply_never_passes_2000_characters(store, trees):
    big = "word " * 3000
    many = [{"approach": "approach %d %s" % (i, big), "why_failed": big} for i in range(30)]
    put(store, "e1", Q, cause=big, fix=big, failed=many, check_cmd=CHECK)
    for tree in (trees[0], trees[1], None):
        r = mem.answer(store, Q, tree=tree)["reply"]
        assert 0 < len(r) <= 2000
        assert r.startswith("lead e1")


def test_p4_a_long_reply_keeps_the_cause_the_fix_and_the_first_warning(store, trees):
    dna = [{"approach": "approach number %d" % i, "why_failed": "because " + "x" * 250} for i in range(12)]
    put(store, "e1", Q, cause="C" * 700, fix="F" * 900, failed=dna, check_cmd=CHECK)
    r = mem.answer(store, Q, tree=trees[0])["reply"]
    assert len(r) <= 2000 and "cause: C" in r and "fix: F" in r and "approach number 0" in r


def test_p4_a_short_reply_is_not_cut(store, trees):
    r = gated(store, trees[0], failed=DNA)["reply"]
    assert len(r) < 2000 and "…" not in r


def test_p4_the_size_is_counted_in_the_log(tmp_path, store):
    put(store, "e1", Q, cause="y " * 5000)
    store.close()
    db, log = tmp_path / "memory.db", tmp_path / "lookups-r.db"
    r = run_mem("lookup", Q.strip(), "--log", str(log), "--run", "r", db=db)
    n = sqlite3.connect(log).execute("SELECT chars_returned FROM lookups").fetchone()[0]
    assert n == len(r.stdout) - 1 <= 2000
