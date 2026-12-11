"""P6: `mem diff <patch>` (PLAN.md §3.5). Measure M6: a change that brings a stored cause back is warned about,
and unrelated changes are not (at most 1 false warning per 10).

The M6 test uses the bank itself: for each of the 20 test families the teach sibling's bug.patch is the planted
change, applied to a copy of clinic-lite v0 (git archive; clinic-lite is never touched). Each entry's check is a
marker check built from that patch, because the real checks run the hidden test and need Postgres: it exits 1 when
every line the patch adds is present in the patched files, and 0 on v0 itself. So what this tests is the
mem diff machinery (footprint match, patched copy, check on the result), not the quality of real checks."""
import difflib
import hashlib
import json
import subprocess
import sys
from pathlib import Path

import pytest

import bankhelp
import gate
import store
import upkeep

MEM = Path(__file__).resolve().parent / "mem.py"
CLINIC = bankhelp.BANK.parent / "clinic-lite"

MARKER = r'''
import sys
want, cur = {}, None
for line in open(sys.argv[1]):
    if line.startswith("+++ "):
        cur = line[4:].split("\t")[0].strip()[2:]
        want[cur] = []
    elif line.startswith("+") and cur and line[1:].strip():
        want[cur].append(line[1:].strip())
for path, lines in want.items():
    try:
        have = {l.strip() for l in open(path)}
    except OSError:
        sys.exit(0)
    if not all(l in have for l in lines):
        sys.exit(0)
sys.exit(1)
'''


def marker_cmd(script, patch_path):
    return "python3 %s %s" % (script, patch_path)


@pytest.fixture(scope="module")
def v0(tmp_path_factory):
    """clinic-lite at v0, extracted to a plain folder."""
    dest = tmp_path_factory.mktemp("v0")
    if not (CLINIC / ".git").exists():
        pytest.skip("clinic-lite is not here")
    tar = subprocess.run(["git", "-C", str(CLINIC), "archive", "v0"], capture_output=True, check=True).stdout
    subprocess.run(["tar", "-x", "-C", str(dest)], input=tar, check=True)
    return dest


def tree_hash(root):
    h = hashlib.sha256()
    for p in sorted(Path(root).rglob("*")):
        if p.is_file() and ".venv" not in p.parts and "__pycache__" not in p.parts:
            h.update(str(p.relative_to(root)).encode() + p.read_bytes())
    return h.hexdigest()


def comment_patch(root, rel):
    """A harmless change to a file: one comment line at its end."""
    old = (Path(root) / rel).read_text().splitlines(keepends=True)
    new = old + ["# touched\n"]
    return "".join(difflib.unified_diff(old, new, "a/" + rel, "b/" + rel))


def files_of(patch_text):
    return upkeep.patch_files(patch_text)


@pytest.fixture(scope="module")
def m6(v0, tmp_path_factory):
    """A store with one entry per test family (its teach sibling's bug is the cause) and the planted patches."""
    folder = tmp_path_factory.mktemp("store")
    db = folder / "m.db"
    script = folder / "marker.py"
    script.write_text(MARKER)
    conn = store.init(db)
    planted = {}
    for fam, m in bankhelp.manifests().items():
        teach = bankhelp.teach_sibling(m)
        if m["kind"] != "test" or teach is None:
            continue
        patch_path = bankhelp.BANK / teach["dir"] / "bug.patch"
        text = patch_path.read_text()
        footprint = [{"path": f, "sha256": hashlib.sha256((v0 / f).read_bytes()).hexdigest()} for f in files_of(text) if (v0 / f).exists()]
        bankhelp.add_entry(conn, teach["id"], bankhelp.symptom(teach)["traceback"], m["cause"], "fix", check_cmd=marker_cmd(script, patch_path))
        store.append_event(conn, teach["id"], "check_passed", {"footprint": footprint}, "test")
        store.refresh_entry(conn, teach["id"])
        planted[teach["id"]] = text
    assert len(planted) == 20
    return dict(conn=conn, db=db, planted=planted, v0=v0)


def test_m6_the_marker_checks_are_quiet_on_v0_itself(m6):
    for eid in m6["planted"]:
        row = m6["conn"].execute("SELECT check_cmd FROM entries WHERE id = ?", (eid,)).fetchone()
        code, tail = gate.run_check_tree(m6["v0"], row["check_cmd"])
        assert code == 0, (eid, tail)


def test_m6_every_planted_change_is_warned_about_and_unrelated_ones_almost_never(m6):
    v0, conn = m6["v0"], m6["conn"]
    before = tree_hash(v0)
    missed, false_warnings, unrelated = [], [], 0
    for eid, text in m6["planted"].items():
        res = upkeep.diff(conn, text, v0)
        assert res["ok"], res
        warned = [w["id"] for w in res["warnings"]]
        if eid not in warned:
            missed.append(eid)
        false_warnings += [(eid, w) for w in warned if w != eid]  # a change that is another entry's cause
    assert not missed, "planted changes that did not warn: %s" % missed
    # unrelated: a comment added to each footprint file, and files no entry protects
    footprint_files = sorted({f for t in m6["planted"].values() for f in files_of(t) if (v0 / f).exists()})
    patches = [comment_patch(v0, f) for f in footprint_files] + [comment_patch(v0, f) for f in ("README.md", "pyproject.toml")]
    for text in patches:
        unrelated += 1
        res = upkeep.diff(conn, text, v0)
        assert res["ok"], res
        false_warnings += [(files_of(text)[0], w["id"]) for w in res["warnings"]]
    assert unrelated >= 10
    assert len(false_warnings) <= unrelated / 10, "false warnings: %s" % false_warnings
    assert tree_hash(v0) == before, "mem diff must never change the project"


