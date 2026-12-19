"""The two example orders and the training weights are written (spec M5 point 3: every training question once, in a
random order drawn with M9's weights, and a second such order for a second pass, both written before the window;
M9 point 3: mb-ROWS writes the training weights into the example orders; mb-LABEL's notes: how they are called).

The breaks these catch: an order that drops or repeats a question; one order written twice as both passes; an order
drawn uniformly or by sorting on the weights rather than drawn with them (the share of draws in which one question
precedes another departs from w_a / (w_a + w_b)); weights not written, or not the training weights (worked by hand
below); an order that cannot be reproduced from its seed; a question with no positive weight let through.
"""
import math

import numpy as np
import pytest

from filefind.labels import Git, carry_all
from filefind.rows.guard import RowsError
from filefind.rows.order import example_orders, read_orders, train_orders, weighted_order, write_orders

from .conftest import qid

# By hand (M9 point 3, one repository gh-0, group train; all eight questions give a pair, mb-LABEL's counts):
# change: C2/1 and C2/2 share unit c-mul (n_in_unit 2), C1/1 alone: units 1/2 + 1/2 + 1 = 2; a question weighs
#   (1/n_in_unit) / 2, capped at 1 / (median units 2) = 1/2: 1/4, 1/4, 1/2; the kind's total 1.
# issue: I1/1, I2/1, I3/1, one each: units 3, each 1/3, total 1.  error: E1/1, E2/1: each 1/2, total 1.
WEIGHT = {"C2/1": 0.25, "C2/2": 0.25, "C1/1": 0.5, "I1/1": 1 / 3, "I2/1": 1 / 3, "I3/1": 1 / 3, "E1/1": 0.5,
          "E2/1": 0.5}
KIND = {"C": "change", "I": "issue", "E": "error"}


@pytest.fixture(scope="module")
def made(standin):
    t = standin.fixture.tables
    _, counts = carry_all(Git(standin.git_dir), t["questions"], t["answers"])
    return train_orders(t["questions"], counts, t["repos"], "train", 7)


def test_the_orders_and_weights_are_written_and_read_back(made, tmp_path):
    tw, kinds, orders = made
    path = tmp_path / "orders.parquet"
    write_orders(path, orders, tw, kinds)
    back, rows = read_orders(path)
    assert back == orders and back.seed == 7
    every = sorted(qid(q) for q in WEIGHT)
    assert sorted(back.first) == every and sorted(back.second) == every       # every training question once, twice
    assert back.first != back.second                                          # a second draw, not a copy
    assert len(rows) == 16
    for r in rows:
        short = r["question_id"][len("gh-0/"):]
        assert r["kind"] == KIND[short[0]]
        assert math.isclose(r["weight"], WEIGHT[short], rel_tol=1e-12)
        assert math.isclose(r["kind_total"], 1.0, rel_tol=1e-12)
        assert math.isclose(r["loss_weight"], WEIGHT[short], rel_tol=1e-12)
    assert [r["question_id"] for r in rows if r["pass_no"] == 1] == list(back.first)


def test_the_orders_are_reproduced_from_the_seed(made):
    tw, kinds, orders = made
    assert example_orders(tw, kinds, 7) == orders
    assert example_orders(tw, kinds, 8).first != orders.first


def test_the_order_is_drawn_with_the_weights(made):
    tw, kinds, _ = made
    runs = 3000
    before = {("C1/1", "C2/1"): 0, ("E1/1", "I1/1"): 0, ("C2/1", "C2/2"): 0}
    first = 0
    for seed in range(runs):
        o = example_orders(tw, kinds, seed).first
        pos = {q: i for i, q in enumerate(o)}
        for a, b in before:
            before[(a, b)] += pos[qid(a)] < pos[qid(b)]
        first += o[0] == qid("C1/1")
    # a precedes b with probability w_a / (w_a + w_b): 0.5 / 0.75 = 2/3; 0.5 / (0.5 + 1/3) = 0.6; 1/2
    for (a, b), want in {("C1/1", "C2/1"): 2 / 3, ("E1/1", "I1/1"): 0.6, ("C2/1", "C2/2"): 0.5}.items():
        se = math.sqrt(want * (1 - want) / runs)
        assert abs(before[(a, b)] / runs - want) < 4.5 * se, (a, b, before[(a, b)] / runs)
    # the first place: C1/1's weight over the sum of all weights, 0.5 / 3 = 1/6 (a uniform order gives 1/8)
    se = math.sqrt((1 / 6) * (5 / 6) / runs)
    assert abs(first / runs - 1 / 6) < 4.5 * se


def test_a_question_with_no_positive_weight_is_refused():
    rng = np.random.default_rng(0)
    with pytest.raises(RowsError):
        weighted_order(["a", "b"], {"a": 1.0, "b": 0.0}, rng)
    with pytest.raises(RowsError):
        weighted_order(["a", "b"], {"a": 1.0}, rng)
    with pytest.raises(RowsError):
        weighted_order(["a", "a"], {"a": 1.0}, rng)
    assert sorted(weighted_order(["a", "b", "c"], {"a": 1.0, "b": 2.0, "c": 0.5}, rng)) == ["a", "b", "c"]
