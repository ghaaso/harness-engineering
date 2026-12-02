"""Each repository's share of the training signal is its M9 weight, whatever a step's weight sum (review B1).

Spec: M9 point 3, "In training, within a kind of question, a question weighs 1/n_in_unit scaled so that every
repository's total is the same ... each kind's loss is divided by its total weight"; M11 point 4, "M9's question
weights"; M11 point 5, "A batch holds whole questions of one repository". mb-TRAIN's runtime (`runtime.py`,
`micro_step` and `finish_gradients`, used here as they are) adds the loss sums of a step's micro-batches and divides
the step's summed gradient once by the sum of the graph family's `weight_fn` over them.

Break caught: a divisor that follows the loss weights of the step's questions (as landed: their sum). A step of one
repository's questions is then the plain mean of their gradients, M9's repository factor divides out, and a
repository's share of training becomes its number of steps, that is its number of questions.

Hand-worked: five copies of one toy question, so every question's loss has the same gradient g. Repository A holds
four at loss weight 1/4, repository B one at loss weight 1: each repository's total is 1, so by M9 A's share of the
run's summed gradient is 1 / (1 + 1) = 1/2, however the questions fall into steps. With d = 1/2 added per micro-batch
and m micro-batches a step, a step whose questions weigh w in all gives (w / (m d)) g:
- one question a step (m 1): A four steps of 0.25 / 0.5 = 0.5, B one of 1 / 0.5 = 2; A's share 2 / 4 = 1/2
  (divided by the weight sum instead: A 4 x 1, B 1, 4/5, the review's 0.8);
- two questions a step (m 1): A two steps of 0.5 / 0.5 = 1, B 2; 2 / 4 = 1/2 (by the weight sum: 2 / 3);
- one repository a step (m 1): A 1 / 0.5 = 2, B 2; 1/2 (by the weight sum 1 and 1: 1/2, the one arrangement it gets
  right);
- two micro-batches a step (m 2), each of one repository: step 1 [A A] [A] weighs 0.75, 0.75 / 1 = 0.75; step 2 [A] [B]
  weighs 1.25, 1.25 / 1 = 1.25, A's part of it 0.25 / 1.25; A 0.75 + 0.25 = 1 of 2, 1/2 (by the weight sum: steps of
  1 and 1, A 1 + 0.2, 0.6).
Within a step the runtime divides once, so a step's gradient falls to its questions in proportion to their weights.
"""
import math

import pytest
import torch

import toy
from filefind.graph.model import loss
from filefind.graph.model.config import ModelError
from filefind.train.runtime import finish_gradients, micro_step

D = 0.5                       # per micro-batch: the share holds for any fixed value; 1/2 keeps the sums exact
WEIGHT = {"A": 0.25, "B": 1.0}
# steps as lists of micro-batches, each a list of the repositories of its questions; the step's coefficient of g
ARRANGEMENTS = {
    "one question a step": ([[["A"]], [["A"]], [["A"]], [["A"]], [["B"]]], [0.5, 0.5, 0.5, 0.5, 2.0]),
    "two questions a step": ([[["A", "A"]], [["A", "A"]], [["B"]]], [1.0, 1.0, 2.0]),
    "one repository a step": ([[["A", "A", "A", "A"]], [["B"]]], [2.0, 2.0]),
    "two micro-batches a step": ([[["A", "A"], ["A"]], [["A"], ["B"]]], [0.75, 1.25]),
}


def _divisor():
    """The weight function the graph family hands the runtime."""
    return loss.BatchWeight(per_micro_batch=D)


def _micro_batch(repos):
    return toy.batch([toy.toy(qid=f"{r}/q{i}", loss_weight=WEIGHT[r]) for i, r in enumerate(repos)])


def _grad(params):
    return torch.cat([(p.grad if p.grad is not None else torch.zeros_like(p)).flatten() for p in params])


@pytest.fixture(scope="module")
def model_and_g():
    model = toy.model(seed=3)
    params = [p for p in model.parameters() if p.requires_grad]
    model.zero_grad(set_to_none=True)
    b = toy.batch(toy.toy())
    loss.question_losses(model(b), b)[0].sum().backward()   # one question's loss at weight 1: the common g
    g = _grad(params).clone()
    assert float(g.norm()) > 0
    return model, params, g


@pytest.mark.parametrize("name", sorted(ARRANGEMENTS))
def test_a_repositorys_share_is_its_m9_weight(name, model_and_g):
    model, params, g = model_and_g
    steps, want = ARRANGEMENTS[name]
    weight_fn = _divisor()
    share_a, total, got = 0.0, 0.0, []
    for i, step in enumerate(steps):
        model.zero_grad(set_to_none=True)
        divisor = 0.0
        for repos in step:
            _, w = micro_step(model, loss.loss_sum, weight_fn, _micro_batch(repos), "cpu", "fp32")
            divisor += w
        finish_gradients(params, divisor, i + 1)
        G = _grad(params)
        c = float(G @ g) / float(g @ g)
        torch.testing.assert_close(G, c * g, rtol=0, atol=1e-10 * float(g.abs().max()))   # all copies: G is c g
        got.append(c)
        w_a = sum(WEIGHT[r] for repos in step for r in repos if r == "A")
        w_all = sum(WEIGHT[r] for repos in step for r in repos)
        share_a += c * w_a / w_all
        total += c
    assert math.isclose(share_a / total, 0.5, rel_tol=1e-12), f"A's share {share_a / total}"
    assert got == pytest.approx(want, rel=1e-12)      # every step divided by m d, whatever its questions weigh


def test_the_number_per_micro_batch_is_required_and_positive():
    with pytest.raises(TypeError):
        loss.BatchWeight()
    for bad in (0, 0.0, -1.0, float("nan"), float("inf"), True, "1"):
        with pytest.raises(ModelError):
            loss.BatchWeight(per_micro_batch=bad)
