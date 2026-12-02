"""The facts line of a hand-worked case in both forms (the row's check; spec M4, PD 288-289).

The break it catches: a fact from the wrong source or of the wrong pair (a merge counted as an event, the age of the
first joint change in place of the last, a link's direction reversed, a tie of ranks not shared, a frame's depth not the
innermost), a form that writes its references against the wrong files, and a line that never reaches the stored rows.

The case, worked by hand. The question is asked at 2026-01-31T00:00Z. Files a.py, b.py, c.py, d.py. Commits:
  c1 2026-01-01  touches a.py b.py          (an event)
  c2 2026-01-11  touches a.py b.py c.py     (an event)
  c3 2026-01-21  touches b.py               (an event)
  m1 2026-01-25  touches a.py c.py, two parents: a merge, not an event (M1's terms)
Edges: a.py imports b.py; c.py uses a.py (twice).
Ties of a.py: with b.py, events c1 and c2: 2, the last c2, 20 days before the moment, link import_out (a.py -> b.py);
with c.py, c2 only (m1 is a merge): 1, 20 days, link use_in (c.py -> a.py); with d.py none; with itself c1 and c2: 2.
Channels: E names a.py by path and in two trace frames of depths 3 and 2 (the innermost is 2), and d.py by a symbol.
L: b#g 9, c#h 7, a#f1 5, d#k 0 (a score of 0 is not in the channel): a#f1 ranks 3. S: a#f1 0.8 and d#k 0.8 share
ranks 1 and 2: 1.5 each; b#g 3. P votes a.py 0.5.
"""
import sqlite3
import types

from filefind.reader.facts import Anchor, FactsLine, facts_line_for, span_facts, ties
from filefind.rows.content import BUDGET_PATH_FACTS, cut_tokens
from filefind.stores.build import SCHEMA

ASKED = "2026-01-31T00:00:00.000Z"


def store():
    con = sqlite3.connect(":memory:")
    con.executescript(SCHEMA)
    for p in ("a.py", "b.py", "c.py", "d.py"):
        con.execute("INSERT INTO files VALUES (?, '100644', NULL, 0, 10, 'python', 3, 0)", (p,))
    commits = [("c1", "2026-01-01T00:00:00.000Z", 1, ("a.py", "b.py")),
               ("c2", "2026-01-11T00:00:00.000Z", 1, ("a.py", "b.py", "c.py")),
               ("c3", "2026-01-21T12:00:00.000Z", 1, ("b.py",)),
               ("m1", "2026-01-25T00:00:00.000Z", 2, ("a.py", "c.py"))]
    for sha, t, n, paths in commits:
        con.execute("INSERT INTO commits VALUES (?, ?, ?, 'msg', ?)", (sha, t, t, n))
        for p in paths:
            con.execute("INSERT INTO touches VALUES (?, 'p0', ?, NULL, 'M', NULL, 1, 1)", (sha, p))
    con.execute("INSERT INTO edges VALUES ('a.py', 'b.py', 'import', 1)")
    con.execute("INSERT INTO edges VALUES ('c.py', 'a.py', 'use', 2)")
    return con


SPAN_FILE = {"a#f1": "a.py", "a#f2": "a.py", "b#g": "b.py", "c#h": "c.py", "d#k": "d.py"}


def facts():
    e = [types.SimpleNamespace(file="a.py", kind="path", depth=None),
         types.SimpleNamespace(file="a.py", kind="frame", depth=3),
         types.SimpleNamespace(file="a.py", kind="frame", depth=2),
         types.SimpleNamespace(file="d.py", kind="symbol", depth=None)]
    hit = lambda s, v: types.SimpleNamespace(span_id=s, score=v)  # noqa: E731
    l_hits = [hit("b#g", 9.0), hit("c#h", 7.0), hit("a#f1", 5.0), hit("d#k", 0.0)]
    s_hits = [hit("a#f1", 0.8), hit("d#k", 0.8), hit("b#g", 0.1)]
    return span_facts(SPAN_FILE, e, l_hits, s_hits, {"a.py": 0.5, "b.py": 0.125})


