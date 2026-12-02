"""The hybrid's loss (spec M11 point 4; A7.c.1; RK section 7, mb-GMODEL points 1 and 3). Not a row test: the unit's own
evidence for the two loss points the learning file names.

Breaks caught: one softmax over all candidates with several right files (right files pushed against each other); a
question's loss summed over its right files (its share grows with them); never-negatives or padded slots in the
denominator; a question with no right file giving a loss, or not being counted; a weight applied per file.

Hand-worked: one right file and two wrong files, every score 0: -log(e^0 / (e^0 + 2 e^0)) = log 3. Five right files
and the same two wrong files, all 0: each right file's own softmax is again log 3, the mean log 3 (one softmax over
all seven would give log 7). The gradient there: a right file (1/5)(1/3 - 1) = -2/15; a wrong file (1/5) 5 (1/3) = 1/3.
"""
import math

import torch

from filefind.graph.model import loss

NINF = float("-inf")


def _batch(right, never=None, weights=None, pads=0):
    right = torch.tensor(right)
    B, F = right.shape
    fm = torch.ones(B, F, dtype=torch.bool)
    if pads:
        fm[:, F - pads:] = False
    return {"file_mask": fm, "right": right & fm,
            "never_negative": torch.zeros(B, F, dtype=torch.bool) if never is None else torch.tensor(never),
            "loss_weight": torch.tensor(weights or [1.0] * B, dtype=torch.float64)}


def test_one_right_file_against_two_wrong():
    l, n = loss.question_losses(torch.zeros(1, 3, dtype=torch.float64), _batch([[True, False, False]]))
    assert math.isclose(float(l[0]), math.log(3), rel_tol=1e-15) and int(n[0]) == 1


def test_five_right_files_do_not_compete():
    b = _batch([[True] * 5 + [False] * 2])
    s = torch.zeros(1, 7, dtype=torch.float64, requires_grad=True)
    l, _ = loss.question_losses(s, b)
    assert math.isclose(float(l[0]), math.log(3), rel_tol=1e-15)            # not log 7, not 5 log 3
    l.sum().backward()
    torch.testing.assert_close(s.grad[0], torch.tensor([-2 / 15] * 5 + [1 / 3] * 2, dtype=torch.float64))
    # one right file raised to log 2: only its own term moves, to log(2 + 2) - log 2 = log 2
    s2 = torch.zeros(1, 7, dtype=torch.float64)
    s2[0, 2] = math.log(2)
    l2, _ = loss.question_losses(s2, b)
    assert math.isclose(float(l2[0]), (4 * math.log(3) + math.log(2)) / 5, rel_tol=1e-14)


def test_never_negatives_and_padding_stay_out_of_the_denominator():
    # files: right, wrong, wrong, a never-negative scored 10, a padded slot
    b = _batch([[True, False, False, False, False]], never=[[False, False, False, True, False]], pads=1)
    s = torch.tensor([[0.0, 0.0, 0.0, 10.0, NINF]], dtype=torch.float64)
    l, _ = loss.question_losses(s, b)
    assert math.isclose(float(l[0]), math.log(3), rel_tol=1e-15)


def test_a_question_with_no_right_file_gives_no_loss_and_is_counted():
    b = _batch([[True, False, False], [False, False, False]], weights=[0.25, 0.75])
    s = torch.zeros(2, 3, dtype=torch.float64, requires_grad=True)
    l, n = loss.question_losses(s, b)
    assert float(l[1]) == 0.0 and int(n[1]) == 0
    assert loss.no_right_count(b) == 1
    assert loss.batch_weight(b) == 1.0                                       # counted in the divisor
    (l * b["loss_weight"]).sum().backward()
    assert torch.all(s.grad[1] == 0) and torch.all(torch.isfinite(s.grad))


def test_the_weight_acts_once_per_question():
    """loss_sum = sum of weight x question loss: 0.25 log 3 + 0.75 log 2 for a question with one right and two wrong
    files and one with one right and one wrong file, whatever their numbers of files."""
    b = _batch([[True, False, False, False], [True, False, False, False]], weights=[0.25, 0.75],
               never=[[False, False, False, False], [False, False, True, True]])
    s = torch.tensor([[0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 5.0, 5.0]], dtype=torch.float64)
    b["right"] = torch.tensor([[True, False, False, True], [True, False, False, False]])
    got = float(loss.loss_sum(lambda batch: s, b))
    # question 1: right files 0 and 3, wrong files 1 and 2: each log 3, mean log 3; question 2: log 2
    assert math.isclose(got, 0.25 * math.log(3) + 0.75 * math.log(2), rel_tol=1e-14)
