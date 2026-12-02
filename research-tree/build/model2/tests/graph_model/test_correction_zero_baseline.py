"""With the correction (the read-out) at zero, the score is the baseline exactly (spec M11 point 3; GTH 46-47; D 7.2).

Breaks caught: a read-out that does not start at zero; a read-out with a bias or any other learned term added to the
score (a constant per kind, per job); the offset not added as it is (scaled, rounded through 16 bits, reordered);
a correction that never reaches the score (the read-out ignored).
"""
import pytest
import torch
from hypothesis import given, settings
from hypothesis import strategies as st

import toy
from filefind.graph.model import jobs

# Offsets of the toy's three files, chosen with no exact binary form at 16 bits (0.1) and of either sign.
OFFSETS = [0.1, -2.375, 7.000001]


@pytest.mark.parametrize("name", [j.name for j in jobs.JOBS])
@pytest.mark.parametrize("dtype", [torch.float32, torch.float64])
def test_untrained_score_is_the_offset_exactly(name, dtype):
    """Every job as built (one code with switches): untrained, score == offset bit for bit, pads at -inf."""
    torch.manual_seed(3)
    m = jobs.build(jobs.job(name), toy.DIMS).to(dtype).eval()
    b = toy.batch(toy.toy(offset=OFFSETS), max_files=5, max_commits=4, dtype=dtype)
    s = m(b)
    assert torch.equal(s[0, :3], torch.tensor(OFFSETS, dtype=dtype))
    assert torch.isneginf(s[0, 3:]).all()


@settings(max_examples=20, deadline=None)
@given(seed=st.integers(0, 10_000), scale=st.floats(0.1, 10.0))
def test_zero_readout_after_any_other_weights_is_the_offset(seed, scale):
    """Every other parameter random and large; only the read-out at zero: still the offset exactly (a hidden learned
    term, like a bias or a per-kind constant, would show here)."""
    m = toy.model(seed=seed % 7)
    with torch.no_grad():
        g = torch.Generator().manual_seed(seed)
        for name, p in m.named_parameters():
            p.add_(scale * torch.randn(p.shape, generator=g, dtype=p.dtype))
        m.readout.weight.zero_()
    for q in (toy.toy(offset=OFFSETS), toy.toy(offset=OFFSETS, kind="error"), toy.random_question(seed, 6, 3)):
        b = toy.batch(q, max_files=8, max_commits=4)
        nf = len(q.files)
        assert torch.equal(m(b)[0, :nf], torch.as_tensor(q.offset, dtype=torch.float64))


def test_a_nonzero_readout_moves_every_score():
    """The correction does reach the score: a read-out off zero changes the toy's scores away from the offset."""
    m = toy.model(seed=1)                     # read-out random (toy.model's `live`)
    b = toy.batch(toy.toy(offset=OFFSETS))
    s = m(b)[0]
    assert torch.all(s != torch.tensor(OFFSETS, dtype=torch.float64))


def test_untrained_order_is_the_offset_order_under_bf16_autocast():
    """Under the runtime's 16-bit autocast (on the processor here), the untrained score is still the 32-bit offset:
    the read-out and the addition are kept out of 16 bits."""
    torch.manual_seed(0)
    m = jobs.build(jobs.job("hybrid"), toy.DIMS).eval()
    b = toy.batch(toy.toy(offset=OFFSETS), dtype=torch.float32)
    with torch.autocast(device_type="cpu", dtype=torch.bfloat16):
        s = m(b)
    assert s.dtype == torch.float32
    assert torch.equal(s[0], torch.tensor(OFFSETS, dtype=torch.float32))
