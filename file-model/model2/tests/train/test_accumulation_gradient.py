"""k small batches give the gradient of one large one (C52; M6 "Units"); the step runs in BF16 with FP32 weights
(CP 152-153); the runtime is single-card (M6 point 1)."""
import os

import numpy as np
import pytest
import torch
from hypothesis import given, settings, strategies as st

from filefind.train import TrainConfig, accumulation_steps, check_single_card, train
from filefind.train.runtime import finish_gradients, micro_step
from filefind.train.shards import ShardDataset, write_shards


class Scale(torch.nn.Module):
    """y_hat = a * x, one parameter."""

    def __init__(self, a=1.0):
        super().__init__()
        self.a = torch.nn.Parameter(torch.tensor(a))

    def forward(self, x):
        return self.a * x


def sq_loss(model, b):
    return (b['w'] * (model(b['x']) - b['y']) ** 2).sum()


def w_of(b):
    return float(b['w'].sum())


def mk(x, y, w):
    return {'x': torch.tensor(x, dtype=torch.float32), 'y': torch.tensor(y, dtype=torch.float32),
            'w': torch.tensor(w, dtype=torch.float32)}


def grad_by_parts(model, parts, precision='fp32'):
    model.zero_grad(set_to_none=True)
    total = 0.0
    for p in parts:
        _, w = micro_step(model, sq_loss, w_of, p,
                          'cpu', precision)
        total += w
    params = list(model.parameters())
    finish_gradients(params, total, 1)
    return [q.grad.clone() for q in params]


def test_hand_worked_uneven_micro_batches():
    # x = 1, 2, 3; y = 0; w = 1, 1, 2; a = 1.
    # d/da of w (a x - y)^2 = 2 w x (a x - y): 2*1*1*1 = 2, 2*1*2*2 = 8, 2*2*3*3 = 36; sum 46; weight 1+1+2 = 4.
    # Gradient of the weighted mean: 46 / 4 = 11.5.
    # In parts [ex0] and [ex1, ex2] the runtime must give 11.5 again. A mean of the two parts' means would give
    # (2/1 + 44/3) / 2 = 8.333..., which is the fault this test catches.
    one = grad_by_parts(Scale(), [mk([1, 2, 3], [0, 0, 0], [1, 1, 2])])
    two = grad_by_parts(Scale(), [mk([1], [0], [1]), mk([2, 3], [0, 0], [1, 2])])
    assert one[0].item() == pytest.approx(11.5, abs=1e-6)
    assert two[0].item() == pytest.approx(11.5, abs=1e-6)


class Mlp(torch.nn.Module):
    def __init__(self):
        super().__init__()
        torch.manual_seed(3)
        self.net = torch.nn.Sequential(torch.nn.Linear(6, 12), torch.nn.Tanh(), torch.nn.Linear(12, 1))

    def forward(self, x):
        return self.net(x).squeeze(-1)


G = np.random.default_rng(11)
X = G.normal(size=(12, 6)).astype(np.float32)
Y = G.normal(size=12).astype(np.float32)
W = G.uniform(0.2, 3.0, size=12).astype(np.float32)


def rows(i, j):
    return {'x': torch.from_numpy(X[i:j]), 'y': torch.from_numpy(Y[i:j]), 'w': torch.from_numpy(W[i:j])}


@settings(max_examples=40, deadline=None)
@given(st.lists(st.integers(1, 11), unique=True, max_size=6).map(sorted))
def test_any_split_of_a_global_batch_gives_its_gradient(cuts):
    """Property: every cut of the 12 examples into contiguous micro-batches, of any sizes, gives the large batch's
    gradient (FP32: equal up to the order of the sums)."""
    edges = [0, *cuts, 12]
    ref = grad_by_parts(Mlp(), [rows(0, 12)])
    got = grad_by_parts(Mlp(), [rows(a, b) for a, b in zip(edges, edges[1:])])
    for r, g in zip(ref, got):
        assert torch.allclose(r, g, rtol=1e-5, atol=1e-6)


def test_split_in_bf16_stays_within_bf16_rounding():
    ref = grad_by_parts(Mlp(), [rows(0, 12)], 'bf16')
    got = grad_by_parts(Mlp(), [rows(0, 5), rows(5, 9), rows(9, 12)], 'bf16')
    for r, g in zip(ref, got):
        assert torch.allclose(r, g, rtol=2e-2, atol=2e-3)


def test_bf16_step_keeps_fp32_weights_and_gradients():
    m = Mlp()
    seen = {}
    m.net[0].register_forward_hook(lambda mod, i, o: seen.update(dtype=o.dtype))
    grad_by_parts(m, [rows(0, 12)], 'bf16')
    assert seen['dtype'] == torch.bfloat16  # the product ran in 16 bits
    assert all(p.dtype == torch.float32 for p in m.parameters())  # FP32 master weights
    assert all(p.grad.dtype == torch.float32 for p in m.parameters())


def test_runtime_steps_equal_for_one_large_and_k_small_micro_batches(tmp_path):
    """Through train() itself: one optimizer step (SGD, no warm-up) with 1 x 12 against 4 x 3 gives the same weights."""
    write_shards(tmp_path / 's', {'x': X, 'y': Y, 'w': W})
    ds = ShardDataset(tmp_path / 's')
    out = {}
    for name, micro in (('one', 12), ('four', 3)):
        m = Mlp()
        opt = torch.optim.SGD(m.parameters(), lr=0.1)
        k = accumulation_steps(12, micro)
        cfg = TrainConfig(job=name, out_dir=str(tmp_path / name), micro_batches_per_step=k, total_steps=1,
                          warmup_steps=0, precision='fp32', seed=0, num_workers=0, checkpoint_every_s=1800,
                          status_every_s=0)
        order = lambda e, micro=micro: [list(range(i, min(i + micro, 12))) for i in range(0, 12, micro)]
        rec = train(m, opt, sq_loss, w_of, ds, order, cfg, 'cpu')
        assert rec['examples_seen'] == 12
        out[name] = [p.detach().clone() for p in m.parameters()]
    for a, b in zip(out['one'], out['four']):
        assert torch.allclose(a, b, rtol=1e-5, atol=1e-7)



def test_global_batch_not_divisible_raises():
    assert accumulation_steps(64, 16) == 4
    with pytest.raises(ValueError):
        accumulation_steps(64, 24)


def test_zero_weight_global_batch_raises():
    m = Scale()
    m.zero_grad()
    micro_step(m, sq_loss, w_of, mk([1.0], [0.0], [0.0]), 'cpu', 'fp32')
    with pytest.raises(RuntimeError, match='weight 0'):
        finish_gradients(list(m.parameters()), 0.0, 1)


def test_single_card_only(monkeypatch):
    m = Scale()
    assert check_single_card(m, 'cpu') == torch.device('cpu')
    monkeypatch.setenv('WORLD_SIZE', '2')
    with pytest.raises(RuntimeError, match='multi-card'):
        check_single_card(m, 'cpu')
    monkeypatch.delenv('WORLD_SIZE')
    with pytest.raises(RuntimeError, match='multi-card'):
        check_single_card(torch.nn.DataParallel(m), 'cpu')
