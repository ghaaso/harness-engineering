"""No leak (plan row C57; DC 277: "Player 2's replay driver builds inputs from base_commit + patch only. The token never
appears"; spec M15 point 4; D 6.1, D 9.4).

The breaks these tests catch:
- the driver reads anything not reachable from the question's base commit (all refs, a branch, a tag, the newest
  commit, the object store as a whole): the planted token, a later commit's id or a later file shows up;
- the driver follows a replace ref or a graft that a clone holds (both rewrite which commit is a parent);
- the driver skips the patch, or applies the answer instead of the patch.
Expected values are worked by hand from `filefind/contract/standin_history.py` (the comments give the work); the
commit ids are the build's own label-to-id map, not the driver's output.
"""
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
