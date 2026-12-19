"""The two-pass reading with anchors and closure (plan row C26; PD 26-27, 118, 296, 529, 565; spec M12 point 4).

One test per invariant C26 states, each naming the break it catches:
1. the anchors are the candidates above the caller's cut on pass 1, and pass 2 never moves them (two passes, fixed);
2. the closure joins exactly the files tied to an anchor's file (a joint change that is an event, or a directed link)
   that are not candidates' files;
3. every line pass 2 reads is written relative to the anchors, the span being judged never its own anchor;
4. pass 2 reads what is new or changed and nothing else; the rest keep their pass-1 logits;
5. pass 2's tokens are the reader's (48,000 for the 150 M, 16,000 for the 0.6 B), filled as the longest prefix of the
   inputs in the caller's order.

The hand-worked case. Asked at 2026-01-31T00:00Z. Files a.py b.py c.py d.py e.py f.py g.py (one folder). Commits:
  c1 2026-01-01         touches a.py c.py          (an event)
  c2 2026-01-11         touches a.py b.py c.py     (an event)
  c3 2026-01-21 12:00   touches d.py g.py          (an event)
  m1 2026-01-25         touches a.py e.py, two parents: a merge, not an event
Edges: f.py imports a.py; g.py uses d.py.
Candidates, in the list's order: a#1 (a.py), b#1 (b.py), d#1 (d.py). The stand-in reader gives pass 1 a#1 3.0, b#1 -1.0,
d#1 0.5; the cut is "logit >= 1.0", so the one anchor is a#1 (b#1's pass-2 logit 5.0 must not make it one).
Ties with a.py: b.py c2 (1 event, 20 days before the moment, no link); c.py c1 and c2 (2, the last 20 days before);
d.py none; e.py none (m1 is a merge); f.py no event, link import_out (f.py -> a.py); g.py none (tied to d.py only).
So the closure joins c.py and f.py, not e.py or g.py; their spans c#1, c#2 and f#1 are new.
Lines (facts: nothing named, no frame, no votes, no ranks). Pass 1, every candidate:
  "named no; trace frame none; votes 0; rank L none, S none"                                         12 words
Pass 2, against the anchor a#1: a#1 has no anchor but itself, so its line is the pass-1 line: unchanged, not read again.
  b#1 "named no; trace frame none; anchor a.py: 1 joint changes, last 20 days ago, links none; votes 0; rank L none, S none"
  d#1 "named no; trace frame none; anchor a.py: 0 joint changes, links none; votes 0; rank L none, S none"
  c#1, c#2 as b#1 with "2 joint changes"; f#1 as d#1 with "links import_out".
Tokens (the stand-in tokenizer counts words; question "why does a fail" 4, path 1, code as written):
  b#1 4+1+23+4 = 32; d#1 4+1+19+4 = 28; c#1 4+1+23+4 = 32; c#2 4+1+23+4 = 32; f#1 4+1+19+2 = 26; in all 150.
"""
import collections
import sqlite3

import numpy as np
import pytest
from hypothesis import HealthCheck, given, settings
from hypothesis import strategies as st

from filefind.reader.facts import Anchor, span_facts, ties
from filefind.reader.passes import PASS2_TOKENS, PassError, closure, two_pass
from filefind.stores import STORED
from filefind.stores.build import SCHEMA
from tests.rows.conftest import Words

ASKED = "2026-01-31T00:00:00.000Z"
QUESTION = "why does a fail"
CODE = {"a#1": "def a(): return 1", "b#1": "def b(): return 2", "d#1": "def d(): return 4",
        "c#1": "def c(): return 3", "c#2": "def c2(): return 33", "f#1": "import a",
        "e#1": "def e(): pass", "g#1": "def g(): pass"}
SPAN_FILE = {s: s.split("#")[0] + ".py" for s in CODE}
PASS1 = {"def a(): return 1": 3.0, "def b(): return 2": -1.0, "def d(): return 4": 0.5}
PASS2 = {"def b(): return 2": 5.0, "def d(): return 4": -2.0, "def c(): return 3": 2.5,
         "def c2(): return 33": -0.5, "import a": 1.25}
NONE_LINE = "named no; trace frame none; votes 0; rank L none, S none"


