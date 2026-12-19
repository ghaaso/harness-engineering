"""The stand-in fixture's history, written out by hand (spec M15 point 2; DC section 11).

A made-up Python package `calc` with 22 commits. Every file version is written in full below; every answer row's
hunks are worked by hand from these versions (the comments give the work) and are checked against git's own diff by
the landing test (DC check 4). The cases the fixture must hold, and where each one is:

DC 274-276
- three branches (five besides main): feature/parser, feature/cli, fix/issue-3, feature/ci, fix/typo
- a squash merge: PR #4 -> `squash4`; a merge commit: PR #1 -> `merge1` (and PR #6 -> `merge6`)
- a rebase: PR #2, `r1`/`r2` re-made on main as `r1x`/`r2x`
- a rename: calc/cli.py -> calc/command.py (`r1`, `r1x`); an added file: tests/test_parser.py (`p2`); a deleted file:
  docs/guide.md (`r2`, `r2x`)
- a bot commit: `bot` (dependabot[bot], p0003); a lockfile change: requirements.lock (`bot`, and `s2` in PR #4)
- an issue edited after its fix: issue #3, version 1 edited 2025-04-05, after PR #4 landed on 2025-04-02
- a planted future commit holding a unique token: `future`, 2025-08-01, after every question's moment
Spec M8: a pure insertion (I1/1 core.py hunk 7,0; also C2/1 and E1/1 at a file's end); a hunk in module-level code
(I1/1 core.py hunk 4,1: `PRECISION`); a file created between a question's commit and its fix (calc/fmt.py, made in
`shift`, after I1/1's base `merge1`, changed by its fix); questions whose two commits differ (C1/1, I1/1, I2/1) and
questions whose two commits are the same (C2/1, C2/2, I3/1, E1/1, E2/1).
Spec M1: an event of 51 files (`bulk`); questions with two start kinds (C2/1: its patch's file and calc/util.py named in
its text; E1/1: calc/command.py in its trace and calc/parser.py named in its text).
Spec M13: a file that changes with a right file inside the gap (I1/1: README.md changes with calc/core.py in `shift`,
5 days after the question, gap_days 14) and one outside it (calc/__init__.py with calc/core.py in `late`, 31 days on).
Spec M9: the repository row with its stratum and probabilities.
"""
from __future__ import annotations

TOKEN = "STANDIN_FUTURE_TOKEN_7f3a9c51e2d84b06"  # in the `future` commit only (a blob, a line, its message)
REPO_ID = "gh-0"  # host id 0 is no real repository's, so the stand-in cannot be taken for one
GAP_DAYS = 14

PEOPLE = {  # code: (name in git, bot)
    "p0001": ("Ada Lane", False),
    "p0002": ("Ben Ortiz", False),
    "p0003": ("dependabot[bot]", True),
    "p0004": ("Cara Diaz", False),
    "p0005": ("Dev Rao", False),
}


def L(*lines: str) -> str:
    return "".join(x + "\n" for x in lines)


# --- file versions ---------------------------------------------------------------------------------------------------

README_1 = L("# calc", "", "A small calculator package.")
README_2 = README_1 + L("Data tables live in data/.")                       # bulk: line 4 added
README_3 = README_2 + L("Formatting lives in calc/fmt.py.")                 # shift: line 5 added
README_2R = L("# calc", "", "A small calculator package with a command line.", "Data tables live in data/.")  # r2
README_3R = README_2R + L("Formatting lives in calc/fmt.py.")              # r2x: line 3 changed on README_3
README_T = "# Calc\n" + README_3R[len("# calc\n"):]                         # t1 (PR #7, never merged)

INIT_1 = L("from .core import add, sub")
INIT_2 = INIT_1 + L("from .parser import parse")                            # p1
INIT_3 = L("from .core import add, mul, sub", "from .parser import parse")  # late: line 1 changed

CORE_1 = L('"""Core arithmetic."""', "", "PRECISION = 2", "", "",
           "def add(a, b):", "    return round(a + b, PRECISION)", "", "",
           "def sub(a, b):", "    return round(a - b, PRECISION)")         # 11 lines
