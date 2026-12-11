"""Tests for `mem lookup` (step 4b, places P3 and P4; measures P3 and M8).

Entries are put straight into the store as events, because the write gate is tested in test_mem.py and
its control pair needs git exports. The bank tests use the real symptoms in bank/ and skip if it is absent.
"""
import json
import sqlite3
import subprocess
import sys
from pathlib import Path

import pytest

import mem

MEM = Path(mem.__file__)
BANK = MEM.parent.parent / "bank"


@pytest.fixture
def store(tmp_path):
    p = tmp_path / "memory.db"
    mem.init_store(p)
    con = mem.open_store(p)
    yield con
    con.close()


def put(con, eid, symptom, cause="the cause", fix="the fix", ambiguous=0, checked=True, verdict="upheld",
        template=None, failed=(), footprint=(), check_cmd="true", rebuild=True):
    tpl = template or mem.make_template(symptom)
    body = dict(symptom=symptom, template=tpl, template_hash=mem.template_hash(tpl), cause=cause, fix=fix,
                failed_approaches=list(failed), footprint=list(footprint), author_model="a", ambiguous=ambiguous,
                check_cmd=check_cmd, control_bad="b", control_good="g", template_given=bool(template))
    mem.add_event(con, eid, "recorded", body, "a")
    if checked:
        mem.add_event(con, eid, "check_passed", {}, "mem")
    if verdict:
        mem.add_event(con, eid, "reviewed", {"reviewer": "r", "verdict": verdict}, "r")
    con.commit()
    if rebuild:
        mem.rebuild(con)


# ---------------------------------------------------------------- the mask

@pytest.mark.parametrize("raw, want", [
    ("ValueError: bad value 42 at /Users/x/proj/app.py", "ValueError: bad value <n> at <path>"),
    ("KeyError: 'status'", "KeyError: <q>"),
    ('KeyError: "a b c"', "KeyError: <q>"),
    ("TypeError: 'NoneType' object is not subscriptable", "TypeError: 'NoneType' object is not subscriptable"),
    ("failed at 2026-03-04T10:00:00+05:00 for 7c9e6679-7425-40de-944b-e07fc1f90ae7",
     "failed at <ts> for <id>"),
    ("object at 0x10b366f00 and token deadbeef12345678", "object at <hex> and token <hex>"),
    ("\x1b[31mFAILED\x1b[0m tests/test_x.py::test_a - boom", "FAILED <path>::test_a - boom"),
    ("Wed 04 Mar 00:00 is not a slot", "<date> <n> <date> <n>:<n> is not a slot"),
    ("a Decimal and Money, Marked, Separate stay", "a Decimal and Money, Marked, Separate stay"),
])
def test_mask_golden(raw, want):
    assert mem.make_template(raw) == want


def test_same_error_from_another_file_gives_the_same_template():
    a = "E   ValueError: no such date: '2026-03-04' (line 12 of /a/b/billing.py)"
    b = "E   ValueError: no such date: 'tomorrow' (line 99 of /c/d/e/staff.py)"
    assert mem.make_template(a) == mem.make_template(b)


def test_template_reads_the_pytest_error_lines_only():
    raw = ("____ test_a ____\nconn = <psycopg.Connection at 0x1>\n\n    def test_a(conn):\n>       x()\n"
           "E       TypeError: 'NoneType' object is not subscriptable\n\ntests/t.py:8: TypeError\n")
    assert mem.make_template(raw) == "TypeError: 'NoneType' object is not subscriptable"


def test_ci_log_and_traceback_of_one_failure_give_one_template():
    tb = "E       AssertionError: assert 3 == 4\n"
    ci = "2026-11-24T14:04:34.5823030Z E       AssertionError: assert 3 == 4\n"
    assert mem.make_template(tb) == mem.make_template(ci) == "AssertionError: assert <n> == <n>"


def test_only_the_first_two_error_lines_count():
    raw = "E   one 1\nE   two 2\nE   three 3\n"
    assert mem.make_template(raw) == "one <n> | two <n>"


