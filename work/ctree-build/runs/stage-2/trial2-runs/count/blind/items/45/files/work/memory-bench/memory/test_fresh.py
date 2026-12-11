"""Tests for step 4c: `mem refresh`, `mem check` and `mem diff` (PLAN.md §3.5, §3.6).
 - P4 / M10: a change under an entry's footprint makes it suspect, and it is never a lead until its check ran again.
 - M6: a patch that brings a stored cause back is warned about; unrelated patches are not (at most 1 in 10).
Run: pytest memory/"""
import hashlib
import json
import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fresh  # noqa: E402
import gate  # noqa: E402
import lookup  # noqa: E402
import store  # noqa: E402

MEM = Path(__file__).resolve().parent / "mem.py"
HERE = Path(__file__).resolve().parent
BANK = HERE.parent / "bank"
CLINIC = HERE.parent / "clinic-lite"
FIX = "take the lock before reading"


def sha(text):
    return hashlib.sha256(text.encode()).hexdigest()


def run_mem(*args, input=None):
    return subprocess.run([sys.executable, str(MEM), *args], capture_output=True, text=True, input=input)


def git(cwd, *args):
    return subprocess.run(["git", "-C", str(cwd), "-c", "user.name=t", "-c", "user.email=t@t", *args],
                          capture_output=True, text=True, check=True).stdout


class World:
    """A code tree (a git repo, so changes are commits) and a store with one verified entry per file."""

    def __init__(self, tmp_path, n=1, check=None, bug=False):
        self.code = tmp_path / "code"
        self.code.mkdir()
        self.db = tmp_path / "m.db"
        git(self.code, "init", "-q")
        self.n = n
        con = store.create(self.db)
        for i in range(n):
            (self.code / ("f%d.py" % i)).write_text("value = %d%s\n" % (i, "  # BUG%d" % i if bug else ""))
            self.put(con, i, check)
        store.rebuild(con)
        con.close()
        git(self.code, "add", "-A")
        git(self.code, "commit", "-qm", "v0")

    def put(self, con, i, check=None, status="verified"):
        text = (self.code / ("f%d.py" % i)).read_text()
        template = "Conflict: slot <N> is taken by visit kind%d" % i
        body = {"symptom": template, "template": template, "cause": "cause number %d" % i, "fix": FIX,
                "author_model": "claude-sonnet-5-5", "control_bad": "x", "control_good": "y",
                "check_cmd": check or "grep -q BUG%d f%d.py && exit 1 || exit 0" % (i, i),
                "footprint": [{"path": "f%d.py" % i, "sha256": sha(text)}],
                "failed_approaches": [{"approach": "wrong try %d" % i, "why_failed": "it hides the error"}]}
        eid = "e%d" % i
        store.append(con, eid, "recorded", "t", body)
        if status in ("verified", "suspect"):
            store.append(con, eid, "check_passed", "t", {})
            store.append(con, eid, "reviewed", "r", {"reviewer": "claude-fable-5-2", "verdict": "upheld"})

    def con(self, readonly=True):
        return store.connect(self.db, readonly=readonly)

    def status(self, eid):
        c = self.con()
        try:
            return c.execute("SELECT status FROM entries WHERE id = ?", (eid,)).fetchone()[0]
        finally:
            c.close()

    def commit_change(self, i, text):
        (self.code / ("f%d.py" % i)).write_text(text)
        git(self.code, "commit", "-qam", "change f%d" % i)

    def ask(self, i, log=None):
        return lookup.lookup(self.db, "E   Conflict: slot %d is taken by visit kind%d" % (i + 10, i), "retry",
                             workdir=self.code, log_path=log)


# --- P4 and M10: suspect on change, never a lead until rechecked -------------------------------------

