"""Labelled lines to the question's own commit, and to the units that are right (spec M8, points 1 and 2).

Every expected value below is worked by hand from the file versions in `filefind/contract/standin_history.py` (the
stand-in) or written out in the test (the small repositories); none is computed by the code under test.

The breaks these tests catch: a range read on the wrong side or off by one; a pure insertion not widened to the line
before and after; a line map that ignores what changed between the two commits; a rename between them not followed;
an added file, or one created after the base commit, treated as rankable; an incidental file taken as a positive; the
skeleton rule or the fall-back applied wrongly; a map that is not the identity when the two commits are the same.
"""
import subprocess

import pytest
from hypothesis import HealthCheck, example, given, settings
from hypothesis import strategies as st

from filefind.labels import carry as C
from filefind.labels.carry import Git, LabelError, carry_all, carry_question, map_line, parse_hunks
from filefind.labels.units import right_ranges, right_spans
from filefind.parse import ParseConfig, parse_file

from .minirepo import answer, lines, make_repo, question

# Test-only parser settings: the window size, overlap and token counter are stated in no design (mb-PARSE, handed
# back); the labelling rule does not depend on their values, only on the spans' line ranges.
CFG = ParseConfig(window_lines=2, window_overlap=1, token_counter=lambda s: len(s.split()))


def _fixture_labels(s):
    git = Git(s.git_dir)
    qs = s.fixture.tables["questions"]
    return carry_all(git, qs, s.fixture.tables["answers"])


def _key(f):
    return (f.question_id.split("/", 1)[1], f.path)


# (question, answer path) -> (status, path at base_commit, carried runs per answer hunk). Worked by hand:
# C2/1, C2/2, I3/1, E1/1, E2/1: base_commit = label_base, so the map is the identity; only the pure insertions widen.
#   C2/1 tests/test_core.py (TEST_CORE_1, 5 lines): (1,1) -> line 1; (5,0) insertion after 5 -> lines 5 and 6, and
#     the file has no line 6 -> 5.
#   C2/2 calc/core.py (CORE_1, 11 lines): (11,0) -> 11 (no line 12).
#   I3/1 (1,1) -> 1 in both files.  E1/1 command.py (9,1) -> 9; tests/test_parser.py (5,0), 5 lines -> 5.
#   E2/1 calc/stats.py (2,1) -> 2.
# C1/1 base `bot`, label_base `p1`: between them p1 adds calc/parser.py and a line of calc/__init__.py; calc/cli.py is
#   unchanged, so its lines map one to one: (3,0) insertion after 3 -> 3, 4; (8,1) -> 8. tests/test_parser.py is A.
# I1/1 base `merge1`, label_base `shift`: shift inserts `import math` after line 2 of calc/core.py (git: -2,0 +3,1).
#   (4,1): line 4 at shift (PRECISION) lies after that insertion -> 4 - 1 = 3 at merge1 (CORE_2 line 3, PRECISION).
#   (7,0): a pure insertion after line 7 -> lines 7 (def add) and 8 (return) at shift -> 6 and 7 at merge1.
#   calc/fmt.py did not exist at merge1 (made in shift): created between. requirements.lock: incidental lockfile ->
#   masked; unchanged between the two commits (LOCK_2 since `bot`) -> (2,1) -> 2.
# I2/1 base `merge1`, label_base `squash4`: calc/command.py is a rename, so the file at label_base is calc/cli.py,
#   unchanged since merge1 -> path calc/cli.py, (7,1) -> 7. docs/guide.md (D) unchanged -> (1,3) -> 1..3.
#   README.md: README_2 (merge1) -> README_3 (squash4) adds line 5 only -> (3,1) -> 3.
EXPECTED = {
    ("C2/1", "tests/test_core.py"): ("right", "tests/test_core.py", [((1, 1),), ((5, 5),)]),
    ("C2/2", "calc/core.py"): ("right", "calc/core.py", [((11, 11),)]),
    ("C1/1", "calc/cli.py"): ("right", "calc/cli.py", [((3, 4),), ((8, 8),)]),
    ("C1/1", "tests/test_parser.py"): ("added", None, []),
    ("I1/1", "calc/core.py"): ("right", "calc/core.py", [((3, 3),), ((6, 7),)]),
    ("I1/1", "calc/fmt.py"): ("created_between", None, []),
    ("I1/1", "requirements.lock"): ("masked", "requirements.lock", [((2, 2),)]),
    ("I2/1", "calc/command.py"): ("right", "calc/cli.py", [((7, 7),)]),
    ("I2/1", "docs/guide.md"): ("right", "docs/guide.md", [((1, 3),)]),
    ("I2/1", "README.md"): ("right", "README.md", [((3, 3),)]),
    ("I3/1", "calc/__init__.py"): ("right", "calc/__init__.py", [((1, 1),)]),
    ("I3/1", "calc/core.py"): ("right", "calc/core.py", [((1, 1),)]),
    ("E1/1", "calc/command.py"): ("right", "calc/command.py", [((9, 9),)]),
    ("E1/1", "tests/test_parser.py"): ("right", "tests/test_parser.py", [((5, 5),)]),
    ("E2/1", "calc/stats.py"): ("right", "calc/stats.py", [((2, 2),)]),
}

