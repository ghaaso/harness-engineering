"""P3: `mem lookup`, steps 1 to 3 of PLAN.md §3.3: the template, the two search tiers, the answer and the lookup log.
The p3 tests are measure P3: "not recorded" when nothing fits, and a text match is never taken for a lead."""
import hashlib
import json
import sqlite3
import subprocess
import sys
from pathlib import Path

import pytest

import bankhelp
import lookup
import mask
import store

MEM = Path(__file__).resolve().parent / "mem.py"
SLOT = "E   clinic_lite.errors.ValidationError: Wed 04 Mar 00:00 is not one of the doctor's slots"


@pytest.fixture
def conn(tmp_path):
    c = store.init(tmp_path / "m.db")
    yield c
    c.close()


def add(conn, entry_id, symptom, cause="A cause nobody else has.", **kw):
    bankhelp.add_entry(conn, entry_id, symptom, cause, "the fix", **kw)


# ---- step 1: the mask ----

@pytest.mark.parametrize("a, b", [
    ("E   clinic_lite.errors.ValidationError: Wed 04 Mar 00:00 is not one of the doctor's slots",
     "E   clinic_lite.errors.ValidationError: Tue 17 Mar 09:30 is not one of the doctor's slots"),
    ("ValueError: no slot for doctor 12 at line 40", "ValueError: no slot for doctor 7 at line 9"),
    ("KeyError: 'phone' in /Users/a/app/x.py", "KeyError: 'name' in /srv/other/y.py"),
    ("ConfigError: CLINIC_PIN_LOCK_MINUTES must be a whole number, got ''",
     "ConfigError: CLINIC_QUIET_END_HOUR must be a whole number, got '08'"),
    ("psycopg.errors.UniqueViolation: key (id)=(7) already exists, row 3",
     "psycopg.errors.UniqueViolation: key (id)=(912) already exists, row 88"),
])
def test_p3_mask_gives_the_same_template_for_the_same_error(a, b):
    assert mask.mask(a) == mask.mask(b)
    assert mask.template_hash(mask.mask(a)) == mask.template_hash(mask.mask(b))


def test_p3_mask_keeps_what_tells_two_errors_apart():
    assert mask.mask("TypeError: 'NoneType' object is not subscriptable") != mask.mask("TypeError: can't compare datetime")
    assert "doctor's" in mask.mask("it is not one of the doctor's slots")  # an apostrophe is not a quote


def test_p3_mask_finds_the_error_in_a_traceback_and_in_a_ci_log():
    tb = "def f():\n>   x = g()\nE   KeyError: 'a'\n\nf.py:3: KeyError\nFAILED t.py::test_a - KeyError: 'a'\n1 failed in 0.1s\n"
    ci = "".join("2026-11-23T17:12:%02d.0791500Z %s\n" % (i, ln) for i, ln in enumerate(tb.splitlines()))
    assert mask.mask(tb) == mask.mask(ci) == "KeyError: <str>"


def test_p3_mask_takes_the_first_line_of_the_last_assert_block():
    tb = ">   assert x == (167, 1277)\nE   assert (166, 1276) == (167, 1277)\nE     \nE     At index 0 diff: 166 != 167\nE     Use -v to get more diff\n"
    assert mask.mask(tb) == "assert (<n>, <n>) == (<n>, <n>)"


def test_p3_twin_templates_equal_their_family_template():
    """Twins are defined as the same error from a different cause, so the mask must give them the same template."""
    man = bankhelp.manifests()
    same, differ = [], []
    for fam, m in man.items():
        if m["kind"] != "twin":
            continue
        teach = bankhelp.teach_sibling(man[m["of"]])
        a = mask.mask(bankhelp.symptom(m["siblings"][0])["traceback"])
        b = mask.mask(bankhelp.symptom(teach)["traceback"])
        (same if a == b else differ).append(fam)
    assert len(same) == 19 and differ == ["like-pattern-built-wrong"], (same, differ)  # a truncated pytest repr


# ---- tier a: an exact template ----

def test_p3_an_exact_template_of_a_verified_entry_is_a_lead(conn):
    add(conn, "e1", SLOT)
    a = lookup.answer(conn, "E   clinic_lite.errors.ValidationError: Tue 17 Mar 09:30 is not one of the doctor's slots")
    assert (a["result"], a["entry"]["id"], a["exact"], a["coverage"]) == ("lead", "e1", True, 1.0)


