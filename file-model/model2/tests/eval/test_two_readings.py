"""The two readings of M5 and of M10 (row mb-EVAL; spec M5 point 5, M10 "Choice"; CP 355; PD 255-256).

M5: at a checkpoint (equal examples) both readers read the top 64 files of the one frozen list; at 7:30 (equal seconds)
the 150 M reader reads the whole list and the 0.6 B the prefix of 64,000 tokens; the comparison is 0.6 B minus 150 M,
paired. M10: as trained, the reader reads the linear stage's top 16 and the order is those 16 in the reader's order,
then the rest of the top 200 in the linear order; as used, the hybrid (and model B) re-score the top 200 and the reader
reads their 16; the refutation reads as used minus as trained, paired.

The breaks these catch: a reader that reads the wrong cut (64 files, 64,000 tokens, 16 files, 200 files) or another
reader's cut; a list re-scored that is not the linear stage's top 200; a difference read unpaired or the wrong way
round. Every expected value is worked by hand in the comments (equal weights: four repositories, S1 = {gh-1, gh-2},
S2 = {gh-3, gh-4}, one question each, one right file each, so a question's value is 1 or 0).
"""
import pytest

from evalkit import even_design
from filefind.eval.design import Design, EvalError
from filefind.eval.readings import Case, m10_reading, m5_reading, reader_spans

DESIGN = Design.for_group(even_design(("S1", "S2"), per=2), "valid")
ORDER = ["S1", "S2"]
QS = ["gh-1/q", "gh-2/q", "gh-3/q", "gh-4/q"]

# M5's frozen list, the same for every question: 70 files f00..f69, two spans each, 600 tokens a span (84,000 in all).
#   top 64 files: f00..f63, 128 spans.   prefix of 64,000 tokens: 106 x 600 = 63,600 fits, 107 x 600 = 64,200 does not:
#   106 spans = f00..f52.   whole: 140 spans.
SPANS = [(f"f{i:02d}", f"f{i:02d}#{j}", 600) for i in range(70) for j in (0, 1)]
TOP64 = [s for s in SPANS if int(s[0][1:]) <= 63]
PREFIX = [s for s in SPANS if int(s[0][1:]) <= 52]
RIGHT5 = {"gh-1/q": "f60", "gh-2/q": "f60", "gh-3/q": "f66", "gh-4/q": "f66"}   # f60: in the top 64, not the prefix
CASES5 = [Case(q, q.split("/")[0], "change", "C1", 1, 1.0, frozenset({RIGHT5[q]})) for q in QS]


def scored(spans, target):
    """A reader that gives 1 to the target file's spans and 0 to every other span it read."""
    return {sid: (1.0 if f == target else 0.0) for f, sid, _ in spans}


def test_which_spans_each_reading_reads():
    assert reader_spans(SPANS, "top64") == TOP64 and len(TOP64) == 128
    assert reader_spans(SPANS, "prefix64k") == PREFIX and len(PREFIX) == 106
    assert reader_spans(SPANS, "whole") == SPANS
    with pytest.raises(EvalError):
        reader_spans(SPANS, "top16")


def test_m5_at_equal_examples_by_hand():
    # Both read f00..f63. 150 M: gives 1 to the right file. gh-1, gh-2 read f60 -> 1; gh-3, gh-4: f66 unread -> 0.
    #   150 M = (1 + 1 + 0 + 0)/4 = 0.5.
    # 0.6 B: as the 150 M, except on gh-2 it ranks f00 first -> 0.   0.6 B = (1 + 0 + 0 + 0)/4 = 0.25.
    # 0.6 B - 150 M per question: 0, -1, 0, 0 -> -0.25. Replicates (the other cluster of the stratum x 2):
    #   gh-1 out: 2 x (-1)/4 = -0.5;  gh-2 out: 0;  gh-3 out: -1/4;  gh-4 out: -1/4.
    lists = {q: SPANS for q in QS}
    s150 = {q: scored(TOP64, RIGHT5[q]) for q in QS}
    s06 = {q: scored(TOP64, "f00" if q == "gh-2/q" else RIGHT5[q]) for q in QS}
    r = m5_reading("equal_examples", CASES5, lists, s150, s06, DESIGN, stratum_order=ORDER)
    assert r.reader_150m.combined.estimate == pytest.approx(0.5)
    assert r.reader_0_6b.combined.estimate == pytest.approx(0.25)
    assert r.difference.combined.estimate == pytest.approx(-0.25)
    assert r.difference.combined.replicates == pytest.approx((-0.5, 0.0, -0.25, -0.25))


def test_m5_at_equal_seconds_by_hand():
    # 150 M reads the whole list: f60 and f66 are read and ranked first -> 1 on every question: 1.0.
    # 0.6 B reads f00..f52: neither f60 nor f66 is read -> 0 on every question: 0.0. Difference -1.0.
    lists = {q: SPANS for q in QS}
    s150 = {q: scored(SPANS, RIGHT5[q]) for q in QS}
    s06 = {q: scored(PREFIX, RIGHT5[q]) for q in QS}
    r = m5_reading("equal_seconds", CASES5, lists, s150, s06, DESIGN, stratum_order=ORDER)
    assert r.reader_150m.combined.estimate == pytest.approx(1.0)
    assert r.reader_0_6b.combined.estimate == pytest.approx(0.0)
    assert r.difference.combined.estimate == pytest.approx(-1.0)


