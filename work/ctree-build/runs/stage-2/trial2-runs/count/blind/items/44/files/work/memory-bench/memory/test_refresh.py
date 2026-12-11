"""P5: `mem refresh` and `mem check` (PLAN.md §3.5). Measures P4 and M10 are the same test: a change under an
entry's footprint makes it suspect, and it is never a lead until its check has run again."""
import json
import subprocess
import sys
from pathlib import Path

import pytest

import gate
import lookup
import store
import upkeep

MEM = Path(__file__).resolve().parent / "mem.py"
SYMPTOM = "E   clinic_lite.errors.ValidationError: Wed 04 Mar 00:00 is not one of the doctor's slots"
CHECK = "grep -q 'CUT_IN_UTC' lib.py && exit 1; exit 0"  # exit 1 = the cause is present


def git(repo, *args):
    p = subprocess.run(["git", "-C", str(repo), "-c", "user.name=t", "-c", "user.email=t@t", *args],
                       capture_output=True, text=True, check=True)
    return p.stdout.strip()


def commit(repo, message, **files):
    for name, text in files.items():
        (repo / name).write_text(text)
    git(repo, "add", "-A")
    git(repo, "commit", "-q", "-m", message)
    return git(repo, "rev-parse", "HEAD")


@pytest.fixture
def world(tmp_path):
    """A repo at the bad commit (the cause in lib.py, the footprint on app.py) and a store holding one verified entry."""
    repo = tmp_path / "proj"
    repo.mkdir()
    git(repo, "init", "-q")
    good = commit(repo, "good", **{"app.py": "def cut(x):\n    return x\n", "lib.py": "A = 1\n"})
    bad = commit(repo, "bad", **{"lib.py": "A = 1  # CUT_IN_UTC\n"})
    db = tmp_path / "m.db"
    conn = store.init(db)
    res = gate.add(conn, dict(id="e1", symptom=SYMPTOM, cause="The day is cut in UTC.", fix="FIXTEXT-7731",
                              author_model="haiku-5-5", check_cmd=CHECK, control_bad=bad, control_good=good,
                              footprint=[{"path": "app.py"}], review={"reviewer": "opus-5-5", "verdict": "upheld"}),
                   repo=repo)
    assert res["ok"] and res["status"] == "verified", res
    return dict(repo=repo, db=db, conn=conn, good=good, bad=bad, tmp=tmp_path)


def status(db, entry_id="e1"):
    c = store.connect(db, readonly=True)
    try:
        return c.execute("SELECT status FROM entries WHERE id = ?", (entry_id,)).fetchone()[0]
    finally:
        c.close()


def n_events(db):
    c = store.connect(db, readonly=True)
    try:
        return c.execute("SELECT COUNT(*) FROM events").fetchone()[0]
    finally:
        c.close()


def mem(db, *args, input=None):
    return subprocess.run([sys.executable, str(MEM), "--db", str(db), *args], capture_output=True, text=True, input=input)


def test_help_lists_refresh_and_check():
    out = mem("x.db", "--help").stdout
    assert "refresh" in out and "check" in out


# ---- P4 / M10: suspect on change, and never a lead until the check has run again ----

def test_p4_an_untouched_footprint_is_a_lead_and_nothing_is_suspect(world):
    reply, ans, outcome = lookup.respond(world["db"], SYMPTOM, repo=world["repo"])
    assert (ans["result"], outcome) == ("lead", "passed") and "FIXTEXT-7731" in reply
    assert upkeep.refresh(world["conn"], world["repo"], save=True)["changed"] == []
    assert status(world["db"]) == "verified"


def test_p4_a_committed_change_under_the_footprint_is_suspect_in_the_run_and_never_a_lead(world):
    commit(world["repo"], "touch app", **{"app.py": "def cut(x):\n    return x + 1\n"})
    before = n_events(world["db"])
    for gate_on in (True, False):  # the SM-g arm shows a lead without its check; a suspect one is still no lead
        reply, ans, outcome = lookup.respond(world["db"], SYMPTOM, repo=world["repo"], gate_on=gate_on)
        assert ans["result"] == "candidate" and "FIXTEXT-7731" not in reply
        assert "suspect: its code changed (app.py)" in reply
    assert status(world["db"]) == "verified" and n_events(world["db"]) == before, "worked out in the run, never saved"


