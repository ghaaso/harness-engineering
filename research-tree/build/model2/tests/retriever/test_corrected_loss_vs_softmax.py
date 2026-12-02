"""With a sampler of known probability, the corrected loss's gradient, averaged over many draws, approaches the full
softmax's as the draw grows; without the correction it does not (spec M13 point 2 and its units line, the spec's
change to this unit's landing test; RK 3.4: corrected sampled softmax is unbiased only as the draw grows; RK 3.5:
the correction is minus the log of the inclusion probability; an uncorrected one learns the score minus that log).

The break it catches: a correction left out, given the wrong sign, or taken from the wrong count; then the averaged
gradient settles on another softmax (frequent or often-drawn spans pushed down too hard) however large the draw.

Built with the unit's own pieces: `data.batch_corrections` and `data.log_expected_count` (the collator's), mb-ROWS's
`draw_uniform` (the build's sampler of drawn spans and its stored probability), `loss.example_losses`, at the recipe's
scale. One probe question (its right span is span 0; spans 1 and 2 are right spans of its own question, never
negatives) over a universe of 160 spans. The full softmax: span 0 against every span but 0, 1 and 2.

Two samplers, each with known probability:
- in-batch: the probe and b - 1 other examples drawn without replacement from an example order in which span j is a
  positive c_j times (c_j from 1 to 40, so frequent and rare spans differ); each other example's right span is
  corrected by log(c_j x b / N); the probe's own question's spans are out.
- drawn: k spans drawn uniformly without replacement from a pool (every span but 0, 1, 2), each with probability
  k / pool size, corrected by its log.
"""
import math

import numpy as np
import pytest
import torch

from filefind.retriever.data import batch_corrections, log_expected_count
from filefind.retriever.loss import example_losses
from filefind.retriever.recipe import RECIPE
from filefind.rows.draw import draw_uniform

M, DIM, DRAWS = 160, 8, 400
NEVER = (0, 1, 2)


def universe(seed):
    """Spans at chosen cosines with the probe's question: its right span 0.35 (score 7), its own other right spans
    1 and 2 at 0.9 (they would swamp the softmax if they leaked in), the rest uniform in [-0.2, 0.3] (scores -4 to
    6), so the softmax's mass is spread over dozens of spans and the right span holds about a sixth of it, where the
    size of the denominator decides the gradient."""
    g = np.random.default_rng(seed)
    q = g.normal(size=DIM)
    q /= np.linalg.norm(q)
    cos = np.concatenate([[0.35, 0.9, 0.9], g.uniform(-0.2, 0.3, size=M - 3)])
    u = g.normal(size=(M, DIM))
    u -= np.outer(u @ q, q)
    u /= np.linalg.norm(u, axis=1, keepdims=True)
    emb = cos[:, None] * q[None] + np.sqrt(1 - cos ** 2)[:, None] * u
    counts = g.integers(1, 41, size=M)
    return torch.tensor(q), torch.tensor(emb), counts


def full_gradient(q, emb):
    """d/d(q, emb) of -s_0 + log(sum over span 0 and every span outside NEVER of exp(s_j))."""
    qq, ee = q.clone().requires_grad_(), emb.clone().requires_grad_()
    s = RECIPE.scale * torch.nn.functional.normalize(ee, dim=-1) @ torch.nn.functional.normalize(qq, dim=0)
    keep = [0] + [j for j in range(M) if j not in NEVER]
    loss = -s[0] + torch.logsumexp(s[keep], dim=0)
    gq, ge = torch.autograd.grad(loss, (qq, ee))
    return torch.cat([gq, ge.flatten()])


def probe_gradient(q, emb, cols, corr_row):
    """The probe's row through the unit's loss: candidates `cols` (spans; the first is its right span)."""
    qq, ee = q.clone().requires_grad_(), emb.clone().requires_grad_()
    docs = ee[torch.tensor(cols)]
    loss = example_losses(qq[None], docs, torch.tensor(corr_row[None]), scale=RECIPE.scale)[0]
    gq, ge = torch.autograd.grad(loss, (qq, ee))
    return torch.cat([gq, ge.flatten()])


