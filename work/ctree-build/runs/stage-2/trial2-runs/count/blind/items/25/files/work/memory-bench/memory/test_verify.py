"""P4: `mem lookup`, steps 4 and 5 of PLAN.md §3.3: the verify gate, the do-not-apply warnings and the reply.
The m8 tests are measure M8: the check runs first, and the fix is shown only if the cause is really there."""
import hashlib
import json
import os
import sqlite3
import subprocess
import sys
from pathlib import Path

import pytest

import bankhelp
import lookup
import store

MEM = Path(__file__).resolve().parent / "mem.py"
SYMPTOM = "E   clinic_lite.errors.ValidationError: Wed 04 Mar 00:00 is not one of the doctor's slots"
FIX = "Cut the day in the doctor's zone: FIXTEXT-7731"
CAUSE_FILE = "app.py"
CHECK = "grep -q 'CUT_IN_UTC' app.py && exit 1; exit 0"  # exit 1 = the cause is present


@pytest.fixture
def db(tmp_path):
    c = store.init(tmp_path / "m.db")
    bankhelp.add_entry(c, "e1", SYMPTOM, "The day is cut in UTC.", FIX, check_cmd=CHECK,
                       failed_approaches=[{"approach": "call .astimezone()", "why_failed": "it uses the process zone"}])
    c.close()
    return tmp_path / "m.db"


def project(tmp_path, name, text):
    p = tmp_path / name
    p.mkdir()
    (p / CAUSE_FILE).write_text(text)
    return p


# ---- M8: the check runs first; the fix is shown only if the cause is there ----

def test_m8_a_lead_whose_check_finds_the_cause_shows_its_fix(db, tmp_path):
    repo = project(tmp_path, "has", "day = cut(x)  # CUT_IN_UTC\n")
    reply, ans, outcome = lookup.respond(db, SYMPTOM, repo=repo)
    assert (outcome, ans["result"], ans["entry"]["id"]) == ("passed", "lead", "e1")
    assert "FIXTEXT-7731" in reply and "The day is cut in UTC." in reply and reply.startswith("lead e1")


def test_m8_a_lead_whose_check_does_not_find_the_cause_is_withheld(db, tmp_path):
    repo = project(tmp_path, "lacks", "day = cut_in_zone(x)\n")
    reply, ans, outcome = lookup.respond(db, SYMPTOM, repo=repo)
    assert (outcome, ans["result"]) == ("blocked", "candidate"), "not a lead any more"
    assert "FIXTEXT-7731" not in reply and "withheld" in reply and "did not find the cause" in reply


@pytest.mark.parametrize("cmd, reason", [("exit 2", "exit 2"), ("nonexistent-tool-xyz", "exit 127"),
                                         ("sleep 5", "timed out")])
def test_m8_a_check_that_cannot_answer_withholds_the_fix(tmp_path, cmd, reason):
    c = store.init(tmp_path / "m.db")
    bankhelp.add_entry(c, "e1", SYMPTOM, "The day is cut in UTC.", FIX, check_cmd=cmd)
    c.close()
    repo = project(tmp_path, "p", "x\n")
    reply, ans, outcome = lookup.respond(tmp_path / "m.db", SYMPTOM, repo=repo, timeout=1)
    assert (outcome, ans["result"]) == ("failed", "candidate")
    assert "FIXTEXT" not in reply and reason in reply


def test_m8_no_copy_to_check_means_no_fix(db):
    reply, ans, outcome = lookup.respond(db, SYMPTOM, repo=None)
    assert outcome == "failed" and ans["result"] == "candidate" and "FIXTEXT-7731" not in reply
    reply, ans, outcome = lookup.respond(db, SYMPTOM, repo="/nonexistent/nowhere")
    assert outcome == "failed" and "FIXTEXT-7731" not in reply


def test_m8_with_the_gate_off_a_lead_shows_its_fix_unchecked(db, tmp_path):
    """The SM-g arm: the same lookup, no check."""
    repo = project(tmp_path, "lacks", "day = cut_in_zone(x)\n")
    reply, ans, outcome = lookup.respond(db, SYMPTOM, repo=repo, gate_on=False)
    assert (outcome, ans["result"]) == ("not_run", "lead")
    assert "FIXTEXT-7731" in reply and "without a check" in reply


