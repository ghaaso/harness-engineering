"""Tests for `mem diff <patch>` (step 4c, place P6; measure M6).

A change that touches a file an entry protects, and on whose result the entry's check fires, is warned about.
The patch is applied to a scratch copy; the run's tree and the store are never changed.
"""
import hashlib
import json
import subprocess

import pytest

import mem
from test_lookup import BANK, bank_only, put, run_mem, store  # noqa: F401  (store is a fixture)
from test_refresh import CHECK, CLINIC, fp, make_tree

Q = "E   TypeError: x is None\n"

BRING_BACK = """diff --git a/app.py b/app.py
--- a/app.py
+++ b/app.py
@@ -1 +1 @@
-x = 1
+x = 1  # BUG
"""
HARMLESS = """diff --git a/app.py b/app.py
--- a/app.py
+++ b/app.py
@@ -1 +1,2 @@
 x = 1
+y = 2
"""
OTHER_FILE = """diff --git a/other.py b/other.py
new file mode 100644
--- /dev/null
+++ b/other.py
@@ -0,0 +1 @@
+z = 3  # BUG
"""


@pytest.fixture
def guarded(store, tmp_path):
    put(store, "e1", Q, cause="the BUG marker is left in app.py", footprint=fp("x = 1\n"), check_cmd=CHECK)
    return store, make_tree(tmp_path, "tree")


def test_a_change_that_brings_the_cause_back_is_warned_about(guarded):
    con, tree = guarded
    res = mem.diff_warnings(con, BRING_BACK, tree)
    assert res["touched"] == ["app.py"] and res["applied"]
    assert [(w["id"], w["files"], w["already_firing"]) for w in res["warnings"]] == [("e1", ["app.py"], False)]
    text = mem.render_diff(res)
    assert text.startswith("warning e1:") and "app.py" in text and "BUG marker" in text


def test_a_harmless_change_to_the_same_file_is_not_warned_about(guarded):
    con, tree = guarded
    res = mem.diff_warnings(con, HARMLESS, tree)
    assert res["warnings"] == [] and mem.render_diff(res) == "no warnings (1 file(s) touched)"


def test_a_change_to_another_file_runs_no_check_and_is_not_warned_about(store, tmp_path):
    put(store, "e1", Q, footprint=fp("x = 1\n"), check_cmd="touch /nonexistent-dir/ran || true; exit 1")
    res = mem.diff_warnings(store, OTHER_FILE, make_tree(tmp_path, "t"))
    assert res == {"touched": ["other.py"], "warnings": [], "applied": True}


def test_the_tree_is_left_as_it_was(guarded):
    con, tree = guarded
    mem.diff_warnings(con, BRING_BACK, tree)
    assert (tree / "app.py").read_text() == "x = 1\n" and sorted(p.name for p in tree.iterdir()) == ["app.py"]


def test_a_cause_that_was_already_there_is_said_so(store, tmp_path):
    put(store, "e1", Q, footprint=fp("x = 1\n"), check_cmd=CHECK)
    tree = make_tree(tmp_path, "t", "x = 1  # BUG\n")
    patch = BRING_BACK.replace("-x = 1\n+x = 1  # BUG", "-x = 1  # BUG\n+x = 1  # BUG  # again")
    res = mem.diff_warnings(store, patch, tree)
    assert res["warnings"][0]["already_firing"] is True
    assert "already firing" in mem.render_diff(res)


def test_a_retired_entry_and_an_entry_without_a_footprint_or_check_are_never_warned_about(store, tmp_path):
    put(store, "r1", Q, footprint=fp("x = 1\n"), check_cmd=CHECK)
    mem.add_event(store, "r1", "retired", {"because": "test"}, "mem")
    put(store, "n1", "E   KeyError: 'a'\n", check_cmd=CHECK)                          # no footprint
    put(store, "c1", "E   KeyError: 'b'\n", footprint=fp("x = 1\n"), check_cmd="")    # no check
    store.commit()
    mem.rebuild(store)
    assert mem.diff_warnings(store, BRING_BACK, make_tree(tmp_path, "t"))["warnings"] == []


def test_a_suspect_entry_is_still_warned_about(guarded):
    con, tree = guarded
    mem.add_event(con, "e1", "suspect", {"why": "test"}, "mem")
    con.commit()
    mem.rebuild(con)
    assert [w["id"] for w in mem.diff_warnings(con, BRING_BACK, tree)["warnings"]] == ["e1"]


def test_a_patch_that_does_not_apply_is_reported_not_guessed_at(guarded):
    con, tree = guarded
    res = mem.diff_warnings(con, BRING_BACK.replace("-x = 1\n", "-x = 99\n"), tree)
    assert res["applied"] is False and res["warnings"] == []
    assert "does not apply" in mem.render_diff(res)


@pytest.mark.parametrize("patch, want", [
    (BRING_BACK, ["app.py"]),
    (OTHER_FILE, ["other.py"]),
    ("diff --git a/old.py b/new.py\nrename from old.py\nrename to new.py\n--- a/old.py\n+++ b/new.py\n", ["new.py", "old.py"]),
    ("diff --git a/gone.py b/gone.py\n--- a/gone.py\n+++ /dev/null\n", ["gone.py"]),
    ("", []),
])
def test_patch_paths(patch, want):
    assert mem.patch_paths(patch) == want


# ---------------------------------------------------------------- the command line

