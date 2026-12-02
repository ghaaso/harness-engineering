"""A sum, not a mean: two neighbours against four give different sums (spec M11 point 2, M14; N 9.5; N 13.2).

Breaks caught: the typed sum built on a mean (the relational layer's default) or a maximum; a sum divided by the
file's own degree (a mean again); the constant per repository and relation applied per file instead of once.

Hand-made case: files A (1) and B (2); A has two folder siblings N1, N2, B has four, N3 to N6; every file has the
same inputs and the pair features are all zero. A sum gives B twice A's sum; a mean gives both the same vector, and
then, by symmetry, the same score.
"""
import dataclasses

import numpy as np
import torch
from torch_geometric.nn import MessagePassing

import toy
from filefind.graph.model.config import RELATIONS

SIB = RELATIONS.index("folder_sibling")
EDGES = ([(1, n, "folder_sibling") for n in (3, 4)] + [(n, 1, "folder_sibling") for n in (3, 4)]
         + [(2, n, "folder_sibling") for n in (5, 6, 7, 8)] + [(n, 2, "folder_sibling") for n in (5, 6, 7, 8)])
NF = 8


def _question(const=1.0):
    consts = np.ones(len(RELATIONS))
    consts[SIB] = const
    q = toy.question(EDGES, NF, 0, same_files=True, rel_const=consts)
    return dataclasses.replace(q, pair=np.zeros_like(q.pair))


def _first_sums(m, b):
    got = []
    hook = m.layers[0].typed_sum.register_forward_hook(lambda mod, inp, out: got.append(out.detach().clone()))
    scores = m(b)[0]
    hook.remove()
    return got[0].view(1 + NF, -1), scores


def test_the_typed_sum_is_message_passing_with_the_sum():
    """M14 names the class and the aggregation; the behaviour is the next tests'."""
    ts = toy.model().layers[0].typed_sum
    assert isinstance(ts, MessagePassing) and ts.aggr == "sum"


def test_two_neighbours_against_four_give_different_sums():
    m = toy.model(seed=3)
    s, _ = _first_sums(m, toy.batch(_question()))
    torch.testing.assert_close(s[2], 2.0 * s[1], rtol=1e-12, atol=1e-12)     # 4 neighbours against 2
    assert (s[2] - s[1]).abs().max() > 1e-3


def test_one_constant_per_relation_keeps_the_ratio():
    """c = 3 for folder siblings: both sums are a third of the plain sums, B's still twice A's (a division by each
    file's own degree would make them equal)."""
    m = toy.model(seed=3)
    plain, _ = _first_sums(m, toy.batch(_question(1.0)))
    third, _ = _first_sums(m, toy.batch(_question(3.0)))
    torch.testing.assert_close(third[1], plain[1] / 3.0, rtol=1e-12, atol=1e-12)
    torch.testing.assert_close(third[2], 2.0 * third[1], rtol=1e-12, atol=1e-12)


def test_the_count_reaches_the_score():
    """Through the whole model (read-out live): A and B score differently; under a mean they would tie."""
    m = toy.model(seed=3)
    _, scores = _first_sums(m, toy.batch(_question()))
    assert abs(float(scores[1] - scores[0])) > 1e-6
