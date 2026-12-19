"""Anchors at training never include the span being judged (the row's check; PD 441; spec M5 point 3).

Training anchors are drawn from the truth (the question's right spans of the list), so a right span among its own
anchors would read its own label in its facts line. The break it catches: the line of a span written against every
anchor of its question (the judged span not taken out), or taking out more than the judged span; and a draw that puts
a span outside the truth or the wrong pool among the anchors, or misses the rate of one wrong anchor in ten.
"""
import numpy as np
import pytest
from hypothesis import given, settings
from hypothesis import strategies as st

from filefind.reader.facts import Anchor, FactsError, FactsLine, SpanFacts, Tie, draw_anchors


def test_the_pass_never_writes_a_span_against_itself(pipeline):
    """mb-ROWS's pass over the stand-in, the anchor form: every item's line leaves its own span out of its anchors,
    and nothing else; some items are among their question's anchors, so the rule is exercised; where no other anchor
    shares the item's file, its stored facts never name that file as an anchor."""
    exercised = 0
    for qid, r in pipeline.rows.items():
        drawn = pipeline.anchors[qid]
        line = pipeline.lines[qid]
        for it, c in zip(r.reader, r.contents):
            used = line.anchors_of(it.span_id)
            assert it.span_id not in {a.span_id for a in used}
            assert used == tuple(a for a in drawn if a.span_id != it.span_id)
            if it.span_id in {a.span_id for a in drawn}:
                exercised += 1
                if not any(a.file == it.file for a in used):
                    assert f"anchor {it.file}:" not in c.facts
    assert exercised > 0


def _line(spans, files, anchors):
    facts = {s: SpanFacts(s, f, False, None, 0.0, None, None) for s, f in zip(spans, files)}
    tie_of = {(a, b): Tie(0, None, ()) for a in set(files) for b in set(files)}
    return FactsLine(facts, tie_of, "anchor", anchors)


@st.composite
def questions(draw):
    n = draw(st.integers(min_value=2, max_value=30))
    files = [f"f{draw(st.integers(min_value=0, max_value=5))}.py" for _ in range(n)]
    spans = [f"s{i}" for i in range(n)]
    right = draw(st.sets(st.sampled_from(spans), min_size=1, max_size=n))
    seed = draw(st.integers(min_value=0, max_value=2**32 - 1))
    return spans, files, [s for s in spans if s in right], [s for s in spans if s not in right], seed


@settings(max_examples=300, deadline=None)
@given(questions())
def test_no_line_holds_its_own_span_among_its_anchors(q):
    spans, files, truth, pool, seed = q
    span_file = dict(zip(spans, files))
    anchors = draw_anchors(truth, pool, span_file, np.random.default_rng(seed))
    line = _line(spans, files, anchors)
    for s, f in zip(spans, files):
        used = line.anchors_of(s)
        assert s not in {a.span_id for a in used}
        assert used == tuple(a for a in anchors if a.span_id != s)
        others = {a.file for a in used}
        text = line(s)
        assert all(f"anchor {g}:" in text for g in others)
        if f not in others:
            assert f"anchor {f}:" not in text


def test_the_draw_takes_the_truth_with_one_wrong_anchor_in_ten():
    """10 right spans, a pool of 50 wrong ones, 2,000 draws: each anchor is wrong with probability 1/10, so the share
    of wrong anchors is 0.1 with a standard error of sqrt(0.1 x 0.9 / 20,000) = 0.0021; 0.01 is about five of them."""
    truth = [f"r{i}" for i in range(10)]
    pool = [f"w{i}" for i in range(50)]
    span_file = {s: f"{s}.py" for s in truth + pool}
    rng = np.random.default_rng(7)
    wrong = 0
    for _ in range(2000):
        a = draw_anchors(truth, pool, span_file, rng)
        assert len(a) == 10 and len({x.span_id for x in a}) == 10
        assert all((x.span_id in truth) == x.right and (x.span_id in pool) != x.right for x in a)
        wrong += sum(not x.right for x in a)
    assert abs(wrong / 20000 - 0.1) < 0.01


def test_a_span_both_right_and_in_the_wrong_pool_raises():
    with pytest.raises(FactsError):
        draw_anchors(["a"], ["a", "b"], {"a": "a.py", "b": "b.py"}, np.random.default_rng(0))
    assert draw_anchors(["a"], [], {"a": "a.py"}, np.random.default_rng(0)) == (Anchor("a", "a.py", True),)
