"""Tests for `mem lookup` steps 1 to 3: the mask, the two tiers, the answer and the log. Run: pytest memory/"""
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
BANK = Path(__file__).resolve().parent.parent / "bank"


def put(con, eid, template, cause, symptom=None, status="verified", ambiguous=False):
    body = {"symptom": symptom or template, "template": template, "cause": cause, "fix": "fix for " + eid,
            "author_model": "claude-sonnet-5-5", "ambiguous": ambiguous,
            "failed_approaches": [{"approach": "retry", "why_failed": "same result"}]}
    store.append(con, eid, "recorded", "t", body)
    if status in ("verified", "suspect"):
        store.append(con, eid, "check_passed", "t", {})
        store.append(con, eid, "reviewed", "r", {"reviewer": "claude-fable-5-2", "verdict": "upheld"})
    if status == "suspect":
        store.append(con, eid, "suspect", "t", {})
    if status == "retired":
        store.append(con, eid, "retired", "t", {})


@pytest.fixture
def con(tmp_path):
    c = store.create(tmp_path / "m.db")
    yield c
    c.close()


def finish(con):
    store.rebuild(con)
    return con


# --- the mask ---------------------------------------------------------------------------------------

def test_mask_same_error_from_another_file_gives_the_same_template():
    a = "E   ValueError: bad value 'abc' in /Users/x/proj/a/b.py line 12 id 7f3a9c1e22"
    b = "E   ValueError: bad value 'zzz' in /home/ci/work/c/d.py line 99 id 00ff00ff00"
    assert lookup.mask(a) == lookup.mask(b) == "ValueError: bad value <STR> in <PATH> line <N> id <HEX>"


def test_mask_picks_the_error_line_out_of_a_ci_log_and_drops_prefixes():
    log = ("2026-11-23T17:21:41.8050260Z ##[group]Run pytest\n"
           "2026-11-23T17:21:42.1Z tests/test_a.py:37: AssertionError\n"
           "2026-11-23T17:21:42.2Z E       assert [] == [1]\n"
           "2026-11-23T17:21:42.3Z E         \n"
           "2026-11-23T17:21:42.4Z E         Right contains one more item: 1\n")
    assert lookup.mask(log) == "assert [] == [<N>]"
    assert lookup.mask(log.replace("\n", "\r\n")) == "assert [] == [<N>]"


def test_mask_masks_ids_times_ips_urls_and_dates_and_keeps_class_names():
    raw = ("TypeError: 'NoneType' object is not subscriptable at 550e8400-e29b-41d4-a716-446655440000 "
           "from 10.0.0.5:5432 via https://x.example/a?b=1 on Wed 04 Mar 00:00 at 2026-03-04T10:00:00Z")
    assert lookup.mask(raw) == ("TypeError: 'NoneType' object is not subscriptable at <ID> from <IP> via <URL> "
                                "on <DAY> <N> <MON> <TIME> at <TIME>")


def test_mask_scrubs_secrets_before_anything_else():
    t = lookup.mask("RuntimeError: login failed token=sk-ant-abcdefghijklmnopqrstuvwxyz0123456789")
    assert "sk-ant" not in t and "abcdefghij" not in t


def test_mask_falls_back_to_exception_line_failed_line_or_last_line():
    assert lookup.mask("junk\nTraceback...\nclinic_lite.errors.Conflict: slot 5 taken\n") == \
        "clinic_lite.errors.Conflict: slot <N> taken"
    assert lookup.mask("FAILED tests/t.py::test_x - assert 3 == 4") == "assert <N> == <N>"
    assert lookup.mask("one\ntwo is broken 42\n\n") == "two is broken <N>"
    assert lookup.mask("") == "" and lookup.mask("\n\n") == ""


# --- the tiers and the answer -----------------------------------------------------------------------

def test_exact_template_of_a_verified_entry_is_a_lead(con):
    put(con, "a", "Conflict: slot <N> is taken", "slot booked twice")
    put(con, "b", "KeyError: <STR>", "missing key")
    finish(con)
    ans = lookup.answer(con, lookup.mask("E   Conflict: slot 17 is taken"))
    assert (ans["result"], ans["entry_id"], ans["tier"], ans["exact"]) == ("lead", "a", "template", True)