@pytest.mark.parametrize("status, kw", [("provisional", {}), ("suspect", {}), ("verified", {"seed": True})])
def test_p3_an_entry_that_may_not_lead_is_at_most_a_candidate(conn, status, kw):
    add(conn, "e1", SLOT, status=status, **kw)
    a = lookup.answer(conn, SLOT)
    assert (a["result"], a["entry"]["id"]) == ("candidate", "e1")


def test_p3_an_ambiguous_template_is_never_a_lead_on_its_own(conn):
    add(conn, "e1", SLOT, cause="The day is cut in UTC.")
    add(conn, "e2", SLOT, cause="The doctor's zone was not used.")
    rows = {r["id"]: r["ambiguous"] for r in conn.execute("SELECT id, ambiguous FROM entries")}
    assert rows == {"e1": 1, "e2": 1}
    a = lookup.answer(conn, SLOT)
    assert a["result"] == "candidate" and a["margin"] == 0.0


def test_p3_a_retired_entry_is_never_returned(conn):
    add(conn, "e1", SLOT, status="retired")
    assert lookup.answer(conn, SLOT)["result"] == "not_recorded"


# ---- tier b: full text, and the answer from coverage and margin ----

LONG = "E   clinic_lite.errors.ConflictError: invoice is not open for payment because it was already voided by staff"


def test_p3_the_same_error_in_other_words_found_by_text_is_a_lead_when_it_covers_and_stands_clear(conn):
    add(conn, "e1", LONG)
    add(conn, "e2", "E   KeyError: 'phone'", cause="A column is read by position.")
    a = lookup.answer(conn, "E   clinic_lite.errors.ConflictError: invoice is not open for payment because it was voided")
    assert a["result"] == "lead" and a["entry"]["id"] == "e1" and not a["exact"]
    assert a["coverage"] >= 0.5 and a["margin"] >= 0.2


def test_p3_a_text_match_that_does_not_stand_clear_of_the_runner_up_is_a_candidate(conn):
    add(conn, "e1", LONG)
    add(conn, "e2", "E   clinic_lite.errors.ConflictError: invoice is not open for payment because it was already paid in full")
    a = lookup.answer(conn, "E   clinic_lite.errors.ConflictError: invoice is not open for payment because of the clock")
    assert a["result"] == "candidate" and a["margin"] < 0.2


def test_p3_a_text_match_on_too_few_words_is_not_taken_for_a_lead(conn):
    add(conn, "e1", "E   AssertionError: assert 1 == 2", cause="A comparison used assert.")
    a = lookup.answer(conn, "E   assert 3 == 4")
    assert a["result"] != "lead"


def test_p3_nothing_that_fits_is_not_recorded(conn):
    assert lookup.answer(conn, SLOT)["result"] == "not_recorded"  # empty store
    add(conn, "e1", LONG)
    a = lookup.answer(conn, "E   ZeroDivisionError: integer division or modulo by zero")
    assert (a["result"], a["entry"], a["coverage"]) == ("not_recorded", None, None)


def test_p3_the_marks_are_the_starting_values_until_a_thresholds_file_says_otherwise(tmp_path, monkeypatch):
    monkeypatch.delenv("MEM_THRESHOLDS", raising=False)
    assert lookup.load_marks(tmp_path / "none.json") == {"theta_lead": 0.5, "theta_cand": 0.3, "mu": 0.2}
    f = tmp_path / "t.json"
    f.write_text(json.dumps({"theta_lead": 0.8, "mu": 0.1}))
    assert lookup.load_marks(f) == {"theta_lead": 0.8, "theta_cand": 0.3, "mu": 0.1}
    assert not (Path(lookup.__file__).resolve().parent.parent / "thresholds.json").exists(), "only step 6 makes it"


def test_p3_the_answer_does_not_depend_on_the_raw_bm25_score(conn):
    add(conn, "e1", LONG)
    q = "E   clinic_lite.errors.ConflictError: invoice is not open for payment because it was voided"
    before = lookup.answer(conn, q)
    for i in range(30):  # other entries change every BM25 score, not the signals
        add(conn, "x%d" % i, "E   OSError: disk %d is full, writing the file %d failed" % (i, i), cause="Unrelated %d." % i)
    after = lookup.answer(conn, q)
    assert (after["result"], after["entry"]["id"]) == (before["result"], before["entry"]["id"]) == ("lead", "e1")


# ---- P3 on the bank: absent families and twins ----

@pytest.fixture(scope="module")
def bank(tmp_path_factory):
    conn, ids = bankhelp.bank_store(tmp_path_factory.mktemp("bank") / "m.db")
    yield conn, ids, bankhelp.manifests()
    conn.close()