def test_a_plain_message_is_its_own_template_and_empty_gives_empty():
    assert mem.make_template("The invoice 12 is blank\nmore") == "The invoice <n> is blank"
    assert mem.make_template("") == ""


def test_the_gate_stores_the_mask_not_the_stand_in(store):
    put(store, "x", "E   ValueError: bad 42 in /a/b.py\n")
    assert store.execute("SELECT template FROM entries").fetchone()[0] == "ValueError: bad <n> in <path>"


def test_rebuild_derives_a_stale_template_again_but_keeps_a_given_one(store):
    for eid, given in (("old", False), ("own", True)):
        body = dict(symptom="E   KeyError: 'a'\n", template="stale text", template_hash=mem.template_hash("stale text"),
                    cause="c", fix="f", failed_approaches=[], footprint=[], author_model="a", template_given=given)
        mem.add_event(store, eid, "recorded", body, "a")
    store.commit()
    mem.rebuild(store)
    got = {r["id"]: (r["template"], r["template_hash"]) for r in store.execute("SELECT * FROM entries")}
    assert got["old"] == ("KeyError: <q>", mem.template_hash("KeyError: <q>"))
    assert got["own"] == ("stale text", mem.template_hash("stale text"))


# ---------------------------------------------------------------- tier a: the exact template

def test_exact_template_of_a_verified_entry_is_a_lead_even_from_another_file(store):
    put(store, "e1", "E   ValueError: no such date: '2026-03-04' at /a/b.py:12\n", cause="date parse")
    ans = mem.lookup(store, "E   ValueError: no such date: 'today' at /z/q/other.py:99\n", "plan")
    assert (ans["result"], ans["entry_id"], ans["tier"]) == ("lead", "e1", "exact")
    assert ans["coverage"] == 1.0


def test_an_ambiguous_template_is_never_a_lead_on_its_own(store):
    put(store, "e1", "E   TypeError: x is None\n", ambiguous=1)
    ans = mem.lookup(store, "E   TypeError: x is None\n")
    assert (ans["result"], ans["entry_id"]) == ("candidate", "e1")


def test_two_entries_on_one_template_give_a_candidate_not_a_lead(store):
    put(store, "e1", "E   TypeError: x is None\n", cause="first cause")
    put(store, "e2", "E   TypeError: x is None\n", cause="another cause entirely")
    ans = mem.lookup(store, "E   TypeError: x is None\n")
    assert ans["result"] == "candidate" and "share this template" in ans["why"]


@pytest.mark.parametrize("kw", [dict(checked=False), dict(verdict=None)])
def test_a_provisional_entry_is_capped_at_candidate(store, kw):
    put(store, "e1", "E   TypeError: x is None\n", **kw)
    assert mem.lookup(store, "E   TypeError: x is None\n")["result"] == "candidate"


def test_a_suspect_entry_is_never_a_lead(store):
    put(store, "e1", "E   TypeError: x is None\n")
    mem.add_event(store, "e1", "suspect", {"why": "footprint changed"}, "mem")
    store.commit()
    mem.rebuild(store)
    assert mem.lookup(store, "E   TypeError: x is None\n")["result"] == "candidate"


def test_a_retired_entry_is_not_found(store):
    put(store, "e1", "E   TypeError: x is None\n")
    mem.add_event(store, "e1", "retired", {"because": "refuted"}, "mem")
    store.commit()
    mem.rebuild(store)
    assert mem.lookup(store, "E   TypeError: x is None\n")["result"] == "not_recorded"


# ---------------------------------------------------------------- tier b: the trigram search

def test_reworded_error_is_found_by_the_search_as_a_candidate_or_lead(store):
    put(store, "e1", "E   clinic_lite.errors.Conflict: that slot is taken\n", cause="cancelled rows count as taken")
    put(store, "e2", "E   ValueError: invalid literal for int() with base 10: 'x'\n", cause="int parse")
    ans = mem.lookup(store, "Conflict: slot taken by another booking")
    assert ans["entry_id"] == "e1" and ans["tier"] == "fts" and ans["result"] in ("lead", "candidate")


