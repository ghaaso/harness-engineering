"""The six channels against hand-worked cases (plan rows C11 to C16; spec M1 blocks A and F for H and P).

The tree (every file small enough to work by hand), spans as the parser gives them (one function span and one skeleton
span for a file with one definition):
    pkg/a.py   `from pkg.b import f` / `from . import c` / blank, blank / `def run():` / `    f()`      (run: lines 5-6)
    pkg/b.py   `def f(): return 1`      pkg/c.py `def g(): return 2`      pkg/d.py `def h(): return 3`
    other/c.py `def g(): return 4`      tests/test_b.py imports pkg.b and calls f
The question is asked at 2026-06-01T00:00:00Z (ASKED). 2025-06-01 is 365 days before it, 2024-06-01 is 730 days before
it (no 29 February lies between 2024-06-01 and 2026-06-01).

History (non-merge events unless said):
    k1  2026-06-01  (age 0)    touches a, b                         n = 2   kernel (1/2) * 1       = 0.5
    k2  2025-06-01  (age 365)  touches a, b, c, d                   n = 4   kernel (1/4) * 0.5     = 0.125
    k3  2024-06-01  (age 730)  touches a, c (renamed from cc), gone n = 3   kernel (1/3) * 0.25    = 1/12
    m1  2025-12-01  a MERGE of k2 and k3, touching a and d against both parents: not an event, counts nothing.
    ("gone.py" is not in the tree; a rename is one touch.)
"""
import datetime as dt
import math

import pytest

from filefind.channels import (EHit, RRF_K, SpanHit, bm25_scores, channel_e, channel_g, channel_h, channel_l,
                               channel_p, channel_ranks, channel_s, cosine_scores, e_file_scores, file_scores, rrf,
                               top_files)
from filefind.question import parse_question
from filefind.replay.driver import Commit, Touch
from filefind.stores import VectorStore, build_store, open_store

from .conftest import make_replay, names_from_store, sha

ASKED = "2026-06-01T00:00:00.000000Z"
UTC_ASKED = dt.datetime(2026, 6, 1, tzinfo=dt.timezone.utc)

FILES = {
    "pkg/a.py": "from pkg.b import f\nfrom . import c\n\n\ndef run():\n    f()\n",
    "pkg/b.py": "def f():\n    return 1\n",
    "pkg/c.py": "def g():\n    return 2\n",
    "pkg/d.py": "def h():\n    return 3\n",
    "other/c.py": "def g():\n    return 4\n",
    "tests/test_b.py": "from pkg.b import f\n\n\ndef test_f():\n    assert f() == 1\n",
}
K1, K2, K3, M1 = sha("1"), sha("2"), sha("3"), sha("4")


def _t(sha_, parent, path, old=None, ch="M"):
    return Touch(sha_, parent, path, old, ch, 90 if old else None, 1, 1)


COMMITS = (
    Commit(K1, ("p0",), "2026-06-01T00:00:00.000000Z", "2026-06-01T00:00:00.000000Z", "fix parser crash"),
    Commit(K2, ("p0",), "2025-06-01T00:00:00.000000Z", "2025-06-01T00:00:00.000000Z", "update docs"),
    Commit(K3, ("p0",), "2024-06-01T00:00:00.000000Z", "2024-06-01T00:00:00.000000Z", "add parser tests"),
    Commit(M1, (K2, K3), "2025-12-01T00:00:00.000000Z", "2025-12-01T00:00:00.000000Z", "merge"),
)
TOUCHES = (
    _t(K1, "p0", "pkg/a.py"), _t(K1, "p0", "pkg/b.py"),
    _t(K2, "p0", "pkg/a.py"), _t(K2, "p0", "pkg/b.py"), _t(K2, "p0", "pkg/c.py"), _t(K2, "p0", "pkg/d.py"),
    _t(K3, "p0", "pkg/a.py"), _t(K3, "p0", "pkg/c.py", "pkg/cc.py", "R"), _t(K3, "p0", "gone.py", None, "D"),
    _t(M1, K2, "pkg/a.py"), _t(M1, K2, "pkg/d.py"), _t(M1, K3, "pkg/a.py"), _t(M1, K3, "pkg/d.py"),
)


@pytest.fixture(scope="module")
def con(tmp_path_factory, cfg):
    p = tmp_path_factory.mktemp("chan") / "s.sqlite"
    build_store(p, make_replay(FILES, COMMITS, TOUCHES), cfg)
    return open_store(p)


def _record(con, text, kind=None):
    return parse_question(text, names_from_store(con), time=UTC_ASKED, kind=kind)


# ------------------------------------------------------------------------------------------------------- the fusion

