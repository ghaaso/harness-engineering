"""Every sampled row carries its probability (plan rows C19, C64; spec M13 points 2 to 4, M5 point 3, M4; D 2.9, D 3.2:
a known inclusion probability is undone by weighting with one over it).

The breaks these catch: a drawn row stored without its probability or with a wrong one (retriever: 7 over the pool's
size; readers: 12 over the wrong spans of the list; linear stage: min(1, 200 / the rest)); a draw that is not the
draw its probability claims (the first k taken, or a biased pick: the empirical inclusion rate departs from p); a
shard whose log probabilities are not those of the table; the graph family's positives taken only among the spans
read, where M4 takes all right spans of its 16 files (review mb-ROWS B2).
"""
import dataclasses
import math

import numpy as np
import pytest

from filefind.graph.first_stage.stage import QuestionTable
from filefind.rows.draw import draw_uniform, graph_reader_items, linear_rows, reader_items, retriever_examples
from filefind.rows.guard import RowsError
from filefind.rows.prepare import question_rows


def test_stored_rows_carry_their_probabilities(passed):
    n_drawn = 0
    for e in passed.read["retriever"]:
        k = min(7, e["pool_size"])
        assert len(e["negatives"]) == k == len(e["p"])
        assert e["p"] == [k / e["pool_size"]] * k                 # 7 / size, or 1 for a pool of 7 or fewer
        n_drawn += k
    assert n_drawn > 100 and any(e["pool_size"] > 7 for e in passed.read["retriever"])
    # readers: by the definitions, from the list handed in (every span of the store) and the stored guard
    guarded = {q["question_id"]: set(q["guarded"]) for q in passed.read["questions"]}
    for q, p in passed.preps.items():
        items = [it for it in passed.read["reader"] if it["question_id"] == q]
        right = set(p.right_spans)
        wrong_pool = [s for s in passed.inputs[q].reader_list if s not in right and p.span_file[s] not in guarded[q]]
        assert [it["span_id"] for it in items if it["label"] == 1] == [s for s in passed.inputs[q].reader_list
                                                                      if s in right]
        wrong = [it for it in items if it["label"] == 0]
        assert len(wrong) == min(12, len(wrong_pool))
        assert all(it["p"] == min(12, len(wrong_pool)) / len(wrong_pool) for it in wrong)
        assert all(it["p"] == 1.0 for it in items if it["label"] == 1)
    # linear stage: under 200 candidates every row is kept, with probability 1
    assert {(r["sampled"], r["pi"]) for r in passed.read["linear"]} <= {(False, 1.0), (True, 1.0)}
    # the shard holds the same probabilities, as logarithms
    sh = passed.read["retriever_shard"]
    for i, e in enumerate(passed.read["retriever"]):
        r = sh.rows([i])
        assert int(r["neg_n"][0]) == len(e["p"])
        assert np.allclose(r["neg_logp"][0][: len(e["p"])], [math.log(x) for x in e["p"]], rtol=0, atol=1e-15)


def test_hand_worked_probabilities():
    rng = np.random.default_rng(1)
    pool = [f"s{i}" for i in range(10)]
    d = draw_uniform(pool, 7, rng)
    assert len(d) == 7 and len({s for s, _ in d}) == 7 and {p for _, p in d} == {0.7}      # 7 / 10
    assert draw_uniform(pool[:5], 7, rng) == tuple((s, 1.0) for s in pool[:5])             # 5 <= 7: all, p 1
    ex = retriever_examples("q", ["r1", "r2"], pool, rng)
    assert [(e.positive, len(e.negatives), e.p, e.pool_size) for e in ex] == [
        ("r1", 7, (0.7,) * 7, 10), ("r2", 7, (0.7,) * 7, 10)]
    # a list of 2 right spans and 20 wrong ones: both right ones with p 1, then 12 of 20 with p 12 / 20 = 0.6
    spans = {f"w{i}": f"f{i % 4}" for i in range(20)} | {"r1": "g", "r2": "g"}
    items = reader_items("q", ["r1"] + [f"w{i}" for i in range(20)] + ["r2"], spans, ["r1", "r2"], {"g"}, rng)
    assert [(i.span_id, i.label, i.p) for i in items[:2]] == [("r1", 1, 1.0), ("r2", 1, 1.0)]
    assert len(items) == 14 and {(i.label, i.p) for i in items[2:]} == {(0, 0.6)}
    # 12 wrong ones: all of them, p 1
    items = reader_items("q", [f"w{i}" for i in range(12)], spans, [], set(), rng)
    assert {(i.label, i.p) for i in items} == {(0, 1.0)} and len(items) == 12
    # linear stage: 450 candidates, 1 right, rows 1..29 taken whole, 420 left: each kept with 200 / 420
    t = _table()
    r = linear_rows(t, set(), np.random.default_rng(3), 1.0)
    assert set(r.rows.pi[r.rows.sampled]) == {200 / 420}
    assert set(r.rows.pi[~r.rows.sampled]) == {1.0} and int(r.whole.sum()) == 29
    assert r.rows.sampled.sum() == len(r.files) - 30


def _table():
    files = tuple(f"d/f{i:03d}.py" for i in range(450))
    return QuestionTable("q", "issue", files, np.zeros((450, 2)), np.zeros(450),
                         np.array([i < 30 for i in range(450)]), frozenset({files[0]}))


@pytest.mark.parametrize("n,k", [(10, 7), (61, 12), (130, 7)])
def test_each_drawn_row_is_included_at_its_probability(n, k):
    pool = [f"s{i}" for i in range(n)]
    rng = np.random.default_rng(11)
    runs = 4000
    seen = np.zeros(n)
    ps = set()
    for _ in range(runs):
        for s, p in draw_uniform(pool, k, rng):
            seen[int(s[1:])] += 1
            ps.add(p)
    assert ps == {k / n}
    se = math.sqrt((k / n) * (1 - k / n) / runs)
    assert np.all(np.abs(seen / runs - k / n) < 5 * se)     # every item, not only on average