def test_unrelated_error_is_not_recorded(store):
    put(store, "e1", "E   clinic_lite.errors.Conflict: that slot is taken\n")
    ans = mem.lookup(store, "E   ZeroDivisionError: division by zero\n")
    assert (ans["result"], ans["entry_id"]) == ("not_recorded", None)


def test_empty_store_and_empty_error_are_not_recorded(store):
    assert mem.lookup(store, "E   anything here\n")["result"] == "not_recorded"
    put(store, "e1", "E   KeyError: 'a'\n")
    assert mem.lookup(store, "")["result"] == "not_recorded"


def test_two_equally_good_entries_leave_no_clear_gap_so_no_fuzzy_lead(store):
    put(store, "e1", "E   Conflict: the slot is taken by a booking", cause="one")
    put(store, "e2", "E   Conflict: the slot is taken by a visit", cause="two")
    ans = mem.lookup(store, "Conflict slot taken booking visit elsewhere")
    assert ans["result"] != "lead"


def test_marks_come_from_the_caller(store):
    put(store, "e1", "E   Conflict: the slot is taken by a booking", cause="cancelled rows")
    q = "Conflict slot taken"
    loose = mem.lookup(store, q, marks={"theta_lead": 0.1, "theta_cand": 0.05, "mu": 0.0})
    strict = mem.lookup(store, q, marks={"theta_lead": 2.0, "theta_cand": 2.0, "mu": 0.0})
    assert loose["result"] == "lead" and strict["result"] == "not_recorded"


def test_load_marks_overrides_only_known_keys(tmp_path):
    f = tmp_path / "t.json"
    f.write_text(json.dumps({"theta_lead": 0.7, "bogus": 1}))
    assert mem.load_marks(f) == {"theta_lead": 0.7, "theta_cand": 0.3, "mu": 0.2}
    assert mem.load_marks() == mem.DEFAULT_MARKS


def test_unknown_trigger_is_refused(store):
    with pytest.raises(ValueError):
        mem.lookup(store, "x", "whenever")


def test_search_terms_cannot_break_the_match_syntax(store):
    put(store, "e1", "E   KeyError: 'a'\n")
    mem.lookup(store, 'E   weird "quote" OR NEAR( AND * ^ -- \' text')


# ---------------------------------------------------------------- read-only, the log and the command line

def run_mem(*args, db, stdin=None):
    return subprocess.run([sys.executable, str(MEM), "--db", str(db), *args], capture_output=True, text=True,
                          input=stdin)


def test_a_read_only_store_can_be_looked_up_and_is_unchanged(tmp_path, store):
    put(store, "e1", "E   TypeError: x is None\n")
    store.close()
    db = tmp_path / "memory.db"
    before = db.read_bytes()
    ro = mem.open_store(db, write=False)
    assert mem.lookup(ro, "E   TypeError: x is None\n")["result"] == "lead"
    ro.close()
    assert db.read_bytes() == before


def test_cli_lookup_prints_the_answer_and_logs_it_to_the_runs_own_file(tmp_path, store):
    put(store, "e1", "E   TypeError: x is None\n")
    store.close()
    db, log = tmp_path / "memory.db", tmp_path / "lookups-r1.db"
    r = run_mem("lookup", "E   TypeError: x is None", "--trigger", "retry", "--log", str(log), "--run", "r1",
                "--arm", "SM", "--stage", "work", db=db)
    assert r.returncode == 0 and r.stdout.startswith("lead e1")
    r2 = run_mem("lookup", "-", "--log", str(log), "--run", "r1", db=db, stdin="E   ZeroDivisionError: division by zero")
    assert r2.stdout.strip() == "not recorded"
    rows = sqlite3.connect(log).execute(
        "SELECT run, arm, stage, trigger_point, result, entry_id, check_outcome, chars_returned, tokens_returned "
        "FROM lookups ORDER BY id").fetchall()
    assert rows[0] == ("r1", "SM", "work", "retry", "lead", "e1", "not_run", len(r.stdout) - 1, None)
    assert rows[1][4:6] == ("not_recorded", None) and rows[1][8] is None
    # the store file itself was not written to
    assert sqlite3.connect(db).execute("SELECT count(*) FROM events").fetchone()[0] == 3