CORE_2 = CORE_1 + L("", "", "def mul(a, b):", "    return round(a * b, PRECISION)")  # mul: 4 lines after line 11
# shift: one line inserted after line 2 -> 16 lines:
# 1 doc, 2 "", 3 import math, 4 PRECISION = 2, 5 "", 6 "", 7 def add, 8 return, 9 "", 10 "", 11 def sub, 12 return,
# 13 "", 14 "", 15 def mul, 16 return
CORE_3 = L('"""Core arithmetic."""', "", "import math", "PRECISION = 2", "", "",
           "def add(a, b):", "    return round(a + b, PRECISION)", "", "",
           "def sub(a, b):", "    return round(a - b, PRECISION)", "", "",
           "def mul(a, b):", "    return round(a * b, PRECISION)")
# s1: a pure insertion after line 7 (`def add`), inside the function
CORE_4 = CORE_3.replace("def add(a, b):\n", "def add(a, b):\n    a, b = float(a), float(b)\n")
# s2: module-level line 4 changed
CORE_5 = CORE_4.replace("PRECISION = 2\n", "PRECISION = 4\n")
# late: line 1 changed
CORE_6 = CORE_5.replace('"""Core arithmetic."""', '"""Core arithmetic: add, sub, mul."""')
# future: one line added at the end (line 18)
CORE_7 = CORE_6 + L("# " + TOKEN)

UTIL_1 = L('"""Helpers."""', "", 'SEPARATOR = ","', "", "",
           "def split(text):", "    return [p.strip() for p in text.split(SEPARATOR)]")

CLI_1 = L("import sys", "", "from .core import add", "", "",
          "def main(argv=None):", "    argv = sys.argv[1:] if argv is None else argv",
          "    print(add(float(argv[0]), float(argv[1])))")                # 8 lines
# p2: a line inserted after line 3; line 8 replaced by two lines -> 10 lines
CLI_2 = L("import sys", "", "from .core import add", "from .parser import parse", "", "",
          "def main(argv=None):", "    argv = sys.argv[1:] if argv is None else argv",
          "    a, b = parse(argv[0])", "    print(add(a, b))")
COMMAND_1 = CLI_2.replace("def main(argv=None):", "def run(argv=None):")  # r1: renamed, line 7 changed
COMMAND_2 = COMMAND_1.replace("    a, b = parse(argv[0])\n",
                              "    nums = parse(argv[0])\n    a, b = (nums + [0.0])[:2]\n")  # fix5: line 9 -> 2 lines

PARSER_1 = L("from .util import split", "", "", "def parse(text):", "    return [float(p) for p in split(text)]")

FMT_1 = L("def show(x):", "    return str(x)")
FMT_2 = L("def show(x):", '    return f"{x:.4f}"')                          # s2: line 2 changed

STATS_1 = L("def mean(xs):", "    return sum(xs) / len(xs)")
STATS_2 = L("def mean(xs):", "    return sum(xs) / len(xs) if xs else 0")   # c6b: line 2 changed

FUTURE_1 = L(f'TOKEN = "{TOKEN}"')

TEST_CORE_1 = L("from calc.core import add, sub", "", "", "def test_add():", "    assert add(1, 2) == 3")
# mul: line 1 changed; four lines after line 5
TEST_CORE_2 = L("from calc.core import add, mul, sub", "", "", "def test_add():", "    assert add(1, 2) == 3",
                "", "", "def test_mul():", "    assert mul(2, 3) == 6")
TEST_PARSER_1 = L("from calc.parser import parse", "", "", "def test_parse():",
                  '    assert parse("1, 2") == [1.0, 2.0]')
TEST_PARSER_2 = TEST_PARSER_1 + L("", "", "def test_parse_one():", '    assert parse("5") == [5.0]')  # fix5
TEST_STATS_1 = L("from calc.stats import mean", "", "", "def test_mean_empty():", "    assert mean([]) == 0")

LOCK_1 = L("numpy==1.26.0", "pytest==8.0.0")
LOCK_2 = L("numpy==1.26.4", "pytest==8.0.0")                               # bot: line 1 changed
LOCK_3 = L("numpy==1.26.4", "pytest==8.1.0")                               # s2: line 2 changed

GUIDE_1 = L("# Guide", "", "Run `python -m calc 1 2`.")

BULK = {f"data/table_{i:02d}.txt": f"row {i:02d}\n" for i in range(50)}  # with README_2: 51 paths in one event

# --- commits ---------------------------------------------------------------------------------------------------------
# (label, parents, author, author time, committer, committer time, message, changes); a change maps a path to its new
# content or to None (deleted). Times are UTC. A merge or squash names its whole change against its first parent.

