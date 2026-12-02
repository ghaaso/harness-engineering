"""Each arm switches off exactly what it names, shown on the toy (spec M7's table; M11; CP 196-199).

For each arm: (1) the parameters it loses are exactly those of the part it names; (2) its scores do not move when the
input of that part moves, while the reference's do; (3) the reference with that part set to zero (and every shared
parameter the same) gives the arm's scores, so nothing else differs. Model B: test_masked_hybrid_equals_model_b.py.
The bridge and the quarter: test_quarter_reference_job.py.

Breaks caught: a switch that removes more (a second part, a layer, a residual) or less (the marks still reached
through the start weights elsewhere in the token); a switch that leaves the part's parameters live; a merged-kinds arm
that still keeps a matrix per kind, or drops the kind entirely, or touches the question, folder or commit relations.
"""
import dataclasses

import numpy as np
import pytest
import torch

import toy
from filefind.graph.model.config import LINK_RELATIONS, MERGED, RELATIONS, Switches, relations_of

TOL = dict(rtol=1e-12, atol=1e-12)
LAYERS = (0, 1)


def _gate_names():
    return {f"layers.{i}.gate.{p}" for i in LAYERS for p in ("u.weight", "v.weight", "b")}


def _bias_names():
    return {f"layers.{i}.attn.bias_net.{k}.{p}" for i in LAYERS for k in (0, 2) for p in ("weight", "bias")}


def _zero_gate(m):
    for layer in m.layers:
        layer.gate.v.weight.zero_()
        layer.gate.b.zero_()


def _zero_bias(m):
    for layer in m.layers:
        layer.attn.bias_net[2].weight.zero_()
        layer.attn.bias_net[2].bias.zero_()


# arm switches, the parameters it must lose, how its input is moved (None: no input of its own), the zeroing in the
# reference that makes the two the same
ARMS = {
    "no_marks": (Switches(marks=False), {"mark_map.weight"},
                 lambda q: dataclasses.replace(q, start_w=np.asarray(q.start_w) + [[0.5, 1.0, 2.0]]),
                 lambda m: m.mark_map.weight.zero_()),
    "no_exact_columns": (Switches(exact_columns=False), {"column_map.weight"},
                         lambda q: dataclasses.replace(q, columns=np.asarray(q.columns) * -3.0 + 1.0),
                         lambda m: m.column_map.weight.zero_()),
    "no_gate": (Switches(gate=False), _gate_names(), None, _zero_gate),
    "bias_removed": (Switches(bias=False), _bias_names(),
                     lambda q: dataclasses.replace(q, pair=np.asarray(q.pair)[::-1, ::-1] * 2.0),
                     _zero_bias),
}


def _scores(m, q):
    return m(toy.batch(q))[0]


@pytest.mark.parametrize("arm", sorted(ARMS))
def test_the_arm_loses_exactly_the_named_parameters(arm):
    sw, lost, _, _ = ARMS[arm]
    ref, a = toy.model(seed=1), toy.model(sw, seed=1)
    assert set(ref.state_dict()) - set(a.state_dict()) == lost
    assert toy.copy_shared(ref, a) == []          # nothing new, nothing reshaped


@pytest.mark.parametrize("arm", sorted(a for a in ARMS if ARMS[a][2] is not None))
def test_the_arm_does_not_read_the_named_input(arm):
    sw, _, move, _ = ARMS[arm]
    ref, a = toy.model(seed=1), toy.model(sw, seed=1)
    toy.copy_shared(ref, a)
    q, q2 = toy.toy(), move(toy.toy())
    assert torch.equal(_scores(a, q), _scores(a, q2))
    assert not torch.allclose(_scores(ref, q), _scores(ref, q2), rtol=1e-6, atol=1e-6)


@pytest.mark.parametrize("arm", sorted(ARMS))
def test_the_reference_with_the_named_part_at_zero_is_the_arm(arm):
    sw, _, _, zero = ARMS[arm]
    ref, a = toy.model(seed=1), toy.model(sw, seed=1)
    toy.copy_shared(ref, a)
    q = toy.random_question(3, 6, 3)
    live = _scores(ref, q)
    with torch.no_grad():
        zero(ref)
    torch.testing.assert_close(_scores(a, q), _scores(ref, q), **TOL)
    assert not torch.allclose(live[:6], _scores(a, q)[:6], rtol=1e-6, atol=1e-6)   # the part mattered on the toy


