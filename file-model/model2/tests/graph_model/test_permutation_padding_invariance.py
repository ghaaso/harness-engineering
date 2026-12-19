"""Reordering or padding the candidates changes no score (spec M11 points 1 and 5, M3; N 6; N 12.1).

Breaks caught: anything that reads a token's slot (a position or slot embedding, a mask built from slot numbers that
do not follow the files); padded slots that leak into a sum, a softmax or the loss; edges moved to the wrong slots
when a batch is padded; one question's tokens reaching another's in a batch; statistics taken over the batch.

The model is "live" (read-out and gate off their zero starting values, every other weight random), else the scores
would be the offsets and trivially invariant. Compared in 64 bits to 1e-9: reordering changes the order of
floating-point additions, nothing else may change.
"""
import numpy as np
import pytest
import torch
from hypothesis import given, settings
from hypothesis import strategies as st

import toy
from filefind.graph.model import loss
from filefind.graph.model.config import Switches

FORMS = {"hybrid": Switches(), "model_b": Switches(candidate_attention=False),
         "kinds_merged": Switches(kinds_merged=True)}
MODELS = {k: toy.model(sw, seed=2) for k, sw in FORMS.items()}
TOL = dict(rtol=1e-9, atol=1e-9)
NF, NC = 7, 4
QUESTION = toy.random_question(21, NF, NC)


def _scores(m, q, **pad):
    b = toy.batch(q, **pad)
    s = m(b)[0]
    return s[: len(q.files)], b, s


@pytest.mark.parametrize("form", sorted(FORMS))
@settings(max_examples=15, deadline=None)
@given(fp=st.permutations(range(NF)), cp=st.permutations(range(NC)))
def test_reordering_files_and_commits_reorders_the_scores(form, fp, cp):
    m = MODELS[form]
    base, _, _ = _scores(m, QUESTION)
    moved, _, _ = _scores(m, toy.permuted(QUESTION, fp, cp))
    torch.testing.assert_close(moved, base[list(fp)], **TOL)


@pytest.mark.parametrize("form", sorted(FORMS))
@settings(max_examples=10, deadline=None)
@given(extra_f=st.integers(0, 9), extra_c=st.integers(0, 6))
def test_padding_changes_no_score_and_no_loss(form, extra_f, extra_c):
    m = MODELS[form]
    base, b0, _ = _scores(m, QUESTION)
    padded, b1, full = _scores(m, QUESTION, max_files=NF + extra_f, max_commits=NC + extra_c)
    torch.testing.assert_close(padded, base, **TOL)
    assert torch.isneginf(full[NF:]).all()
    l0, _ = loss.question_losses(m(b0), b0)
    l1, _ = loss.question_losses(m(b1), b1)
    torch.testing.assert_close(l1, l0, **TOL)


@pytest.mark.parametrize("form", sorted(FORMS))
def test_a_question_scores_the_same_alone_and_beside_others(form):
    m = MODELS[form]
    other = toy.random_question(5, 3, 6, qid="repo/other")
    alone, _, _ = _scores(m, QUESTION)
    b = toy.batch([other, QUESTION, toy.toy()], max_files=10, max_commits=8)
    torch.testing.assert_close(m(b)[1, :NF], alone, **TOL)


def test_the_toy_hand_reordered():
    """Hand-made case: files listed C, A, B and commits c2, c1 give the scores of C, A, B."""
    m = MODELS["hybrid"]
    q = toy.toy()
    base, _, _ = _scores(m, q)
    moved, _, _ = _scores(m, toy.permuted(q, [2, 0, 1], [1, 0]))
    torch.testing.assert_close(moved, torch.stack([base[2], base[0], base[1]]), **TOL)
    assert len(set(np.round(base.detach().numpy(), 6))) == 3   # three different scores, so the reordering is visible