# Right spans at base_commit, by hand from the same versions (spans: one per definition, a skeleton over the whole
# file for code, windows of 2 lines with overlap 1 for files with no grammar or no definition):
#   C2/1 TEST_CORE_1: test_add 4-5; line 1 (an import) lies in no definition -> skeleton; line 5 -> test_add.
#   C2/2 CORE_1: add 6-7, sub 10-11; line 11 -> sub; it lies inside a definition -> no skeleton.
#   C1/1 CLI_1: main 6-8; lines 3-4 in no definition -> skeleton; 8 -> main.
#   I1/1 CORE_2: add 6-7, sub 10-11, mul 14-15, 15 lines; line 3 (module level) -> skeleton; 6-7 -> add.
#   I1/1 requirements.lock (masked; no grammar, 2 lines): one window 1-2, holding line 2.
#   I2/1 calc/cli.py at merge1 (CLI_2): main 7-10 holds line 7. docs/guide.md (3 lines): windows 1-2 and 2-3, both
#     hold a line of 1..3. README_2 (4 lines): windows 1-2, 2-3, 3-4; line 3 is in 2-3 and 3-4.
#   I3/1 INIT_2: no definition -> skeleton 1-2 and window 1-2, both hold line 1. CORE_5 (17 lines): line 1, the
#     docstring, lies in no definition -> skeleton only.
#   E1/1 COMMAND_1: run 7-10 holds 9. TEST_PARSER_1: test_parse 4-5 holds 5. E2/1 STATS_1: mean 1-2 holds 2.
EXPECTED_SPANS = {
    ("C2/1", "tests/test_core.py"): ["tests/test_core.py#skeleton::1-5", "tests/test_core.py#function:test_add:4-5"],
    ("C2/2", "calc/core.py"): ["calc/core.py#function:sub:10-11"],
    ("C1/1", "calc/cli.py"): ["calc/cli.py#skeleton::1-8", "calc/cli.py#function:main:6-8"],
    ("I1/1", "calc/core.py"): ["calc/core.py#skeleton::1-15", "calc/core.py#function:add:6-7"],
    ("I1/1", "requirements.lock"): ["requirements.lock#window::1-2"],
    ("I2/1", "calc/command.py"): ["calc/cli.py#function:main:7-10"],
    ("I2/1", "docs/guide.md"): ["docs/guide.md#window::1-2", "docs/guide.md#window::2-3"],
    ("I2/1", "README.md"): ["README.md#window::2-3", "README.md#window::3-4"],
    ("I3/1", "calc/__init__.py"): ["calc/__init__.py#skeleton::1-2", "calc/__init__.py#window::1-2"],
    ("I3/1", "calc/core.py"): ["calc/core.py#skeleton::1-17"],
    ("E1/1", "calc/command.py"): ["calc/command.py#function:run:7-10"],
    ("E1/1", "tests/test_parser.py"): ["tests/test_parser.py#function:test_parse:4-5"],
    ("E2/1", "calc/stats.py"): ["calc/stats.py#function:mean:1-2"],
}


def test_every_fixture_label_as_worked_by_hand(standin):
    files, _ = _fixture_labels(standin)
    got = {_key(f): (f.status, f.base_path, [h.runs for h in f.hunks]) for f in files}
    assert got == EXPECTED