COMMITS = [
    ("init", [], "p0001", "2025-03-03T09:00:00", "p0001", "2025-03-03T09:00:00", "Start the calc package\n",
     {"README.md": README_1, "calc/__init__.py": INIT_1, "calc/core.py": CORE_1, "calc/util.py": UTIL_1,
      "calc/cli.py": CLI_1, "tests/test_core.py": TEST_CORE_1, "requirements.lock": LOCK_1,
      "docs/guide.md": GUIDE_1}),
    ("mul", ["init"], "p0001", "2025-03-05T10:00:00", "p0001", "2025-03-05T10:00:00",
     "Add mul\n\nThe splitting helper stays in calc/util.py.\n",
     {"calc/core.py": CORE_2, "tests/test_core.py": TEST_CORE_2}),
    ("bulk", ["mul"], "p0002", "2025-03-10T12:00:00", "p0002", "2025-03-10T12:00:00", "Add the data tables\n",
     {**BULK, "README.md": README_2}),
    ("bot", ["bulk"], "p0003", "2025-03-12T08:00:00", "p0003", "2025-03-12T08:00:00",
     "Bump numpy from 1.26.0 to 1.26.4\n", {"requirements.lock": LOCK_2}),
    ("p1", ["bot"], "p0001", "2025-03-13T09:00:00", "p0001", "2025-03-13T09:00:00", "Add a parser\n",
     {"calc/parser.py": PARSER_1, "calc/__init__.py": INIT_2}),
    ("p2", ["p1"], "p0001", "2025-03-14T09:00:00", "p0001", "2025-03-14T09:00:00",
     "Use the parser in the command line\n", {"calc/cli.py": CLI_2, "tests/test_parser.py": TEST_PARSER_1}),
    ("merge1", ["bot", "p2"], "p0001", "2025-03-15T10:00:00", "p0001", "2025-03-15T10:00:00",
     "Merge pull request #1 from feature/parser\n",
     {"calc/parser.py": PARSER_1, "calc/__init__.py": INIT_2, "calc/cli.py": CLI_2,
      "tests/test_parser.py": TEST_PARSER_1}),
    ("r1", ["merge1"], "p0002", "2025-03-16T10:00:00", "p0002", "2025-03-16T10:00:00", "Rename the command module\n",
     {"calc/cli.py": None, "calc/command.py": COMMAND_1}),
    ("r2", ["r1"], "p0002", "2025-03-17T10:00:00", "p0002", "2025-03-17T10:00:00", "Drop the old guide\n",
     {"docs/guide.md": None, "README.md": README_2R}),
    ("shift", ["merge1"], "p0002", "2025-03-25T11:00:00", "p0002", "2025-03-25T11:00:00", "Add a formatter\n",
     {"calc/core.py": CORE_3, "calc/fmt.py": FMT_1, "README.md": README_3}),
    ("s1", ["shift"], "p0004", "2025-03-27T10:00:00", "p0004", "2025-03-27T10:00:00",
     "Convert inputs before adding\n", {"calc/core.py": CORE_4}),
    ("s2", ["s1"], "p0004", "2025-03-28T10:00:00", "p0004", "2025-03-28T10:00:00", "Raise the precision\n",
     {"calc/core.py": CORE_5, "calc/fmt.py": FMT_2, "requirements.lock": LOCK_3}),
    ("squash4", ["shift"], "p0004", "2025-04-02T09:00:00", "p0001", "2025-04-02T09:00:00",
     "Fix rounding of negative numbers (#4)\n\n* Convert inputs before adding\n* Raise the precision\n\nFixes #3\n",
     {"calc/core.py": CORE_5, "calc/fmt.py": FMT_2, "requirements.lock": LOCK_3}),
    ("r1x", ["squash4"], "p0002", "2025-03-16T10:00:00", "p0001", "2025-04-10T09:00:00",
     "Rename the command module\n", {"calc/cli.py": None, "calc/command.py": COMMAND_1}),
    ("r2x", ["r1x"], "p0002", "2025-03-17T10:00:00", "p0001", "2025-04-10T09:00:00", "Drop the old guide\n",
     {"docs/guide.md": None, "README.md": README_3R}),
    ("late", ["r2x"], "p0001", "2025-04-20T10:00:00", "p0001", "2025-04-20T10:00:00",
     "Export mul from the package\n", {"calc/core.py": CORE_6, "calc/__init__.py": INIT_3}),
    ("fix5", ["late"], "p0002", "2025-05-12T09:00:00", "p0002", "2025-05-12T09:00:00",
     "Accept one number on the command line\n\nCloses #5\n",
     {"calc/command.py": COMMAND_2, "tests/test_parser.py": TEST_PARSER_2}),
    ("c6a", ["fix5"], "p0001", "2025-06-15T10:00:00", "p0001", "2025-06-15T10:00:00", "Add mean\n",
     {"calc/stats.py": STATS_1, "tests/test_stats.py": TEST_STATS_1}),
    ("c6b", ["c6a"], "p0001", "2025-06-16T09:00:00", "p0001", "2025-06-16T09:00:00",
     "Handle an empty list in mean\n", {"calc/stats.py": STATS_2}),
    ("merge6", ["fix5", "c6b"], "p0001", "2025-06-20T12:00:00", "p0001", "2025-06-20T12:00:00",
     "Merge pull request #6 from feature/ci\n", {"calc/stats.py": STATS_2, "tests/test_stats.py": TEST_STATS_1}),
    ("t1", ["merge6"], "p0002", "2025-07-01T10:00:00", "p0002", "2025-07-01T10:00:00", "Capitalise the title\n",
     {"README.md": README_T}),
    ("future", ["merge6"], "p0001", "2025-08-01T09:00:00", "p0001", "2025-08-01T09:00:00",
     f"Plant the future marker {TOKEN}\n", {"calc/core.py": CORE_7, "calc/future.py": FUTURE_1}),
]

