"""A toy job on the shared runtime, run as its own process by the tests (so it can be killed for real).

usage: python toy_job.py OUT SHARDS TOTAL_STEPS [--die-after-step S] [--die-in-save-at-step S] [--workers N]
         [--precision bf16|fp32] [--every-steps N] [--device cpu|cuda]
--die-after-step S: SIGKILL itself right after optimizer step S (after that step's checkpoint, if any).
--die-in-save-at-step S: SIGKILL itself in the middle of writing the checkpoint of step S (after its first file).
"""
from __future__ import annotations

import argparse
import os
import signal
import sys

import numpy as np
import torch

from filefind.train import TrainConfig, permutation_order, train, write_shards
from filefind.train import runtime as rt
from filefind.train.shards import ShardDataset

N, D, MICRO, K = 40, 8, 4, 2  # 40 examples, micro-batch 4, 2 per step: global batch 8, 5 steps an epoch


def make_shards(path, seed=0):
    g = np.random.default_rng(seed)
    x = g.normal(size=(N, D)).astype(np.float32)
    y = (x @ g.normal(size=D) + 0.1 * g.normal(size=N)).astype(np.float32)
    w = g.uniform(0.5, 2.0, size=N).astype(np.float32)
    write_shards(path, {'x': x, 'y': y, 'w': w})


class Toy(torch.nn.Module):
    def __init__(self):
        super().__init__()
        self.net = torch.nn.Sequential(torch.nn.Linear(D, 16), torch.nn.ReLU(), torch.nn.Dropout(0.2),
                                       torch.nn.Linear(16, 1))

    def forward(self, x):
        return self.net(x).squeeze(-1)


def loss_fn(model, batch):
    return (batch['w'] * (model(batch['x']).float() - batch['y']) ** 2).sum()


def weight_fn(cpu_batch):
    return float(cpu_batch['w'].sum())


def build(out, shards, total_steps, workers, precision, every_steps, seed=7):
    torch.manual_seed(seed)  # the model's first weights; the runtime seeds its own streams again from cfg.seed
    model = Toy()
    opt = torch.optim.AdamW(model.parameters(), lr=1e-2)
    cfg = TrainConfig(job='toy', out_dir=out, micro_batches_per_step=K, total_steps=total_steps, warmup_steps=3,
                      precision=precision, seed=seed, num_workers=workers, checkpoint_every_s=rt.CHECKPOINT_EVERY_S,
                      status_every_s=0.0, checkpoint_every_steps=every_steps)
    return model, opt, cfg


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument('out')
    ap.add_argument('shards')
    ap.add_argument('total_steps', type=int)
    ap.add_argument('--die-after-step', type=int)
    ap.add_argument('--die-in-save-at-step', type=int)
    ap.add_argument('--workers', type=int, default=2)
    ap.add_argument('--precision', default='bf16')
    ap.add_argument('--every-steps', type=int, default=3)
    ap.add_argument('--device', default='cpu')
    a = ap.parse_args(argv)
    torch.set_num_threads(1)  # the same thread count in every process: the same sums in the same order
    model, opt, cfg = build(a.out, a.shards, a.total_steps, a.workers, a.precision, a.every_steps)

    if a.die_in_save_at_step is not None:
        real = rt._save
        calls = {'n': 0}

        def cut(obj, path):
            if os.path.basename(os.path.dirname(path)) == f'.tmp-step-{a.die_in_save_at_step:09d}':
                calls['n'] += 1
                if calls['n'] == 2:  # the weights are written, the state is not
                    os.kill(os.getpid(), signal.SIGKILL)
            real(obj, path)
        rt._save = cut

    def on_step_end(step, progress):
        if a.die_after_step is not None and step == a.die_after_step:
            os.kill(os.getpid(), signal.SIGKILL)

    ds = ShardDataset(a.shards)
    train(model, opt, loss_fn, weight_fn, ds, permutation_order(N, MICRO, cfg.seed), cfg, a.device,
          on_step_end=on_step_end)
    torch.save(model.state_dict(), os.path.join(a.out, 'final.pt'))
    return 0


if __name__ == '__main__':
    sys.exit(main())
