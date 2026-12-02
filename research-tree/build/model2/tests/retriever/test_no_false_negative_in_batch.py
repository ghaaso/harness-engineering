"""Another right span in the batch is never used as a wrong one (spec M13 point 1 and its units line; RK 3.5, the
accidental hits; N 13.6).

The break each test catches: a batch whose other examples' right spans all enter row i's softmax, so that a second
right span of i's own question (or a span of one of its guarded files) is trained down as if it were wrong; and the
opposite fault, a span of another repository with the same path taken out as if it were i's.
"""
import dataclasses
import math

import numpy as np
import pytest
import torch
from hypothesis import given, settings, strategies as st

from filefind.retriever.data import Example, RetrieverCollator, RetrieverData, batch_corrections
from filefind.retriever.loss import example_losses

from .conftest import PAD, by_repository_and_span, rows_set

INF = math.inf
L2 = math.log(0.5)


def test_hand_worked_batch():
    """Three examples; 0 and 1 are two right spans of one question A, 2 is of question B. Row 0 draws one span with
    probability 1/2. Every right span is expected 1/2 times in a batch (log 0.5).

    Corrections, by hand (columns: right spans 0, 1, 2, then row 0's drawn span):
        row 0: [0, +inf (A's other right span), log 0.5, log 0.5]
        row 1: [+inf, 0, log 0.5, +inf (row 0's drawn span is not row 1's)]
        row 2: [log 0.5, log 0.5, 0, +inf]
    Row 0's loss at scale 2, q0 = (1, 0); right spans (1, 0), (0.6, 0.8), (0, 1); drawn (0.8, -0.6). Cosines with q0:
    1, 0.6, 0, 0.8. None of spans 1 to 3 is parallel to q0, so each would take a gradient from row 0 if it were in.
        logits [2, -inf, 0 - log 0.5 = 0.693147, 1.6 - log 0.5 = 2.293147]
        loss = -2 + ln(e^2 + 2 + 2e^1.6) = -2 + ln(7.389056 + 2 + 9.906065) = -2 + ln(19.295121) = 0.959851.
    Were span 1 in row 0's softmax (+ 2e^1.2 = 6.640234) the loss would be -2 + ln(25.935355) = 1.255607.
    """
    excluded = {(0, 1), (1, 0)}
    corr = batch_corrections(3, [[L2], [], []], lambda i, j: (i, j) in excluded, [L2, L2, L2])
    want = np.array([[0, INF, L2, L2], [INF, 0, L2, INF], [L2, L2, 0, INF]])
    assert np.array_equal(corr, want)
    q = torch.tensor([[1.0, 0.0], [0.6, 0.8], [0.0, 1.0]])
    d = torch.tensor([[1.0, 0.0], [0.6, 0.8], [0.0, 1.0], [0.8, -0.6]], requires_grad=True)
    loss = example_losses(q, d, torch.tensor(corr, dtype=torch.float32), scale=2.0)
    assert loss[0].item() == pytest.approx(0.959851, abs=1e-5)
    (g,) = torch.autograd.grad(loss[0], d)
    assert torch.equal(g[1], torch.zeros(2))       # row 0 takes no gradient through A's other right span
    assert g[2].abs().sum() > 0 and g[3].abs().sum() > 0


def test_real_rows_same_question_out_other_repository_in(passed):
    """On the stand-in's rows: two right spans of one question, the same two under a second repository name, and a
    right span of another question. Same question, same repository: out both ways. The second repository's copy of
    the same path: in, with its expected count's log."""
    data = RetrieverData([rows_set(passed, "gh-0"), rows_set(passed, "gh-1")], count_key=by_repository_and_span)
    n = len(data) // 2
    by_q = {}
    for i in range(n):
        by_q.setdefault(data.examples[i].question_id, []).append(i)
    two = next(v for v in by_q.values() if len(v) >= 2)
    other = next(v[0] for k, v in by_q.items() if k != data.examples[two[0]].question_id)
    batch = [two[0], two[1], other, two[0] + n]        # the last: the first example again, under "gh-1"
    order = list(range(len(data)))                        # every example once, N = 2n
    # its span is a right span of c examples of each repository (read from the rows, not from the code)
    c = sum(1 for e in data.examples[:n] if e.positive == data.examples[two[0]].positive)
    label = RetrieverCollator(data, order, pad_id=PAD)([{"example": i} for i in batch])["label"].numpy()
    assert label[0, 1] == INF and label[1, 0] == INF
    assert label[0, 3] == pytest.approx(math.log(c * 4 / (2 * n)), abs=1e-6)
    assert label[3, 0] == pytest.approx(math.log(c * 4 / (2 * n)), abs=1e-6)
    assert [label[i, i] for i in range(4)] == [0, 0, 0, 0]