REFS = {  # ref: label
    "refs/heads/main": "future",
    "refs/heads/feature/parser": "p2", "refs/heads/feature/cli": "r2", "refs/heads/fix/issue-3": "s2",
    "refs/heads/feature/ci": "c6b", "refs/heads/fix/typo": "t1",
    "refs/pull/1/head": "p2", "refs/pull/2/head": "r2", "refs/pull/4/head": "s2", "refs/pull/6/head": "c6b",
    "refs/pull/7/head": "t1",
    "refs/tags/v0.1.0": "merge1", "refs/tags/v0.2.0": "merge6",
}

# The default branch in first-parent order, with how each commit landed: (label, landed_at, landed_src). A push time
# is 30 s after the commit's committer time; a direct commit lands at its committer time.
MAINLINE = [
    ("init", "2025-03-03T09:00:00", "committer"), ("mul", "2025-03-05T10:00:00", "committer"),
    ("bulk", "2025-03-10T12:00:00", "committer"), ("bot", "2025-03-12T08:00:00", "committer"),
    ("merge1", "2025-03-15T10:00:30", "push"), ("shift", "2025-03-25T11:00:00", "committer"),
    ("squash4", "2025-04-02T09:00:30", "push"), ("r1x", "2025-04-10T09:00:30", "push"),
    ("r2x", "2025-04-10T09:00:30", "push"), ("late", "2025-04-20T10:00:00", "committer"),
    ("fix5", "2025-05-12T09:00:00", "committer"), ("merge6", "2025-06-20T12:00:30", "push"),
    ("future", "2025-08-01T09:00:00", "committer"),
]