def make_store(files, commits, edges):
    con = sqlite3.connect(":memory:")
    con.executescript(SCHEMA)
    for p in files:
        con.execute("INSERT INTO files VALUES (?, '100644', NULL, 0, 10, 'python', 3, 0)", (p,))
    for sha, t, n_parents, paths in commits:
        con.execute("INSERT INTO commits VALUES (?, ?, ?, 'msg', ?)", (sha, t, t, n_parents))
        for p in paths:
            con.execute("INSERT INTO touches VALUES (?, 'p0', ?, NULL, 'M', NULL, 1, 1)", (sha, p))
    for src, dst, kind in edges:
        con.execute("INSERT INTO edges VALUES (?, ?, ?, 1)", (src, dst, kind))
    return con


def hand_store():
    return make_store([f"{x}.py" for x in "abcdefg"],
                      [("c1", "2026-01-01T00:00:00.000Z", 1, ("a.py", "c.py")),
                       ("c2", "2026-01-11T00:00:00.000Z", 1, ("a.py", "b.py", "c.py")),
                       ("c3", "2026-01-21T12:00:00.000Z", 1, ("d.py", "g.py")),
                       ("m1", "2026-01-25T00:00:00.000Z", 2, ("a.py", "e.py"))],
                      [("f.py", "a.py", "import"), ("g.py", "d.py", "use")])


class StandInReader:
    """A reader whose logit is a table entry for the span's code: the pass-1 table when the line has no anchor, the
    pass-2 table when it has one. Records every call, as the codes read."""

    def __init__(self, p1, p2):
        self.p1, self.p2, self.calls = p1, p2, []

    def __call__(self, texts):
        codes, out = [], []
        for _, doc in texts:
            _, facts, code = doc.split("\n", 2)
            codes.append(code)
            out.append((self.p2 if "anchor " in facts else self.p1)[code])
        self.calls.append(codes)
        return np.array(out)


def run(con, reader, candidates=("a#1", "b#1", "d#1"), order=lambda inp: 0, template="150m", **kw):
    args = dict(kind="issue", question=QUESTION, asked_at=ASKED, candidates=candidates, span_file=SPAN_FILE,
                span_text=CODE, facts=span_facts(SPAN_FILE, [], [], [], {}), read=reader,
                above_cut=lambda s, z: bool(z >= 1.0),
                spans_of=lambda f: [s for s in sorted(SPAN_FILE) if SPAN_FILE[s] == f],
                order=order, offsets=Words().offsets, template=template)
    args.update(kw)
    return two_pass(con, **args)


def test_anchors_are_pass_ones_above_the_cut_and_pass_two_never_moves_them():
    """Break caught: anchors taken without the caller's cut (every positive logit, a top-k), or from pass 2's
    logits, or a third pass. b#1 reads 5.0 in pass 2 and is not an anchor; d#1 is positive but under the cut."""
    reader = StandInReader(PASS1, PASS2)
    r = run(hand_store(), reader)
    assert r.pass1 == {"a#1": 3.0, "b#1": -1.0, "d#1": 0.5}
    assert r.anchors == (Anchor("a#1", "a.py", None),)
    assert len(reader.calls) == 2


def test_the_closure_joins_exactly_the_files_tied_to_an_anchor():
    """Break caught: a merge counted as an event (e.py would join), a link read in one direction only (f.py would be
    missed), a symmetric kind taken as a link (folder siblings: every file would join), a candidate's file joined
    again (b.py), a file tied only to a candidate that is not an anchor joined (g.py)."""
    r = run(hand_store(), StandInReader(PASS1, PASS2))
    assert r.joined == ("c.py", "f.py")
    assert [i.span_id for i in r.inputs if i.new] == ["c#1", "c#2", "f#1"]


def test_pass_two_reads_lines_relative_to_the_anchors_never_its_own():
    """Break caught: pass 2 reading the pass-1 line, a line against the start files or every candidate, a span
    written against itself (a#1 would then read 'anchor a.py: 2 joint changes' and count as changed)."""
    r = run(hand_store(), StandInReader(PASS1, PASS2))
    line = {i.span_id: i.content.facts for i in r.inputs}
    tie_1 = "anchor a.py: 1 joint changes, last 20 days ago, links none"
    tie_2 = "anchor a.py: 2 joint changes, last 20 days ago, links none"
    assert line == {
        "b#1": f"named no; trace frame none; {tie_1}; votes 0; rank L none, S none",
        "d#1": "named no; trace frame none; anchor a.py: 0 joint changes, links none; votes 0; rank L none, S none",
        "c#1": f"named no; trace frame none; {tie_2}; votes 0; rank L none, S none",
        "c#2": f"named no; trace frame none; {tie_2}; votes 0; rank L none, S none",
        "f#1": "named no; trace frame none; anchor a.py: 0 joint changes, links import_out; votes 0; rank L none, S none"}
    assert {i.span_id: [(a, t.joint, t.links) for a, t in i.ties] for i in r.inputs} == {
        "b#1": [("a.py", 1, ())], "d#1": [("a.py", 0, ())], "c#1": [("a.py", 2, ())], "c#2": [("a.py", 2, ())],
        "f#1": [("a.py", 0, ("import_out",))]}