def test_refresh_leaves_unchanged_entries_alone(tmp_path):
    w = World(tmp_path, n=3)
    con = w.con(readonly=False)
    events = len(store.events(con))
    out = fresh.refresh(con, w.code)
    assert out["checked"] == 3 and out["unchanged"] == ["e0", "e1", "e2"] and out["newly_suspect"] == []
    assert len(store.events(con)) == events


def test_refresh_marks_a_changed_entry_suspect_with_one_appended_event(tmp_path):
    w = World(tmp_path, n=3)
    w.commit_change(1, "value = 1\nextra = 2\n")
    con = w.con(readonly=False)
    before = [tuple(r) for r in store.events(con)]
    out = fresh.refresh(con, w.code)
    assert out["newly_suspect"] == ["e1"] and out["unchanged"] == ["e0", "e2"]
    after = [tuple(r) for r in store.events(con)]
    assert after[:len(before)] == before and len(after) == len(before) + 1     # only appended
    assert after[-1][2:4] == ("e1", "suspect") and "f1.py" in after[-1][5]
    assert {r["id"]: r["status"] for r in con.execute("SELECT id, status FROM entries")} == {
        "e0": "verified", "e1": "suspect", "e2": "verified"}
    again = fresh.refresh(con, w.code)                                          # nothing new the second time
    assert again["newly_suspect"] == [] and again["already_suspect"] == ["e1"]
    assert len(store.events(con)) == len(after)


def test_a_missing_footprint_file_counts_as_changed(tmp_path):
    w = World(tmp_path, n=1)
    (w.code / "f0.py").unlink()
    assert fresh.changed(w.con().execute("SELECT * FROM entries").fetchone(), w.code) == ["f0.py"]


def test_a_suspect_entry_is_never_a_lead_even_when_its_check_fires(tmp_path):
    w = World(tmp_path, n=2, bug=True)
    text, ans = w.ask(0)
    assert ans["result"] == "lead" and FIX in text                       # fine before the change
    w.commit_change(0, "value = 0  # BUG0 changed\n")                            # the cause is now here, and the file changed
    con = w.con(readonly=False)
    fresh.refresh(con, w.code)
    con.close()
    text, ans = w.ask(0)
    assert ans["result"] == "candidate" and ans["status"] == "suspect" and ans["check"] == "not_run"
    assert FIX not in text and "suspect" in text and "f0.py" in text
    assert w.ask(1)[1]["result"] == "lead"                                # the other entry is untouched


def test_a_run_sees_its_own_suspect_without_saving_it(tmp_path):
    """§3.6: the store copy is read-only; suspect is worked out against the run's own code copy."""
    w = World(tmp_path, n=2, bug=True)
    w.commit_change(0, "value = 0  # BUG0 changed\n")
    before = w.db.read_bytes()
    text, ans = w.ask(0)
    assert ans["result"] == "candidate" and ans["status"] == "suspect" and ans["changed"] == ["f0.py"]
    assert FIX not in text
    assert w.db.read_bytes() == before
    out = run_mem("--db", str(w.db), "refresh", "--workdir", str(w.code), "--no-save")
    assert json.loads(out.stdout)["newly_suspect"] == ["e0"] and w.db.read_bytes() == before
    assert w.status("e0") == "verified"                                    # nothing was saved


def test_recheck_ends_suspect_and_the_entry_leads_again(tmp_path):
    w = World(tmp_path, n=2, bug=True)
    w.commit_change(0, "value = 0  # BUG0 changed\n")
    con = w.con(readonly=False)
    fresh.refresh(con, w.code)
    out = fresh.recheck(con, "e0", w.code, record=True)
    assert out["outcome"] == "fires" and out["recorded"] and out["status"] == "verified"
    con.close()
    text, ans = w.ask(0)
    assert ans["result"] == "lead" and ans["check"] == "passed" and FIX in text
    con = w.con(readonly=False)
    assert fresh.refresh(con, w.code)["newly_suspect"] == []              # the new hashes now match
    # and a rebuild from events alone gives the same answer
    store.rebuild(con)
    assert con.execute("SELECT status FROM entries WHERE id='e0'").fetchone()[0] == "verified"
    assert json.loads(con.execute("SELECT footprint FROM entries WHERE id='e0'").fetchone()[0])[0]["sha256"] == \
        sha("value = 0  # BUG0 changed\n")