# Units: (unit, kind, commits, landed, merge method, opened_at, author, bot, n_files, added, removed, bulk). A lone
# commit's id is c-<sha12>, filled in when the ids exist; it is written here as "c-" + label. The counts are worked by
# hand from the file versions above (net change of the unit against the landed commit's first parent).
UNITS = [
    ("c-init", "commit", ["init"], "init", "direct", None, "p0001", False, 8, 40, 0, False),  # 3+1+11+7+8+5+2+3
    ("c-mul", "commit", ["mul"], "mul", "direct", None, "p0001", False, 2, 9, 1, False),       # core +4; test +5 -1
    ("c-bulk", "commit", ["bulk"], "bulk", "direct", None, "p0002", False, 51, 51, 0, True),
    ("c-bot", "commit", ["bot"], "bot", "direct", None, "p0003", True, 1, 1, 1, False),
    ("pr-1", "pr", ["p1", "p2"], "merge1", "merge", "2025-03-13T09:30:00", "p0001", False, 4, 14, 1, False),
    # parser +5, __init__ +1, cli +3 -1, test_parser +5
    ("c-shift", "commit", ["shift"], "shift", "direct", None, "p0002", False, 3, 4, 0, False),  # core +1 fmt +2 README +1
    ("pr-4", "pr", ["s1", "s2"], "squash4", "squash", "2025-03-27T10:30:00", "p0004", False, 3, 4, 3, False),
    # core +2 -1, fmt +1 -1, lock +1 -1
    ("pr-2", "pr", ["r1x", "r2x"], "r2x", "rebase", "2025-03-17T12:00:00", "p0002", False, 3, 2, 5, False),
    # command (renamed) +1 -1, guide -3, README +1 -1
    ("c-late", "commit", ["late"], "late", "direct", None, "p0001", False, 2, 2, 2, False),
    ("c-fix5", "commit", ["fix5"], "fix5", "direct", None, "p0002", False, 2, 6, 1, False),  # command +2 -1, test +4
    ("pr-6", "pr", ["c6a", "c6b"], "merge6", "merge", "2025-06-15T10:05:00", "p0001", False, 2, 7, 0, False),
    ("c-future", "commit", ["future"], "future", "direct", None, "p0001", False, 2, 2, 0, False),
]

ISSUE_3_TITLE = "add() gives wrong results for negative numbers"
ISSUE_3_BODY = "add(-1.005, 0) returns -1.0 instead of -1.005."
ISSUE_3_BODY_EDITED = ISSUE_3_BODY + "\n\nEdit: fixed by #4."
ISSUE_5_TITLE = "calc.command crashes on one number"
ISSUE_5_BODY = ("Running `python -m calc.command 5` fails:\n\n"
                "Traceback (most recent call last):\n"
                '  File "<frozen runpy>", line 198, in _run_module_as_main\n'
                '  File "/home/dev/calc/calc/command.py", line 9, in run\n'
                "    a, b = parse(argv[0])\n"
                "ValueError: not enough values to unpack (expected 2, got 1)\n\n"
                "Maybe calc/parser.py should accept one number.")
CI_6_1_LOG = ("tests/test_stats.py:5: in test_mean_empty\n"
              "    assert mean([]) == 0\n"
              "calc/stats.py:2: in mean\n"
              "    return sum(xs) / len(xs)\n"
              "E   ZeroDivisionError: division by zero\n"
              "FAILED tests/test_stats.py::test_mean_empty - ZeroDivisionError: division by zero\n")
PR_TEXT = {  # number: (title, body)
    1: ("Add a parser", "Parses comma-separated numbers."),
    2: ("Rename the command module", "Moves calc/cli.py to calc/command.py and drops docs/guide.md."),
    4: ("Fix rounding of negative numbers", "Fixes #3."),
    6: ("Add mean", "Adds calc/stats.py."),
    7: ("Capitalise the title", ""),
}

# Questions: (id, kind, tier, asked_at, base, patch as (from, to, paths) or None, text source, unit, n_in_unit,
# source, flags that are true). A change question's text is its commit message (DC section 6); an issue's text is its
# first title and body joined by a blank line; an E2's is the failing run's output.
QUESTIONS = [
    ("C2/1", "change", "C2", "2025-03-05T10:00:00", "init", ("init", "mul", ["calc/core.py"]), ("message", "mul"),
     "c-mul", 2, "c-mul", []),
    ("C2/2", "change", "C2", "2025-03-05T10:00:00", "init", ("init", "mul", ["tests/test_core.py"]),
     ("message", "mul"), "c-mul", 2, "c-mul", []),
    ("C1/1", "change", "C1", "2025-03-13T09:00:00", "bot", ("bot", "p1", None), ("message", "p1"),
     "pr-1", 1, "pr-1", []),
    ("I1/1", "issue", "I1", "2025-03-20T12:00:00", "merge1", None, ("text", ISSUE_3_TITLE + "\n\n" + ISSUE_3_BODY),
     "pr-4", 1, "issue-3", ["text_edited_later"]),
    ("I2/1", "issue", "I2", "2025-03-17T12:00:00", "merge1", None, ("text", PR_TEXT[2][0] + "\n\n" + PR_TEXT[2][1]),
     "pr-2", 1, "pr-2", []),
    ("I3/1", "issue", "I3", "2025-04-20T10:00:00", "r2x", None, ("message", "late"), "c-late", 1, "c-late", []),
    ("E1/1", "error", "E1", "2025-05-10T08:00:00", "late", None, ("text", ISSUE_5_TITLE + "\n\n" + ISSUE_5_BODY),
     "c-fix5", 1, "issue-5", ["trace_present"]),
    ("E2/1", "error", "E2", "2025-06-15T10:20:00", "c6a", None, ("text", CI_6_1_LOG), "pr-6", 1, "ci-6-1",
     ["trace_present"]),
]

