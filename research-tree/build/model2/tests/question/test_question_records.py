"""The fixture's questions give the expected question records (row mb-QUEST, plan row C10).

Every expectation below is worked by hand from the stand-in's file versions (`filefind/contract/standin_history.py`)
and the question texts, as the comment of each case shows; none is copied from the parser's output. Span ids have the
form of the span parser's: `<file>#<kind>:<symbol>:<first line>-<last line>`.
"""
import datetime as dt

import pytest

from filefind.question import NameTable, NSpan, find_frames, parse_question, detect_kind

UTC = dt.timezone.utc


def sid(path, sym, a, b):
    return f"{path}#function:{sym}:{a}-{b}"


def P(path, token=None):
    return ("path", token or path, (path,), (), None, None)


def S(name, path, a, b):
    return ("symbol", name, (path,), (sid(path, name, a, b),), None, None)


def F(raw, path, line, func, a, b):
    sym = func
    return ("frame", raw, (path,), (sid(path, sym, a, b),), line, func)


def as_tuples(rec):
    return [(n.kind, n.token, n.paths, n.spans, n.line, n.func) for n in rec.named]


# question id -> (kind, expected named list in text order). Texts are in the stand-in's questions table.
EXPECTED = {
    # C2/1: text "Add mul / The splitting helper stays in calc/util.py."; patch adds `mul` to calc/core.py. The state is
    # the base with the patch applied: core.py = CORE_1 (lines 1 doc, 3 PRECISION, 6 def add, 7 return, 10 def sub,
    # 11 return) + blank 12, 13 + `def mul` 14, return 15 -> add 6-7, sub 10-11, mul 14-15.
    # Words of the text in order: "Add" (capital: no symbol `add`), "mul" -> symbol; "splitting" is not `split`;
    # "calc/util.py" -> a file. The patch: its `diff --git` line -> file calc/core.py; the hunk header's function
    # context `def add` -> add; the context lines `def sub` -> sub; `def mul` again -> already named.
    "gh-0/C2/1": ("change", [S("mul", "calc/core.py", 14, 15), P("calc/util.py"), P("calc/core.py"),
                             S("add", "calc/core.py", 6, 7), S("sub", "calc/core.py", 10, 11)]),
    # C2/2: same text, base before `mul` exists, so "mul" names nothing; calc/util.py is a file. The patch is of
    # tests/test_core.py (TEST_CORE_1 -> 2): header -> file; `-from calc.core import add, sub` -> add, sub (calc, core,
    # import are no symbols); `+from calc.core import add, mul, sub` adds nothing (mul is not yet defined);
    # `def test_add` (TEST_CORE_2 line 4, assert on 5) and `def test_mul` (line 8, assert on 9) -> symbols.
    # core.py = CORE_1: add 6-7, sub 10-11.
    "gh-0/C2/2": ("change", [P("calc/util.py"), P("tests/test_core.py"),
                             S("add", "calc/core.py", 6, 7), S("sub", "calc/core.py", 10, 11),
                             S("test_add", "tests/test_core.py", 4, 5), S("test_mul", "tests/test_core.py", 8, 9)]),
    # C1/1: text "Add a parser": `parser` is no symbol (the function is `parse`); nothing named. The patch makes
    # calc/__init__.py and a new calc/parser.py (PARSER_1: line 4 `def parse`, 5 return -> parse 4-5): header ->
    # file; `from .core import add, sub` -> add 6-7, sub 10-11 (CORE_2: mul at 14-15 too, not mentioned);
    # `from .parser import parse` -> parse; second header -> file calc/parser.py (`.parser` is not a file);
    # `from .util import split` -> split (UTIL_1: line 6 def, 7 return -> 6-7).
    "gh-0/C1/1": ("change", [P("calc/__init__.py"), S("add", "calc/core.py", 6, 7), S("sub", "calc/core.py", 10, 11),
                             S("parse", "calc/parser.py", 4, 5), P("calc/parser.py"),
                             S("split", "calc/util.py", 6, 7)]),
    # I1/1: "add() gives wrong results for negative numbers / add(-1.005, 0) returns -1.0 instead of -1.005."
    # `add` -> symbol (named once, the second use is the same name); "-1.005" and "-1.0" are no files.
    "gh-0/I1/1": ("issue", [S("add", "calc/core.py", 6, 7)]),
    # I2/1: "Moves calc/cli.py to calc/command.py and drops docs/guide.md." At the PR's opening cli.py and guide.md
    # exist and command.py does not (the PR creates it): so two files, and the absent one is not named.
    "gh-0/I2/1": ("issue", [P("calc/cli.py"), P("docs/guide.md")]),
    # I3/1: "Export mul from the package": `mul` -> symbol. core.py after the pure insertion s1 (CORE_4): 1 doc, 3 import
    # math, 4 PRECISION, 7 def add, 8 inserted line, 9 return, 12 def sub, 13 return, 16 def mul, 17 return.
    "gh-0/I3/1": ("issue", [S("mul", "calc/core.py", 16, 17)]),
    # E1/1: a traceback with two frames. `<frozen runpy>` is outside: dropped. The second frame's raw path
    # /home/dev/calc/calc/command.py: its longest suffix that is a file is calc/command.py (calc/calc/command.py is
    # not); line 9 lies in `run` (COMMAND_1: 7 def run, 8 argv, 9 a, b = parse(...), 10 print -> 7-10). Then the code
    # line `a, b = parse(argv[0])` -> parse (PARSER_1 4-5), and "calc/parser.py" in the last sentence -> file.
    # "calc.command" and `python -m` name nothing (no symbol `command`).
    "gh-0/E1/1": ("error", [F("/home/dev/calc/calc/command.py", "calc/command.py", 9, "run", 7, 10),
                            S("parse", "calc/parser.py", 4, 5), P("calc/parser.py")]),
    # E2/1: pytest short form. Frame 1: tests/test_stats.py line 5 in test_mean_empty (TEST_STATS_1: 4 def, 5 assert
    # -> 4-5). Its code line `assert mean([]) == 0` -> mean (STATS_1: 1 def, 2 return -> 1-2). Frame 2: calc/stats.py
    # line 2 in mean -> mean 1-2. The last line `FAILED tests/test_stats.py::test_mean_empty - ...` -> the file, and
    # after the `::` the function test_mean_empty.
    "gh-0/E2/1": ("error", [F("tests/test_stats.py", "tests/test_stats.py", 5, "test_mean_empty", 4, 5),
                            S("mean", "calc/stats.py", 1, 2),
                            F("calc/stats.py", "calc/stats.py", 2, "mean", 1, 2),
                            P("tests/test_stats.py"), S("test_mean_empty", "tests/test_stats.py", 4, 5)]),
}