def test_every_fixture_label_to_its_right_spans_as_worked_by_hand(standin):
    files, _ = _fixture_labels(standin)
    got = {}
    for f in files:
        if f.status in ("right", "masked"):
            text = subprocess.run(["git", f"--git-dir={standin.git_dir}", "show", f"{f.base_commit}:{f.base_path}"],
                                  env=C.git_env(), capture_output=True, check=True).stdout.decode()
            u = right_spans(f, parse_file(f.base_path, text, CFG).spans)
            assert u.flags == ()
            got[_key(f)] = list(u.right)
    assert got == EXPECTED_SPANS


def test_identity_when_the_two_commits_are_the_same(standin):
    """C2/1, C2/2, I3/1, E1/1, E2/1 have base_commit == label_base: each hunk's lines come back unchanged (bar the
    pure insertion's widening, worked above), and no git diff is needed between equal commits."""
    files, _ = _fixture_labels(standin)
    same = [f for f in files if f.base_commit == f.label_base]
    assert sorted({_key(f)[0] for f in same}) == ["C2/1", "C2/2", "E1/1", "E2/1", "I3/1"]
    for f in same:
        assert f.base_path == f.label_path
        for h in f.hunks:
            if h.old_len:
                assert h.runs == ((h.old_start, h.old_start + h.old_len - 1),)


def test_question_counts_on_the_fixture(standin):
    _, counts = _fixture_labels(standin)
    got = {c.question_id.split("/", 1)[1]: (c.n_right, c.n_masked, c.n_added, c.n_created_between, c.has_pair)
           for c in counts}
    # by hand from EXPECTED: C1/1 one right, one added; I1/1 one right, one masked, one created between; I2/1 three.
    assert got == {"C2/1": (1, 0, 0, 0, True), "C2/2": (1, 0, 0, 0, True), "C1/1": (1, 0, 1, 0, True),
                   "I1/1": (1, 1, 0, 1, True), "I2/1": (3, 0, 0, 0, True), "I3/1": (2, 0, 0, 0, True),
                   "E1/1": (2, 0, 0, 0, True), "E2/1": (1, 0, 0, 0, True)}


# --- cases the stand-in does not hold: what changed between the two commits ------------------------------------------

A0 = lines("import os", "# one", "def f():", "    return 1", "# two", "# three", "def g():", "    return 2", "# four",
           "X = 5")
# A1: two lines added after line 1; line 4 changed; line 6 ("# three") deleted. git -U0, A0 -> A1:
#   -1,0 +2,2 ; -4 +6 ; -6 +7,0   i.e. (1,0,2,2), (4,1,6,1), (6,1,7,0)
A1 = lines("import os", "import sys", "import re", "# one", "def f():", "    return 10", "# two", "def g():",
           "    return 2", "# four", "X = 5")
N0 = lines("A = 1", "B = 2", "C = 3", "D = 4", "E = 5", "F = 6", "G = 7", "H = 8")
N1 = lines("A = 1", "B = 20", "C = 3", "D = 4", "E = 5", "F = 6", "G = 7", "H = 8")  # line 2 changed


@pytest.fixture(scope="module")
def between(tmp_path_factory):
    d = tmp_path_factory.mktemp("between")
    sha = make_repo(d, [
        ("c0", None, {"a.py": A0, "old/name.py": N0, "b.bin": b"\x00\x01\x02\n", "notes.txt": lines("n1", "n2"),
                      "m.py": lines("def h():", "    pass")}),
        ("c1", "c0", {"a.py": A1, "old/name.py": None, "new/name.py": N1, "b.bin": b"\x00\x09\x02\n",
                      "new.py": lines("def k():", "    return 0"), "notes.txt": ("100755", lines("n1", "n2")),
                      "m.py": ("100755", lines("def h():", "    pass"))}),
    ])
    return sha


