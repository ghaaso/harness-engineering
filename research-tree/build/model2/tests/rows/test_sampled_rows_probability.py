"""Every sampled row carries its probability (plan rows C19, C64; spec M13 points 2 to 4, M5 point 3, M4; D 2.9, D 3.2:
a known inclusion probability is undone by weighting with one over it).

The breaks these catch: a drawn row stored without its probability or with a wrong one (retriever: 7 over the pool's
size; readers: 12 over the wrong spans of the list; linear stage: min(1, 200 / the rest)); a draw that is not the
draw its probability claims (the first k taken, or a biased pick: the empirical inclusion rate departs from p); a
shard whose log probabilities are not those of the table.
"""
import math

import numpy as np
import pytest

from filefind.graph.first_stage.stage import QuestionTable
from filefind.rows.draw import draw_uniform, linear_rows, reader_items, retriever_examples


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