def test_recheck_without_record_changes_nothing(tmp_path):
    w = World(tmp_path, n=1)
    w.commit_change(0, "value = 5\n")
    con = w.con(readonly=False)
    fresh.refresh(con, w.code)
    con.close()
    before = w.db.read_bytes()
    out = run_mem("--db", str(w.db), "check", "e0", "--workdir", str(w.code))
    assert out.returncode == 0 and json.loads(out.stdout)["outcome"] == "quiet"
    assert w.db.read_bytes() == before and w.status("e0") == "suspect"


@pytest.mark.parametrize("check,why", [("exit 2", "exit 2"), ("sleep 5", "timeout"), ("no-such-cmd-xyz", "missing")])
def test_a_broken_check_leaves_the_entry_suspect(tmp_path, check, why):
    w = World(tmp_path, n=1, check=check)
    w.commit_change(0, "value = 7\n")
    con = w.con(readonly=False)
    fresh.refresh(con, w.code)
    out = fresh.recheck(con, "e0", w.code, timeout=1, record=True)
    assert out["outcome"] == "broken" and not out["recorded"]
    assert con.execute("SELECT status FROM entries").fetchone()[0] == "suspect"
    assert w.ask(0)[1]["result"] == "candidate"


def test_a_deleted_footprint_file_cannot_be_rechecked_back(tmp_path):
    w = World(tmp_path, n=1, check="exit 0")
    (w.code / "f0.py").unlink()
    con = w.con(readonly=False)
    fresh.refresh(con, w.code)
    out = fresh.recheck(con, "e0", w.code, record=True)
    assert out["outcome"] == "quiet" and not out["recorded"] and "missing" in out["reason"]
    assert con.execute("SELECT status FROM entries").fetchone()[0] == "suspect"


def test_retired_entries_are_skipped_and_stay_retired(tmp_path):
    w = World(tmp_path, n=2)
    con = w.con(readonly=False)
    store.append(con, "e0", "retired", "t", {})
    store.rebuild(con)
    w.commit_change(0, "value = 9\n")
    assert "e0" not in sum((v for v in fresh.refresh(con, w.code).values() if isinstance(v, list)), [])
    out = fresh.recheck(con, "e0", w.code, record=True)
    assert not out["recorded"] and con.execute("SELECT status FROM entries WHERE id='e0'").fetchone()[0] == "retired"


def test_p4_every_changed_entry_is_suspect_then_leads_only_after_its_recheck(tmp_path):
    """P4 as a script: commit a change under each entry's footprint, look each one up."""
    n = 12
    w = World(tmp_path, n=n, bug=True)
    assert all(w.ask(i)[1]["result"] == "lead" for i in range(n))
    for i in range(n):
        w.commit_change(i, "value = %d  # BUG%d again\n" % (i, i))
    # before any refresh, the run's own copy already shows it
    assert [w.ask(i)[1]["result"] for i in range(n)] == ["candidate"] * n
    con = w.con(readonly=False)
    assert len(fresh.refresh(con, w.code)["newly_suspect"]) == n
    con.close()
    for i in range(n):
        text, ans = w.ask(i)
        assert ans["result"] != "lead" and ans["status"] == "suspect" and FIX not in text
    con = w.con(readonly=False)
    for i in range(n):
        assert fresh.recheck(con, "e%d" % i, w.code, record=True)["recorded"]
    con.close()
    assert [w.ask(i)[1]["result"] for i in range(n)] == ["lead"] * n