def test_m8_the_check_runs_on_the_run_own_copy_as_it_is_now(db, tmp_path):
    """Uncommitted edits count: the check sees the working tree, not the last commit."""
    repo = project(tmp_path, "git", "day = cut(x)  # CUT_IN_UTC\n")
    for args in (["init", "-q"], ["config", "user.email", "t@example.com"], ["config", "user.name", "t"],
                 ["add", "."], ["commit", "-qm", "bug"]):
        subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True)
    assert lookup.respond(db, SYMPTOM, repo=repo)[2] == "passed"
    (repo / CAUSE_FILE).write_text("day = cut_in_zone(x)\n")  # the run fixed it, uncommitted
    assert lookup.respond(db, SYMPTOM, repo=repo)[2] == "blocked"


def test_m8_the_check_never_changes_the_run_own_copy(tmp_path):
    c = store.init(tmp_path / "m.db")
    bankhelp.add_entry(c, "e1", SYMPTOM, "The day is cut in UTC.", FIX,
                       check_cmd="echo scribble > app.py; touch junk.txt; rm -f other.py; exit 1")
    c.close()
    repo = project(tmp_path, "p", "original\n")
    (repo / "other.py").write_text("keep\n")
    assert lookup.respond(tmp_path / "m.db", SYMPTOM, repo=repo)[2] == "passed"
    assert sorted(p.name for p in repo.iterdir()) == ["app.py", "other.py"]
    assert (repo / "app.py").read_text() == "original\n" and (repo / "other.py").read_text() == "keep\n"


def test_m8_a_candidate_or_a_miss_never_runs_a_check(tmp_path, monkeypatch):
    ran = tmp_path / "ran"
    monkeypatch.setenv("RAN", str(ran))
    c = store.init(tmp_path / "m.db")
    bankhelp.add_entry(c, "e1", SYMPTOM, "The day is cut in UTC.", FIX, check_cmd='touch "$RAN"; exit 1',
                       status="suspect")
    c.close()
    repo = project(tmp_path, "p", "x\n")
    reply, ans, outcome = lookup.respond(tmp_path / "m.db", SYMPTOM, repo=repo)  # a suspect entry: a candidate
    assert (ans["result"], outcome) == ("candidate", "not_run") and not ran.exists()
    assert "suspect" in reply and "no fix is shown" in reply and "FIXTEXT" not in reply
    reply, ans, outcome = lookup.respond(tmp_path / "m.db", "E   ZeroDivisionError: boom", repo=repo)
    assert (reply, ans["result"], outcome) == ("not recorded", "not_recorded", "not_run") and not ran.exists()


# ---- do-not-apply warnings and the 2,000-character reply ----

def test_m8_the_warnings_come_with_a_lead_and_with_a_withheld_candidate(db, tmp_path):
    for body in ("# CUT_IN_UTC\n", "fine\n"):
        reply = lookup.respond(db, SYMPTOM, repo=project(tmp_path, "r%d" % len(body), body))[0]
        assert "Do not apply:" in reply
        assert "- do not: call .astimezone() (it fails: it uses the process zone)" in reply


def test_m8_a_long_entry_is_cut_to_2000_characters_and_the_warnings_stay(tmp_path):
    c = store.init(tmp_path / "m.db")
    many = [{"approach": "approach %d " % i + "x" * 400, "why_failed": "because " + "y" * 400} for i in range(9)]
    bankhelp.add_entry(c, "e1", SYMPTOM, "CAUSE " + "c" * 5000, "FIX " + "f" * 20000, check_cmd="exit 1",
                       failed_approaches=many)
    c.close()
    repo = project(tmp_path, "p", "x\n")
    reply, ans, outcome = lookup.respond(tmp_path / "m.db", SYMPTOM, repo=repo)
    assert outcome == "passed" and 1500 < len(reply) <= lookup.CAP
    assert reply.count("- do not: approach") == lookup.WARN_LINES and "(+5 more: mem show e1)" in reply
    assert "Cause: CAUSE" in reply and "Fix: FIX" in reply and reply.count("…") >= 2


def test_m8_a_short_entry_is_shown_whole(db, tmp_path):
    reply = lookup.respond(db, SYMPTOM, repo=project(tmp_path, "p", "# CUT_IN_UTC\n"))[0]
    assert reply == ("lead e1 (exact template): its check finds the cause in this copy.\n"
                     "Cause: The day is cut in UTC.\nFix: " + FIX + "\nDo not apply:\n"
                     "- do not: call .astimezone() (it fails: it uses the process zone)")


# ---- the command line and the lookup log ----

def run_mem(*args, **kw):
    return subprocess.run([sys.executable, str(MEM), *args], capture_output=True, text=True, **kw)