# ---- kinds merged: one relation for all link kinds, the kind as a feature ----

MERGED_SW = Switches(kinds_merged=True)
LINK_IDX = [RELATIONS.index(r) for r in LINK_RELATIONS]


def _relabelled(q):
    """Every link edge moved to the next link kind (import_out -> import_in -> ... -> folder_sibling -> import_out);
    each link kind's constant moves with it, so the merged relation's constant is unchanged."""
    e = np.asarray(q.edges).copy()
    nxt = {LINK_IDX[i]: LINK_IDX[(i + 1) % len(LINK_IDX)] for i in range(len(LINK_IDX))}
    e[:, 2] = [nxt.get(int(r), int(r)) for r in e[:, 2]]
    c = np.asarray(q.rel_const).copy()
    c[[nxt[i] for i in LINK_IDX]] = np.asarray(q.rel_const)[LINK_IDX]
    return dataclasses.replace(q, edges=e, rel_const=c)


def test_merged_keeps_one_matrix_for_the_links_and_its_own_for_the_rest():
    rel = relations_of(MERGED_SW)
    assert len(rel) == 19 - len(LINK_RELATIONS) + 1 == 9
    assert set(rel) == (set(RELATIONS) - set(LINK_RELATIONS)) | {MERGED}
    a = toy.model(MERGED_SW)
    for layer in a.layers:
        assert layer.typed_sum.mix.shape[0] == 9 and layer.typed_sum.kind_map.in_features == len(LINK_RELATIONS)


def test_merged_reads_the_kind_only_as_a_feature():
    q = toy.random_question(8, 6, 3, density=0.5)
    a = toy.model(MERGED_SW, seed=2)
    moved = _relabelled(q)
    assert not torch.allclose(_scores(a, q), _scores(a, moved), rtol=1e-6, atol=1e-6)   # the kind is a feature
    with torch.no_grad():
        for layer in a.layers:
            layer.typed_sum.kind_map.weight.zero_()
    torch.testing.assert_close(_scores(a, q), _scores(a, moved), rtol=1e-10, atol=1e-10)  # and nothing else
    ref = toy.model(seed=2)
    assert not torch.allclose(_scores(ref, q), _scores(ref, moved), rtol=1e-6, atol=1e-6)  # the reference's kinds matter


def test_reference_with_one_shared_link_matrix_is_the_merged_arm():
    """The reference whose ten code-link relations and folder sibling all take the arm's link matrix and the merged
    constant (the sum of the kinds' constants), with the arm's kind feature at zero, gives the arm's scores."""
    q = toy.random_question(9, 6, 3, density=0.5)
    ref, a = toy.model(seed=5), toy.model(MERGED_SW, seed=5)
    assert toy.copy_shared(ref, a) == [f"layers.{i}.typed_sum.{p}" for i in LAYERS for p in ("kind_map.weight", "mix")]
    rel = relations_of(MERGED_SW)
    with torch.no_grad():
        for lr, la in zip(ref.layers, a.layers):
            la.typed_sum.kind_map.weight.zero_()
            for i, r in enumerate(RELATIONS):
                lr.typed_sum.mix[i] = la.typed_sum.mix[rel.index(MERGED if r in LINK_RELATIONS else r)]
    c = np.asarray(q.rel_const).copy()
    c[LINK_IDX] = c[LINK_IDX].sum()
    torch.testing.assert_close(_scores(a, q), _scores(ref, dataclasses.replace(q, rel_const=c)), rtol=1e-10,
                               atol=1e-10)


# ---- the big form: six layers at width 512, nothing else ----

def test_big_form_changes_only_depth_and_width():
    from filefind.graph.model import jobs
    big, ref = jobs.job("big_hybrid"), jobs.job("reference")
    assert (big.layers, big.width, big.switches) == (6, 512, ref.switches)
    m, r = jobs.build(big, toy.DIMS), jobs.build(ref, toy.DIMS)
    assert m.cfg.heads == 8 and r.cfg.heads == 4                  # heads of width 64 at both sizes
    names = {k.replace("layers.3.", "layers.0.").replace("layers.4.", "layers.0.").replace("layers.5.", "layers.0.")
             for k in m.state_dict()}
    assert names == set(r.state_dict())                            # the same parts, three more layers of them