def test_m6_a_patch_that_touches_no_footprint_runs_no_check(m6):
    res = upkeep.diff(m6["conn"], comment_patch(m6["v0"], "README.md"), m6["v0"])
    assert res["ok"] and res["considered"] == [] and res["warnings"] == []


# ---- the machinery, on a small project ----

@pytest.fixture
def small(tmp_path):
    repo = tmp_path / "p"
    repo.mkdir()
    (repo / "app.py").write_text("x = 1\n")
    (repo / "other.py").write_text("y = 1\n")
    conn = store.init(tmp_path / "m.db")
    sha = hashlib.sha256(b"x = 1\n").hexdigest()

    def entry(eid, status="verified", seed=False, check="grep -q BAD app.py && exit 1; exit 0", footprint=True):
        bankhelp.add_entry(conn, eid, "E   Failed: boom %s" % eid, "cause of " + eid, "fix", check_cmd=check, status=status, seed=seed)
        if footprint:
            store.append_event(conn, eid, "check_passed", {"footprint": [{"path": "app.py", "sha256": sha}]}, "t")
            store.refresh_entry(conn, eid)
    return dict(repo=repo, conn=conn, entry=entry, db=tmp_path / "m.db", tmp=tmp_path)


BAD = "--- a/app.py\n+++ b/app.py\n@@ -1 +1,2 @@\n x = 1\n+BAD = True\n"
OK = "--- a/app.py\n+++ b/app.py\n@@ -1 +1,2 @@\n x = 1\n+fine = True\n"


def test_diff_warns_only_when_the_check_fires_on_the_result(small):
    small["entry"]("e1")
    assert [w["id"] for w in upkeep.diff(small["conn"], BAD, small["repo"])["warnings"]] == ["e1"]
    res = upkeep.diff(small["conn"], OK, small["repo"])
    assert res["considered"] == ["e1"] and res["warnings"] == []
    assert (small["repo"] / "app.py").read_text() == "x = 1\n"


def test_diff_a_suspect_entry_still_warns_but_retired_seed_and_checkless_ones_do_not(small):
    small["entry"]("e_sus", status="suspect")
    small["entry"]("e_ret", status="retired")
    small["entry"]("e_seed", seed=True)
    assert [w["id"] for w in upkeep.diff(small["conn"], BAD, small["repo"])["warnings"]] == ["e_sus"]


def test_diff_an_entry_with_no_footprint_never_warns(small):
    small["entry"]("e1", footprint=False)
    res = upkeep.diff(small["conn"], BAD, small["repo"])
    assert res["considered"] == [] and res["warnings"] == []


def test_diff_a_broken_check_is_reported_as_unanswered_not_as_a_warning(small):
    small["entry"]("e1", check="exit 2")
    res = upkeep.diff(small["conn"], BAD, small["repo"])
    assert res["warnings"] == [] and res["unanswered"] == [{"id": "e1", "check_exit": 2}]


def test_diff_a_patch_that_does_not_apply_is_refused(small):
    small["entry"]("e1")
    res = upkeep.diff(small["conn"], BAD.replace("x = 1", "x = 9"), small["repo"])
    assert not res["ok"] and "does not apply" in res["reason"]


def test_diff_a_new_file_and_a_deleted_file_are_matched_by_path(small):
    small["entry"]("e1")
    delete = "--- a/app.py\n+++ /dev/null\n@@ -1 +0,0 @@\n-x = 1\n"
    assert upkeep.patch_files(delete) == ["app.py"]
    res = upkeep.diff(small["conn"], delete, small["repo"])
    assert res["considered"] == ["e1"] and res["warnings"] == []  # the file is gone, so the grep finds no cause
    assert upkeep.patch_files("--- /dev/null\n+++ b/new.py\n@@ -0,0 +1 @@\n+z\n") == ["new.py"]


def test_cli_diff_prints_the_warning_and_reads_stdin_and_the_store_is_read_only(small):
    small["entry"]("e1")
    patch = small["tmp"] / "bad.patch"
    patch.write_text(BAD)
    n = store.connect(small["db"], readonly=True).execute("SELECT COUNT(*) FROM events").fetchone()[0]
    p = subprocess.run([sys.executable, str(MEM), "--db", str(small["db"]), "diff", str(patch), "--repo", str(small["repo"])],
                       capture_output=True, text=True)
    assert p.returncode == 0 and p.stdout.startswith("WARNING:") and "e1" in p.stdout and "app.py" in p.stdout
    p = subprocess.run([sys.executable, str(MEM), "--db", str(small["db"]), "diff", "-", "--repo", str(small["repo"])],
                       input=OK, capture_output=True, text=True)
    assert p.returncode == 0 and p.stdout.startswith("no warnings")
    p = subprocess.run([sys.executable, str(MEM), "--db", str(small["db"]), "diff", "-", "--repo", str(small["repo"])],
                       input="--- a/app.py\n+++ b/app.py\n@@ -1 +1 @@\n-nope\n+x\n", capture_output=True, text=True)
    assert p.returncode == 2 and "does not apply" in p.stderr
    assert store.connect(small["db"], readonly=True).execute("SELECT COUNT(*) FROM events").fetchone()[0] == n


def test_help_lists_diff_and_refresh():
    out = subprocess.run([sys.executable, str(MEM), "--help"], capture_output=True, text=True).stdout
    assert "diff" in out and "refresh" in out
