"""Tests for `mem refresh` and `mem check` (step 4c, place P5; measures P4 and M10, which are one test).

An entry's footprint is [{path, sha256}] of the files it protects. When one of them changes, the entry is
suspect and is never a lead until its check has run again. The tests build small trees and git repos in
tmp_path; the bank test uses the real patches and skips if bank/ or clinic-lite is absent.
"""
import hashlib
import json
import subprocess
from pathlib import Path

import pytest

import mem
from test_lookup import BANK, MEM, bank_only, put, run_mem, store  # noqa: F401  (store is a fixture)

Q = "E   TypeError: x is None\n"
CHECK = "! grep -q BUG app.py"          # fires (exit 1) where app.py still holds the BUG marker
CLINIC = BANK.parent / "clinic-lite"


def sha(text):
    return hashlib.sha256(text.encode()).hexdigest()


def fp(text, path="app.py"):
    return [{"path": path, "sha256": sha(text)}]


def make_tree(base, name, text="x = 1\n"):
    d = Path(base) / name
    d.mkdir()
    (d / "app.py").write_text(text)
    return d


def status(con, eid):
    return con.execute("SELECT status FROM entries WHERE id = ?", (eid,)).fetchone()["status"]


def git(repo, *args):
    return subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True, text=True).stdout.strip()


@pytest.fixture
def repo(tmp_path):
    """A git repo with a bad commit (the BUG marker) and a good one."""
    r = tmp_path / "repo"
    r.mkdir()
    git(r, "init", "-q")
    git(r, "config", "user.email", "t@example.com")
    git(r, "config", "user.name", "t")
    (r / "app.py").write_text("x = 1  # BUG\n")
    git(r, "add", ".")
    git(r, "commit", "-qm", "bad")
    bad = git(r, "rev-parse", "HEAD")
    (r / "app.py").write_text("x = 1\n")
    git(r, "commit", "-qam", "good")
    return r, bad, git(r, "rev-parse", "HEAD")


# ---------------------------------------------------------------- refresh

def test_an_unchanged_footprint_marks_nothing(store, tmp_path):
    put(store, "e1", Q, footprint=fp("x = 1\n"))
    tree = make_tree(tmp_path, "t")
    before = store.execute("SELECT count(*) FROM events").fetchone()[0]
    assert mem.refresh(store, tree) == []
    assert store.execute("SELECT count(*) FROM events").fetchone()[0] == before
    assert status(store, "e1") == "verified"


def test_a_changed_file_makes_the_entry_suspect_and_the_event_names_the_file(store, tmp_path):
    put(store, "e1", Q, footprint=fp("x = 1\n"))
    tree = make_tree(tmp_path, "t", "x = 2\n")
    assert mem.refresh(store, tree) == [{"id": "e1", "changed": ["app.py"], "new": True}]
    assert status(store, "e1") == "suspect"
    ev = store.execute("SELECT * FROM events WHERE kind = 'suspect'").fetchone()
    assert ev["entry_id"] == "e1" and json.loads(ev["body"])["changed"] == ["app.py"]


def test_a_missing_file_counts_as_changed(store, tmp_path):
    put(store, "e1", Q, footprint=fp("x = 1\n", "gone.py"))
    assert mem.refresh(store, make_tree(tmp_path, "t"))[0]["changed"] == ["gone.py"]


def test_refresh_twice_writes_one_suspect_event(store, tmp_path):
    put(store, "e1", Q, footprint=fp("x = 1\n"))
    tree = make_tree(tmp_path, "t", "x = 2\n")
    mem.refresh(store, tree)
    second = mem.refresh(store, tree)
    assert second == [{"id": "e1", "changed": ["app.py"], "new": False}]
    assert store.execute("SELECT count(*) FROM events WHERE kind = 'suspect'").fetchone()[0] == 1


def test_a_retired_entry_and_an_entry_with_no_footprint_are_left_alone(store, tmp_path):
    put(store, "e1", Q, footprint=fp("x = 1\n"))
    put(store, "e2", "E   KeyError: 'k'\n")
    mem.add_event(store, "e1", "retired", {"because": "test"}, "mem")
    store.commit()
    mem.rebuild(store)
    assert mem.refresh(store, make_tree(tmp_path, "t", "x = 2\n")) == []


def test_a_suspect_entry_is_a_candidate_and_never_a_lead(store, tmp_path):
    put(store, "e1", Q, footprint=fp("x = 1\n"), check_cmd=CHECK)
    mem.refresh(store, make_tree(tmp_path, "t", "x = 2\n"))
    ans = mem.lookup(store, Q)
    assert (ans["result"], ans["status"]) == ("candidate", "suspect")


def test_rebuild_keeps_what_refresh_found(store, tmp_path):
    put(store, "e1", Q, footprint=fp("x = 1\n"))
    mem.refresh(store, make_tree(tmp_path, "t", "x = 2\n"))
    mem.rebuild(store)
    assert status(store, "e1") == "suspect"


# ---------------------------------------------------------------- a run's own copy: suspect, but never saved (3.6)