def test_log_rows_of_a_suspect_lookup_are_candidates_with_no_check_run(tmp_path):
    w = World(tmp_path, n=1, bug=True)
    w.commit_change(0, "value = 3\n")
    log = tmp_path / "lookups-r.db"
    w.ask(0, log=log)
    import sqlite3
    row = sqlite3.connect(str(log)).execute("SELECT result, check_outcome FROM lookups").fetchone()
    assert row == ("candidate", "not_run")


# --- M6: mem diff -------------------------------------------------------------------------------------

def make_patch(path, old, new):
    return ("diff --git a/%s b/%s\n--- a/%s\n+++ b/%s\n@@ -1 +1,2 @@\n %s\n+%s\n" % (path, path, path, path, old, new))


def test_patch_paths_reads_git_and_plain_diffs():
    text = ("diff --git a/x/a.py b/x/a.py\n--- a/x/a.py\n+++ b/x/a.py\n@@ -1 +1 @@\n-a\n+b\n"
            "diff --git a/new.py b/new.py\nnew file mode 100644\n--- /dev/null\n+++ b/new.py\n@@ -0,0 +1 @@\n+z\n"
            "diff --git a/old.py b/moved.py\nsimilarity index 100%\nrename from old.py\nrename to moved.py\n"
            "--- plain/p.py\t2026-03-01\n+++ plain/p.py\t2026-03-02\n")
    assert fresh.patch_paths(text) == ["x/a.py", "new.py", "old.py", "moved.py", "plain/p.py"]


def test_diff_warns_when_a_patch_brings_the_cause_back(tmp_path):
    w = World(tmp_path, n=3)
    con = w.con()
    res = fresh.diff(con, make_patch("f1.py", "value = 1", "x = 'BUG1'"), w.code)
    assert [x["id"] for x in res["warnings"]] == ["e1"] and res["warnings"][0]["paths"] == ["f1.py"]
    assert res["warnings"][0]["cause"] == "cause number 1" and res["warnings"][0]["do_not"][0]["approach"] == "wrong try 1"
    assert "WARNING e1" in fresh.diff_text(res) and FIX in fresh.diff_text(res)
    assert (w.code / "f1.py").read_text() == "value = 1\n"                  # the patch went to a scratch copy


def test_diff_is_quiet_for_a_patch_that_does_not_bring_the_cause_back(tmp_path):
    w = World(tmp_path, n=2)
    con = w.con()
    harmless = fresh.diff(con, make_patch("f0.py", "value = 0", "# a comment"), w.code)
    assert harmless["warnings"] == [] and harmless["considered"] == 1
    (w.code / "other.py").write_text("a\n")
    elsewhere = fresh.diff(con, make_patch("other.py", "a", "BUG0"), w.code)  # BUG0 in a file no entry covers
    assert elsewhere["warnings"] == [] and elsewhere["considered"] == 0
    assert "touches nothing" in fresh.diff_text(elsewhere)


def test_diff_does_not_blame_a_patch_for_a_cause_that_was_already_here(tmp_path):
    w = World(tmp_path, n=1)
    (w.code / "f0.py").write_text("value = 0  # BUG0\n")
    res = fresh.diff(w.con(), make_patch("f0.py", "value = 0  # BUG0", "# more"), w.code)
    assert res["warnings"] == [] and res["already_present"] == ["e0"]


def test_diff_ignores_entries_that_are_not_verified(tmp_path):
    w = World(tmp_path, n=1)
    con = w.con(readonly=False)
    w.put(con, 0, status="provisional")                                   # same id: ignored by fold
    con.close()
    (w.code / "f5.py").write_text("v = 5\n")
    con = w.con(readonly=False)
    w.put(con, 5, status="provisional")
    store.rebuild(con)
    con.close()
    res = fresh.diff(w.con(), make_patch("f5.py", "v = 5", "BUG5"), w.code)
    assert res["warnings"] == [] and res["considered"] == 0
    con = w.con(readonly=False)
    store.append(con, "e0", "suspect", "t", {})
    store.rebuild(con)
    con.close()
    assert fresh.diff(w.con(), make_patch("f0.py", "value = 0", "BUG0"), w.code)["warnings"] == []