def test_pass_two_reads_what_is_new_or_changed_and_the_rest_keep_pass_one():
    """Break caught: pass 2 reading every candidate again (a#1 is unchanged), reading only the joined spans (b#1 and
    d#1 changed), or a final logit taken from the wrong pass. With no anchor there is nothing new or changed."""
    reader = StandInReader(PASS1, PASS2)
    r = run(hand_store(), reader)
    assert r.unchanged == ("a#1",)
    assert reader.calls == [["def a(): return 1", "def b(): return 2", "def d(): return 4"],
                            ["def b(): return 2", "def d(): return 4", "def c(): return 3", "def c2(): return 33",
                             "import a"]]
    assert r.read == ("b#1", "d#1", "c#1", "c#2", "f#1") and r.left_out == ()
    assert r.final == {"a#1": 3.0, "b#1": 5.0, "d#1": -2.0, "c#1": 2.5, "c#2": -0.5, "f#1": 1.25}
    assert [i.tokens for i in r.inputs] == [32, 28, 32, 32, 26] and r.tokens == 150
    quiet = StandInReader(PASS1, PASS2)
    r0 = run(hand_store(), quiet, above_cut=lambda s, z: False)
    assert (r0.anchors, r0.joined, r0.inputs, r0.read) == ((), (), (), ())
    assert r0.final == r0.pass1 == {"a#1": 3.0, "b#1": -1.0, "d#1": 0.5} and len(quiet.calls) == 1


def test_the_callers_order_decides_what_is_read_first():
    """Break caught: the order key ignored (the base order kept). Key: most joint changes first, then most links:
    c#1, c#2 (2), b#1 (1), f#1 (0, one link), d#1 (0, none)."""
    def strength(inp):
        return (-sum(t.joint for _, t in inp.ties), -sum(len(t.links) for _, t in inp.ties))
    reader = StandInReader(PASS1, PASS2)
    r = run(hand_store(), reader, order=strength)
    assert r.read == ("c#1", "c#2", "b#1", "f#1", "d#1")
    assert reader.calls[1] == ["def c(): return 3", "def c2(): return 33", "def b(): return 2", "import a",
                               "def d(): return 4"]


def budget_case():
    """a.py (the one candidate, the anchor) and 110 partners p000..p109, p_i tied to a.py by 1 + i % 3 events, and z.py
    by 1 event. Every p_i span: 4 (question) + 1 (path) + 23 (its line, as b#1's) + 430 (its 500 words cut to 430) =
    458 tokens; z.py's span: 4 + 1 + 23 + 2 = 30."""
    files = ["a.py"] + [f"p{i:03d}.py" for i in range(110)] + ["z.py"]
    commits, n = [], 0
    for i in range(110):
        for _ in range(1 + i % 3):
            commits.append((f"k{n}", f"2026-01-{1 + n % 28:02d}T00:00:00.000Z", 1, ("a.py", f"p{i:03d}.py")))
            n += 1
    commits.append(("kz", "2026-01-02T00:00:00.000Z", 1, ("a.py", "z.py")))
    span_file = {f[:-3] + "#1": f for f in files}
    code = {s: ("x " * 500).strip() for s in span_file}
    code["a#1"], code["z#1"] = "def a(): return 1", "x y"
    return make_store(files, commits, []), span_file, code