def queries(man, kind):
    for fam, m in sorted(man.items()):
        if m["kind"] == kind:
            for s in m["siblings"]:
                sym = bankhelp.symptom(s)
                for form in ("traceback", "ci_log", "user_report"):
                    yield fam, form, sym[form]


def test_p3_absent_families_asked_in_plain_words_are_not_recorded(bank):
    """No entry exists for these 10 families. Asked as a user would say it (30 queries) the lookup says so.
    The two error forms can still meet a stored entry through a shared template or similar words; with the
    starting marks that is left to the verify gate (P4's tests), and the marks are tuned in step 6, on the
    calibration families only, never on these."""
    conn, ids, man = bank
    n = 0
    for fam, form, text in queries(man, "absent"):
        if form == "user_report":
            a = lookup.answer(conn, text)
            n += 1
            assert a["result"] == "not_recorded", (fam, a["entry"]["id"], a["coverage"])
    assert n == 30


def test_p3_a_family_asked_about_itself_is_found_by_its_template(bank):
    """The stored teach siblings come back as exact-template leads for their own error."""
    conn, ids, man = bank
    for fam, entry_id in ids.items():
        teach = bankhelp.teach_sibling(man[fam])
        a = lookup.answer(conn, bankhelp.symptom(teach)["traceback"])
        assert a["exact"] and a["coverage"] == 1.0 and entry_id in a["found"], fam


# ---- the store is only read, and the lookup is logged per run ----

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def test_p3_a_lookup_opens_the_store_read_only_and_leaves_it_byte_for_byte(tmp_path):
    c = store.init(tmp_path / "m.db")
    add(c, "e1", SLOT)
    c.close()
    before = sha(tmp_path / "m.db")
    assert lookup.lookup_store(tmp_path / "m.db", SLOT)["result"] == "lead"
    assert sha(tmp_path / "m.db") == before
    ro = store.connect(tmp_path / "m.db", readonly=True)
    with pytest.raises(sqlite3.OperationalError, match="readonly"):
        ro.execute("DELETE FROM entries")


def test_p3_every_lookup_is_logged_to_its_runs_own_file(tmp_path):
    c = store.init(tmp_path / "m.db")
    add(c, "e1", SLOT)
    c.close()
    log = tmp_path / "lookups-r1.db"
    for text, trig in [(SLOT, "plan"), ("E   ZeroDivisionError: x", "retry")]:
        ans = lookup.lookup_store(tmp_path / "m.db", text)
        lookup.log(log, run="r1", arm="SM", stage="work", trigger=trig, raw_error=text, ans=ans, chars=42)
    rows = [dict(r) for r in _rows(log)]
    assert [(r["trigger_point"], r["result"], r["entry_id"], r["arm"], r["run"]) for r in rows] == [
        ("plan", "lead", "e1", "SM", "r1"), ("retry", "not_recorded", None, "SM", "r1")]
    assert rows[0]["score"] == 1.0 and rows[0]["template"] == mask.mask(SLOT) and rows[0]["raw_error"] == SLOT
    assert rows[0]["chars_returned"] == 42 and rows[0]["tokens_returned"] is None, "tokens are NULL, never 0, when not counted"
    with pytest.raises(ValueError):
        lookup.log(log, run="r1", arm="SM", stage="work", trigger="whenever", raw_error="x", ans=ans, chars=1)


def _rows(path):
    c = sqlite3.connect(str(path))
    c.row_factory = sqlite3.Row
    return c.execute("SELECT * FROM lookups ORDER BY id").fetchall()


def run_mem(*args, stdin=None, env=None):
    return subprocess.run([sys.executable, str(MEM), *args], input=stdin, capture_output=True, text=True, env=env)


def test_p3_mem_lookup_on_the_command_line(tmp_path):
    db, log = tmp_path / "m.db", tmp_path / "lookups-r9.db"
    c = store.init(db)
    add(c, "e1", SLOT)
    c.close()
    r = run_mem("--db", str(db), "lookup", SLOT, "--trigger", "plan", "--log", str(log), "--run", "r9", "--arm", "SM")
    assert r.returncode == 0 and r.stdout.startswith("lead e1"), r
    r = run_mem("--db", str(db), "lookup", "-", "--trigger", "retry", "--log", str(log), "--run", "r9", stdin="KeyError: 'zz'")
    assert r.returncode == 0 and r.stdout.strip() == "not recorded"
    assert [x["result"] for x in _rows(log)] == ["lead", "not_recorded"]
    assert run_mem("--db", str(db), "lookup", SLOT).returncode == 2, "--trigger is required"
    assert "lookup" in run_mem("--help").stdout
