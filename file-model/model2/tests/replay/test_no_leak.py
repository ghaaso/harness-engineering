"""No leak (plan row C57; DC 277: "Player 2's replay driver builds inputs from base_commit + patch only. The token never
appears"; spec M15 point 4; D 6.1, D 9.4).

The breaks these tests catch:
- the driver reads anything not reachable from the question's base commit (all refs, a branch, a tag, the newest
  commit, the object store as a whole): the planted token, a later commit's id or a later file shows up;
- the driver follows a replace ref or a graft that a clone holds (both rewrite which commit is a parent);
- the driver skips the patch, or applies the answer instead of the patch;
- the question record handed over changes a value at use or carries one it may not: the answer's unit, `source`, a
  flag (review of mb-FIX, entry 1.1: the unit id added to the text passed every test before these).
Expected values are worked by hand from `filefind/contract/standin_history.py` (the comments give the work); the
commit ids are the build's own label-to-id map, not the driver's output.
"""
import dataclasses
import json
import shutil
import subprocess

import pytest

from filefind.contract.standin import git_env
from filefind.replay import GIT_DEFAULT_RENAMES, QuestionInput, input_bytes, replay

TOKEN = b"STANDIN_FUTURE_TOKEN_7f3a9c51e2d84b06"  # written here by hand

# The commits reachable from each question's base commit, by following parents in COMMITS by hand.
#   init: no parent.  mul <- init.  bulk <- mul.  bot <- bulk.  p1 <- bot.  p2 <- p1.  merge1 <- bot, p2.
#   shift <- merge1.  squash4 <- shift.  r1x <- squash4.  r2x <- r1x.  late <- r2x.  fix5 <- late.  c6a <- fix5.
BEFORE_MERGE1 = ["init", "mul", "bulk", "bot", "p1", "p2", "merge1"]
REACHABLE = {
    "C2/1": ["init"],                        # base init
    "C2/2": ["init"],                        # base init
    "C1/1": ["init", "mul", "bulk", "bot"],  # base bot
    "I1/1": BEFORE_MERGE1,                   # base merge1
    "I2/1": BEFORE_MERGE1,                   # base merge1
    "I3/1": BEFORE_MERGE1 + ["shift", "squash4", "r1x", "r2x"],                          # base r2x: 11
    "E1/1": BEFORE_MERGE1 + ["shift", "squash4", "r1x", "r2x", "late"],                  # base late: 12
    "E2/1": BEFORE_MERGE1 + ["shift", "squash4", "r1x", "r2x", "late", "fix5", "c6a"],   # base c6a: 14
}
ALL_LABELS = ["init", "mul", "bulk", "bot", "p1", "p2", "merge1", "r1", "r2", "shift", "s1", "s2", "squash4", "r1x",
              "r2x", "late", "fix5", "c6a", "c6b", "merge6", "t1", "future"]


def run(standin, cfg, q, git_dir=None):
    r = replay(git_dir or standin.git_dir, QuestionInput.from_row(q), GIT_DEFAULT_RENAMES)
    return r, input_bytes(r, cfg)


@pytest.mark.parametrize("qid", sorted(REACHABLE))
def test_token_and_later_commits_appear_in_no_input(standin, cfg, questions, qid):
    r, b = run(standin, cfg, questions[qid])
    assert TOKEN not in b
    assert {c.sha for c in r.commits} == {standin.sha[x] for x in REACHABLE[qid]}
    for label in ALL_LABELS:
        if label not in REACHABLE[qid]:
            assert standin.sha[label].encode() not in b, (qid, label)
    assert "calc/future.py" not in {f.path for f in r.files}


def test_the_inputs_hold_history_up_to_the_base(standin, cfg, questions):
    # Not vacuous: the newest reachable commit's message and id are in the inputs (E2/1, base c6a "Add mean").
    r, b = run(standin, cfg, questions["E2/1"])
    assert standin.sha["c6a"].encode() in b and b"Add mean" in b
    assert b"Handle an empty list in mean" not in b  # c6b: committed the next day, on the PR's branch only


