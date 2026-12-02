"""A job on the landed training runtime (filefind.train.train) for the pod tests: the real loop, its heartbeat and its
checkpoints, with a tiny model of its own (it does not use the training unit's test helpers). Its output folder is
POD_CKPT_DIR, the pod's interface. 32 examples, micro-batch 4, 2 micro-batches a step: 8 examples a step.

usage: python realjob.py SHARDS STEPS [--step-s X] [--every-steps N] [--hang-at-step S]
--step-s X: sleep X seconds after each step (after its heartbeat and checkpoint).
--hang-at-step S: on try 1 only, after step S, stop: no more beats (a hang inside the real loop)."""
import argparse
import os
import time

import numpy as np
import torch

from filefind.train import TrainConfig, permutation_order, train, write_shards
from filefind.train.shards import ShardDataset

N, D, MICRO, K = 32, 4, 4, 2

ap = argparse.ArgumentParser()
ap.add_argument("shards")
ap.add_argument("steps", type=int)
ap.add_argument("--step-s", type=float, default=0.0)
ap.add_argument("--every-steps", type=int)
ap.add_argument("--hang-at-step", type=int)
a = ap.parse_args()
out, try_ = os.environ["POD_CKPT_DIR"], int(os.environ["POD_TRY"])
torch.set_num_threads(1)
if not os.path.exists(os.path.join(a.shards, "meta.json")):
    g = np.random.default_rng(0)
    x = g.normal(size=(N, D)).astype(np.float32)
    write_shards(a.shards, {"x": x, "y": (x @ g.normal(size=D)).astype(np.float32)})

torch.manual_seed(1)
model = torch.nn.Linear(D, 1)
opt = torch.optim.SGD(model.parameters(), lr=0.05)
cfg = TrainConfig(job=os.environ["POD_JOB"], out_dir=out, micro_batches_per_step=K, total_steps=a.steps, warmup_steps=0,
                  precision="fp32", seed=1, num_workers=0, checkpoint_every_s=1800, status_every_s=0.0,
                  checkpoint_every_steps=a.every_steps)


def on_step_end(step, progress):
    if try_ == 1 and step == a.hang_at_step:
        while True:
            time.sleep(1)
    time.sleep(a.step_s)


train(model, opt, lambda m, b: ((m(b["x"]).squeeze(-1) - b["y"]) ** 2).sum(), lambda b: float(len(b["index"])),
      ShardDataset(a.shards), permutation_order(N, MICRO, cfg.seed), cfg, "cpu", on_step_end=on_step_end)
