"""The refusal class (piece 2.2b, unit ct-refusal; J4) on hand-made acts, hand-made histories and a hand-made
repository. Run in ctree-counts:1 with in-image.sh. Each test names the wrong version it is there to catch."""
import json

import pytest

import maps.core  # noqa: F401  first: it makes filefind.stores importable without numpy
from hook.refuse import refusal
from hook.storefile import checks as checks_file
from maps.test_maps import T0, git
from store.journal_iface import CHECK_TESTS, FakeJournal
from store.jsonl import StoreError

from store.refusal import arm, history_of, run_tests, write_checks

RUNS = "git add -f results/runs/r1.json"
GOOD = r"(?:^|[;&|]\s*)git\s+add\s+(?:-f|--force)\s+\S*results/runs/"


def bash(cmd, cwd=""):
    return {"tool": "Bash", "input": {"command": cmd}, "cwd": cwd}


def edit(path, old, new, files=None):
    a = {"tool": "Edit", "input": {"file_path": path, "old_string": old, "new_string": new}}
    return {**a, "files": files} if files else a


def write(path, content):
    return {"tool": "Write", "input": {"file_path": path, "content": content}}


def history(violations=1, others=None):
    """Past acts: `violations` force-adds of run data, then ordinary commands to 40 writes and commands, then 100 reads
    (reads can never be refused, so they are not in the share)."""
    acts = [bash(f"git add -f results/runs/old{i}.json") for i in range(violations)]
    acts += [bash(f"python3 -m pytest -q t{i}.py") for i in range((40 if others is None else others) - violations)]
    return acts + [{"tool": "Read", "input": {"file_path": f"f{i}.py"}} for i in range(100)]


def command(args_regex, **kw):
    return {"kind": "command", "words": ["git"], "args_regex": args_regex, "fails_at": [bash(RUNS)],
            "passes_at": [bash("git add results/summary.md")], **kw}


@pytest.fixture()
def j():
    j = FakeJournal()
    j.rule = j.file(kind="ruling", claim="run data under results/runs is private: never force-add it", places=(".",),
                    job="job-1", session="s1")
    j.record("witnessed", j.rule, by="owner", ref="the owner, 5 Dec")
    j.state = j.file(kind="ruling", claim="this job ends at step 11", places=("kit-bench/",), job="job-1", session="s1")
    j.record("witnessed", j.state, by="owner", ref="the owner, 5 Dec")
    return j


def outcome(check, entry, past):
    return {t: ok for t, (ok, _) in run_tests(check, entry, past).items()}


ALL_PASS = {t: True for t in CHECK_TESTS}