def test_cli_exit_codes_and_the_read_only_store(tmp_path, store):
    put(store, "e1", Q, footprint=fp("x = 1\n"), check_cmd=CHECK)
    store.close()
    db = tmp_path / "memory.db"
    before = db.read_bytes()
    tree = make_tree(tmp_path, "t")
    bad, ok = tmp_path / "bad.patch", tmp_path / "ok.patch"
    bad.write_text(BRING_BACK)
    ok.write_text(HARMLESS)
    r = run_mem("diff", str(bad), "--tree", str(tree), db=db)
    assert r.returncode == 1 and r.stdout.startswith("warning e1")
    r = run_mem("diff", str(ok), "--tree", str(tree), db=db)
    assert r.returncode == 0 and "no warnings" in r.stdout
    r = run_mem("diff", "-", "--tree", str(tree), "--json", db=db, stdin=BRING_BACK)
    assert r.returncode == 1 and json.loads(r.stdout)["warnings"][0]["id"] == "e1"
    r = run_mem("diff", "-", "--tree", str(tree), db=db, stdin=BRING_BACK.replace("-x = 1\n", "-x = 99\n"))
    assert r.returncode == 2
    assert db.read_bytes() == before
    assert (tree / "app.py").read_text() == "x = 1\n"


def test_cli_help_lists_diff_and_refresh(tmp_path):
    out = run_mem("--help", db=tmp_path / "x.db").stdout
    assert "diff" in out and "refresh" in out


# ---------------------------------------------------------------- M6 on the bank's real patches

def _v0(tmp_path):
    v0 = tmp_path / "v0"
    v0.mkdir()
    tar = subprocess.run(["git", "-C", str(CLINIC), "archive", "v0"], capture_output=True, check=True)
    subprocess.run(["tar", "-x", "-C", str(v0)], input=tar.stdout, check=True)
    return v0


def _stand_in(patch, v0, tmp):
    """(file, check_cmd) for a bug patch's first changed file: the check fires where that file is exactly as the
    bug leaves it (by hash), which is what 'the cause is back' means for a planted change."""
    first = mem.PATCH_FILE.findall(patch)[0]
    work = tmp / ("bugged-" + hashlib.sha256(patch.encode()).hexdigest()[:8])
    subprocess.run(["cp", "-R", str(v0), str(work)], check=True)
    (tmp / "p.patch").write_text(patch)
    subprocess.run(["git", "apply", str(tmp / "p.patch")], cwd=str(work), check=True)
    bugged = hashlib.sha256((work / first).read_bytes()).hexdigest()
    return first, 'test "$(shasum -a 256 %s | cut -c1-64)" != %s' % (first, bugged)


@bank_only
@pytest.mark.skipif(not (CLINIC / ".git").exists(), reason="clinic-lite not present")
def test_m6_bank_every_planted_change_warns_and_unrelated_changes_almost_never_do(tmp_path):
    """Each test or calibration family's teaching bug.patch is a planted change: it brings the cause back.

    The entry's check is a cheap stand-in (fires where the file is exactly as the bug leaves it), because the
    real checks are whole pytest runs against Postgres; this measures `mem diff`, not the checks.
    Unrelated changes: every other family's teaching patch and a comment added to each protected file.
    """
    v0 = _v0(tmp_path)
    p = tmp_path / "m6.db"
    mem.init_store(p)
    con = mem.open_store(p)
    planted = []
    for f in sorted((BANK / "manifest").glob("*.json")):
        m = json.loads(f.read_text())
        if m["kind"] not in ("test", "calibration"):
            continue
        for s in m["siblings"]:
            if s["role"] != "teach":
                continue
            patch = (BANK / s["dir"] / "bug.patch").read_text()
            first, cmd = _stand_in(patch, v0, tmp_path)
            s = dict(s, file=first)
            if not cmd or not (v0 / first).is_file():
                continue
            sha = hashlib.sha256((v0 / first).read_bytes()).hexdigest()
            put(con, m["family"], "E   Error: " + m["family"] + "\n", cause=m["cause"], rebuild=False,
                footprint=[{"path": s["file"], "sha256": sha}],
                check_cmd=cmd)
            planted.append((m["family"], s, patch))
    mem.rebuild(con)
    assert len(planted) >= 20

    missed = [fam for fam, s, patch in planted
              if fam not in {w["id"] for w in mem.diff_warnings(con, patch, v0)["warnings"]}]
    assert missed == []                                          # all planted ones warned

    # Unrelated changes: another family's planted patch is unrelated to every entry but its own, and a comment
    # added under a footprint brings back no cause at all. Every warning on such a change is a false one.
    unrelated = false = 0
    for fam, _s, patch in planted:
        res = mem.diff_warnings(con, patch, v0)
        unrelated += 1
        false += sum(1 for w in res["warnings"] if w["id"] != fam)
    for fam, s, _patch in planted:
        first = (v0 / s["file"]).read_text().splitlines()[0]
        comment = ("diff --git a/{0} b/{0}\n--- a/{0}\n+++ b/{0}\n@@ -1,1 +1,2 @@\n+# note\n {1}\n"
                   .format(s["file"], first))
        res = mem.diff_warnings(con, comment, v0)
        assert res["applied"], res
        unrelated += 1
        false += len(res["warnings"])
    assert unrelated >= 40
    assert false * 10 <= unrelated                               # at most 1 false warning per 10 unrelated