# Answers, worked by hand: (question, path, old_path, change, label_base, hunks, added, removed, is_test, incidental).
# A hunk is git's unified-diff header (old_start, old_len, new_start, new_len) at zero context; a pure insertion has
# old_len 0 and old_start the line it follows.
ANSWERS = [
    # C2/1: the commit's other file. TEST_CORE_1 -> TEST_CORE_2: line 1 replaced; 4 lines after line 5 (new 6-9).
    ("C2/1", "tests/test_core.py", None, "M", "init", [(1, 1, 1, 1), (5, 0, 6, 4)], 5, 1, True, "none"),
    # C2/2: CORE_1 -> CORE_2: 4 lines after line 11 (new 12-15).
    ("C2/2", "calc/core.py", None, "M", "init", [(11, 0, 12, 4)], 4, 0, False, "none"),
    # C1/1: the PR's other files, against p1 (the parent of the rest of the PR). CLI_1 -> CLI_2: one line after
    # line 3 (new 4); line 8 replaced by new 9-10. tests/test_parser.py added, 5 lines.
    ("C1/1", "calc/cli.py", None, "M", "p1", [(3, 0, 4, 1), (8, 1, 9, 2)], 3, 1, False, "none"),
    ("C1/1", "tests/test_parser.py", None, "A", "p1", [(0, 0, 1, 5)], 5, 0, True, "none"),
    # I1/1: squash4 against its parent shift. CORE_3 -> CORE_5: line 4 PRECISION (module level); one line after line 7
    # (`def add`, a pure insertion inside the function, new line 8). FMT_1 -> FMT_2 line 2. LOCK_2 -> LOCK_3 line 2.
    ("I1/1", "calc/core.py", None, "M", "shift", [(4, 1, 4, 1), (7, 0, 8, 1)], 2, 1, False, "none"),
    ("I1/1", "calc/fmt.py", None, "M", "shift", [(2, 1, 2, 1)], 1, 1, False, "none"),
    ("I1/1", "requirements.lock", None, "M", "shift", [(2, 1, 2, 1)], 1, 1, False, "lockfile"),
    # I2/1: the rebased PR (r1x, r2x) against squash4. cli.py -> command.py, line 7 `def main` -> `def run`;
    # docs/guide.md deleted (3 lines); README_3 -> README_3R line 3.
    ("I2/1", "calc/command.py", "calc/cli.py", "R", "squash4", [(7, 1, 7, 1)], 1, 1, False, "none"),
    ("I2/1", "docs/guide.md", None, "D", "squash4", [(1, 3, 0, 0)], 0, 3, False, "none"),
    ("I2/1", "README.md", None, "M", "squash4", [(3, 1, 3, 1)], 1, 1, False, "none"),
    # I3/1: late against r2x. INIT_2 -> INIT_3 line 1; CORE_5 -> CORE_6 line 1.
    ("I3/1", "calc/__init__.py", None, "M", "r2x", [(1, 1, 1, 1)], 1, 1, False, "none"),
    ("I3/1", "calc/core.py", None, "M", "r2x", [(1, 1, 1, 1)], 1, 1, False, "none"),
    # E1/1: fix5 against late. COMMAND_1 -> COMMAND_2: line 9 replaced by new 9-10. TEST_PARSER_1 -> _2: 4 lines
    # after line 5.
    ("E1/1", "calc/command.py", None, "M", "late", [(9, 1, 9, 2)], 2, 1, False, "none"),
    ("E1/1", "tests/test_parser.py", None, "M", "late", [(5, 0, 6, 4)], 4, 0, True, "none"),
    # E2/1: files changed between the failing head c6a and the passing head c6b. STATS_1 -> STATS_2 line 2.
    ("E2/1", "calc/stats.py", None, "M", "c6a", [(2, 1, 2, 1)], 1, 1, False, "none"),
]