def test_the_linear_stage_sample_is_included_at_its_probability():
    t = _table()
    runs = 2000
    seen = {}
    pis = set()
    for i in range(runs):
        r = linear_rows(t, set(), np.random.default_rng(1000 + i), 1.0)
        for f, s, pi in zip(r.files, r.rows.sampled, r.rows.pi):
            if s:
                seen[f] = seen.get(f, 0) + 1
                pis.add(float(pi))
    assert pis == {200 / 420}
    rate = np.array([seen.get(f, 0) / runs for f in t.candidates[30:]])
    se = math.sqrt((200 / 420) * (220 / 420) / runs)
    assert np.all(np.abs(rate - 200 / 420) < 5 * se)
    # weighting back by 1 / pi recovers the count of the rest: 420 on average
    assert abs(rate.sum() * 420 / 200 - 420) < 2.0


def test_graph_reader_items_take_every_right_span_of_the_16_files():
    """M4: the graph family's items are all right spans of the 16 files of its frozen list, then 12 wrong spans drawn
    from the spans read (each file's two best), each with its probability (M13 point 3).

    Worked by hand. (1) The review's run (B2): a.py, a right file, has spans a#1 a#2 a#3 and its right span is a#3, its
    third; b.py has b#1 b#2 b#3. Read: a#1 a#2 b#1 b#2. Guarded: a.py (a right file). Positive: a#3, p 1. Wrong pool:
    the spans read that are not right and not of a.py: b#1 b#2; 2 <= 12, so both, p 1.
    (2) 16 files: a.py as above and f01.py .. f15.py with three spans each, the first two read: 32 spans read. z.py is
    a right file outside the 16 (right span z#1). Guarded: a.py, z.py. Positive: a#3 alone (z#1 is not of the 16), p 1.
    Wrong pool: f01#1 .. f15#2, 30 spans; 12 drawn, each p 12 / 30 = 0.4; never an unread third span, never a#1 or a#2.
    """
    span_file = {"a#1": "a.py", "a#2": "a.py", "a#3": "a.py", "b#1": "b.py", "b#2": "b.py", "b#3": "b.py"}
    items = graph_reader_items("q", ["a.py", "b.py"], ["a#1", "a#2", "b#1", "b#2"], span_file, ["a#3"], {"a.py"},
                               np.random.default_rng(5))
    assert [(i.span_id, i.file, i.label, i.p) for i in items] == [
        ("a#3", "a.py", 1, 1.0), ("b#1", "b.py", 0, 1.0), ("b#2", "b.py", 0, 1.0)]
    wrong_files = [f"f{i:02d}" for i in range(1, 16)]
    span_file = {f"{f}#{k}": f"{f}.py" for f in ["a"] + wrong_files for k in (1, 2, 3)} | {"z#1": "z.py"}
    files = ["a.py"] + [f"{f}.py" for f in wrong_files]
    read = [f"{f}#{k}" for f in ["a"] + wrong_files for k in (1, 2)]
    assert len(files) == 16 and len(read) == 32
    items = graph_reader_items("q", files, read, span_file, ["a#3", "z#1"], {"a.py", "z.py"}, np.random.default_rng(7))
    assert [(i.span_id, i.label, i.p) for i in items if i.label == 1] == [("a#3", 1, 1.0)]
    wrong = [i for i in items if i.label == 0]
    assert len(wrong) == 12 and len({i.span_id for i in wrong}) == 12 and {i.p for i in wrong} == {0.4}
    assert {i.span_id for i in wrong} <= {f"{f}#{k}" for f in wrong_files for k in (1, 2)}
    with pytest.raises(RowsError):      # a span read of a file outside the reader's files: not one list's two parts
        graph_reader_items("q", ["b.py"], ["a#1", "b#1"], span_file | {"b#1": "b.py"}, [], set(), np.random.default_rng(7))


def test_graph_reader_rows_through_the_pass(passed):
    """The pass hands the graph family's files to its draw: a training question of the stand-in, its right files and
    the next files of the linear order up to 16, each file read by two spans that are not right ones. By M4 every right
    span of these files is a positive although none is read; the wrong ones come from the spans read, not guarded.
    The break: the pass drawing the graph family's items by the pipeline's rule (positives only among the spans read)."""
    q, p = next((q, p) for q, p in sorted(passed.preps.items()) if p.counts.has_pair and p.right_spans)
    right = set(p.right_spans)
    right_files = sorted({p.span_file[s] for s in right})
    others = [f for f in passed.inputs[q].file_order if f not in right_files and f not in p.guard.files]
    files = tuple(right_files + others)[:16]
    by_file: dict = {}
    for s, f in sorted(p.span_file.items()):
        by_file.setdefault(f, []).append(s)
    read = tuple(s for f in files for s in [x for x in by_file.get(f, []) if x not in right][:2])
    expected = [s for s in p.right_spans if p.span_file[s] in files]
    assert expected and not set(read) & right
    inp = dataclasses.replace(passed.inputs[q], reader_list=read, reader_files=files)
    r = question_rows(p, inp, np.random.default_rng(3))
    assert [(it.span_id, it.label, it.p) for it in r.reader if it.label == 1] == [(s, 1, 1.0) for s in expected]
    pool = [s for s in read if p.span_file[s] not in p.guard.files]
    wrong = [it for it in r.reader if it.label == 0]
    assert pool and len(wrong) == min(12, len(pool)) and {it.span_id for it in wrong} <= set(pool)
    assert all(it.p == min(12, len(pool)) / len(pool) for it in wrong)
