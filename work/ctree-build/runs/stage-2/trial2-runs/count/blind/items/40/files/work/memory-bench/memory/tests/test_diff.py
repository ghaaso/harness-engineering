"""`mem diff PATCH` (PLAN.md 3.5): warn when a change touches what an entry protects and that entry's check
fires on the result.

Tests with `m6_` in the name are measure M6: planted changes that bring back a stored cause must all be
warned; unrelated changes may bring at most 1 false warning per 10.
"""
import json
import subprocess

import pytest

import mask
import refresh
import store
from test_refresh import FIX, MEM, N, err, git, make_repo, mem, sha


@pytest.fixture
def filled(con):
    """N verified entries, each protecting f<i>.py as it is in a clean copy (no BUG)."""
    for i in range(N):
        tpl = mask.template_of(err(i))
        body = {
            "symptom": err(i), "template": tpl, "template_hash": mask.template_hash(tpl),
            "cause": "cause number %d" % i, "fix": FIX, "check_cmd": "python3 check%d.py" % i, "author_model": "author",
            "footprint": [{"path": "f%d.py" % i, "sha256": sha("x = 'ok'\n")}],
        }
        with con:
            store.append_event(con, "e%d" % i, "recorded", "author", body)
            store.append_event(con, "e%d" % i, "check_passed", "mem", {})
            store.append_event(con, "e%d" % i, "reviewed", "reviewer", {"reviewer": "reviewer", "verdict": "upheld"})
    store.rebuild(con)
    return con


@pytest.fixture
def clean(tmp_path):
    """A clean git copy of the code: no check fires."""
    repo = make_repo(tmp_path / "run", has_bug=False)
    git(repo, "init", "-q")
    git(repo, "add", "-A")
    git(repo, "commit", "-q", "-m", "base")
    return repo


def patch_of(repo, name, text):
    """The unified diff of writing `text` to `name` (the file in the repo is put back afterwards)."""
    f = repo / name
    old = f.read_text() if f.exists() else None
    f.write_text(text)
    out = subprocess.run(["git", "-C", str(repo), "diff", "--", name], capture_output=True, text=True, check=True).stdout
    if old is None:
        f.unlink()
    else:
        f.write_text(old)
    return out


# --- M6 ----------------------------------------------------------------------------------------------

def test_m6_every_planted_change_that_brings_a_cause_back_is_warned(filled, clean):
    for i in range(N):
        res = refresh.diff(filled, patch_of(clean, "f%d.py" % i, "x = 'BUG'\n"), clean)
        assert [w["id"] for w in res["warnings"]] == ["e%d" % i], i
        assert res["warnings"][0]["touches"] == ["f%d.py" % i] and res["warnings"][0]["was_already_there"] is False
        assert res["quiet"] == [] and res["unchecked"] == [], i


def test_m6_unrelated_changes_bring_at_most_one_false_warning_in_ten(filled, clean):
    patches = []
    for k in range(5):  # files no entry protects
        (clean / ("other%d.py" % k)).write_text("y = 1\n")
        git(clean, "add", "-A")
        git(clean, "commit", "-q", "-m", "other%d" % k)
        patches.append(patch_of(clean, "other%d.py" % k, "y = 2\n"))
    for i in range(5):  # a protected file, changed without the cause
        patches.append(patch_of(clean, "f%d.py" % i, "x = 'ok'\n# a comment\n"))
    assert len(patches) == 10
    false_warnings = sum(len(refresh.diff(filled, p, clean)["warnings"]) for p in patches)
    assert false_warnings <= 1
    assert false_warnings == 0  # the starting design does better than the bar


def test_a_change_to_a_protected_file_that_stays_clean_is_quiet_not_a_warning(filled, clean):
    res = refresh.diff(filled, patch_of(clean, "f1.py", "x = 'ok'\n# a comment\n"), clean)
    assert res["warnings"] == [] and [q["id"] for q in res["quiet"]] == ["e1"]


