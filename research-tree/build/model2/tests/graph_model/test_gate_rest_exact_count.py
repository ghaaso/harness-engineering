"""With the gate at rest, each sum is the exact count (spec M11 point 2; MH 546-548; N 9.5).

Breaks caught: a gate whose resting value is not 1 (sigmoid without the factor 2 gives 0.5); a gate that does not
start at rest; a sum divided by the file's own degree or averaged (a count of 3 against 1 would read 1 against 1);
the relation's constant not applied, or applied as a product; the gate not reaching the commit-to-file sum at all.
"""
import dataclasses

import numpy as np
import torch

import toy
from filefind.graph.model.config import RELATIONS, Switches

C2F = RELATIONS.index("commit_to_file")

# Hand-worked: files A (1), B (2), C (3); commits c1 (4), c2 (5), c3 (6), all three with the same inputs.
# c1, c2, c3 touch A; c1 touches B; none touches C. So A's commit-to-file sum holds 3 commit vectors, B's 1, C's 0.
EDGES = [(4, 1, "commit_to_file"), (5, 1, "commit_to_file"), (6, 1, "commit_to_file"), (4, 2, "commit_to_file"),
         (1, 4, "file_to_commit"), (1, 5, "file_to_commit"), (1, 6, "file_to_commit"), (2, 4, "file_to_commit")]
COUNTS = [3.0, 1.0, 0.0]


def _identity_on_commit_to_file(m):
    """Set layer 0's matrices so that W_commit_to_file = I and every other relation's W = 0."""
    ts = m.layers[0].typed_sum
    with torch.no_grad():
        ts.bases.zero_()
        ts.bases[0].copy_(torch.eye(ts.bases.shape[1], dtype=ts.bases.dtype))
        ts.mix.zero_()
        ts.mix[C2F, 0] = 1.0


def _first_sums(m, b):
    got = []
    hook = m.layers[0].typed_sum.register_forward_hook(lambda mod, inp, out: got.append(out.detach().clone()))
    m(b)
    hook.remove()
    T = 1 + b["file_mask"].shape[1] + b["commit_mask"].shape[1]
    return got[0].view(-1, T, got[0].shape[-1])[0]


def _setup(switches=Switches(), const=1.0):
    consts = [1.0] * len(RELATIONS)
    consts[C2F] = const
    q = toy.question(EDGES, 3, 3, rel_const=consts)
    # The three commits get the same small-integer inputs and the commit map small-integer weights, so every commit
    # token is the same integer vector u and 3u, u/2 are exact (a matrix product of real-valued rows is not
    # bit-identical across rows, which would blur an exact comparison).
    g = np.random.default_rng(11)
    q = dataclasses.replace(q, commit_vec=np.tile(g.integers(-2, 3, toy.DIMS.enc_dim), (3, 1)).astype(float),
                            commit_feat=np.tile(g.integers(-2, 3, toy.DIMS.commit_dim), (3, 1)).astype(float))
    m = toy.model(switches, live=False)        # as built: the gate at its starting values
    with torch.no_grad():
        m.commit_map.weight.copy_(torch.as_tensor(g.integers(-3, 4, tuple(m.commit_map.weight.shape)), dtype=torch.float64))
    _identity_on_commit_to_file(m)
    b = toy.batch(q)
    u = m.tokens(b)[0, 1 + 3]                   # the commit tokens' common starting vector
    return m, b, u


def test_gate_starts_at_rest_and_rest_is_one():
    """A fresh model's gate is 1 exactly for any question and commit vectors, in every layer."""
    m = toy.model(live=False)
    g = torch.Generator().manual_seed(5)
    q = torch.randn(4, 128, generator=g, dtype=torch.float64)
    c = torch.randn(4, 7, 128, generator=g, dtype=torch.float64)
    for layer in m.layers:
        assert torch.equal(layer.gate(q, c), torch.ones(4, 7, dtype=torch.float64))


def test_at_rest_each_commit_to_file_sum_is_the_exact_count():
    m, b, u = _setup()
    s = _first_sums(m, b)
    for slot, n in zip((1, 2, 3), COUNTS):
        assert torch.equal(s[slot], n * u), f"file slot {slot}: not {n} times the commit vector"


def test_the_sum_is_divided_by_its_relation_constant_and_stays_a_count():
    """c = 2 for commit-to-file: A's sum is 3/2 of the commit vector, B's 1/2: still in the ratio of the counts."""
    m, b, u = _setup(const=2.0)
    s = _first_sums(m, b)
    assert torch.equal(s[1], 1.5 * u)
    assert torch.equal(s[2], 0.5 * u)


def test_off_rest_the_gate_scales_the_commit_sum():
    """b = 0.7: each commit's message is multiplied by 2 sigmoid(0.7) (about 1.336), so A's sum is 3 x 1.336 x u."""
    m, b, u = _setup()
    with torch.no_grad():
        m.layers[0].gate.b.fill_(0.7)
    s = _first_sums(m, b)
    g = 2.0 * torch.sigmoid(torch.tensor(0.7, dtype=torch.float64))
    assert not torch.equal(s[1], 3.0 * u)
    assert torch.allclose(s[1], 3.0 * g * u, rtol=1e-12, atol=1e-12)


def test_no_gate_arm_keeps_the_exact_count_whatever_the_question():
    """The arm without the gate: no gate parameter exists and every sum is the exact count."""
    m, b, u = _setup(Switches(gate=False))
    assert not any(".gate." in k for k in m.state_dict())
    s = _first_sums(m, b)
    for slot, n in zip((1, 2, 3), COUNTS):
        assert torch.equal(s[slot], n * u)