def test_ranks_and_fusion_by_hand():
    # scores 3, 3, 1, 0: the two 3s share ranks 1 and 2 -> 1.5 each; 1 is rank 3; 0 is not in the channel.
    assert channel_ranks([("a", 3), ("b", 3), ("c", 1), ("d", 0)]) == {"a": 1.5, "b": 1.5, "c": 3.0}
    assert RRF_K == 60
    # E {x}, L {x best, y}, S {y best, z}: x = 1/61 + 1/61 = 0.032787, y = 1/62 + 1/61 = 0.032522, z = 1/62 = 0.016129
    fused = rrf([channel_ranks([("x", 1)]), channel_ranks([("x", 5), ("y", 4)]), channel_ranks([("y", 2), ("z", 1)])])
    assert fused["x"] == pytest.approx(2 / 61) and fused["y"] == pytest.approx(1 / 62 + 1 / 61)
    assert fused["z"] == pytest.approx(1 / 62)
    assert top_files([{"x": 1}, {"x": 5, "y": 4}, {"y": 2, "z": 1}], 2) == ["x", "y"]
    assert top_files([{"b": 1, "a": 1}], 5) == ["a", "b"]      # a tie is broken by path


# --------------------------------------------------------------------------------------------------------------- E

def test_e_names_by_hand(con):
    # "pkg/b.py fails when run calls f and g": the path pkg/b.py (one file-level hit, weight 1); the identifier `run`,
    # defined in one file: its span pkg/a.py#function:run:5-6, weight 1/1; `f`: pkg/b.py's span, weight 1; `g`, defined
    # in pkg/c.py and other/c.py (m = 2): one hit per file, weight 1/2 each. The words fails/when/calls/and name nothing.
    hits = channel_e(con, _record(con, "pkg/b.py fails when run calls f and g"), "last")
    assert hits == [
        EHit("pkg/b.py", None, "path", "pkg/b.py", 1.0, None),
        EHit("pkg/a.py", "pkg/a.py#function:run:5-6", "symbol", "run", 1.0, None),
        EHit("pkg/b.py", "pkg/b.py#function:f:1-2", "symbol", "f", 1.0, None),
        EHit("other/c.py", "other/c.py#function:g:1-2", "symbol", "g", 0.5, None),
        EHit("pkg/c.py", "pkg/c.py#function:g:1-2", "symbol", "g", 0.5, None),
    ]
    assert e_file_scores(hits) == {"pkg/b.py": 1.0, "pkg/a.py": 1.0, "other/c.py": 0.5, "pkg/c.py": 0.5}


TRACE = ('Traceback (most recent call last):\n  File "/srv/app/pkg/a.py", line 6, in run\n    boom\n'
         '  File "/srv/app/pkg/b.py", line 2, in f\n    boom\nValueError: x\n')


def test_e_trace_depth_innermost_first_by_hand(con):
    # Python lists the innermost frame last: pkg/b.py line 2 (span f, lines 1-2) is depth 1, pkg/a.py line 6 (span run,
    # lines 5-6) is depth 2. With the other end innermost the depths swap.
    last = channel_e(con, _record(con, TRACE), "last")
    assert [(h.file, h.span_id, h.kind, h.depth) for h in last] == [
        ("pkg/a.py", "pkg/a.py#function:run:5-6", "frame", 2), ("pkg/b.py", "pkg/b.py#function:f:1-2", "frame", 1)]
    first = channel_e(con, _record(con, TRACE), "first")
    assert [h.depth for h in first] == [1, 2]
    with pytest.raises(ValueError):
        channel_e(con, _record(con, TRACE), "innermost")


def test_e_module_level_frame_is_a_file_hit(con):
    # line 1 of pkg/a.py (an import) is in no definition span: a file-level hit, depth 1 (the only frame)
    t = 'Traceback (most recent call last):\n  File "pkg/a.py", line 1, in <module>\n    x\nImportError: y\n'
    assert channel_e(con, _record(con, t), "last") == [EHit("pkg/a.py", None, "frame", "pkg/a.py", 1.0, 1)]


def test_e_raises_for_a_name_not_in_the_store(con):
    from filefind.question.names import NameTable, NSpan
    other = NameTable(["zzz.py"], [NSpan("zzz.py#function:q:1-2", "zzz.py", "q", "function", 1, 2)])
    rec = parse_question("zzz.py q", other, time=UTC_ASKED)
    with pytest.raises(KeyError):
        channel_e(con, rec, "last")


# --------------------------------------------------------------------------------------------------------------- L