def test_the_line_map_through_changes_between_the_commits(between):
    git = Git(between["git_dir"])
    b, lb = between["c0"], between["c1"]
    assert git.blob_hunks(b, "a.py", lb, "a.py") == [(1, 0, 2, 2), (4, 1, 6, 1), (6, 1, 7, 0)]
    # by hand, line y of A1 -> lines of A0: 1->1; 2,3 added -> none; 4->2; 5->3; 6 replaced old 4 -> 4; 7->5;
    # 8->7 (old 6 deleted before it); 9->8; 10->9; 11->10.
    want = {1: (1,), 2: (), 3: (), 4: (2,), 5: (3,), 6: (4,), 7: (5,), 8: (7,), 9: (8,), 10: (9,), 11: (10,)}
    hunks = git.blob_hunks(b, "a.py", lb, "a.py")
    assert {y: map_line(hunks, y) for y in range(1, 12)} == want


def test_a_question_whose_lines_changed_between_its_two_commits(between):
    b, lb = between["c0"], between["c1"]
    q = question("gh-9/I1/1", b)
    ans = [
        answer("gh-9/I1/1", "a.py", "M", lb, [(2, 2, 2, 0), (6, 1, 6, 1), (7, 0, 8, 1), (10, 2, 10, 1), (1, 4, 1, 1)]),
        answer("gh-9/I1/1", "new/name.py", "M", lb, [(2, 1, 2, 1), (4, 1, 4, 1)]),
        answer("gh-9/I1/1", "new.py", "M", lb, [(2, 1, 2, 1)]),
        answer("gh-9/I1/1", "b.bin", "M", lb, []),
        answer("gh-9/I1/1", "notes.txt", "M", lb, []),
    ]
    files, counts = carry_question(Git(between["git_dir"]), q, ans)
    got = {f.path: (f.status, f.base_path, [h.runs for h in f.hunks], f.flags) for f in files}
    assert got == {
        # (2,2): lines 2-3 were added between -> nothing. (6,1) -> 4. (7,0): lines 7, 8 -> 5, 7 (old 6 deleted in
        # between, so two runs). (10,2) -> 9, 10. (1,4): 1, 2, 3, 4 -> 1, -, -, 2 -> 1-2.
        "a.py": ("right", "a.py", [(), ((4, 4),), ((5, 5), (7, 7)), ((9, 10),), ((1, 2),)], ()),
        # renamed between the commits: found at old/name.py; line 2 replaced its own old line 2; line 4 unchanged.
        "new/name.py": ("right", "old/name.py", [((2, 2),), ((4, 4),)], ()),
        "new.py": ("created_between", None, [], ()),
        # binary: no line diff between the commits, and no hunk to carry.
        "b.bin": ("right", "b.bin", [], ("binary_between", "carried_to_nothing")),
        # a change of mode only: no hunk.
        "notes.txt": ("right", "notes.txt", [], ("carried_to_nothing",)),
    }
    (c,) = [counts]
    assert (c.n_right, c.n_created_between, c.n_fallback, c.has_pair) == (4, 1, 2, True)


def test_skeleton_and_fallback_rules(between):
    """a.py at c0: f 3-4, g 7-8, skeleton 1-10 (by hand from A0). A run outside every definition makes the skeleton
    right; a file whose ranges carry to nothing takes its skeleton, or its first window if it has none, flagged."""
    b, lb = between["c0"], between["c1"]
    git = Git(between["git_dir"])
    q = question("gh-9/I1/2", b)
    pf = parse_file("a.py", A0.decode(), CFG)
    ids = lambda u: list(u.right)  # noqa: E731

    def one(hunks):
        (f,), _ = carry_question(git, q, [answer("gh-9/I1/2", "a.py", "M", lb, hunks)])
        return right_spans(f, pf.spans)

    assert ids(one([(6, 1, 6, 1)])) == ["a.py#function:f:3-4"]                       # -> 4, inside f only
    assert ids(one([(7, 0, 8, 1)])) == ["a.py#skeleton::1-10", "a.py#function:g:7-8"]  # -> 5 (outside), 7 (g)
    assert ids(one([(10, 2, 10, 1)])) == ["a.py#skeleton::1-10"]                      # -> 9-10, module level
    u = one([(2, 2, 2, 0)])                                                           # -> nothing: fall back
    assert ids(u) == ["a.py#skeleton::1-10"] and u.flags == ("fallback",)

    (f,), _ = carry_question(git, q, [answer("gh-9/I1/2", "notes.txt", "M", lb, [])])
    u = right_spans(f, parse_file("notes.txt", "n1\nn2\n", CFG).spans)  # no grammar: windows only, the first one
    assert ids(u) == ["notes.txt#window::1-2"] and u.flags == ("fallback",)
    (f,), _ = carry_question(git, q, [answer("gh-9/I1/2", "m.py", "M", lb, [])])  # a change of mode of code
    u = right_spans(f, parse_file("m.py", "def h():\n    pass\n", CFG).spans)
    assert ids(u) == ["m.py#skeleton::1-2"] and u.flags == ("fallback",)