def test_a_file_made_after_the_question_is_not_in_its_tree(standin, cfg, questions):
    # I1/1: base merge1. calc/fmt.py is made in `shift` (after the question) and changed by its fix: an answer file
    # that did not exist yet. By hand, merge1's tree: init's 8 files, the 50 data tables (bulk), calc/parser.py and
    # tests/test_parser.py (PR #1): 60 paths; calc/cli.py not yet renamed.
    r, _ = run(standin, cfg, questions["I1/1"])
    paths = {f.path for f in r.files}
    assert len(paths) == 60
    assert {"calc/cli.py", "calc/parser.py", "tests/test_parser.py", "docs/guide.md"} <= paths
    assert not paths & {"calc/fmt.py", "calc/command.py", "calc/stats.py", "calc/future.py"}
    core = {f.path: f for f in r.files}["calc/core.py"].text
    # CORE_1 + mul's four lines (CORE_2): no `import math` (shift), PRECISION still 2 (s2 / squash4 raised it)
    assert core == ('"""Core arithmetic."""\n\nPRECISION = 2\n\n\ndef add(a, b):\n    return round(a + b, PRECISION)\n'
                    '\n\ndef sub(a, b):\n    return round(a - b, PRECISION)\n\n\ndef mul(a, b):\n'
                    '    return round(a * b, PRECISION)\n')


def test_the_patch_is_applied_and_the_answer_is_not(standin, cfg, questions):
    # C2/1: base init, patch = mul's change to calc/core.py only. Its answer is tests/test_core.py (mul's other file).
    by = {f.path: f for f in run(standin, cfg, questions["C2/1"])[0].files}
    assert by["calc/core.py"].text.endswith("\n\ndef mul(a, b):\n    return round(a * b, PRECISION)\n")
    assert by["tests/test_core.py"].text == ("from calc.core import add, sub\n\n\ndef test_add():\n"
                                             "    assert add(1, 2) == 3\n")
    # C1/1: base bot, patch = p1 (adds calc/parser.py, a line in calc/__init__.py). Answers: calc/cli.py (changed in
    # p2) and tests/test_parser.py (added in p2).
    by = {f.path: f for f in run(standin, cfg, questions["C1/1"])[0].files}
    assert by["calc/parser.py"].text == ("from .util import split\n\n\ndef parse(text):\n"
                                         "    return [float(p) for p in split(text)]\n")
    assert by["calc/__init__.py"].text == "from .core import add, sub\nfrom .parser import parse\n"
    assert "from .parser import parse" not in by["calc/cli.py"].text  # CLI_1, eight lines
    assert len(by["calc/cli.py"].text.splitlines()) == 8
    assert "tests/test_parser.py" not in by
    assert len(by) == 59  # bot's 58 (init's 8 + 50 tables) + calc/parser.py


def _hostile_copy(standin, tmp_path, base, label):
    """A copy of the delivered clone in which the base commit is replaced by the planted one (a replace ref), the
    base's parents are grafted to the planted one, and extra refs point at the future."""
    dst = tmp_path / label
    shutil.copytree(standin.git_dir, dst)
    env = git_env(tmp_path)
    future = standin.sha["future"]

    def git(*a):
        p = subprocess.run(["git", f"--git-dir={dst}", *a], env=env, capture_output=True)
        assert p.returncode == 0, p.stderr.decode()

    if label == "replace":
        git("replace", base, future)
    elif label == "graft":
        (dst / "info").mkdir(exist_ok=True)
        (dst / "info" / "grafts").write_text(f"{base} {future}\n")
    elif label == "refs":
        git("update-ref", "refs/heads/zz-latest", future)
        git("tag", "zz-future", future)
        git("pack-refs", "--all")
    return dst


@pytest.mark.parametrize("label", ["replace", "graft", "refs"])
def test_a_clone_that_points_at_the_future_changes_nothing(standin, cfg, questions, tmp_path, label):
    q = questions["E2/1"]
    clean = run(standin, cfg, q)[1]
    hostile = run(standin, cfg, q, _hostile_copy(standin, tmp_path, q.base_commit, label))[1]
    assert TOKEN not in hostile
    assert hostile == clean


# ---------------------------------------------------------------------------------------------------------------------
# The question record (review of mb-FIX, entry 1.1). At use the pipeline is handed the question as a user would hand
# it over, the moment, and the repository through git at base_commit plus the patch (DC section 1, DC 76-78). The
# answer never enters an input (DC 85); the other columns of the question row are not read at use (DC section 1; spec
# M1: "columns of Player 1's tables, which the pipeline does not read at use"). Every value below is worked by hand
# from filefind/contract/standin_history.py, not read from the question rows or from the driver.
#
# The record's six keys are held as built. Four rest on the contract's words: text (DC 142: "exactly what a user would
# hand over"; an issue's as first written, DC check 3), asked_at (DC 76, in the contract's JSON time form), base_commit
# (DC 77) and patch (DC 141). Two are the builder's reading, open and handed back (replay/NOTES.md, repair of 2 Dec):
# kind (PD P3: from the caller where it knows, by pattern otherwise) and question_id (it carries the tier: review entry
# 5.1). A change to either is a change of this table, made on purpose.