def test_p4_an_uncommitted_edit_counts_too(world):
    (world["repo"] / "app.py").write_text("def cut(x):\n    return x * 2\n")
    _, ans, _ = lookup.respond(world["db"], SYMPTOM, repo=world["repo"])
    assert ans["result"] == "candidate"


def test_m10_refresh_saves_suspect_then_check_makes_it_verified_and_a_lead_again(world):
    commit(world["repo"], "touch app", **{"app.py": "def cut(x):\n    return x + 1\n"})
    res = upkeep.refresh(world["conn"], world["repo"], save=True)
    assert res["changed"] == [{"id": "e1", "status": "verified", "files": ["app.py"], "saved": True}]
    assert status(world["db"]) == "suspect"
    # the stored status alone keeps it from leading, even against a copy where the file is back as it was
    git(world["repo"], "checkout", "-q", world["bad"], "--", "app.py")
    _, ans, _ = lookup.respond(world["db"], SYMPTOM, repo=world["repo"])
    assert ans["result"] == "candidate" and ans["entry"]["status"] == "suspect"
    # a second refresh adds nothing
    n = n_events(world["db"])
    assert upkeep.refresh(world["conn"], world["repo"], save=True)["changed"] == []
    assert n_events(world["db"]) == n
    # its check passes again: verified, footprint re-baselined, a lead
    commit(world["repo"], "touch app again", **{"app.py": "def cut(x):\n    return x + 2\n"})
    r = upkeep.check(world["conn"], "e1", world["repo"])
    assert r["ok"] and r["was"] == "suspect" and r["now"] == "verified", r
    reply, ans, outcome = lookup.respond(world["db"], SYMPTOM, repo=world["repo"])
    assert (ans["result"], outcome) == ("lead", "passed") and "FIXTEXT-7731" in reply
    assert upkeep.refresh(world["conn"], world["repo"], save=True)["changed"] == []


def test_m10_every_entry_whose_footprint_changed_is_suspect_and_the_others_are_not(tmp_path):
    repo = tmp_path / "p"
    repo.mkdir()
    git(repo, "init", "-q")
    files = {"f%d.py" % i: "x = %d\n" % i for i in range(10)}
    commit(repo, "v0", **files)
    conn = store.init(tmp_path / "m.db")
    import bankhelp
    import hashlib
    for i in range(10):
        bankhelp.add_entry(conn, "e%d" % i, "E   Failed: boom %d" % i, "cause %d" % i, "fix %d" % i)
        h = hashlib.sha256(files["f%d.py" % i].encode()).hexdigest()
        store.append_event(conn, "e%d" % i, "check_passed", {"footprint": [{"path": "f%d.py" % i, "sha256": h}]}, "t")
        store.refresh_entry(conn, "e%d" % i)
    commit(repo, "change five", **{"f%d.py" % i: "x = changed\n" for i in range(0, 10, 2)})
    res = upkeep.refresh(conn, repo, save=True)
    assert [c["id"] for c in res["changed"]] == ["e0", "e2", "e4", "e6", "e8"] and res["checked"] == 10
    got = {r["id"]: r["status"] for r in conn.execute("SELECT id, status FROM entries")}
    assert got == {"e%d" % i: ("suspect" if i % 2 == 0 else "verified") for i in range(10)}


def test_m10_a_missing_or_escaping_footprint_path_counts_as_changed(world):
    assert upkeep.footprint_changes([{"path": "gone.py", "sha256": "0" * 64}], world["repo"]) == ["gone.py"]
    assert upkeep.footprint_changes([{"path": "../proj.db", "sha256": "0" * 64}], world["repo"]) == ["../proj.db"]