ISSUES = [  # number, created, closed, state, author, bot, title_v0, body_v0, labels, versions
    (3, "2025-03-20T12:00:00", "2025-04-02T09:00:30", "closed", "p0004", False, ISSUE_3_TITLE, ISSUE_3_BODY, ["bug"],
     2),
    (5, "2025-05-10T08:00:00", "2025-05-12T09:00:00", "closed", "p0005", False, ISSUE_5_TITLE, ISSUE_5_BODY, [], 1),
]
ISSUE_VERSIONS = [
    (3, 0, "2025-03-20T12:00:00", ISSUE_3_TITLE, ISSUE_3_BODY),
    (3, 1, "2025-04-05T15:00:00", ISSUE_3_TITLE, ISSUE_3_BODY_EDITED),  # edited after the fix landed (04-02)
    (5, 0, "2025-05-10T08:00:00", ISSUE_5_TITLE, ISSUE_5_BODY),
]
PULLS = [  # number, opened, merged, closed, base_ref, base at open, head, merge commit, method, author, n_commits
    (1, "2025-03-13T09:30:00", "2025-03-15T10:00:30", "2025-03-15T10:00:30", "main", "bot", "p2", "merge1", "merge",
     "p0001", 2),
    (2, "2025-03-17T12:00:00", "2025-04-10T09:00:30", "2025-04-10T09:00:30", "main", "merge1", "r2", "r2x", "rebase",
     "p0002", 2),
    (4, "2025-03-27T10:30:00", "2025-04-02T09:00:30", "2025-04-02T09:00:30", "main", "shift", "s2", "squash4",
     "squash", "p0004", 2),
    (6, "2025-06-15T10:05:00", "2025-06-20T12:00:30", "2025-06-20T12:00:30", "main", "fix5", "c6b", "merge6", "merge",
     "p0001", 2),
    (7, "2025-07-01T10:30:00", None, "2025-07-03T10:00:00", "main", "merge6", "t1", None, None, "p0002", 1),
]
PULL_COMMITS = {1: ["p1", "p2"], 2: ["r1", "r2"], 4: ["s1", "s2"], 6: ["c6a", "c6b"], 7: ["t1"]}
LINKS = [  # from_kind, from_id, to_kind, to_id, kind, visible_at, source ("@label" = that commit's id)
    ("pr", "4", "issue", "3", "closing_keyword_pr", "2025-04-02T09:00:30", "pr body"),
    ("pr", "4", "issue", "3", "timeline_closed", "2025-04-02T09:00:30", "issue timeline"),
    ("commit", "@fix5", "issue", "5", "closing_keyword_commit", "2025-05-12T09:00:00", "commit message"),
]
CI_RUNS = [  # pr, head, check, conclusion, started, ended, log_ref, log_kept
    (6, "c6a", "tests", "failure", "2025-06-15T10:06:00", "2025-06-15T10:20:00", "raw/ci-6-1.log", True),
    (6, "c6b", "tests", "success", "2025-06-16T09:02:00", "2025-06-16T09:15:00", None, False),
]
ERRORS = [  # error_id, tier, text, source, frames (raw_path, path, line, func, in_repo)
    ("e-1", "E1", ISSUE_5_BODY, "issue-5",
     [("<frozen runpy>", None, 198, "_run_module_as_main", False),
      ("/home/dev/calc/calc/command.py", "calc/command.py", 9, "run", True)]),
    ("e-2", "E2", CI_6_1_LOG, "ci-6-1",
     [("tests/test_stats.py", "tests/test_stats.py", 5, "test_mean_empty", True),
      ("calc/stats.py", "calc/stats.py", 2, "mean", True)]),
]
REPO_ROW = {  # the fields not read from git
    "repo_id": REPO_ID, "full_name": "standin/calc", "host_id": 0, "cluster_id": "k-0",
    "stratum": "s-small-young", "p_incl": 0.125, "group": "train", "depth": "host", "p_depth": 0.5,
    "default_branch": "main", "created_at": "2025-03-01T00:00:00", "cloned_at": "2025-08-15T00:00:00",
    "has_host": True, "licence": "MIT", "main_language": "Python", "archived": False,
}
META = {"train_until": "2025-05-28", "gap_days": GAP_DAYS, "test_from": "2025-06-11", "schema_version": "0.3"}
# test_from: 2025-06-11, the bound that holds for all three models' weight files (spec M15 point 1; the read is
# research-tree/build/model-build/facts/WEIGHT-HISTORY.md). train_until = test_from - gap_days.