def test_only_entries_tied_to_the_patch_are_run(filled, clean):
    (clean / "check3.py").write_text("raise SystemExit(7)\n")  # would be `unchecked` if it were run
    res = refresh.diff(filled, patch_of(clean, "f1.py", "x = 'BUG'\n"), clean)
    assert [w["id"] for w in res["warnings"]] == ["e1"] and res["unchecked"] == [] and res["not_touched"] == N - 1


def test_a_cause_that_was_already_there_is_still_warned_and_marked(filled, clean):
    (clean / "f0.py").write_text("x = 'BUG'\n")
    git(clean, "commit", "-q", "-am", "bug already in")
    res = refresh.diff(filled, patch_of(clean, "f0.py", "x = 'BUG'\n# touched\n"), clean)
    assert res["warnings"][0]["id"] == "e0" and res["warnings"][0]["was_already_there"] is True


def test_a_check_that_cannot_answer_is_unchecked_not_a_warning(filled, clean):
    (clean / "check2.py").write_text("raise SystemExit(2)\n")
    res = refresh.diff(filled, patch_of(clean, "f2.py", "x = 'BUG'\n"), clean)
    assert res["warnings"] == [] and [u["id"] for u in res["unchecked"]] == ["e2"] and res["unchecked"][0]["reason"]


def test_a_retired_entry_is_not_run(filled, clean):
    with filled:
        store.append_event(filled, "e0", "retired", "mem", {})
    store.rebuild(filled)
    assert refresh.diff(filled, patch_of(clean, "f0.py", "x = 'BUG'\n"), clean)["warnings"] == []


def test_diff_changes_neither_the_repo_nor_the_store(db, filled, clean, tmp_path):
    patch = tmp_path / "bring-back.patch"
    patch.write_text(patch_of(clean, "f0.py", "x = 'BUG'\n"))
    filled.close()
    before = db.read_bytes()
    r = mem("--store", str(db), "diff", str(patch), "--repo", str(clean))
    assert r.returncode == 1 and json.loads(r.stdout)["warnings"][0]["id"] == "e0"
    assert db.read_bytes() == before
    assert (clean / "f0.py").read_text() == "x = 'ok'\n"
    assert subprocess.run(["git", "-C", str(clean), "status", "--porcelain"], capture_output=True, text=True).stdout == ""


def test_diff_exit_codes_and_stdin(db, filled, clean, tmp_path):
    filled.close()
    good = patch_of(clean, "f0.py", "x = 'ok'\n# c\n")
    r = subprocess.run(["python3", MEM, "--store", str(db), "diff", "-", "--repo", str(clean)],
                       input=good, capture_output=True, text=True)
    assert r.returncode == 0 and json.loads(r.stdout)["warnings"] == []
    bad = patch_of(clean, "f0.py", "x = 'ok'\n# c\n").replace("x = 'ok'", "x = 'nope'")  # does not apply
    r = subprocess.run(["python3", MEM, "--store", str(db), "diff", "-", "--repo", str(clean)],
                       input=bad, capture_output=True, text=True)
    assert r.returncode == 2 and "does not apply" in r.stderr
    r = subprocess.run(["python3", MEM, "--store", str(db), "diff", "-", "--repo", str(clean)],
                       input="not a diff\n", capture_output=True, text=True)
    assert r.returncode == 2 and "names no file" in r.stderr
    assert mem("--store", str(db), "diff", str(tmp_path / "missing.patch"), "--repo", str(clean)).returncode == 2


def test_patch_files_reads_renames_and_new_files():
    text = ("diff --git a/old.py b/new.py\nsimilarity index 90%\nrename from old.py\nrename to new.py\n"
            "--- a/old.py\n+++ b/new.py\n@@ -1 +1 @@\n-a\n+b\n"
            "diff --git a/c.py b/c.py\nnew file mode 100644\n--- /dev/null\n+++ b/c.py\n@@ -0,0 +1 @@\n+z\n")
    assert refresh.patch_files(text) == ["old.py", "new.py", "c.py"]


def test_help_lists_diff():
    assert "diff" in mem("--help").stdout and "--repo" in mem("diff", "--help").stdout