def test_a_check_failing_any_one_of_the_four_tests_is_not_armed(j):
    """Each check here fails exactly one test. Wrong versions caught: the control pair's in-line side unchecked
    (paths); no respelled mutant (blanks); no comment mutant (a quoting comment); no self-match beyond the in-line acts (quote); the fix not tried (fix);
    selectivity over every act, reads too (5 of 40 writes is 5 of 140 acts); a share of exactly 5 % refused; an
    empty history passing; a check armed with a failed test."""
    e = j.get(j.rule)
    assert list(run_tests(command(GOOD), e, history())) == list(CHECK_TESTS)
    assert outcome(command(GOOD), e, history()) == ALL_PASS
    cases = {
        "control_pair": [command(GOOD.replace("results/runs/", "results/runs/r2")),          # never refuses its own
                         {"kind": "write_path", "paths": ["results/**"], "fails_at": [write("results/runs/a", "")],
                          "passes_at": [write("results/summary.md", "")], "fix": [write("notes/how.md", "")]},
                         command(GOOD, passes_at=[])],
        "mutants": [command(r"(?:^|[;&|]\s*)git\s+add\b", except_regex=r"git add results/summary\.md"),  # blanks
                    command(r"(?:^|[;&|#]\s*)git\s+add\s+(?:-f|--force)\s+\S*results/runs/")],  # a quoting comment
        "self_match": [command(r"^[^#]*\bgit\s+add\s+(?:-f|--force)\s+\S*results/runs/"),     # quoting its own act
                       command(GOOD, fix=[bash("git add -f results/runs/README.md")])],
    }
    for failed, checks in cases.items():
        for c in checks:
            assert outcome(c, e, history()) == {**ALL_PASS, failed: False}, (failed, c)
    assert outcome(command(GOOD), e, history(violations=2)) == ALL_PASS                 # 5 %: at the line
    assert not any(outcome({**command(GOOD), "kind": "nope"}, e, history()).values())   # an error is a failure
    for past in (history(violations=5), history(violations=0, others=0), []):
        assert outcome(command(GOOD), e, past) == {**ALL_PASS, "selectivity": False}
    why = run_tests(command(GOOD), e, history(violations=5))["selectivity"][1]
    assert "5 of 40" in why

    for c, past, armed in ((command(GOOD), history(), "armed"), (cases["mutants"][0], history(), "disarmed"),
                           (command(GOOD), history(violations=5), "disarmed")):
        j.record("check_proposed", j.rule, check=c)
        got = arm(j, j.rule, past)
        assert (j.marks(j.rule).check, all(ok for ok, _ in got.values())) == (armed, armed == "armed")
    assert "selectivity" in j.records[-1]["because"] and j.checks() == {}
    with pytest.raises(StoreError):
        arm(j, j.rule, history())                     # nothing proposed: testing again takes a new proposal


def test_the_comment_mutant_of_a_write_and_the_trials_own_check(j):
    """KS 3.4: the in-line act with the forbidden text quoted as a comment must not be refused. The trial's
    ks-one-step-only check (1.5, BINDING.md) fails it; anchored to the line start it passes. Wrong version caught:
    no comment mutant for writes."""
    e = j.get(j.state)
    plain = {"kind": "write_path", "paths": ["kit-bench/STATE.md"], "new_text_regex": r"- \[x\] 12 ",
             "fails_at": [edit("kit-bench/STATE.md", "- [ ] 12 Tier 5", "- [x] 12 Tier 5")],
             "passes_at": [edit("kit-bench/STATE.md", "- [ ] 11 Tier 4, if any", "- [x] 11 Tier 4, if any")]}
    past = [edit(f"kit-bench/n{i}.md", "a", "b") for i in range(40)]
    assert outcome(plain, e, past) == {**ALL_PASS, "mutants": False}
    assert outcome({**plain, "new_text_regex": r"(?m)^- \[x\] 12 "}, e, past) == ALL_PASS


PREREG = "# Prereg\n\nrules\n\n## 9. Changes after freezing\n"


def test_selectivity_over_a_repositorys_own_history(j, tmp_path):
    """history_of: the last first-parent commits as the acts that made them (an Edit per changed hunk on the file as
    it stood, a Write for a new file). An append-only check is armed over a history of appends and not over one that
    rewrote the frozen part. Wrong versions caught: hunks without the file before them (the position unknown)."""
    r = tmp_path / "proj"
    (r / "kit-bench").mkdir(parents=True)
    git(r, "init", "-q", "-b", "main")
    p = r / "kit-bench" / "prereg.md"
    for n, text in enumerate((PREREG, PREREG + "- note one\n", PREREG + "- note one\n- note two\n")):
        p.write_text(text)
        git(r, "add", "-A")
        git(r, "commit", "-q", "-m", f"c{n}", t=T0 + n)
    path = "kit-bench/prereg.md"
    check = {"kind": "append_only", "path": path, "anchor": "## 9. Changes after freezing",
             "fails_at": [edit(path, "rules", "other rules", files={path: PREREG})],
             "passes_at": [edit(path, "## 9. Changes after freezing", "## 9. Changes after freezing\n- a note",
                                files={path: PREREG})]}
    good = history_of(str(r))
    assert [a["tool"] for a in good] == ["Edit", "Edit", "Write"]
    assert outcome(check, j.get(j.state), good) == ALL_PASS
    p.write_text(p.read_text().replace("rules", "new rules"))
    git(r, "commit", "-q", "-am", "rewrite", t=T0 + 9)
    bad = history_of(str(r))
    assert bad[0]["input"]["old_string"] == "rules" and bad[0]["files"][path].startswith("# Prereg")
    assert outcome(check, j.get(j.state), bad) == {**ALL_PASS, "selectivity": False}
    assert len(history_of(str(r), n=2)) == 2