def test_ties_worked_by_hand():
    t = ties(store(), {("a.py", "b.py"), ("a.py", "c.py"), ("a.py", "d.py"), ("a.py", "a.py")}, ASKED)
    assert (t[("a.py", "b.py")].joint, t[("a.py", "b.py")].age_last, t[("a.py", "b.py")].links) == (2, 20.0, ("import_out",))
    assert (t[("a.py", "c.py")].joint, t[("a.py", "c.py")].age_last, t[("a.py", "c.py")].links) == (1, 20.0, ("use_in",))
    assert (t[("a.py", "d.py")].joint, t[("a.py", "d.py")].age_last, t[("a.py", "d.py")].links) == (0, None, ())
    assert (t[("a.py", "a.py")].joint, t[("a.py", "a.py")].links) == (2, ())


def test_span_facts_worked_by_hand():
    f = facts()
    a = f["a#f1"]
    assert (a.named, a.trace_frame, a.votes, a.rank_l, a.rank_s) == (True, 2, 0.5, 3.0, 1.5)
    d = f["d#k"]
    assert (d.named, d.trace_frame, d.votes, d.rank_l, d.rank_s) == (True, None, 0.0, None, 1.5)
    b = f["b#g"]
    assert (b.named, b.trace_frame, b.votes, b.rank_l, b.rank_s) == (False, None, 0.125, 1.0, 3.0)


def test_the_line_in_both_forms_worked_by_hand():
    con, f = store(), facts()
    anchors = (Anchor("b#g", "b.py", True), Anchor("a#f1", "a.py", True), Anchor("c#h", "c.py", False))
    pipeline = facts_line_for(con, f, "anchor", anchors, ASKED)
    graph = facts_line_for(con, f, "start", ("c.py", "d.py"), ASKED)
    bare = facts_line_for(con, f, "none", (), ASKED)
    # the anchor form: a#f1 is not its own anchor, so a.py is not a reference of its line; b.py and c.py are
    assert pipeline("a#f1") == ("named yes; trace frame 2; "
                                "anchor b.py: 2 joint changes, last 20 days ago, links import_out; "
                                "anchor c.py: 1 joint changes, last 20 days ago, links use_in; "
                                "votes 0.5; rank L 3, S 1.5")
    # a#f2 has a#f1 among its anchors: a.py is then a reference of a.py's other span, with a.py's own events
    assert pipeline("a#f2") == ("named yes; trace frame 2; "
                                "anchor b.py: 2 joint changes, last 20 days ago, links import_out; "
                                "anchor a.py: 2 joint changes, last 20 days ago, links none; "
                                "anchor c.py: 1 joint changes, last 20 days ago, links use_in; "
                                "votes 0.5; rank L none, S none")
    # the start form (the graph family): the question's start files in place of anchors
    assert graph("a#f1") == ("named yes; trace frame 2; "
                             "start c.py: 1 joint changes, last 20 days ago, links use_in; "
                             "start d.py: 0 joint changes, links none; "
                             "votes 0.5; rank L 3, S 1.5")
    assert graph("d#k") == ("named yes; trace frame none; "
                            "start c.py: 0 joint changes, links none; start d.py: 0 joint changes, links none; "
                            "votes 0; rank L none, S 1.5")
    assert bare("a#f1") == "named yes; trace frame 2; votes 0.5; rank L 3, S 1.5"


def test_the_pass_stores_each_form_as_its_line_cut(pipeline, graph):
    """Through mb-ROWS's pass: every stored facts text (not dropped) is its span's line cut to what the path leaves
    of the 70 tokens, on the pass's tokenizer; the pipeline's lines are the anchor form, the graph family's the start
    form."""
    from tests.rows.conftest import Words
    tok = Words()
    for ps, word in ((pipeline, "anchor "), (graph, "start ")):
        seen = 0
        for qid, r in ps.rows.items():
            for it, c, dropped in zip(r.reader, r.contents, r.facts_dropped):
                line = ps.lines[qid](it.span_id)
                want, _ = cut_tokens(line, BUDGET_PATH_FACTS - c.n_tokens[1], tok.offsets)
                assert c.facts == want
                seen += word in line
        assert seen > 0
    assert not any("start " in ps_line(pipeline, q, it) for q, r in pipeline.rows.items() for it in r.reader)


def ps_line(ps, qid, item):
    return ps.lines[qid](item.span_id)