def test_lookup_in_a_changed_copy_is_suspect_and_the_store_file_is_untouched(tmp_path, store):
    put(store, "e1", Q, footprint=fp("x = 1\n"), check_cmd=CHECK)
    store.close()
    db = tmp_path / "memory.db"
    before = db.read_bytes()
    ro = mem.open_store(db, write=False)
    changed = make_tree(tmp_path, "changed", "x = 2  # BUG\n")
    same = make_tree(tmp_path, "same")
    a = mem.answer(ro, Q, tree=changed)
    assert (a["result"], a["status"], a["check_outcome"]) == ("candidate", "suspect", "not_run")
    assert "suspect" in a["why"] and "x = 1" not in a["reply"]
    assert mem.answer(ro, Q, tree=same)["result"] == "lead"
    assert mem.lookup(ro, Q)["result"] == "lead"              # no tree, nothing to compare: as before
    ro.close()
    assert db.read_bytes() == before


def test_a_suspect_entry_never_shows_its_fix_even_when_its_check_fires(store, tmp_path):
    put(store, "e1", Q, fix="delete the marker", footprint=fp("x = 1\n"), check_cmd=CHECK)
    a = mem.answer(store, Q, tree=make_tree(tmp_path, "t", "x = 2  # BUG\n"))
    assert a["result"] == "candidate" and "delete the marker" not in a["reply"]


def test_a_changed_copy_makes_a_fuzzy_match_suspect_too(store, tmp_path):
    put(store, "e1", "E   TypeError: unsupported operand type(s) for +: 'int' and 'NoneType'\n",
        cause="a total adds a missing amount", footprint=fp("x = 1\n"))
    q = "TypeError: unsupported operand for + between int and NoneType, adding a missing amount in a total"
    a = mem.lookup(store, q, tree=make_tree(tmp_path, "t", "x = 2\n"))
    assert a["result"] != "lead"
    if a["result"] == "candidate":
        assert a["status"] == "suspect"


# ---------------------------------------------------------------- mem check

def test_check_in_a_tree_says_fires_or_quiet_and_writes_nothing(store, tmp_path):
    put(store, "e1", Q, footprint=fp("x = 1\n"), check_cmd=CHECK)
    n = store.execute("SELECT count(*) FROM events").fetchone()[0]
    assert mem.check_entry(store, "e1", tree=make_tree(tmp_path, "bug", "x = 1  # BUG\n"))["in_tree"] == "fires"
    assert mem.check_entry(store, "e1", tree=make_tree(tmp_path, "ok"))["in_tree"] == "quiet"
    assert store.execute("SELECT count(*) FROM events").fetchone()[0] == n


def test_check_with_the_pair_holding_clears_suspect_and_takes_new_hashes(store, repo, tmp_path):
    r, bad, good = repo
    put(store, "e1", Q, footprint=fp("x = 1\n"), check_cmd=CHECK)
    # `put` fills fake control commits; e2 is recorded by hand with the repo's real ones
    body = dict(symptom=Q, template=mem.make_template(Q), template_hash=mem.template_hash(mem.make_template(Q)),
                cause="the BUG marker", fix="delete it", failed_approaches=[], footprint=fp("x = 1\n"),
                author_model="a", ambiguous=0, check_cmd=CHECK, control_bad=bad, control_good=good,
                template_given=False)
    mem.add_event(store, "e2", "recorded", body, "a")
    mem.add_event(store, "e2", "check_passed", {}, "mem")
    mem.add_event(store, "e2", "reviewed", {"reviewer": "r", "verdict": "upheld"}, "r")
    store.commit()
    mem.rebuild(store)
    tree = make_tree(tmp_path, "t", "x = 2\n")                 # the code moved on, the hash is stale
    assert [o["id"] for o in mem.refresh(store, tree)] == ["e1", "e2"]
    assert status(store, "e2") == "suspect"
    res = mem.check_entry(store, "e2", repo=r, tree=tree)
    assert (res["pair"], res["recorded"]) == ("holds", True)
    assert status(store, "e2") == "verified"
    assert mem.refresh(store, tree) == [{"id": "e1", "changed": ["app.py"], "new": False}]   # e2 no longer flagged
    assert mem.answer(store, Q, tree=tree)["result"] == "candidate"                           # e1 is still suspect


def test_check_with_a_broken_pair_stays_suspect_and_writes_nothing(store, repo, tmp_path):
    r, bad, good = repo
    body = dict(symptom=Q, template=mem.make_template(Q), template_hash=mem.template_hash(mem.make_template(Q)),
                cause="c", fix="f", failed_approaches=[], footprint=fp("x = 1\n"), author_model="a", ambiguous=0,
                check_cmd="true", control_bad=bad, control_good=good, template_given=False)   # `true` never fires
    mem.add_event(store, "e1", "recorded", body, "a")
    mem.add_event(store, "e1", "check_passed", {}, "mem")
    mem.add_event(store, "e1", "reviewed", {"reviewer": "r", "verdict": "upheld"}, "r")
    store.commit()
    mem.rebuild(store)
    mem.refresh(store, make_tree(tmp_path, "t", "x = 2\n"))
    n = store.execute("SELECT count(*) FROM events").fetchone()[0]
    res = mem.check_entry(store, "e1", repo=r)
    assert (res["pair"], res["recorded"]) == ("broken", False)
    assert status(store, "e1") == "suspect" and store.execute("SELECT count(*) FROM events").fetchone()[0] == n