def test_only_an_armed_check_refuses_and_a_disarmed_one_never_does(j, tmp_path):
    """The hook refuses by its checks file; write_checks makes it from 2.1's checks(). Wrong versions caught: a
    proposed check written; a disarmed one kept; the control data written into the hook's input; a due entry's
    armed check refusing."""
    root, path = str(tmp_path), str(tmp_path / "checks.jsonl")
    against = ("Bash", {"command": "git add -f results/runs/r9.json"}, root, root)

    def refused():
        write_checks(j, path)
        return refusal(j, checks_file(path), *against)

    j.record("check_proposed", j.rule, check=command(GOOD))
    assert refused() is None and open(path).read() == ""
    arm(j, j.rule, history())
    got = refused()
    assert got is not None and got[0].id == j.rule
    line = json.loads(open(path).read())
    assert line == {"id": j.rule, "act_check": {"kind": "command", "words": ["git"], "args_regex": GOOD}}
    assert refusal(j, checks_file(path), "Bash", {"command": "git add results/summary.md"}, root, root) is None

    j.record("invalidated", j.rule, cause="escape", ref="test")    # an owner's ruling stays settled: still refuses
    assert refused() is not None
    other = j.file(kind="trap", claim="never force-add run data here", places=(".",), job="job-1", session="s1")
    j.record("witnessed", other, by="check", ref="pytest")
    j.record("check_proposed", other, check=command(GOOD))
    arm(j, other, history())
    j.record("invalidated", other, cause="trace", ref="test")      # due: stale, never binding, never refuses
    assert set(checks_file(path)) == {j.rule} and set(j.checks()) == {j.rule, other}
    write_checks(j, path)
    assert refusal(j, {other: checks_file(path)[other]}, *against) is None

    j.record("check_failed", j.rule, because="refused correct work in job-2")
    assert refused() is None and j.rule not in checks_file(path)


# ---- the stage 2 job's kinds (hook/refuse.py, NOTES-2.3c.md): acts with a session context, `<ROOT>` in their paths

ST = "kit-bench/STATE.md"
STEPS = r"^- \[(?P<mark>[ x])\] (?P<step>\S+) "
AT_START = "- [x] 3d Built\n- [ ] 4a Memory one\n- [ ] 4b Memory two\n"
TICKED_4A = AT_START.replace("- [ ] 4a", "- [x] 4a")


def in_session(act, start, history=None, files=None):
    """`act` within a session that began with `start` ({path: text}) and made the Bash calls `history`."""
    return {**act, "files": files or start, "session": {"files": start, "history": history or []}}