def test_every_batch_of_an_order_keeps_a_questions_right_spans_apart(passed, data):
    """Over a shuffled order of all the stand-in's examples in batches of 8: whenever two examples of one question
    share a batch, each is out of the other's softmax."""
    order = np.random.default_rng(7).permutation(len(data)).tolist()
    coll = RetrieverCollator(data, order, pad_id=PAD)
    pairs = 0
    for s in range(0, len(order), 8):
        idx = order[s:s + 8]
        label = coll([{"example": i} for i in idx])["label"].numpy()
        for a in range(len(idx)):
            for b in range(len(idx)):
                if a != b and data.examples[idx[a]].question_id == data.examples[idx[b]].question_id:
                    assert label[a, b] == INF
                    pairs += 1
    assert pairs > 0   # the order did put two right spans of one question in one batch


@st.composite
def batches(draw):
    """Questions in two repositories, each with right files and further guarded files from six paths; a batch of
    2 to 8 examples, each a right span of one question (its file one of that question's right files)."""
    paths = [f"src/f{k}.py" for k in range(6)]
    nq = draw(st.integers(1, 4))
    qs = []
    for k in range(nq):
        right = draw(st.lists(st.sampled_from(paths), min_size=1, max_size=3, unique=True))
        extra = draw(st.lists(st.sampled_from(paths), max_size=2, unique=True))
        qs.append((draw(st.sampled_from(["r0", "r1"])), f"q{k}", frozenset(right), frozenset(right) | set(extra)))
    b = draw(st.integers(2, 8))
    picks = [draw(st.integers(0, nq - 1)) for _ in range(b)]
    files = [draw(st.sampled_from(sorted(qs[p][2]))) for p in picks]
    drawn = [draw(st.integers(0, 3)) for _ in range(b)]
    return qs, picks, files, drawn


@settings(max_examples=300, deadline=None)
@given(batches(), st.integers(0, 2 ** 31 - 1))
def test_a_right_span_of_the_rows_question_never_moves_its_loss(case, seed):
    qs, picks, files, drawn = case
    data = RetrieverData.__new__(RetrieverData)
    data.guarded = {(r, q): g for r, q, _, g in qs}
    data.examples = [Example(qs[p][0], qs[p][1], "base", f"{f}#s{e}", f, 0, e) for e, (p, f) in
                     enumerate(zip(picks, files))]
    b = len(picks)
    corr = batch_corrections(b, [[L2] * k for k in drawn], data.excluded_for, [L2] * b)
    g = torch.Generator().manual_seed(seed)
    q = torch.randn(b, 8, generator=g, dtype=torch.float64)
    d = torch.randn(b + sum(drawn), 8, generator=g, dtype=torch.float64, requires_grad=True)
    losses = example_losses(q, d, torch.tensor(corr), scale=20.0)
    for i in range(b):
        (grad,) = torch.autograd.grad(losses[i], d, retain_graph=True)
        ri, qi, right_i, _ = qs[picks[i]]
        for j in range(b):
            if j == i:
                continue
            rj = qs[picks[j]][0]
            if rj == ri and files[j] in right_i:          # another right span of row i's own question
                assert torch.count_nonzero(grad[j]) == 0
                moved = d.detach().clone()
                moved[j] = torch.randn(8, generator=g, dtype=torch.float64) * 5
                assert example_losses(q, moved, torch.tensor(corr), scale=20.0)[i].item() == losses[i].item()
            elif rj != ri:                                  # another repository: a real wrong span, in the softmax
                assert torch.count_nonzero(grad[j]) > 0