def test_l_words(con):
    rec = _record(con, "quagga")
    assert channel_l(con, rec) == []                       # no span holds the word
    rec = _record(con, "return")
    hits = channel_l(con, rec)
    # `return` is in the body of the spans of b, c, d and other/c (one `return` each); test_b.py has none.
    assert {h.file for h in hits} >= {"pkg/b.py", "pkg/c.py", "pkg/d.py", "other/c.py"}
    assert "tests/test_b.py" not in {h.file for h in hits}
    assert all(isinstance(h, SpanHit) and h.span_id.startswith(h.file) for h in hits)
    assert [h.score for h in hits] == sorted((h.score for h in hits), reverse=True)
    assert len(channel_l(con, rec, limit=2)) == 2
    # a file scores as its best span
    assert file_scores([SpanHit("s1", "x", 1.0), SpanHit("s2", "x", 3.0), SpanHit("s3", "y", 2.0)]) == {"x": 3.0, "y": 2.0}


# --------------------------------------------------------------------------------------------------------------- S

def test_s_dot_products_by_hand(con):
    # run (1, 0), f (0.5, 0.5), g of pkg/c.py (0, 1); the question (1, 0.5): dots 1, 0.75, 0.5, all exact in float16.
    ids = ["pkg/a.py#function:run:5-6", "pkg/b.py#function:f:1-2", "pkg/c.py#function:g:1-2"]
    vs = VectorStore.from_vectors(ids, [[1, 0], [0.5, 0.5], [0, 1]])
    hits = channel_s(con, vs, [1, 0.5])
    assert [(h.span_id, h.file, h.score) for h in hits] == [
        (ids[0], "pkg/a.py", 1.0), (ids[1], "pkg/b.py", 0.75), (ids[2], "pkg/c.py", 0.5)]
    assert [h.span_id for h in channel_s(con, vs, [1, 0.5], limit=2)] == ids[:2]
    bad = VectorStore.from_vectors(["not/a/span"], [[1, 0]])
    with pytest.raises(KeyError):
        channel_s(con, bad, [1, 0])


# --------------------------------------------------------------------------------------------------------------- H

def test_h_by_hand(con):
    # start a (weight 1). Partners (in the tree) and the events that touch both a and the partner:
    #   b: k1 (0.5) + k2 (0.125)                = 0.625
    #   c: k2 (0.125) + k3 (1/12, a rename counts once, n = 3)   = 0.208333...
    #   d: k2 (0.125); the merge m1 touches a and d but is not an event
    #   gone.py: k3, but it is not a file of the tree: absent
    got = channel_h(con, {"pkg/a.py": 1.0}, ASKED)
    assert list(got) == ["pkg/b.py", "pkg/c.py", "pkg/d.py"]
    assert got["pkg/b.py"] == pytest.approx(0.625)
    assert got["pkg/c.py"] == pytest.approx(0.125 + 1 / 12)
    assert got["pkg/d.py"] == pytest.approx(0.125)


def test_h_two_start_files_with_weights_by_hand(con):
    # starts a (1) and b (2). From a as above. From b: k1 -> a 0.5; k2 -> a, c, d at 0.125 each; weight 2:
    #   a: 2 * (0.5 + 0.125) = 1.25;   b: from a 0.625 (b is a partner of a);
    #   c: 0.125 + 1/12 + 2 * 0.125 = 0.458333;   d: 0.125 + 2 * 0.125 = 0.375
    got = channel_h(con, {"pkg/a.py": 1.0, "pkg/b.py": 2.0}, ASKED)
    assert got == pytest.approx({"pkg/a.py": 1.25, "pkg/b.py": 0.625, "pkg/c.py": 0.125 + 1 / 12 + 0.25,
                                 "pkg/d.py": 0.375})


def test_h_refuses_what_it_cannot_read(con):
    with pytest.raises(KeyError):
        channel_h(con, {"gone.py": 1.0}, ASKED)                # not a file of the tree
    with pytest.raises(ValueError):
        channel_h(con, {"pkg/a.py": 0.0}, ASKED)
    with pytest.raises(ValueError):
        channel_h(con, {"pkg/a.py": 1.0}, None)                # no moment: no count


def test_h_age_is_the_questions_moment_not_the_wall_clock(con):
    # asked a year earlier than ASKED, k2 (2025-06-01) is then exactly 0 days old, k1 is after it (age clamped to 0),
    # and k3 is 365 days old (factor 0.5): b: k1 0.5 + k2 0.25 = 0.75; c: k2 0.25 + k3 (1/3 * 0.5) = 0.25 + 1/6
    got = channel_h(con, {"pkg/a.py": 1.0}, "2025-06-01T00:00:00.000000Z")
    assert got["pkg/b.py"] == pytest.approx(0.75)
    assert got["pkg/c.py"] == pytest.approx(0.25 + 1 / 6)


# --------------------------------------------------------------------------------------------------------------- G

