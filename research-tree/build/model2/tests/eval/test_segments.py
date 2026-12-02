"""The segments every arm's prediction is read on (row mb-EVAL; spec M7, the arm table and "Segments are computed from
the exact columns and the labels by the evaluation unit before any run and stored with its package"; M15 point 1 for
the date flags; point 14 of the intervals file for mb-EVAL: every segment reports its G).

Each segment's members below are worked by hand from M7's wording, one fact at a time; the code's output is never the
source of an expected value. The breaks these catch: a segment that reads the wrong fact or the wrong sign of it (joint
history, code link, paths of two links, named files, the date flags); a question with no rankable right file put in a
segment; a file segment read with the whole question's measure; a store whose hash depends on input order; a segment
with one cluster read as if it had an interval.
"""
import pytest
from hypothesis import given, settings, strategies as st

from evalkit import even_design
from filefind.eval.design import Design, EvalError
from filefind.eval.segments import QuestionFacts, RightFileFacts, compute, counts, read_segment

DESIGN = Design.for_group(even_design(("S1", "S2"), per=2), "valid")   # gh-1, gh-2 in S1; gh-3, gh-4 in S2
ORDER = ["S1", "S2"]


def f(path, joint, code, paths2, text):
    return RightFileFacts(path, joint, frozenset(code), paths2, text)


def q(qid, rid, kind, tier, right, named, any_joint, asked_after, created_after, files, pairs=()):
    return QuestionFacts(qid, rid, kind, tier, 1, 1.0, frozenset(right), named, any_joint, asked_after, created_after,
                         tuple(files), frozenset(frozenset(p) for p in pairs))


FACTS = [
    # Q1: change, three right files, names no file, a joint event, asked and created before the bound.
    #   A: joint history with 2 start files, no code link, a path of <= 2 links, a text match
    #   B: no joint history, an import link from a start file, a path of <= 2 links, no text match
    #   C: no joint history, no code link, no path of <= 2 links, a text match. A and B are linked to each other.
    q("gh-1/q1", "gh-1", "change", "C1", "ABC", 0, True, False, False,
      [f("A", 2, [], 1, True), f("B", 0, ["import"], 1, False), f("C", 0, [], 0, True)], [("A", "B")]),
    # Q2: error, one right file, names two files, no joint event, asked and created after the bound.
    #   D: joint history with 1 start file, a call link, no path of <= 2 links, no text match.
    q("gh-2/q1", "gh-2", "error", "E1", "D", 2, False, True, True, [f("D", 1, ["call"], 0, False)]),
    # Q3: change (tier C1 as Q1: a segment is read per (kind, tier) cell, and a cell of one cluster has no
    # interval), two right files, names one file, a joint event, asked before and created after the bound.
    #   E: no joint history, call and import links, paths of <= 2 links, a text match
    #   F: joint history with 3 start files, a call link, no path of <= 2 links, a text match. E and F are linked.
    q("gh-3/q1", "gh-3", "change", "C1", "EF", 1, True, False, True,
      [f("E", 0, ["call", "import"], 2, True), f("F", 3, ["call"], 0, True)], [("E", "F")]),
    # Q4: no rankable right file: it has no value and falls in no segment (M8: counted on its own).
    q("gh-4/q1", "gh-4", "issue", "I3", "", 0, True, False, False, []),
]


def test_question_and_file_segments_by_hand():
    s = compute(FACTS, DESIGN)
    assert dict(s.questions) == {
        "kind:change": {"gh-1/q1", "gh-3/q1"},                 # no marks; bias removed
        "kind:error": {"gh-2/q1"},                              # no marks (Q4's issue kind: no right file, absent)
        "stratum:S1": {"gh-1/q1", "gh-2/q1"}, "stratum:S2": {"gh-3/q1"},
        "any_joint_event": {"gh-1/q1", "gh-3/q1"},             # no gate
        "names_no_file": {"gh-1/q1"},                           # the bridge; the merge without channel P
        "right_3plus": {"gh-1/q1"}, "right_1": {"gh-2/q1"},     # model B (Q3 has two: in neither)
        "asked_after_bound": {"gh-2/q1"}, "asked_before_bound": {"gh-1/q1", "gh-3/q1"},
        "created_after_bound": {"gh-2/q1", "gh-3/q1"}, "created_before_bound": {"gh-1/q1"},
    }
    assert {k: dict(v) for k, v in s.files.items()} == {
        "text_and_joint": {"gh-1/q1": {"A"}, "gh-3/q1": {"F"}},          # C has text but no joint; D joint, no text
        "code_no_joint:import": {"gh-1/q1": {"B"}, "gh-3/q1": {"E"}},    # per kind of link (kinds merged)
        "code_no_joint:call": {"gh-3/q1": {"E"}},                        # D and F have a call link but joint history
        "two_links_joint": {"gh-1/q1": {"A"}},                           # F is joint but has no path of <= 2 links
        "no_joint_no_code": {"gh-1/q1": {"C"}},                          # B and E have code links
        "no_joint_no_path2": {"gh-1/q1": {"C"}},                         # B and E have paths of <= 2 links
        "linked_to_right": {"gh-1/q1": {"A", "B"}, "gh-3/q1": {"E", "F"}},
    }
    assert s.skipped == ()


