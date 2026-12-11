"""`mem lookup` steps 1 to 3 (PLAN.md 3.3): the template, the two tiers, the answer, the per-run log.

The test with `p3_` in its name is measure P3 on the bank: a store of the teach siblings' lessons
(test and calibration families), queried with the absent families' own failures.
"""
import json
import os
import sqlite3
import subprocess
import sys

import pytest

import lookup
import mask
import store
from conftest import MEMORY

BANK = MEMORY.parent / "bank"
MEM = str(MEMORY / "mem.py")

ERR = "clinic_lite.errors.ValidationError: Tue 03 Mar 08:00 is not one of the doctor's slots"
CAUSE_A = "The day is read off a UTC instant."


def record(con, eid, error, cause, fix="use the doctor's zone", verified=True, ambiguous=False, symptom=None,
           check_cmd="exit 1", failed_approaches=None):
    tpl = mask.template_of(error)
    body = {
        "symptom": symptom or error, "template": tpl, "template_hash": mask.template_hash(tpl),
        "cause": cause, "fix": fix, "check_cmd": check_cmd, "author_model": "author", "ambiguous": ambiguous,
        "failed_approaches": failed_approaches or [],
    }
    with con:
        store.append_event(con, eid, "recorded", "author", body)
        if verified:
            store.append_event(con, eid, "check_passed", "mem", {})
            store.append_event(con, eid, "reviewed", "reviewer", {"reviewer": "reviewer", "verdict": "upheld"})
    store.rebuild(con)


def look(con, error, trigger="plan"):
    return lookup.lookup(con, error, trigger)


# --- step 1: the template ------------------------------------------------------------------------

def test_the_same_error_from_another_day_and_file_gives_one_template():
    a = mask.template_of("ValueError: bad value 'x1' in /Users/a/b/c.py line 12 at 2026-03-04T10:00:00Z")
    b = mask.template_of("ValueError: bad value 'y2' in /home/z/q/r.py line 99 at 2026-11-23T17:21:55Z")
    assert a == b


def test_a_slash_between_words_is_not_a_path():
    assert "and/or" in mask.mask("use a or b, and/or c")


def test_memory_addresses_and_ips_are_masked():
    t = mask.mask("<function f at 0x1087afb00> host=127.0.0.1")
    assert "0x1087" not in t and "127.0.0.1" not in t


def test_the_signature_is_the_first_block_of_e_lines():
    log = "tests/x.py:3: in f\n    foo()\nE   ValueError: boom 4\nE   +  where 4 = f()\nclinic/a.py:9: ValueError\nFAILED tests/x.py::t"
    assert mask.signature(log) == "ValueError: boom 4"


def test_the_signature_drops_ci_timestamps_and_takes_the_last_exception_of_a_traceback():
    log = "2026-11-23T17:21:55.8931460Z Traceback (most recent call last):\n2026-11-23T17:21:55.8931460Z   File \"a.py\", line 1\nValueError: boom"
    assert mask.signature(log) == "ValueError: boom"


def test_a_pytest_failure_and_the_bare_error_line_give_one_template():
    full = "def t():\n>   x()\nE   clinic_lite.errors.Conflict: slot taken 12\n\nclinic_lite/a.py:3: Conflict"
    assert mask.template_of(full) == mask.template_of("clinic_lite.errors.Conflict: slot taken 7")


# --- steps 2 and 3: tiers and the answer ----------------------------------------------------------

def test_an_empty_store_says_not_recorded(con):
    res = look(con, ERR)
    assert res["result"] == "not_recorded" and res["entry_id"] is None


def test_an_exact_template_on_a_verified_entry_is_a_lead(con):
    record(con, "e1", ERR, CAUSE_A)
    res = look(con, "clinic_lite.errors.ValidationError: Wed 04 Mar 09:30 is not one of the doctor's slots")
    assert (res["result"], res["entry_id"], res["exact"]) == ("lead", "e1", True)


def test_a_suspect_entry_is_never_a_lead(con):
    record(con, "e1", ERR, CAUSE_A)
    with con:
        store.append_event(con, "e1", "suspect", "mem", {})
    store.rebuild(con)
    res = look(con, ERR)
    assert (res["result"], res["status"]) == ("candidate", "suspect")


def test_a_provisional_entry_is_never_a_lead(con):
    record(con, "e1", ERR, CAUSE_A, verified=False)
    assert look(con, ERR)["result"] == "candidate"