@pytest.mark.parametrize("qid", sorted(EXPECTED))
def test_fixture_question_gives_expected_record(tables, qid):
    q, names = tables[qid]
    kind, expected = EXPECTED[qid]
    # kind detected by pattern (no kind from the caller) must equal the contract's kind of the question
    rec = parse_question(q.text, names, time=q.asked_at, patch=q.patch or None)
    assert q.kind == kind == rec.kind
    assert as_tuples(rec) == expected
    assert rec.text == q.text and rec.time == q.asked_at and rec.delivered == ()


def test_all_eight_questions_are_covered(standin):
    assert sorted(q.question_id for q in standin.fixture.tables["questions"]) == sorted(EXPECTED)


@pytest.mark.parametrize("qid", ["gh-0/E1/1", "gh-0/E2/1"])
def test_frames_equal_the_contracts_error_rows(standin, tables, qid):
    """The contract's `errors` table is the answer key of frame resolution: raw_path, path, line, func, in_repo."""
    _q, names = tables[qid]
    q = tables[qid][0]
    err = next(e for e in standin.fixture.tables["errors"] if e.source == q.source)
    got = [(f.raw_path, f.path, f.line, f.func, f.in_repo) for f in find_frames(err.text, names)]
    want = [(f.raw_path, f.path, f.line, f.func, f.in_repo) for f in err.frames]
    assert got == want


def test_a_diff_handed_over_as_the_text_is_a_change_and_its_files_are_named(tables):
    q, names = tables["gh-0/C2/2"]
    rec = parse_question(q.patch, names, time=q.asked_at)
    assert rec.kind == "change"
    assert [n.paths[0] for n in rec.named if n.kind == "path"] == ["tests/test_core.py"]


def test_the_callers_kind_wins_over_the_pattern(tables):
    q, names = tables["gh-0/E1/1"]
    t = dt.datetime(2025, 5, 10, 8, tzinfo=UTC)
    assert parse_question(q.text, names, time=t).kind == "error"
    assert parse_question(q.text, names, time=t, kind="issue").kind == "issue"
    with pytest.raises(ValueError):
        parse_question(q.text, names, time=t, kind="bug")