@pytest.mark.parametrize("template", ["150m", "0.6b"])
def test_pass_two_fills_the_readers_tokens_as_the_longest_prefix(template):
    """Break caught: one budget for both readers, a budget passed by one input, or a greedy fill that reads a later,
    smaller input after the first that does not fit (z.py, 30 tokens, fits what is left in both cases).
    Order: most joint changes first, then the path. The classes: 3 events, i % 3 == 2 (36 files: p002, p005, ..,
    p107); 2 events, i % 3 == 1 (37: p001, .., p109); 1 event, i % 3 == 0 (37: p000, .., p108), then z.py.
    150 M: 48,000 // 458 = 104 inputs, 47,632 tokens (105 would be 48,090): 36 + 37 + the first 31 of the last class
    (p000 .. p090); left out p093, p096, p099, p102, p105, p108 and z.py; 368 tokens are left, z.py's 30 are not read.
    0.6 B: 16,000 // 458 = 34 inputs, 15,572 tokens (35 would be 16,030): p002, p005, .., p101; left out the other
    two of the first class (p104, p107), the 74 of the next two, and z.py."""
    con, span_file, code = budget_case()
    reader = StandInReader({"def a(): return 1": 3.0}, collections.defaultdict(float))   # pass 2 reads codes as cut
    r = run(con, reader, candidates=("a#1",), span_file=span_file, span_text=code,
            facts=span_facts(span_file, [], [], [], {}), template=template,
            spans_of=lambda f: [f[:-3] + "#1"],
            order=lambda inp: (-inp.ties[0][1].joint, inp.file))
    assert len(r.joined) == 111 and r.unchanged == ("a#1",)
    assert {i.tokens for i in r.inputs if i.file != "z.py"} == {458}
    assert [i.tokens for i in r.inputs if i.file == "z.py"] == [30]
    if template == "150m":
        assert (len(r.read), r.tokens, r.budget) == (104, 47_632, 48_000)
        assert r.left_out == ("p093#1", "p096#1", "p099#1", "p102#1", "p105#1", "p108#1", "z#1")
    else:
        assert (len(r.read), r.tokens, r.budget) == (34, 15_572, 16_000)
        assert r.read == tuple(f"p{i:03d}#1" for i in range(2, 102, 3))
        assert r.left_out[:2] == ("p104#1", "p107#1") and r.left_out[-1] == "z#1" and len(r.left_out) == 77
    assert len(reader.calls[1]) == len(r.read)
    assert set(r.final) == {"a#1"} | set(r.read)


TIMES = [f"2026-01-{d:02d}T00:00:00.000Z" for d in range(1, 29)]


@st.composite
def stores(draw):
    n = draw(st.integers(3, 8))
    files = [f"f{i}.py" for i in range(n)]
    commits = [(f"c{j}", draw(st.sampled_from(TIMES)), draw(st.sampled_from([1, 1, 2])),
                tuple(draw(st.lists(st.sampled_from(files), min_size=1, max_size=4, unique=True))))
               for j in range(draw(st.integers(0, 8)))]
    edges = list({(a, b, k) for a, b, k in draw(st.lists(st.tuples(st.sampled_from(files), st.sampled_from(files),
                                                                    st.sampled_from(STORED)), max_size=8))
                  if a != b})
    cands = draw(st.lists(st.sampled_from(files), min_size=1, unique=True))
    anchors = draw(st.lists(st.sampled_from(cands), unique=True))
    return files, commits, edges, cands, anchors


@settings(max_examples=300, deadline=None, suppress_health_check=[HealthCheck.too_slow])
@given(stores())
def test_the_closure_is_the_files_whose_line_would_show_a_tie(case):
    """Oracle: facts.ties, the facts line's own count (the events of both files, merges excluded; the directed kinds
    from the file's side). The closure (from the anchors' side) must give exactly the files with a non-zero tie to an
    anchor file, less the candidates' files."""
    files, commits, edges, cands, anchors = case
    con = make_store(files, commits, edges)
    t = ties(con, {(f, a) for f in files for a in anchors}, ASKED)
    want = tuple(sorted(f for f in files if f not in cands
                        and any(t[(f, a)].joint > 0 or t[(f, a)].links for a in anchors)))
    assert closure(con, anchors, cands, ASKED) == want


def test_a_missing_input_raises():
    """No silent fallback: a joined span without facts, a cut that is not a bool, a reader not named."""
    facts = span_facts({s: f for s, f in SPAN_FILE.items() if s != "f#1"}, [], [], [], {})
    with pytest.raises(PassError, match="f#1"):
        run(hand_store(), StandInReader(PASS1, PASS2), facts=facts)
    with pytest.raises(PassError, match="bool"):
        run(hand_store(), StandInReader(PASS1, PASS2), above_cut=lambda s, z: z)
    with pytest.raises(PassError, match="template"):
        run(hand_store(), StandInReader(PASS1, PASS2), template="8b")