def test_cli_lookup_on_a_missing_store_and_help(tmp_path):
    assert run_mem("lookup", "x", db=tmp_path / "none.db").returncode == 2
    assert "lookup" in run_mem("--help", db=tmp_path / "none.db").stdout


# ---------------------------------------------------------------- P3 measured on the bank

bank_only = pytest.mark.skipif(not (BANK / "manifest").exists(), reason="bank/ not present")


def bank_store(tmp_path, ambiguous_of=(), name="bank.db"):
    """A store with each test and calibration family's teaching sibling, as a store builder would make it."""
    fams = {}
    for f in (BANK / "manifest").glob("*.json"):
        m = json.loads(f.read_text())
        fams[m["family"]] = m
    p = tmp_path / name
    mem.init_store(p)
    con = mem.open_store(p)
    for name, m in fams.items():
        if m["kind"] in ("test", "calibration"):
            for s in m["siblings"]:
                if s["role"] == "teach":
                    sy = json.loads((BANK / s["dir"] / "symptom.json").read_text())
                    put(con, name, sy["traceback"], cause=m["cause"], ambiguous=int(name in ambiguous_of),
                        rebuild=False)
    mem.rebuild(con)
    return con, fams


def queries(fams, kind, form):
    for name, m in fams.items():
        if m["kind"] == kind:
            for s in m["siblings"]:
                sy = json.loads((BANK / s["dir"] / "symptom.json").read_text())
                if sy.get(form):
                    yield name, sy[form]


@bank_only
def test_p3_bank_every_answer_obeys_the_rules(tmp_path):
    con, fams = bank_store(tmp_path)
    marks = mem.DEFAULT_MARKS
    seen = 0
    for kind in ("absent", "twin", "do_not_apply", "test", "calibration"):
        for form in ("traceback", "ci_log", "user_report"):
            for name, raw in queries(fams, kind, form):
                a = mem.lookup(con, raw)
                seen += 1
                if a["result"] == "lead":
                    assert a["tier"] == "exact" or (a["coverage"] >= marks["theta_lead"] and a["margin"] >= marks["mu"])
                if a["result"] == "candidate":
                    assert a["tier"] == "exact" or a["coverage"] >= marks["theta_cand"]
                if a["result"] == "not_recorded":
                    assert a["entry_id"] is None
    assert seen >= 600


@bank_only
def test_p3_bank_absent_prose_queries_are_not_recorded(tmp_path):
    """The user's one-line report names no error, so with no entry for the family it must say so."""
    con, fams = bank_store(tmp_path)
    results = [mem.lookup(con, raw)["result"] for _n, raw in queries(fams, "absent", "user_report")]
    assert len(results) == 30
    assert results.count("lead") == 0
    assert results.count("not_recorded") / len(results) >= 0.9


@bank_only
def test_p3_bank_an_ambiguous_entry_is_never_the_lead_for_its_twins(tmp_path):
    """Where a template is known to have several causes it is flagged, and its twins cannot lead on it."""
    _c, fams = bank_store(tmp_path, name="plain.db")
    of = {m["of"] for m in fams.values() if m["kind"] == "twin"}
    con, fams = bank_store(tmp_path, ambiguous_of=of, name="flagged.db")
    for kind in ("twin",):
        for name, raw in queries(fams, kind, "traceback"):
            a = mem.lookup(con, raw)
            if a["result"] == "lead":
                assert a["entry_id"] not in of, (name, a)