def test_a_trace_of_outside_code_only_is_an_error_with_no_frame_named():
    # the repository has a y.py; the frame is in an installed package whose file is also called y.py: still outside
    names = NameTable({"y.py"}, [])
    text = ('Traceback (most recent call last):\n  File "/usr/lib/python3.11/site-packages/x/y.py", line 3, in go\n'
            '    pass\nKeyError: 1\n')
    rec = parse_question(text, names, time=dt.datetime(2025, 5, 10, 8, tzinfo=UTC))
    assert rec.kind == "error" and rec.named == ()
    assert detect_kind("just words", names) == "issue"


def test_a_node_trace_resolves_to_the_span_holding_the_line():
    # src/a.js: 1 function f() {, 2 g(); 3 } ; 4 function g() {, 5 throw 1; 6 }. Line 5 is in g (4-6).
    names = NameTable({"src/a.js"}, [NSpan("A#f", "src/a.js", "f", "function", 1, 3),
                                     NSpan("A#g", "src/a.js", "g", "function", 4, 6)])
    text = ("Error: boom\n    at g (/work/proj/src/a.js:5:9)\n    at f (/work/proj/src/a.js:2:3)\n"
            "    at Module._compile (node:internal/modules/cjs/loader:1:1)\n"
            "    at /work/proj/node_modules/lib/i.js:7:7\n")
    rec = parse_question(text, names, time=dt.datetime(2026, 1, 1, tzinfo=UTC))
    assert rec.kind == "error"
    assert [(n.kind, n.paths, n.spans, n.line, n.func) for n in rec.named] == [
        ("frame", ("src/a.js",), ("A#g",), 5, "g"), ("frame", ("src/a.js",), ("A#f",), 2, "f")]


def test_a_frame_line_outside_every_definition_names_the_file_and_no_span():
    names = NameTable({"m.py"}, [NSpan("m#f", "m.py", "f", "function", 5, 6)])
    text = 'Traceback (most recent call last):\n  File "m.py", line 2, in <module>\n'
    rec = parse_question(text, names, time=dt.datetime(2026, 1, 1, tzinfo=UTC))
    assert [(n.paths, n.spans, n.line) for n in rec.named] == [(("m.py",), (), 2)]


def test_delivered_spans_are_kept_once_in_order_and_later_answers_are_differences(tables):
    q, names = tables["gh-0/I1/1"]
    rec = parse_question(q.text, names, time=q.asked_at, delivered=("s1",))
    r2 = rec.after_delivery(["s2", "s1", "s3", "s2"])
    assert r2.delivered == ("s1", "s2", "s3") and rec.delivered == ("s1",)      # the record is not changed in place
    assert r2.undelivered(["s3", "s4", "s4", "s5", "s1"]) == ("s4", "s5")


def test_time_must_be_utc_aware_and_the_table_a_name_table(tables):
    q, names = tables["gh-0/I1/1"]
    with pytest.raises(ValueError):
        parse_question(q.text, names, time=dt.datetime(2025, 1, 1))
    with pytest.raises(ValueError):
        parse_question(q.text, names, time=dt.datetime(2025, 1, 1, tzinfo=dt.timezone(dt.timedelta(hours=2))))
    with pytest.raises(TypeError):
        parse_question(q.text, {"files": []}, time=q.asked_at)


def test_a_name_not_in_the_table_is_never_named(tables):
    """Exact lookup: a word that is not a symbol and a path that is not a file produce nothing."""
    _q, names = tables["gh-0/I1/1"]
    rec = parse_question("see calc/nothing.py and frobnicate() and ../calc/core.py", names,
                         time=dt.datetime(2025, 1, 1, tzinfo=UTC))
    assert rec.named == ()     # `../calc/core.py` is relative and not exactly a file


def test_the_same_input_gives_the_same_record(tables):
    q, names = tables["gh-0/E2/1"]
    a = parse_question(q.text, names, time=q.asked_at)
    assert a == parse_question(q.text, names, time=q.asked_at)


def test_a_diff_header_naming_a_file_not_in_the_table_names_nothing(tables):
    _q, names = tables["gh-0/I1/1"]
    diff = "diff --git a/x/new.py b/x/new.py\n--- a/x/new.py\n+++ b/x/new.py\n@@ -1 +1 @@\n-a\n+b\n"
    rec = parse_question(diff, names, time=dt.datetime(2025, 1, 1, tzinfo=UTC))
    assert rec.kind == "change" and rec.named == ()