def in_batch_draw(rng, counts, b):
    """The probe (span 0) and b - 1 other examples of the order; returns candidate spans and the probe's row."""
    order = np.repeat(np.arange(M), counts)                 # the example order's right spans, N examples
    probe_at = int(np.flatnonzero(order == 0)[0])
    others = np.delete(np.arange(order.size), probe_at)
    spans = [0] + order[rng.choice(others, size=b - 1, replace=False)].tolist()
    logcount = [log_expected_count(int(counts[s]), b, order.size) for s in spans]
    corr = batch_corrections(b, [[] for _ in spans], lambda i, j: i == 0 and spans[j] in NEVER, logcount)
    return spans, corr[0]


def drawn_draw(rng, k):
    pool = [j for j in range(M) if j not in NEVER]
    d = draw_uniform(pool, k, rng)
    corr = batch_corrections(1, [[math.log(p) for _, p in d]], lambda i, j: False, [0.0])
    return [0] + [s for s, _ in d], corr[0]


def uncorrected(row):
    out = row.copy()
    out[np.isfinite(out)] = 0.0
    return out


def relative_errors(q, emb, draw, sizes, seed):
    """For each draw size: |mean sampled gradient - full gradient| / |full gradient|, corrected and uncorrected, on
    the same draws."""
    g_full = full_gradient(q, emb)
    out = []
    for n in sizes:
        rng = np.random.default_rng(seed + n)
        acc_c = torch.zeros_like(g_full)
        acc_u = torch.zeros_like(g_full)
        for _ in range(DRAWS):
            cols, row = draw(rng, n)
            acc_c += probe_gradient(q, emb, cols, row)
            acc_u += probe_gradient(q, emb, cols, uncorrected(row))
        e = lambda acc: float(torch.linalg.norm(acc / DRAWS - g_full) / torch.linalg.norm(g_full))
        out.append((n, e(acc_c), e(acc_u)))
    return out


@pytest.mark.parametrize("seed", [11, 12])
def test_in_batch_correction_approaches_full_softmax(seed):
    """Seen on these seeds (corrected, uncorrected): b 8 (0.22, 0.81), 32 (0.05, 0.43), 128 (0.017, 0.069),
    512 (0.004, 0.150) for seed 11; seed 12 alike. The uncorrected denominator grows with b, so its error passes near
    the full softmax once and then grows again; the corrected error falls at every step."""
    q, emb, counts = universe(seed)
    errs = relative_errors(q, emb, lambda rng, b: in_batch_draw(rng, counts, b), [8, 32, 128, 512], seed)
    print("in-batch", seed, errs)
    c, u = [e[1] for e in errs], [e[2] for e in errs]
    assert all(x > y for x, y in zip(c, c[1:])), errs
    assert c[-1] < 0.01, errs
    assert u[-1] > u[-2] and u[-1] > 0.1 and u[-1] > 10 * c[-1], errs


@pytest.mark.parametrize("seed", [21, 22])
def test_drawn_correction_approaches_full_softmax(seed):
    """Draws up to a quarter of the pool of 157. Seen on seed 21 (corrected, uncorrected): k 4 (0.23, 0.87),
    10 (0.10, 0.71), 20 (0.046, 0.53), 39 (0.022, 0.32); seed 22 alike. Without the correction the error falls only as
    the draw becomes the pool itself (at k = 157 both are the full softmax); at any part of it, it stays far above."""
    q, emb, _ = universe(seed)
    errs = relative_errors(q, emb, drawn_draw, [4, 10, 20, 39], seed)
    print("drawn", seed, errs)
    c, u = [e[1] for e in errs], [e[2] for e in errs]
    assert all(x > y for x, y in zip(c, c[1:])), errs
    assert c[-1] < 0.05, errs
    assert all(y > 3 * x for x, y in zip(c, u)) and u[-1] > 0.25 and u[-1] > 8 * c[-1], errs