def test_refresh_dry_run_reports_and_saves_nothing(world):
    commit(world["repo"], "touch app", **{"app.py": "changed\n"})
    n = n_events(world["db"])
    p = mem(world["db"], "refresh", "--repo", str(world["repo"]), "--dry-run")
    assert p.returncode == 0 and json.loads(p.stdout)["changed"][0]["saved"] is False
    assert n_events(world["db"]) == n and status(world["db"]) == "verified"
    p = mem(world["db"], "refresh", "--repo", str(world["repo"]))
    assert json.loads(p.stdout)["changed"][0]["saved"] is True and status(world["db"]) == "suspect"


def test_refresh_leaves_unverified_entries_alone(tmp_path):
    repo = tmp_path / "p"
    repo.mkdir()
    git(repo, "init", "-q")
    commit(repo, "v0", **{"a.py": "1\n"})
    conn = store.init(tmp_path / "m.db")
    import bankhelp
    bankhelp.add_entry(conn, "s1", "E   Failed: seed", "c", "f", seed=True)
    store.append_event(conn, "s1", "check_passed", {"footprint": [{"path": "a.py", "sha256": "0" * 64}]}, "t")
    store.refresh_entry(conn, "s1")
    res = upkeep.refresh(conn, repo, save=True)
    assert res["changed"] == [{"id": "s1", "status": "provisional", "files": ["a.py"], "saved": False}]


# ---- mem check ----

def test_check_refuses_a_check_that_no_longer_flips_and_leaves_the_entry_suspect(world):
    commit(world["repo"], "touch app", **{"app.py": "changed\n"})
    upkeep.refresh(world["conn"], world["repo"], save=True)
    world["conn"].execute("UPDATE entries SET check_cmd = 'exit 0' WHERE id = 'e1'")  # never fires
    p = mem(world["db"], "check", "e1", "--repo", str(world["repo"]))
    assert p.returncode == 1 and "no longer flips" in json.loads(p.stdout)["reason"]


def test_check_refuses_a_check_that_cannot_answer_and_a_seed_and_an_unknown_id(world):
    commit(world["repo"], "touch app", **{"app.py": "changed\n"})
    upkeep.refresh(world["conn"], world["repo"], save=True)
    world["conn"].execute("UPDATE entries SET control_bad = NULL, control_good = NULL, check_cmd = 'exit 2' WHERE id = 'e1'")
    r = upkeep.check(world["conn"], "e1", world["repo"])
    assert not r["ok"] and "no answer" in r["reason"]
    assert not upkeep.check(world["conn"], "nope", world["repo"])["ok"]
    import bankhelp
    bankhelp.add_entry(world["conn"], "s1", "E   Failed: seed", "c", "f", seed=True)
    assert "no check" in upkeep.check(world["conn"], "s1", world["repo"])["reason"]
    assert status(world["db"]) == "suspect"


def test_check_dry_run_records_nothing(world):
    commit(world["repo"], "touch app", **{"app.py": "changed\n"})
    upkeep.refresh(world["conn"], world["repo"], save=True)
    n = n_events(world["db"])
    p = mem(world["db"], "check", "e1", "--repo", str(world["repo"]), "--dry-run")
    assert p.returncode == 0 and json.loads(p.stdout)["ok"] and n_events(world["db"]) == n
    assert status(world["db"]) == "suspect"


def test_rebuild_after_check_gives_the_same_entry(world):
    commit(world["repo"], "touch app", **{"app.py": "changed\n"})
    upkeep.refresh(world["conn"], world["repo"], save=True)
    assert upkeep.check(world["conn"], "e1", world["repo"])["now"] == "verified"
    before = dict(world["conn"].execute("SELECT * FROM entries WHERE id = 'e1'").fetchone())
    store.rebuild(world["conn"])
    assert dict(world["conn"].execute("SELECT * FROM entries WHERE id = 'e1'").fetchone()) == before
    import hashlib
    assert json.loads(before["footprint"])[0]["sha256"] == hashlib.sha256((world["repo"] / "app.py").read_bytes()).hexdigest()