def test_m5_a_reader_scored_on_another_cut_is_refused():
    lists = {q: SPANS for q in QS}
    # The 0.6 B scored on the prefix at a checkpoint (where it must read the top 64 files): refused.
    with pytest.raises(EvalError):
        m5_reading("equal_examples", CASES5, lists, {q: scored(TOP64, "f00") for q in QS},
                   {q: scored(PREFIX, "f00") for q in QS}, DESIGN, stratum_order=ORDER)
    # The 150 M scored on the top 64 files at 7:30 (where it reads the whole list): refused.
    with pytest.raises(EvalError):
        m5_reading("equal_seconds", CASES5, lists, {q: scored(TOP64, "f00") for q in QS},
                   {q: scored(PREFIX, "f00") for q in QS}, DESIGN, stratum_order=ORDER)
    with pytest.raises(EvalError):
        m5_reading("at_use", CASES5, lists, {}, {}, DESIGN, stratum_order=ORDER)


# M10: the linear stage's order g000..g219 for every question (its top 200 is g000..g199).
L = [f"g{i:03d}" for i in range(220)]
L200 = L[:200]
RIGHT10 = {"gh-1/q": "g100", "gh-2/q": "g005", "gh-3/q": "g210", "gh-4/q": "g001"}
CASES10 = [Case(q, q.split("/")[0], "change", "C1", 1, 1.0, frozenset({RIGHT10[q]})) for q in QS]


def moved(f, pos):
    out = [x for x in L200 if x != f]
    out.insert(pos, f)
    return out


def reader_on(order, q):
    """The reader scores exactly the first 16 files of the list it reads, two spans each; the right file's best span
    0.9, every other file's 0.1 (a file's score is its best span's)."""
    return {f: ([0.9, 0.2] if f == RIGHT10[q] else [0.1, 0.0]) for f in order[:16]}


HYBRID = {"gh-1/q": moved("g100", 0), "gh-2/q": moved("g005", 50), "gh-3/q": L200, "gh-4/q": L200}
MODEL_B = {"gh-1/q": moved("g100", 10), "gh-2/q": L200, "gh-3/q": L200, "gh-4/q": L200}


def test_m10_as_trained_and_as_used_by_hand():
    # As trained (the linear 16 = g000..g015):
    #   gh-1: g100 is 101st -> not read, not in the top 1 -> 0;  gh-2: g005 read, ranked first -> 1;
    #   gh-3: g210 is beyond the top 200 -> never in the order -> 0;  gh-4: g001 -> 1.        (0 + 1 + 0 + 1)/4 = 0.5
    # As used, the hybrid's 16: gh-1: g100 moved first -> 1;  gh-2: g005 moved to 51st -> 0;  gh-3 0;  gh-4 1.  0.5
    # As used, model B's 16: gh-1: g100 moved to 11th -> read -> 1;  gh-2 1;  gh-3 0;  gh-4 1.            0.75
    # Used (hybrid) minus trained per question: 1, -1, 0, 0 -> 0. Replicates: gh-1 out: 2 x (-1)/4 = -0.5;
    #   gh-2 out: 2 x 1/4 = 0.5; gh-3 out: (1 - 1)/4 = 0; gh-4 out: 0.
    lin = {q: L for q in QS}
    r = m10_reading(CASES10, lin, HYBRID, MODEL_B, {q: reader_on(L, q) for q in QS},
                    {q: reader_on(HYBRID[q], q) for q in QS}, {q: reader_on(MODEL_B[q], q) for q in QS}, DESIGN,
                    stratum_order=ORDER)
    assert r.as_trained.combined.estimate == pytest.approx(0.5)
    assert r.as_used_hybrid.combined.estimate == pytest.approx(0.5)
    assert r.as_used_model_b.combined.estimate == pytest.approx(0.75)
    assert r.used_minus_trained.combined.estimate == pytest.approx(0.0, abs=1e-12)
    assert r.used_minus_trained.combined.replicates == pytest.approx((-0.5, 0.5, 0.0, 0.0))


def test_m10_refuses_another_list_or_another_cut():
    lin = {q: L for q in QS}
    good_h = {q: reader_on(HYBRID[q], q) for q in QS}
    good_b = {q: reader_on(MODEL_B[q], q) for q in QS}
    # The hybrid re-scores a list that is not the linear top 200 (g205 in place of g199): refused.
    bad = dict(HYBRID, **{"gh-3/q": L[:199] + ["g205"]})
    with pytest.raises(EvalError):
        m10_reading(CASES10, lin, bad, MODEL_B, {q: reader_on(L, q) for q in QS},
                    dict(good_h, **{"gh-3/q": reader_on(bad["gh-3/q"], "gh-3/q")}), good_b, DESIGN,
                    stratum_order=ORDER)
    # The reader scored 17 files of the linear list instead of 16: refused.
    wide = {q: reader_on(L, q) for q in QS}
    wide["gh-1/q"] = dict(wide["gh-1/q"], g016=[0.0])
    with pytest.raises(EvalError):
        m10_reading(CASES10, lin, HYBRID, MODEL_B, wide, good_h, good_b, DESIGN, stratum_order=ORDER)