def test_diff_with_a_patch_that_does_not_apply_is_an_error(tmp_path):
    w = World(tmp_path, n=1)
    with pytest.raises(store.StoreError, match="does not apply"):
        fresh.diff(w.con(), make_patch("f0.py", "nothing like this line", "BUG0"), w.code)


def test_diff_check_that_cannot_answer_is_unchecked_not_a_warning(tmp_path):
    w = World(tmp_path, n=1, check="exit 2")
    res = fresh.diff(w.con(), make_patch("f0.py", "value = 0", "BUG0"), w.code)
    assert res["warnings"] == [] and res["unchecked"] == ["e0"]


def test_m6_planted_changes_are_all_warned_and_unrelated_ones_almost_never(tmp_path):
    n = 10
    w = World(tmp_path, n=n)
    for name in ("g.py", "h.py"):
        (w.code / name).write_text("a = 1\n")
    con = w.con()
    planted = [make_patch("f%d.py" % i, "value = %d" % i, "x = 'BUG%d'" % i) for i in range(n)]
    unrelated = (
        [make_patch("g.py", "a = 1", "b = 'BUG%d'" % i) for i in range(n)] +      # a file nothing covers
        [make_patch("f%d.py" % i, "value = %d" % i, "# tidy") for i in range(n)] +  # a covered file, no cause
        [make_patch("h.py", "a = 1", "# note")] * n)
    warned = [bool(fresh.diff(con, p, w.code)["warnings"]) for p in planted]
    false = [bool(fresh.diff(con, p, w.code)["warnings"]) for p in unrelated]
    assert all(warned), warned
    assert sum(false) <= len(unrelated) // 10, false


def test_diff_command_exit_codes_and_stdin(tmp_path):
    w = World(tmp_path, n=1)
    bad = make_patch("f0.py", "value = 0", "BUG0")
    out = run_mem("--db", str(w.db), "diff", "-", "--workdir", str(w.code), input=bad)
    assert out.returncode == 1 and "WARNING e0" in out.stdout
    good = tmp_path / "ok.patch"
    good.write_text(make_patch("f0.py", "value = 0", "# fine"))
    ok = run_mem("--db", str(w.db), "diff", str(good), "--workdir", str(w.code), "--json")
    assert ok.returncode == 0 and json.loads(ok.stdout)["warnings"] == []
    assert run_mem("--db", str(w.db), "diff", str(tmp_path / "none.patch")).returncode == 2
    broken = run_mem("--db", str(w.db), "diff", "-", "--workdir", str(w.code), input=make_patch("f0.py", "zzz", "q"))
    assert broken.returncode == 1 and "does not apply" in broken.stderr


# --- the commands -------------------------------------------------------------------------------------

def test_mem_help_lists_refresh_check_and_diff():
    out = run_mem("--help")
    assert out.returncode == 0 and all(w in out.stdout for w in ("refresh", "check", "diff", "rebuild"))


def test_cli_refresh_then_check_record_round_trip(tmp_path):
    w = World(tmp_path, n=2, bug=True)
    w.commit_change(1, "value = 1  # BUG1 again\n")
    r = run_mem("--db", str(w.db), "refresh", "--workdir", str(w.code))
    assert r.returncode == 0 and json.loads(r.stdout)["newly_suspect"] == ["e1"]
    assert w.status("e1") == "suspect"
    c = run_mem("--db", str(w.db), "check", "e1", "--workdir", str(w.code), "--record")
    assert c.returncode == 1 and json.loads(c.stdout)["recorded"]            # exit 1: the cause is present
    assert w.status("e1") == "verified"
    assert run_mem("--db", str(w.db), "check", "nope", "--workdir", str(w.code)).returncode == 1
    assert run_mem("--db", str(tmp_path / "none.db"), "refresh").returncode == 1