def test_a_retired_entry_is_never_returned(con):
    record(con, "e1", ERR, CAUSE_A)
    with con:
        store.append_event(con, "e1", "retired", "mem", {})
    store.rebuild(con)
    assert look(con, ERR)["result"] == "not_recorded"


def test_an_ambiguous_template_is_never_a_lead_on_its_own(con):
    record(con, "e1", ERR, "cause one")
    record(con, "e2", ERR, "a different cause")
    res = look(con, ERR)
    assert res["result"] == "candidate" and res["hits"][0]["ambiguous"]


def test_a_declared_ambiguous_entry_is_not_a_lead(con):
    record(con, "e1", ERR, CAUSE_A, ambiguous=True)
    assert look(con, ERR)["result"] == "candidate"


def test_a_partial_match_is_found_by_the_text_tier(con):
    record(con, "e1", "psycopg.errors.UniqueViolation: duplicate key value violates unique constraint 'uq_invoice_number'",
           "numbers are handed out twice")
    res = look(con, "duplicate key value violates unique constraint on the invoice number")
    assert res["entry_id"] == "e1" and not res["exact"] and res["result"] in ("candidate", "lead")


def test_unrelated_errors_are_not_recorded(con):
    record(con, "e1", ERR, CAUSE_A)
    record(con, "e2", "psycopg.errors.UniqueViolation: duplicate key value violates unique constraint 'uq_x'", "dup")
    res = look(con, "ZeroDivisionError: integer division or modulo by zero")
    assert res["result"] == "not_recorded"


def test_a_one_word_query_cannot_cover_an_entry(con):
    record(con, "e1", "AssertionError: assert 1 == 2 in the booking path", "x")
    res = look(con, "assert")
    assert res["result"] == "not_recorded"


def test_a_lead_needs_a_clear_gap_to_the_runner_up(con):
    record(con, "e1", "RuntimeError: invoice total mismatch while rounding tax", "a")
    record(con, "e2", "RuntimeError: invoice total mismatch while rounding discount", "b")
    res = look(con, "invoice total mismatch while rounding")
    assert res["result"] != "lead"


def test_the_marks_come_from_a_file_when_given(tmp_path):
    f = tmp_path / "t.json"
    f.write_text(json.dumps({"theta_lead": 0.9, "theta_cand": 0.6, "mu": 0.3}))
    assert lookup.load_thresholds(f) == {"theta_lead": 0.9, "theta_cand": 0.6, "mu": 0.3}
    with pytest.raises(store.StoreError):
        lookup.load_thresholds(tmp_path / "none.json")


def test_the_default_marks_are_the_designs():
    assert lookup.DEFAULT_THRESHOLDS == {"theta_lead": 0.5, "theta_cand": 0.3, "mu": 0.2}


def test_an_unknown_trigger_is_refused(con):
    with pytest.raises(store.StoreError):
        lookup.lookup(con, ERR, "whenever")


# --- read-only and the CLI -----------------------------------------------------------------------

def mem(*args, stdin=None, env=None):
    e = dict(os.environ)
    e.pop("MEM_STORE", None)
    e.pop("MEM_LOG", None)
    e.update(env or {})
    return subprocess.run([sys.executable, MEM, *args], capture_output=True, text=True, input=stdin, env=e)


def test_lookup_leaves_the_store_file_untouched(db, con):
    record(con, "e1", ERR, CAUSE_A)
    con.close()
    before = db.read_bytes()
    r = mem("--store", str(db), "lookup", ERR, "--trigger", "plan")
    assert r.returncode == 0 and "lead e1" in r.stdout
    assert db.read_bytes() == before


def test_a_read_only_store_refuses_a_write_but_lookup_still_answers(db, con):
    record(con, "e1", ERR, CAUSE_A)
    ro = store.connect(db, readonly=True)
    with pytest.raises(sqlite3.OperationalError):
        ro.execute("INSERT INTO events(entry_id, kind) VALUES ('x', 'retired')")
    assert lookup.lookup(ro, ERR, "plan")["result"] == "lead"
    ro.close()


