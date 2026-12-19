"""The cut meets its token budget exactly and the files it drops are recorded (plan row C18; spec M5 point 1, M2 point 1;
RK 7 mb-MERGE point 6: no later stage recovers a file the cut drops).

The breaks these catch: a cut that stops early (tokens left that the next span would fit) or late (over the budget);
a cut that skips a span that does not fit and takes a later, smaller one (then a smaller budget is no longer a prefix
of the frozen list, M5 point 1, and mb-EVAL's 64,000-token reading differs from the cut at 64,000); a file with more
than its two best spans, or not its best ones; dropped files or spans not recorded, or recorded wrongly.

Property-based tests: Hypothesis, from the build's image (CC-BY-SA-4.0 guidance of Trail of Bits' property-based
testing skill was read as reference).
"""
import pytest
from hypothesis import example, given, settings, strategies as st

from filefind.eval.measure import prefix_by_tokens
from filefind.merge.cut import FROZEN_BUDGET, CutError, cut_list, full_list, share_inside

# Hand-worked case. Files in the merge's order a, b, c, d, e; spans best first with their tokens:
#   a: a1 700, a2 650, a3 900 (a3 is a's third span: never listed)
#   b: b1 400
#   c: c1 700, c2 700
#   d: d1 40, d2 200
#   e: none (a file with no span)
# Full list: a1 700, a2 650, b1 400, c1 700, c2 700, d1 40, d2 200 (7 spans, 3,390 tokens).
# Budget 2,500: running sums 700, 1,350, 1,750, 2,450; c2 would make 3,150 > 2,500: stop there. d1 (40) would still
# fit after c1 (2,490) but lies after c2 in the list: not taken (a prefix). Kept 2,450 tokens; c is in with one span.
ORDER = ["a", "b", "c", "d", "e"]
SPANS = {"a": ["a1", "a2", "a3"], "b": ["b1"], "c": ["c1", "c2"], "d": ["d1", "d2"], "e": []}
TOKENS = {"a1": 700, "a2": 650, "a3": 900, "b1": 400, "c1": 700, "c2": 700, "d1": 40, "d2": 200}


def test_hand_worked_cut():
    sl = cut_list("q1", ORDER, SPANS, TOKENS, budget=2500)
    assert sl.spans == (("a", "a1", 700), ("a", "a2", 650), ("b", "b1", 400), ("c", "c1", 700))
    assert sl.tokens == 2450
    assert sl.files == ("a", "b", "c")
    assert sl.dropped_files == ("d",)
    assert sl.dropped_spans == (("c", "c2", 700), ("d", "d1", 40), ("d", "d2", 200))
    assert sl.no_span_files == ("e",)
    # exactly at the budget: 2,450 keeps the same four spans; one token less keeps three (1,750)
    assert cut_list("q1", ORDER, SPANS, TOKENS, budget=2450).tokens == 2450
    sl3 = cut_list("q1", ORDER, SPANS, TOKENS, budget=2449)
    assert sl3.tokens == 1750 and sl3.files == ("a", "b") and sl3.dropped_files == ("c", "d")
    # everything fits: 3,390 tokens; nothing dropped but the file with no span
    sl_all = cut_list("q1", ORDER, SPANS, TOKENS, budget=FROZEN_BUDGET)
    assert sl_all.tokens == 3390 and sl_all.dropped_files == () and sl_all.dropped_spans == ()
    # the share of right files inside: right {b, d}: b inside, d dropped -> 1/2
    assert share_inside(sl, {"b", "d"}) == 0.5


def test_missing_inputs_raise():
    with pytest.raises(CutError):
        cut_list("q", ["a", "z"], SPANS, TOKENS, budget=100)                 # z: no span order handed in
    with pytest.raises(CutError):
        cut_list("q", ["a"], {"a": ["a1", "x"]}, {"a1": 3}, budget=100)        # x: no token count
    with pytest.raises(CutError):
        cut_list("q", ["a"], {"a": ["a1"]}, {"a1": 0}, budget=100)             # a token count below 1
    with pytest.raises(CutError):
        cut_list("q", ["a", "a"], SPANS, TOKENS, budget=100)                   # a file twice
    with pytest.raises(CutError):
        cut_list("q", ["a"], SPANS, TOKENS, budget=0)
    with pytest.raises(CutError):
        share_inside(cut_list("q", ["a"], SPANS, TOKENS, budget=800), set())


@st.composite
def lists(draw):
    n = draw(st.integers(0, 25))
    order = [f"f{i}" for i in draw(st.permutations(list(range(n))))]
    spans, tokens = {}, {}
    for f in order:
        k = draw(st.integers(0, 4))
        spans[f] = [f"{f}.s{j}" for j in range(k)]
        for s in spans[f]:
            tokens[s] = draw(st.integers(1, 1500))
    budget = draw(st.integers(1, 30000))
    smaller = draw(st.integers(1, budget))
    return order, spans, tokens, budget, smaller


@settings(max_examples=300, deadline=None)
@given(lists())
@example((["f0", "f1"], {"f0": ["x"], "f1": ["y"]}, {"x": 5, "y": 5}, 10, 5))     # the budget met to the token
@example((["f0"], {"f0": ["x"]}, {"x": 11}, 10, 10))                            # the first span alone is over
def test_cut_is_the_longest_prefix_within_the_budget(case):
    order, spans, tokens, budget, smaller = case
    sl = cut_list("q", order, spans, tokens, budget)
    full, none = full_list(order, spans, tokens)
    # the list is every file in order with its first two spans; the cut is a prefix of it, the rest is recorded
    assert sl.spans + sl.dropped_spans == full
    assert sl.tokens == sum(t for _, _, t in sl.spans) <= budget
    if sl.dropped_spans:
        assert sl.tokens + sl.dropped_spans[0][2] > budget               # the next span would pass the budget
    for f in order:
        listed = [s for g, s, _ in full if g == f]
        assert listed == spans[f][:2]                                     # its two best spans, best first
    # every file of the order is kept, dropped or has no span: exactly one of the three, in the order
    kept = set(sl.files)
    assert sl.dropped_files == tuple(f for f in order if spans[f] and f not in kept)
    assert sl.no_span_files == none == tuple(f for f in order if not spans[f])
    assert list(sl.files) == [f for f in order if spans[f]][:len(sl.files)]
    # a smaller budget is a prefix of the frozen list (M5 point 1), and mb-EVAL's reading of a prefix agrees
    small = cut_list("q", order, spans, tokens, smaller)
    assert small.spans == sl.spans[:len(small.spans)]
    assert list(small.spans) == prefix_by_tokens(list(sl.spans), smaller)