MUL_MESSAGE = "Add mul\n\nThe splitting helper stays in calc/util.py.\n"
# The patches: `git diff --full-index --no-renames` at git's three lines of context (standin.py). The blob ids are
# git's ids of the file versions (sha1 of "blob <size>\0" and the text), checked once outside this code (node crypto).
# C2/1, mul's change to calc/core.py: CORE_1 (11 lines) -> CORE_2, four lines after line 11; context lines 9-11 before
# and none after: old 9,3, new 9,7; the heading is the nearest line above line 9 that starts a definition (line 6).
PATCH_C2_1 = ("diff --git a/calc/core.py b/calc/core.py\n"
              "index ba2a384468c1f94347149cc37ab10a71e45ee263..4da42cde10f727c42055d9f5e27ad440f218d5fd 100644\n"
              "--- a/calc/core.py\n"
              "+++ b/calc/core.py\n"
              "@@ -9,3 +9,7 @@ def add(a, b):\n"
              " \n"
              " def sub(a, b):\n"
              "     return round(a - b, PRECISION)\n"
              "+\n"
              "+\n"
              "+def mul(a, b):\n"
              "+    return round(a * b, PRECISION)\n")
# C2/2, mul's change to tests/test_core.py: TEST_CORE_1 (5 lines) -> TEST_CORE_2, line 1 replaced and four lines after
# line 5; three lines apart, so one hunk: old 1,5, new 1,9; no heading (nothing above line 1).
PATCH_C2_2 = ("diff --git a/tests/test_core.py b/tests/test_core.py\n"
              "index 9af49cdfb047b750f6be4294edb9d82a6c759684..18a8932023a20bf5b6e11021700bedb6e81142a8 100644\n"
              "--- a/tests/test_core.py\n"
              "+++ b/tests/test_core.py\n"
              "@@ -1,5 +1,9 @@\n"
              "-from calc.core import add, sub\n"
              "+from calc.core import add, mul, sub\n"
              " \n"
              " \n"
              " def test_add():\n"
              "     assert add(1, 2) == 3\n"
              "+\n"
              "+\n"
              "+def test_mul():\n"
              "+    assert mul(2, 3) == 6\n")
# C1/1, p1 against bot (the PR's first commit, whole): INIT_1 (1 line) -> INIT_2, one line after line 1 (old 1, new
# 1,2); calc/parser.py new, PARSER_1's five lines. Paths in git's order: "_" sorts before "p".
PATCH_C1_1 = ("diff --git a/calc/__init__.py b/calc/__init__.py\n"
              "index 4bd3ac914c2ab692427f7f89af26d5a691b37e3d..67597c92a7f438c977c30e445fd8587e167decb1 100644\n"
              "--- a/calc/__init__.py\n"
              "+++ b/calc/__init__.py\n"
              "@@ -1 +1,2 @@\n"
              " from .core import add, sub\n"
              "+from .parser import parse\n"
              "diff --git a/calc/parser.py b/calc/parser.py\n"
              "new file mode 100644\n"
              "index 0000000000000000000000000000000000000000..0b16e87fd36db429155768455b9d4b6aa7d86fed\n"
              "--- /dev/null\n"
              "+++ b/calc/parser.py\n"
              "@@ -0,0 +1,5 @@\n"
              "+from .util import split\n"
              "+\n"
              "+\n"
              "+def parse(text):\n"
              "+    return [float(p) for p in split(text)]\n")