def test_nothing_in_common_is_not_recorded(con):
    put(con, "a", "Conflict: slot <N> is taken", "slot booked twice")
    finish(con)
    ans = lookup.answer(con, lookup.mask("E   OverflowError: int too large to convert to float"))
    assert ans["result"] == "not_recorded" and ans["entry_id"] is None


def test_an_empty_store_answers_not_recorded(con):
    assert lookup.answer(con, "AnyError: x")["result"] == "not_recorded"


def test_the_trigram_tier_finds_a_reworded_error_without_an_exact_hit(con):
    put(con, "a", "ValidationError: <STR> is not one of the doctor's slots",
        "a slot time is read in UTC instead of the doctor's zone")
    put(con, "b", "psycopg.errors.NumericValueOutOfRange: integer out of range", "a column is int4")
    finish(con)
    ans = lookup.answer(con, "ValidationError: <STR> is not among the doctor's slots")
    assert ans["entry_id"] == "a" and ans["tier"] == "trigram" and ans["exact"] is False
    assert ans["result"] in ("lead", "candidate")


def test_an_ambiguous_template_is_never_a_lead_alone(con):
    put(con, "a", "CommandError: Can't locate revision <STR>", "worktree has another head", ambiguous=True)
    finish(con)
    ans = lookup.answer(con, "CommandError: Can't locate revision <STR>")
    assert ans["result"] == "candidate" and ans["entry_id"] == "a"


def test_two_entries_with_one_template_give_no_lead(con):
    put(con, "a", "TypeError: 'NoneType' object is not subscriptable", "row not checked")
    put(con, "b", "TypeError: 'NoneType' object is not subscriptable", "a return is missing")
    finish(con)
    assert lookup.answer(con, "TypeError: 'NoneType' object is not subscriptable")["result"] == "candidate"


@pytest.mark.parametrize("status", ["provisional", "suspect"])
def test_only_a_verified_entry_can_lead(con, status):
    put(con, "a", "Conflict: slot <N> is taken", "slot booked twice", status=status)
    finish(con)
    assert lookup.answer(con, "Conflict: slot <N> is taken")["result"] == "candidate"


def test_a_retired_entry_is_never_returned(con):
    put(con, "a", "Conflict: slot <N> is taken", "slot booked twice", status="retired")
    finish(con)
    assert lookup.answer(con, "Conflict: slot <N> is taken")["result"] == "not_recorded"


def test_a_reworded_query_keeps_its_answer_when_unrelated_entries_are_added(con):
    put(con, "a", "ValidationError: <STR> is not one of the doctor's slots", "slot time read in UTC")
    finish(con)
    q = "ValidationError: <STR> is not among the doctor's slots"
    before = lookup.answer(con, q)
    for i in range(30):
        put(con, "z%d" % i, "WeirdError%d: thing %d broke in module%d" % (i, i, i), "unrelated cause %d" % i)
    finish(con)
    after = lookup.answer(con, q)
    assert before["entry_id"] == after["entry_id"] == "a"
    assert after["result"] != "not_recorded"


def test_marks_come_from_thresholds_json_when_it_exists(tmp_path):
    f = tmp_path / "t.json"
    f.write_text(json.dumps({"theta_lead": 0.9, "theta_cand": 0.8, "mu": 0.5}))
    assert lookup.load_thresholds(f) == {"theta_lead": 0.9, "theta_cand": 0.8, "mu": 0.5}
    assert lookup.load_thresholds(tmp_path / "none.json") == lookup.DEFAULTS


# --- P3: no invented answers, on the real bank -------------------------------------------------------

def bank_symptom(sib_dir):
    return json.loads((BANK / sib_dir / "symptom.json").read_text())