def test_any_unit_by_its_line_range(standin):
    """Chunks or windows of any size are labelled from the stored ranges alone (M8 point 5). I1/1 calc/core.py carried
    to 3 and 6-7: a unit 1-2 is not right, 3-5 and 7-9 are."""
    files, _ = _fixture_labels(standin)
    (f,) = [x for x in files if _key(x) == ("I1/1", "calc/core.py")]
    assert right_ranges(f, [("u1", 1, 2), ("u2", 3, 5), ("u3", 7, 9), ("u4", 8, 15)]) == ("u2", "u3")


def test_contract_breaks_raise(standin, between):
    git = Git(between["git_dir"])
    b, lb = between["c0"], between["c1"]
    with pytest.raises(LabelError):  # the file is not at label_base
        carry_question(git, question("gh-9/I1/3", b), [answer("gh-9/I1/3", "nope.py", "M", lb, [(1, 1, 1, 1)])])
    with pytest.raises(LabelError):  # a hunk past the file's end (A1 has 11 lines)
        carry_question(git, question("gh-9/I1/3", b), [answer("gh-9/I1/3", "a.py", "M", lb, [(11, 2, 11, 1)])])
    patch = "diff --git a/a.py b/a.py\n--- a/a.py\n+++ b/a.py\n@@ -1 +1 @@\n-import os\n+import io\n"
    with pytest.raises(LabelError):  # a change question's own file given as its answer
        carry_question(git, question("gh-9/C2/1", b, kind="change", patch=patch),
                       [answer("gh-9/C2/1", "a.py", "M", lb, [(4, 1, 4, 1)])])


# --- the line map against a known edit, over generated edits (Hypothesis; Trail of Bits property-based-testing skill,
# CC-BY-SA-4.0, read as reference) -----------------------------------------------------------------------------------

def _git_hunks(tmp, old: list, new: list):
    a, b = tmp / "a.txt", tmp / "b.txt"
    a.write_bytes("".join(x + "\n" for x in old).encode())
    b.write_bytes("".join(x + "\n" for x in new).encode())
    p = subprocess.run(["git", "diff", "--no-index", "-U0", *Git.DIFF, "a.txt", "b.txt"], env=C.git_env(),
                       capture_output=True, cwd=tmp)  # outside any repository: --no-index reads the two files only
    assert p.returncode in (0, 1), p.stderr
    return parse_hunks(p.stdout.decode())


OPS = st.lists(st.sampled_from(["keep", "keep", "delete", "insert", "replace"]), min_size=0, max_size=25)


@settings(max_examples=60, deadline=None, database=None, suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(ops=OPS)
@example(ops=[])
@example(ops=["keep", "keep", "keep"])
@example(ops=["insert", "keep"])
@example(ops=["keep", "delete"])
def test_line_map_follows_a_known_edit(tmp_path, ops):
    """Every line is unique, so the kept lines are the only common lines and git's diff must align exactly them: a
    kept line maps to its own base line, a new line maps only to base lines that were removed, and with no edit the
    map is the identity."""
    old, new, origin, n_old = [], [], {}, 0
    removed = set()
    for i, op in enumerate(ops):
        if op in ("keep", "delete", "replace"):
            n_old += 1
            old.append(f"o{n_old}")
        if op == "keep":
            new.append(f"o{n_old}")
            origin[len(new)] = n_old
        elif op in ("insert", "replace"):
            new.append(f"n{i}")
        if op in ("delete", "replace"):
            removed.add(n_old)
    hunks = _git_hunks(tmp_path, old, new)
    for y in range(1, len(new) + 1):
        got = map_line(hunks, y)
        if y in origin:
            assert got == (origin[y],)
        else:
            assert set(got) <= removed
    if all(op == "keep" for op in ops):
        assert hunks == [] and all(map_line(hunks, y) == (y,) for y in range(1, len(new) + 1))