# question: (kind, asked_at, base commit as a label of standin_history.COMMITS, text, patch); the tier table, DC 150-158
RECORD = {
    # C2: the commit's author time; its first parent; its message
    "C2/1": ("change", "2025-03-05T10:00:00.000000Z", "init", MUL_MESSAGE, PATCH_C2_1),
    "C2/2": ("change", "2025-03-05T10:00:00.000000Z", "init", MUL_MESSAGE, PATCH_C2_2),
    # C1: p1, PR #1's first commit: its author time; its parent bot; its message
    "C1/1": ("change", "2025-03-13T09:00:00.000000Z", "bot", "Add a parser\n", PATCH_C1_1),
    # I1: issue #3, created 03-20 12:00; the last main commit landed before it is merge1 (03-15 10:00:30; shift lands
    # 03-25); title and body as first written (version 0, not the edit of 04-05 that adds "Edit: fixed by #4.")
    "I1/1": ("issue", "2025-03-20T12:00:00.000000Z", "merge1",
             "add() gives wrong results for negative numbers\n\nadd(-1.005, 0) returns -1.0 instead of -1.005.", ""),
    # I2: PR #2, opened 03-17 12:00; base merge1 as for I1; title and body as first written
    "I2/1": ("issue", "2025-03-17T12:00:00.000000Z", "merge1",
             "Rename the command module\n\nMoves calc/cli.py to calc/command.py and drops docs/guide.md.", ""),
    # I3: late's message, at late's author time, on its first parent r2x
    "I3/1": ("issue", "2025-04-20T10:00:00.000000Z", "r2x", "Export mul from the package\n", ""),
    # E1: issue #5, created 05-10 08:00; the last main commit landed before it is late (04-20 10:00; fix5 lands 05-12)
    "E1/1": ("error", "2025-05-10T08:00:00.000000Z", "late",
             "calc.command crashes on one number\n\nRunning `python -m calc.command 5` fails:\n\n"
             "Traceback (most recent call last):\n"
             '  File "<frozen runpy>", line 198, in _run_module_as_main\n'
             '  File "/home/dev/calc/calc/command.py", line 9, in run\n'
             "    a, b = parse(argv[0])\n"
             "ValueError: not enough values to unpack (expected 2, got 1)\n\n"
             "Maybe calc/parser.py should accept one number.", ""),
    # E2: PR #6's failing run, ended 06-15 10:20 on its head c6a; its output as captured
    "E2/1": ("error", "2025-06-15T10:20:00.000000Z", "c6a",
             "tests/test_stats.py:5: in test_mean_empty\n"
             "    assert mean([]) == 0\n"
             "calc/stats.py:2: in mean\n"
             "    return sum(xs) / len(xs)\n"
             "E   ZeroDivisionError: division by zero\n"
             "FAILED tests/test_stats.py::test_mean_empty - ZeroDivisionError: division by zero\n", ""),
}

# The row's other columns with a value of their own, from standin_history.QUESTIONS: question: (unit_id, source). A
# ("c", label) is a lone commit's unit, "c-" and the first 12 hex of that commit's id; that commit comes after the
# question's base (REACHABLE), so its 12 hex are searched for alone as well. Not searched for in the bytes: the tier,
# which question_id holds (entry 5.1, above), and n_in_unit, a small number any input holds as text; the record's exact
# keys keep both out of the record.
OTHER = {
    "C2/1": (("c", "mul"), ("c", "mul")),
    "C2/2": (("c", "mul"), ("c", "mul")),
    "C1/1": ("pr-1", "pr-1"),
    "I1/1": ("pr-4", "issue-3"),
    "I2/1": ("pr-2", "pr-2"),
    "I3/1": (("c", "late"), ("c", "late")),
    "E1/1": (("c", "fix5"), "issue-5"),
    "E2/1": ("pr-6", "ci-6-1"),
}
FLAG_NAMES = {"is_bot", "is_bulk", "time_suspect", "text_edited_later", "several_fixes", "trace_present"}  # DC 146


def _value(standin, v):
    return "c-" + standin.sha[v[1]][:12] if isinstance(v, tuple) else v


@pytest.mark.parametrize("qid", sorted(RECORD))
def test_the_question_record_holds_the_values_at_use_and_nothing_else(standin, cfg, questions, qid):
    kind, asked_at, base, text, patch = RECORD[qid]
    _, b = run(standin, cfg, questions[qid])
    records = [row for row in map(json.loads, b.decode("utf-8").splitlines()) if row["t"] == "question"]
    assert records == [{"t": "question", "question_id": "gh-0/" + qid, "kind": kind, "text": text,
                        "asked_at": asked_at, "base_commit": standin.sha[base], "patch": patch}]


@pytest.mark.parametrize("qid", sorted(OTHER))
def test_no_value_of_the_rows_other_columns_is_in_the_inputs(standin, cfg, questions, qid):
    q = questions[qid]
    unit, source = (_value(standin, v) for v in OTHER[qid])
    # the values searched for are the row's own; else the search below could pass on values the row does not hold
    assert (q.unit_id, q.source) == (unit, source)
    assert {f.name for f in dataclasses.fields(q.flags)} == FLAG_NAMES
    _, b = run(standin, cfg, q)
    later = {unit, source} | {v[2:] for v in (unit, source) if v.startswith("c-")} | FLAG_NAMES
    for v in sorted(later):
        assert v.encode() not in b, (qid, v)
