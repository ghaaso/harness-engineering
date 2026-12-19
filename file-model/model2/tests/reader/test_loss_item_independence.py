"""The loss on one item does not change when another item's score changes (the row's check; spec M4 choice (b): a
per-item loss has no denominator, so one right file never pushes another down, MH 659).

The break it catches: a list loss in place of the per-item one (MH's softmax over the list, ruled out by M4), a
normalisation by anything that depends on the scores, a weight applied to the wrong item; and, through the readers'
real path, a score that depends on the other items of its batch (padding on the wrong side for the causal reader, whose
score is read at the last position; a mask that lets pads in).

Worked by hand: scores (0, 2, -1), labels (1, 0, 0), weights (1, 2, 4), divisor 2.
  item 0, right, s 0:  log(1 + e^0) = log 2 = 0.6931472, x 1 = 0.6931472
  item 1, wrong, s 2:  log(1 + e^2) = log 8.3890561 = 2.1269280, x 2 = 4.2538561
  item 2, wrong, s -1: log(1 + e^-1) = log 1.3678794 = 0.3132617, x 4 = 1.2530467
  loss = 6.2000500 / 2 = 3.1000250.  d loss / d s_i = w_i (sigmoid(s_i) - y_i) / 2:
  -0.5 / 2 = -0.25;  2 x 0.8807971 / 2 = 0.8807971;  4 x 0.2689414 / 2 = 0.5378828.
"""
import numpy as np
import torch
from hypothesis import given, settings
from hypothesis import strategies as st

from filefind.reader.loss import WeightedYesNoLoss, item_terms
from filefind.reader.read import features, pad_batch
from filefind.reader.shards import ReaderCollator
from filefind.reader.templates import padding_side


class Fixed(torch.nn.Module):
    """A stand-in reader whose scores are its parameters (to move one item's score and nothing else)."""

    def __init__(self, scores):
        super().__init__()
        self.s = torch.nn.Parameter(torch.tensor(scores, dtype=torch.float64))

    def forward(self, features):
        return {"scores": self.s[:, None]}


def test_worked_by_hand():
    m = Fixed([0.0, 2.0, -1.0])
    loss = WeightedYesNoLoss(m)({}, torch.tensor([1.0, 0.0, 0.0]), torch.tensor([1.0, 2.0, 4.0]), 2.0)
    loss.backward()
    assert abs(loss.item() - 3.1000250) < 1e-6
    assert np.allclose(m.s.grad.numpy(), [-0.25, 0.8807971, 0.5378828], atol=1e-6)


@settings(max_examples=300, deadline=None)
@given(st.integers(min_value=2, max_value=24).flatmap(lambda n: st.tuples(
    st.lists(st.floats(min_value=-8, max_value=8), min_size=n, max_size=n),
    st.lists(st.sampled_from([0.0, 1.0]), min_size=n, max_size=n),
    st.lists(st.floats(min_value=1.0, max_value=40.0), min_size=n, max_size=n),
    st.integers(min_value=0, max_value=n - 1), st.integers(min_value=0, max_value=n - 1),
    st.floats(min_value=-8, max_value=8))))
def test_moving_another_items_score_leaves_an_items_loss_and_gradient(case):
    scores, labels, weights, i, k, new = case
    if i == k:
        k = (i + 1) % len(scores)
    lab, w = torch.tensor(labels, dtype=torch.float64), torch.tensor(weights, dtype=torch.float64)

    def run(s):
        m = Fixed(s)
        loss = WeightedYesNoLoss(m)({}, lab, w, 3.0)
        loss.backward()
        return loss.item(), item_terms(m.s.detach(), lab, w).numpy(), m.s.grad.numpy()

    moved = list(scores)
    moved[k] = new
    l0, t0, g0 = run(scores)
    l1, t1, g1 = run(moved)
    assert t1[i] == t0[i] and g1[i] == g0[i]
    # the total is summed in float32 by the loss class: its rounding grows with its size
    assert abs((l1 - l0) - (t1[k] - t0[k]) / 3.0) <= 1e-6 * (1.0 + (t0.sum() + t1.sum()) / 3.0)


def test_an_items_score_is_its_own_in_any_batch(shards, reader):
    """Both readers, through the collator and the library's CrossEncoder: every item of a question scored inside the
    question's batch (items of different lengths, padded on the template's side) equals the item scored alone."""
    for template in ("150m", "0.6b"):
        sh = shards[("pipeline", template)]
        model = reader(template)
        model.eval()
        col = ReaderCollator(sh, {q: 1.0 for q in sh.question_ids})
        qid = max(sh.question_ids, key=lambda q: len(sh.items_of[q]))
        batch = col([qid])
        assert len(set(batch["attention_mask"].sum(1).tolist())) > 1          # lengths differ: pads in play
        with torch.no_grad():
            together = model({k: v for k, v in batch.items() if k in ("input_ids", "attention_mask",
                                                                     "logits_to_keep")})["scores"].view(-1)
            alone = []
            for j in range(len(batch["labels"])):
                ids = batch["input_ids"][j][batch["attention_mask"][j] == 1].tolist()
                a, m = pad_batch([ids], sh.pad_id, padding_side(template))
                alone.append(model(features(template, a, m))["scores"].view(-1)[0])
        assert torch.allclose(together, torch.stack(alone), atol=1e-4), (template, together, alone)