def test_lookup_logs_one_row_per_call(db, con, tmp_path):
    record(con, "e1", ERR, CAUSE_A)
    con.close()
    log = tmp_path / "lookups-r1.db"
    r = mem("--store", str(db), "lookup", ERR, "--trigger", "retry", "--log", str(log), "--run", "r1", "--arm", "SM", "--stage", "work")
    assert r.returncode == 0
    mem("--store", str(db), "lookup", "ZeroDivisionError: x by zero", "--trigger", "plan", "--log", str(log), "--run", "r1", "--arm", "SM")
    rows = sqlite3.connect(log).execute(
        "SELECT run, arm, stage, trigger_point, result, entry_id, check_outcome, chars_returned, tokens_returned, template FROM lookups ORDER BY id"
    ).fetchall()
    assert len(rows) == 2
    assert rows[0][:7] == ("r1", "SM", "work", "retry", "lead", "e1", "passed")
    assert rows[0][7] == len(r.stdout.rstrip("\n")) and rows[0][8] is None
    assert rows[1][4] == "not_recorded" and rows[1][5] is None


def test_the_log_never_holds_a_secret(db, con, tmp_path):
    con.close()
    log = tmp_path / "l.db"
    key = "AKIA" + "IOSFODNN7EXAMPLE"
    mem("--store", str(db), "lookup", "boom with " + key, "--trigger", "plan", "--log", str(log))
    raw = sqlite3.connect(log).execute("SELECT raw_error FROM lookups").fetchone()[0]
    assert key not in raw


def test_lookup_reads_the_error_from_stdin(db, con):
    record(con, "e1", ERR, CAUSE_A)
    con.close()
    r = mem("--store", str(db), "lookup", "-", "--trigger", "plan", stdin=ERR)
    assert "lead e1" in r.stdout


def test_lookup_json_and_usage_errors(db, con):
    record(con, "e1", ERR, CAUSE_A)
    con.close()
    out = json.loads(mem("--store", str(db), "lookup", ERR, "--trigger", "plan", "--json").stdout)
    assert out["result"] == "lead" and out["entry_id"] == "e1" and out["reply"].startswith("lead e1")
    assert mem("--store", str(db), "lookup", ERR, "--trigger", "whenever").returncode == 2
    assert mem("--store", str(db), "lookup", "   ", "--trigger", "plan").returncode == 2
    assert mem("--store", str(db) + ".missing", "lookup", ERR, "--trigger", "plan").returncode == 2


def test_help_lists_lookup():
    assert "lookup" in mem("--help").stdout


# --- measure P3 on the bank ----------------------------------------------------------------------

def _bank():
    man = {p.stem: json.loads(p.read_text()) for p in (BANK / "manifest").glob("*.json")}
    if not man:
        pytest.skip("no bank")
    return man


def _symptom(fam, sid, key="traceback"):
    return json.loads((BANK / "siblings" / fam / sid.split("-")[-1] / "symptom.json").read_text())[key]


def test_p3_a_twin_asks_the_same_template_as_the_family_it_twins():
    """Step 3d could not say whether a twin's template equals its `of` template; the mask can. 16 of 20 do.
    The four that differ name a different env var, constraint or value in the error line itself."""
    man = _bank()
    same = total = 0
    for fam, m in man.items():
        if m["kind"] != "twin":
            continue
        of = man[m["of"]]
        teach = next(s for s in of["siblings"] if s["role"] == "teach")
        total += 1
        same += mask.template_of(_symptom(m["of"], teach["id"])) == mask.template_of(_symptom(fam, m["siblings"][0]["id"]))
    assert total == 20 and same >= 15


def test_p3_absent_families_are_mostly_not_found_and_their_leads_are_exact_or_covered(tmp_path):
    """The store holds one lesson per test and calibration family (the teach sibling's). Each absent
    family's failure is looked up. Before the verify gate (P4) a generic template that one entry holds
    still comes back as a lead, which is the design's intent: the gate refuses it."""
    man = _bank()
    path = tmp_path / "m.db"
    store.init(path)
    con = store.connect(path)
    for fam, m in man.items():
        if m["kind"] in ("test", "calibration"):
            teach = next(s for s in m["siblings"] if s["role"] == "teach")
            raw = _symptom(fam, teach["id"])
            record(con, "e-" + fam, raw, m["cause"], symptom=raw[:300])
    asked = missed = 0
    for fam, m in man.items():
        if m["kind"] != "absent":
            continue
        for s in m["siblings"]:
            res = lookup.lookup(con, _symptom(fam, s["id"]), "plan")
            asked += 1
            missed += res["result"] == "not_recorded"
            if res["result"] == "lead":
                assert res["exact"] or res["coverage"] >= 0.5
    assert asked == 30
    assert missed >= 8  # 11 at the starting marks; step 6 tunes them