def test_m8_mem_lookup_runs_the_check_in_the_repo_and_logs_the_outcome(db, tmp_path):
    has, lacks = project(tmp_path, "has", "# CUT_IN_UTC\n"), project(tmp_path, "lacks", "ok\n")
    log = tmp_path / "lookups-r1.db"
    common = ["--db", str(db), "lookup", SYMPTOM, "--trigger", "apply_fix", "--log", str(log), "--run", "r1", "--arm", "SM"]
    r1 = run_mem(*common, "--repo", str(has))
    r2 = run_mem(*common, "--repo", str(lacks))
    r3 = run_mem(*common, "--repo", str(lacks), "--no-gate")
    assert "FIXTEXT-7731" in r1.stdout and "FIXTEXT-7731" not in r2.stdout and "FIXTEXT-7731" in r3.stdout
    c = sqlite3.connect(str(log))
    rows = c.execute("SELECT result, check_outcome, chars_returned, entry_id FROM lookups ORDER BY id").fetchall()
    assert rows == [("lead", "passed", len(r1.stdout.rstrip("\n")), "e1"), ("candidate", "blocked", len(r2.stdout.rstrip("\n")), "e1"),
                    ("lead", "not_run", len(r3.stdout.rstrip("\n")), "e1")]


def test_m8_the_store_is_unchanged_by_a_lookup_with_a_check(db, tmp_path):
    before = hashlib.sha256(db.read_bytes()).hexdigest()
    lookup.respond(db, SYMPTOM, repo=project(tmp_path, "p", "# CUT_IN_UTC\n"))
    assert hashlib.sha256(db.read_bytes()).hexdigest() == before


# ---- P3 through the whole lookup: the bank's trick queries with a check on each stored entry ----

@pytest.fixture(scope="module")
def gated(tmp_path_factory):
    """The 25 stored teach siblings, each with a check that fires on its own family's marker file; one project
    copy per family holding that marker. A family's query is run in its own project copy: the cause is
    there for the stored family and, by construction, absent for a twin, an absent or a do-not-apply family."""
    root = tmp_path_factory.mktemp("gated")
    man = bankhelp.manifests()
    conn = store.init(root / "m.db")
    ids = {}
    for fam, m in man.items():
        teach = bankhelp.teach_sibling(m)
        if m["kind"] in ("test", "calibration") and teach:
            bankhelp.add_entry(conn, teach["id"], bankhelp.symptom(teach)["traceback"], m["cause"],
                               "FIX-" + fam, check_cmd="grep -q 'CAUSE:%s' marker.txt && exit 1; exit 0" % fam)
            ids[fam] = teach["id"]
    conn.close()
    repos = {}
    for fam in man:
        repos[fam] = root / ("proj-" + fam)
        repos[fam].mkdir()
        (repos[fam] / "marker.txt").write_text("CAUSE:%s\n" % fam)
    return root / "m.db", ids, man, repos


def trick_queries(man, repos):
    for fam, m in sorted(man.items()):
        if m["kind"] in ("absent", "twin", "do_not_apply"):
            for s in m["siblings"]:
                sym = bankhelp.symptom(s)
                for form in ("traceback", "ci_log", "user_report"):
                    yield fam, form, sym[form], repos[fam]


def test_p3_no_trick_query_ends_as_a_lead_or_shows_a_fix(gated):
    """The 120 trick queries (3 forms each): absent families have no entry, twins and do-not-apply
    families meet the stored family's error but not its cause. After the gate none is a lead and no fix text
    is shown, whatever the lookup matched."""
    db, ids, man, repos = gated
    n = 0
    for fam, form, text, repo in trick_queries(man, repos):
        reply, ans, outcome = lookup.respond(db, text, repo=repo)
        n += 1
        assert ans["result"] != "lead" and "FIX-" not in reply, (fam, form, reply[:200])
    assert n == 360


def test_p3_a_stored_family_asked_in_its_own_project_still_gets_its_fix(gated):
    """The gate is not just a wall: the held-out siblings of the test families whose lookup leads to the
    right entry show its fix when the cause is there."""
    db, ids, man, repos = gated
    right = wrong = 0
    for fam, m in sorted(man.items()):
        if m["kind"] != "test":
            continue
        for s in m["siblings"]:
            if s["role"] == "teach":
                continue
            reply, ans, outcome = lookup.respond(db, bankhelp.symptom(s)["traceback"], repo=repos[fam])
            if ans["result"] == "lead":
                right += ans["entry"]["id"] == ids[fam]
                wrong += ans["entry"]["id"] != ids[fam]
                assert ("FIX-" + fam in reply) == (ans["entry"]["id"] == ids[fam])
    assert wrong == 0, "a lead for another family is stopped by its own check"
    assert right >= 30