# --- M6 on the real bank's patches --------------------------------------------------------------------

def sib_files(patch_text):
    return fresh.patch_paths(patch_text)


@pytest.mark.skipif(not ((BANK / "manifest").is_dir() and (CLINIC / ".git").exists()), reason="bank not present")
def test_m6_on_real_bank_patches(tmp_path):
    """One entry per sibling: its footprint is the files its bug.patch touches in clinic-lite v0, and its check
    fires when every line the bug adds is present. Planted: the sibling's own bug.patch. Unrelated: its own
    fix.patch and dead_end.patch, and bug patches from other families."""
    v0 = tmp_path / "v0"
    v0.mkdir()
    gate.export(CLINIC, "v0", v0)
    checker = tmp_path / "chk.py"
    checker.write_text(
        "import json, sys\n"
        "sig = json.load(open(sys.argv[1]))\n"
        "sys.exit(1 if all(l in open(p).read().splitlines() for p, l in sig) else 0)\n")
    sibs = []
    for mf in sorted((BANK / "manifest").glob("*.json")):
        m = json.loads(mf.read_text())
        if m["kind"] in ("test", "calibration"):
            sibs += [(m["family"], s["dir"]) for s in m["siblings"][:2]]
    sibs = sibs[:30]
    db = tmp_path / "bank.db"
    con = store.create(db)
    patches = {}
    for family, d in sibs:
        sd = BANK / d
        bug = (sd / "bug.patch").read_text()
        added = []
        cur = None
        for line in bug.splitlines():
            if line.startswith("+++ "):
                cur = line[4:].split("\t")[0][2:]
            elif line.startswith("+") and not line.startswith("+++") and line[1:].strip():
                added.append((cur, line[1:]))
        files = sib_files(bug)
        sig = tmp_path / ("sig-%s.json" % d.replace("/", "-"))
        sig.write_text(json.dumps(added))
        eid = "b-" + d.replace("/", "-")
        template = "E   %s: %s" % (family, d)
        body = {"symptom": template, "template": template, "cause": family, "fix": "see fix.patch",
                "author_model": "m", "control_bad": "x", "control_good": "y",
                "check_cmd": "%s %s %s" % (sys.executable, checker, sig),
                "footprint": [{"path": f, "sha256": fresh.sha256_file(v0 / f)} for f in files]}
        store.append(con, eid, "recorded", "t", body)
        store.append(con, eid, "check_passed", "t", {})
        store.append(con, eid, "reviewed", "r", {"reviewer": "claude-fable-5-2", "verdict": "upheld"})
        patches[eid] = {"bug": bug, "fix": (sd / "fix.patch").read_text(), "dead": (sd / "dead_end.patch").read_text()}
    store.rebuild(con)
    con.close()
    ro = store.connect(db, readonly=True)
    warned = [eid for eid, p in patches.items()
              if eid in [w["id"] for w in fresh.diff(ro, p["bug"], v0)["warnings"]]]
    assert warned == list(patches), "own bug.patch not warned: %s" % sorted(set(patches) - set(warned))
    unrelated = []
    for eid, p in patches.items():
        # fix.patch and dead_end.patch are written against the buggy tree, so build that first
        buggy = tmp_path / ("buggy-" + eid)
        buggy.mkdir()
        fresh.snapshot(v0, buggy)
        assert fresh.apply_patch(p["bug"], buggy) == ""
        for kind in ("fix", "dead"):
            res = fresh.diff(ro, p[kind], buggy)
            unrelated.append(eid in [w["id"] for w in res["warnings"]])
    assert len(unrelated) == 2 * len(patches)
    assert sum(unrelated) <= len(unrelated) // 10, "%d false warnings in %d" % (sum(unrelated), len(unrelated))