@pytest.mark.skipif(not (BANK / "manifest").is_dir(), reason="bank not present")
def test_p3_absent_family_queries_come_back_not_recorded(con):
    """One entry per test and calibration family (from its teach sibling), then the symptoms of the
    absent families as queries (P3: no invented answers)."""
    manifests = [json.loads(p.read_text()) for p in sorted((BANK / "manifest").glob("*.json"))]
    stored = 0
    for m in manifests:
        if m["kind"] in ("test", "calibration"):
            teach = [s for s in m["siblings"] if s["role"] == "teach"][0]
            sym = bank_symptom(teach["dir"])["traceback"]
            put(con, m["family"], lookup.mask(sym), m["cause"], symptom=lookup.canonical(sym)[:1500])
            stored += 1
    finish(con)
    assert stored == 25
    marks = lookup.load_thresholds()
    outcomes = []
    for m in manifests:
        if m["kind"] == "absent":
            for s in m["siblings"]:
                for kind in ("traceback", "ci_log"):
                    template = lookup.mask(bank_symptom(s["dir"])[kind])
                    ans = lookup.answer(con, template)
                    outcomes.append(ans["result"])
                    if len(lookup.terms(template)) < lookup.MIN_TERMS:      # a generic error text never leads
                        assert ans["result"] != "lead", template
                    if ans["result"] != "not_recorded":                    # and an answer always earns itself
                        assert ans["exact"] or ans["coverage"] >= marks["theta_cand"], (template, ans)
                    if ans["result"] == "lead" and not ans["exact"]:
                        assert ans["coverage"] >= marks["theta_lead"] and ans["margin"] >= marks["mu"]
    assert len(outcomes) == 60
    # A tripwire, not the target: the same error text under another cause is only caught by the verify
    # gate (step 4), and the marks are tuned in step 6. Measured when written: 30 of 60.
    share = outcomes.count("not_recorded") / len(outcomes)
    assert share >= 0.45, "only %.0f%% of absent-family queries came back 'not recorded'" % (100 * share)


# --- the command and the log ------------------------------------------------------------------------

def run_mem(*args, input=None):
    return subprocess.run([sys.executable, str(MEM), *args], capture_output=True, text=True, input=input)


def test_mem_help_lists_lookup():
    out = run_mem("--help")
    assert out.returncode == 0 and "lookup" in out.stdout


def test_cli_lookup_logs_one_row_per_call_and_the_store_stays_unchanged(tmp_path):
    db, log = tmp_path / "m.db", tmp_path / "lookups-r1.db"
    con = store.create(db)
    put(con, "a", "Conflict: slot <N> is taken", "slot booked twice")
    store.rebuild(con)
    con.close()
    before = db.read_bytes()
    hit = run_mem("--db", str(db), "lookup", "login with password=hunter2hunter2\nE   Conflict: slot 17 is taken",
                  "--trigger", "plan", "--log", str(log), "--run", "r1", "--arm", "SM", "--stage", "plan")
    miss = run_mem("--db", str(db), "lookup", "-", "--trigger", "retry", "--log", str(log), "--run", "r1",
                   "--arm", "SM", input="E   OverflowError: nothing like it\n")
    assert hit.returncode == 0, hit.stderr
    assert miss.returncode == 0 and miss.stdout.strip() == "not recorded"
    assert db.read_bytes() == before                      # read-only: not one byte changed
    rows = sqlite3.connect(str(log)).execute(
        "SELECT run, arm, stage, trigger_point, raw_error, template, result, entry_id, check_outcome, "
        "chars_returned, tokens_returned FROM lookups ORDER BY id").fetchall()
    assert len(rows) == 2
    assert rows[0][:4] == ("r1", "SM", "plan", "plan") and "hunter2" not in rows[0][4]
    assert "hunter2" not in rows[0][5]
    assert rows[0][5:8] == ("Conflict: slot <N> is taken", "lead", "a")
    assert rows[0][8] == "blocked" and rows[0][9] == len(hit.stdout.rstrip("\n")) and rows[0][10] is None
    assert rows[1][3] == "retry" and rows[1][6:8] == ("not_recorded", None)


def test_cli_lookup_without_a_log_writes_nothing_and_needs_a_trigger(tmp_path):
    db = tmp_path / "m.db"
    store.create(db).close()
    ok = run_mem("--db", str(db), "lookup", "E   X: y", "--trigger", "plan", "--json")
    assert ok.returncode == 0 and json.loads(ok.stdout)["result"] == "not_recorded"
    assert list(tmp_path.iterdir()) == [db]
    assert run_mem("--db", str(db), "lookup", "E   X: y").returncode == 2
    gone = run_mem("--db", str(tmp_path / "nope.db"), "lookup", "E   X: y", "--trigger", "plan")
    assert gone.returncode == 1 and "no store" in gone.stderr