# A model's order per question. R is each question's number of right files.
ORDERS = {"gh-1/q1": ["A", "X", "C", "B", "Y"],   # R 3: top 3 {A, X, C}: right A, C -> 2/3
          "gh-2/q1": ["Z", "D"],                   # R 1: top 1 {Z} -> 0
          "gh-3/q1": ["F", "E", "Z"],              # R 2: top 2 {F, E} -> 1
          "gh-4/q1": ["A"]}
FACT = {x.question_id: x for x in FACTS}


def test_reading_a_question_segment_and_a_file_segment_by_hand():
    s = compute(FACTS, DESIGN)
    # kind:change: Q1 2/3 (cluster k1, S1) and Q3 1 (k3, S2), weights 1: (2/3 + 1)/2 = 5/6. Each stratum holds one
    # cluster, so the two are joined (the draw's order S1, S2): 2 clusters, 1 stratum, 1 degree of freedom.
    ch = read_segment("kind:change", s, FACT, ORDERS, DESIGN, stratum_order=ORDER)
    assert (ch.questions, ch.clusters) == (2, 2)
    assert ch.reading.combined.estimate == pytest.approx(5 / 6)
    assert ch.reading.combined.df == 1
    # linked_to_right, a file segment: of the segment's files, the share in the top R (R = all right files):
    #   Q1 {A, B}: top 3 {A, X, C} holds A -> 1/2;   Q3 {E, F}: top 2 holds both -> 1.   (1/2 + 1)/2 = 3/4.
    # Read with the whole question's measure it would be (2/3 + 1)/2 = 5/6 instead.
    lk = read_segment("linked_to_right", s, FACT, ORDERS, DESIGN, stratum_order=ORDER)
    assert lk.reading.combined.estimate == pytest.approx(3 / 4)
    # no_joint_no_code holds one question in one cluster: no interval, and it says why.
    one = read_segment("no_joint_no_code", s, FACT, ORDERS, DESIGN, stratum_order=ORDER)
    assert (one.questions, one.clusters, one.reading) == (1, 1, None) and one.why_none
    none = read_segment("kind:issue", s, FACT, ORDERS, DESIGN, stratum_order=ORDER)
    assert (none.questions, none.clusters, none.reading) == (0, 0, None)


def test_counts_give_questions_right_files_and_clusters():
    # MH's count 7: per segment, (questions, right files, clusters).
    #   kind:change: Q1 (3 right files, k1) and Q3 (2, k3) -> (2, 5, 2)
    #   linked_to_right: Q1 {A, B} and Q3 {E, F} -> (2, 4, 2); right_1: Q2 -> (1, 1, 1)
    c = counts(compute(FACTS, DESIGN), FACT, DESIGN)
    assert c["kind:change"] == (2, 5, 2)
    assert c["linked_to_right"] == (2, 4, 2)
    assert c["right_1"] == (1, 1, 1)


def test_a_missing_text_match_fact_raises_unless_that_segment_is_skipped():
    blind = [FACTS[0]] + [q("gh-2/q1", "gh-2", "error", "E1", "D", 2, False, True, True,
                            [f("D", 1, ["call"], 0, None)])]
    with pytest.raises(EvalError):
        compute(blind, DESIGN)
    s = compute(blind, DESIGN, skip=("text_and_joint",))
    assert "text_and_joint" not in s.files and s.skipped == ("text_and_joint",)
    with pytest.raises(EvalError):
        read_segment("text_and_joint", s, FACT, ORDERS, DESIGN, stratum_order=ORDER)


def test_malformed_facts_are_refused():
    with pytest.raises(EvalError):   # joint change is not a code link (M1)
        compute([q("gh-1/q1", "gh-1", "change", "C1", "A", 0, True, False, False, [f("A", 0, ["joint"], 0, True)])],
                DESIGN)
    with pytest.raises(EvalError):   # the file facts must cover every right file once
        compute([q("gh-1/q1", "gh-1", "change", "C1", "AB", 0, True, False, False, [f("A", 0, [], 0, True)])], DESIGN)
    with pytest.raises(EvalError):   # a question twice
        compute([FACTS[1], FACTS[1]], DESIGN)


def test_the_stored_segments_change_when_a_fact_changes():
    a = compute(FACTS, DESIGN)
    moved = list(FACTS)
    moved[1] = q("gh-2/q1", "gh-2", "error", "E1", "D", 2, False, False, True, [f("D", 1, ["call"], 0, False)])
    b = compute(moved, DESIGN)
    assert b.questions["asked_before_bound"] == {"gh-1/q1", "gh-2/q1", "gh-3/q1"}
    assert a.sha256() != b.sha256()


@settings(max_examples=30, deadline=None, database=None)
@given(st.permutations(FACTS))
def test_the_stored_segments_do_not_depend_on_input_order(perm):
    # Determinism: the store is JSON over sets and dicts; its bytes and hash must not move with the facts' order.
    a, b = compute(FACTS, DESIGN), compute(perm, DESIGN)
    assert b.dump() == a.dump() and b.sha256() == a.sha256()