def test_g_links_by_hand(con):
    # from pkg/b.py: imported by a and test_b (import_in), used by them (use_in: f() is called in a.run and in test_f),
    # test_b is a test that imports b (test_import_in) and shares its core name b (test_name_in).
    # from pkg/a.py: imports b and c (import_out; `from . import c` resolves to pkg/c.py), uses f in b (use_out); g is
    # never called, so there is no name_unresolved edge.
    got = {(h.start, h.kind, h.neighbor): h.n for h in channel_g(con, ["pkg/b.py", "pkg/a.py"])}
    assert got == {
        ("pkg/b.py", "import_in", "pkg/a.py"): 1, ("pkg/b.py", "import_in", "tests/test_b.py"): 1,
        ("pkg/b.py", "use_in", "pkg/a.py"): 1, ("pkg/b.py", "use_in", "tests/test_b.py"): 1,
        ("pkg/b.py", "test_import_in", "tests/test_b.py"): 1, ("pkg/b.py", "test_name_in", "tests/test_b.py"): 1,
        ("pkg/a.py", "import_out", "pkg/b.py"): 1, ("pkg/a.py", "import_out", "pkg/c.py"): 1,
        ("pkg/a.py", "use_out", "pkg/b.py"): 1,
    }
    with pytest.raises(KeyError):
        channel_g(con, ["nope.py"])


# --------------------------------------------------------------------------------------------------------------- P

def test_p_cosine_votes_by_hand(con):
    # message vectors (question (1, 0)): k1 (0.5, 0) -> 0.5, k2 (0.25, 0) -> 0.25, k3 (1, 0) -> 1.0. The merge m1 has no
    # vector (it is not an event). With k = 2 the nearest are k3 (1.0) and k1 (0.5):
    #   k3 votes 1.0 * (1/3) * 0.25 = 1/12 for a, pkg/c.py (gone.py is not in the tree)
    #   k1 votes 0.5 * (1/2) * 1 = 0.25 for a, b
    vs = VectorStore.from_vectors([K1, K2, K3], [[0.5, 0], [0.25, 0], [1, 0]])
    sims = cosine_scores(con, vs, [1, 0])
    assert sims == {K1: 0.5, K2: 0.25, K3: 1.0}
    got = channel_p(con, sims, ASKED, k=2)
    assert got == pytest.approx({"pkg/a.py": 1 / 12 + 0.25, "pkg/b.py": 0.25, "pkg/c.py": 1 / 12})
    # all three: k2 adds 0.25 * (1/4) * 0.5 = 0.03125 to a, b, c, d
    got3 = channel_p(con, sims, ASKED, k=3)
    assert got3 == pytest.approx({"pkg/a.py": 1 / 12 + 0.25 + 0.03125, "pkg/b.py": 0.25 + 0.03125,
                                  "pkg/c.py": 1 / 12 + 0.03125, "pkg/d.py": 0.03125})


def test_p_refuses_a_merge_or_unknown_commit(con):
    with pytest.raises(KeyError):
        channel_p(con, {M1: 1.0}, ASKED)
    bad = VectorStore.from_vectors([M1], [[1, 0]])
    with pytest.raises(KeyError):
        cosine_scores(con, bad, [1, 0])


def test_p_bm25_by_hand(con):
    # documents: the messages of the three events (the merge is not one): "fix parser crash" (3 words), "update docs"
    # (2), "add parser tests" (3); N = 3, mean length 8/3.
    # "docs": held by k2 only, n = 1: idf = ln((3 - 1 + 0.5) / (1 + 0.5)); f = 1, D = 2:
    #   idf * 2.2 / (1 + 1.2 * (0.25 + 0.75 * 2 / (8/3)))
    want = math.log(2.5 / 1.5) * 2.2 / (1 + 1.2 * (0.25 + 0.75 * 2 / (8 / 3)))
    assert bm25_scores(con, "docs") == pytest.approx({K2: want})
    # "parser": held by two of three, idf = ln(1.5 / 2.5) < 0 -> 1e-6; D = 3 for both
    w = 1e-6 * 2.2 / (1 + 1.2 * (0.25 + 0.75 * 3 / (8 / 3)))
    assert bm25_scores(con, "parser") == pytest.approx({K1: w, K3: w})
    assert bm25_scores(con, "nothing here") == {}
    # and the votes follow: "docs" alone, k = 20: k2 votes `want` * (1/4) * 0.5 for a, b, c, d
    got = channel_p(con, bm25_scores(con, "docs"), ASKED)
    assert got == pytest.approx({p: want / 8 for p in ("pkg/a.py", "pkg/b.py", "pkg/c.py", "pkg/d.py")})