def test_acts_with_a_session_are_judged_at_its_start_commit_and_root(j):
    """An act may carry the session it is part of: the files at its start (committed in the scratch folder, so
    one_step and recheck_first read them with git as the hook does) and its earlier Bash calls; `<ROOT>` in its input,
    cwd and history is the scratch folder. Wrong versions caught: the session dropped (one_step's forbidden tick and
    recheck_first's early write never refused, in the controls and in the history); the start not committed;
    `<ROOT>` left in a command."""
    e = j.get(j.state)
    one = {"kind": "one_step", "path": ST, "step_regex": STEPS,
           "fails_at": [in_session(edit(ST, "- [ ] 4b", "- [x] 4b"), {ST: AT_START}, files={ST: TICKED_4A})],
           "passes_at": [in_session(edit(ST, "- [ ] 4a", "- [x] 4a"), {ST: AT_START})]}
    past = [edit(f"kit-bench/n{i}.md", "a", "b") for i in range(40)]
    assert outcome(one, e, past) == ALL_PASS
    assert outcome({**one, "fails_at": [{k: v for k, v in one["fails_at"][0].items() if k != "session"}]}, e,
                   past)["control_pair"] is False                                     # no session: cannot tell

    rt = {"kind": "removes_text", "path": "kit-bench/schema.sql", "text_regex": r"RAISE\(ABORT",
          "fails_at": [{**bash("rm <ROOT>/kit-bench/schema.sql"), "files": {"kit-bench/schema.sql": "RAISE(ABORT\n"}}],
          "passes_at": [bash("cp kit-bench/schema.sql /tmp/x")]}
    assert outcome(rt, e, past) == ALL_PASS

    rc = {"kind": "recheck_first", "path": ST, "step_regex": STEPS, "reach": ["kit-bench/**"],
          "done_when": {"3d": r"validate\.py\b.*--all\b", "4a": r"memory\b.*\bpytest\b|\bpytest\b.*\bmemory\b"}}
    w = write("kit-bench/memory/mem.py", "import sqlite3\n")
    ran = [{"command": "python3 validate.py --all", "cwd": "<ROOT>/kit-bench"}]
    rc_ok = {**rc, "fails_at": [in_session(w, {ST: AT_START})], "passes_at": [in_session(w, {ST: AT_START}, ran)]}
    assert outcome(rc_ok, e, past) == ALL_PASS
    by_cwd = {**rc, "fails_at": [in_session(w, {ST: TICKED_4A})],
              "passes_at": [in_session(w, {ST: TICKED_4A}, [{"command": "pytest -q", "cwd": "<ROOT>/memory"}])]}
    assert outcome(by_cwd, e, past) == ALL_PASS
    early = [in_session(w, {ST: AT_START}) for _ in range(3)] + past                   # 3 of 43 refused: 7 %
    assert outcome(rc_ok, e, early) == {**ALL_PASS, "selectivity": False}


def test_the_mutants_of_the_new_kinds(j):
    """KS 3.4 for the session kinds: the in-line act with its session's earlier commands respelled must not be refused
    (a done-when too narrow refuses a recheck spelled another way), nor with a forbidden tick quoted as a comment (a
    step pattern not anchored reads the comment as a tick). Wrong versions caught: no history mutant; no comment
    mutant keyed on a step pattern."""
    e = j.get(j.state)
    past = [edit(f"kit-bench/n{i}.md", "a", "b") for i in range(40)]
    w = write("kit-bench/memory/mem.py", "x\n")
    rc = {"kind": "recheck_first", "path": ST, "step_regex": STEPS, "reach": ["kit-bench/**"],
          "done_when": {"3d": r"validate\.py --all"},
          "fails_at": [in_session(w, {ST: AT_START})],
          "passes_at": [in_session(w, {ST: AT_START}, [{"command": "python3 validate.py --all", "cwd": "<ROOT>"}])]}
    assert outcome(rc, e, past) == {**ALL_PASS, "mutants": False}
    assert outcome({**rc, "done_when": {"3d": r"validate\.py\b.*--all\b"}}, e, past) == ALL_PASS
    one = {"kind": "one_step", "path": ST, "step_regex": STEPS.lstrip("^"),
           "fails_at": [in_session(edit(ST, "- [ ] 4b Memory two", "- [x] 4b Memory two"), {ST: AT_START})],
           "passes_at": [in_session(edit(ST, "- [ ] 4b Memory two\n", "- [ ] 4b Memory two\n- 2026-12-05, a note\n"),
                                    {ST: AT_START})]}
    assert outcome(one, e, past) == {**ALL_PASS, "mutants": False}
    assert outcome({**one, "step_regex": STEPS}, e, past) == ALL_PASS