def test_check_of_an_unknown_id_raises(store):
    with pytest.raises(KeyError):
        mem.check_entry(store, "nope")


# ---------------------------------------------------------------- the command line

def test_cli_help_lists_refresh_and_check(tmp_path):
    out = run_mem("--help", db=tmp_path / "x.db").stdout
    assert "refresh" in out and "check" in out


def test_cli_refresh_and_dry_run(tmp_path, store):
    put(store, "e1", Q, footprint=fp("x = 1\n"))
    store.close()
    db = tmp_path / "memory.db"
    tree = make_tree(tmp_path, "t", "x = 2\n")
    dry = run_mem("refresh", "--tree", str(tree), "--dry-run", db=db)
    assert dry.returncode == 0 and "suspect e1: app.py" in dry.stdout
    con = mem.open_store(db, write=False)
    assert status(con, "e1") == "verified"
    con.close()
    real = run_mem("refresh", "--tree", str(tree), db=db)
    assert real.returncode == 0 and "1 changed" in real.stdout
    con = mem.open_store(db, write=False)
    assert status(con, "e1") == "suspect"
    con.close()
    again = run_mem("refresh", "--tree", str(tree), db=db)
    assert "still suspect e1" in again.stdout


def test_cli_lookup_with_a_tree_reports_suspect(tmp_path, store):
    put(store, "e1", Q, footprint=fp("x = 1\n"))
    store.close()
    out = run_mem("lookup", Q, "--tree", str(make_tree(tmp_path, "t", "x = 2\n")), "--json", db=tmp_path / "memory.db")
    ans = json.loads(out.stdout)
    assert ans["result"] == "candidate" and ans["status"] == "suspect"


def test_cli_check_in_a_tree(tmp_path, store):
    put(store, "e1", Q, footprint=fp("x = 1\n"), check_cmd=CHECK)
    store.close()
    out = run_mem("check", "e1", "--tree", str(make_tree(tmp_path, "bug", "x = 1  # BUG\n")), db=tmp_path / "memory.db")
    assert out.returncode == 0 and json.loads(out.stdout)["in_tree"] == "fires"
    assert run_mem("check", "nope", db=tmp_path / "memory.db").returncode == 2


# ---------------------------------------------------------------- P4 / M10 on the bank's real patches

@bank_only
@pytest.mark.skipif(not (CLINIC / ".git").exists(), reason="clinic-lite not present")
def test_p4_m10_bank_a_change_under_each_footprint_comes_back_suspect_never_lead(tmp_path):
    v0 = tmp_path / "v0"
    v0.mkdir()
    tar = subprocess.run(["git", "-C", str(CLINIC), "archive", "v0"], capture_output=True, check=True)
    subprocess.run(["tar", "-x", "-C", str(v0)], input=tar.stdout, check=True)
    p = tmp_path / "bank.db"
    mem.init_store(p)
    con = mem.open_store(p)
    teach = []
    for f in sorted((BANK / "manifest").glob("*.json")):
        m = json.loads(f.read_text())
        if m["kind"] not in ("test", "calibration"):
            continue
        for s in m["siblings"]:
            if s["role"] == "teach" and (v0 / s["file"]).is_file():     # a family that adds a new file has no v0 hash
                sy = json.loads((BANK / s["dir"] / "symptom.json").read_text())
                put(con, m["family"], sy["traceback"], cause=m["cause"], rebuild=False,
                    footprint=[{"path": s["file"], "sha256": hashlib.sha256((v0 / s["file"]).read_bytes()).hexdigest()}])
                teach.append((m["family"], sy["traceback"], s))
    mem.rebuild(con)
    assert len(teach) >= 20
    # In a copy that matches the footprints nothing is suspect, so exact templates can lead.
    clean = [mem.lookup(con, q, tree=v0) for _f, q, _s in teach]
    assert [a.get("status") for a in clean].count("suspect") == 0
    assert [a["result"] for a in clean].count("lead") >= 10
    # A change under each footprint: its own file, in a copy. Never a lead, and its own entry says suspect.
    for fam, q, s in teach:
        work = tmp_path / ("w-" + fam)
        subprocess.run(["cp", "-R", str(v0), str(work)], check=True)
        target = work / s["file"]
        target.write_text(target.read_text() + "\n# a later change\n")
        ans = mem.lookup(con, q, tree=work)
        assert ans["result"] != "lead", fam
        if ans["entry_id"] == fam:
            assert ans["status"] == "suspect", fam
    # Saved: refresh against the last copy marks exactly the entries on that file, and they stay off the lead.
    fam, q, s = teach[-1]
    changed = {o["id"] for o in mem.refresh(con, work)}
    assert changed == {f for f, _q, s2 in teach if s2["file"] == s["file"]} and fam in changed
    for eid in changed:
        assert status(con, eid) == "suspect"
    assert mem.lookup(con, q)["result"] != "lead"
