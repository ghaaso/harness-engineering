"""The shared training runtime for the jobs written as PyTorch modules (M14: the hybrid, model B, the arms, the linear
stage). The retriever and the readers train on the sentence-transformers / transformers trainer and its own save and
resume; they take only the heartbeat and status of ``status.trainer_callback``.

What it does, and from where:
- One process on one card; no multi-card path (M6 point 1). A distributed or wrapped model raises.
- The global batch is fixed and reached by accumulation (C52; CP 271-273; G 4.5): ``micro_batches_per_step``
  micro-batches, then one optimizer step. The loss function returns the *sum* of the per-example losses of its
  micro-batch and the weight that sum is to be divided by; the runtime adds the gradients of the sums and divides them
  once by the weight of the whole global batch. So k small batches give exactly the gradient of one large one, also when
  the micro-batches differ in size or weight (a mean of per-micro-batch means would not).
- 16-bit (CP 152-153): BF16 autocast on the device, the weights, gradients and optimizer state kept in FP32 (G 3.2).
  BF16 has the FP32 range, so no loss scaling is used.
- The rate: warm-up, then constant (M6 point 2; CP 390-392), by transformers' ``get_constant_schedule_with_warmup``.
- Data: a deterministic stream of micro-batches (``shards.StreamBatchSampler``) through a loader with persistent workers
  and pinned memory on a card (C51; G 6.3, G 6.4).
- Checkpoint and resume (C53; CP 162-163, 279-281): at an optimizer-step boundary, every ``checkpoint_every_s``
  seconds (the card design's 30 minutes is ``CHECKPOINT_EVERY_S``) and at the end; written to a temporary directory and
  published by an atomic rename, so a kill during a write leaves the previous checkpoint whole. A checkpoint holds the
  weights, the optimizer and schedule state, every random state, the stream position and the examples seen. A resumed
  run reads exactly the micro-batches the unbroken run would have read next.
- Heartbeat after every step and status (``status.StatusWriter``).
"""
from __future__ import annotations

import json
import os
import random
import shutil
import time
from dataclasses import asdict, dataclass
from pathlib import Path

import numpy as np
import torch

from .shards import StreamBatchSampler, make_loader
from .status import StatusWriter

CHECKPOINT_EVERY_S = 30 * 60  # CP 279-281: checkpoints every 30 minutes
LATEST = 'LATEST'
CKPT_DIR = 'checkpoints'
PRECISIONS = ('bf16', 'fp32')
# The settings a resumed run must share with the run it continues (a change makes it another run).
_RESUME_KEYS = ('job', 'micro_batches_per_step', 'warmup_steps', 'precision', 'seed')

_save = torch.save  # module-level so a test can interrupt a write


@dataclass
class TrainConfig:
    job: str
    out_dir: str
    micro_batches_per_step: int
    total_steps: int
    warmup_steps: int
    precision: str
    seed: int
    num_workers: int
    checkpoint_every_s: float
    status_every_s: float
    checkpoint_every_steps: int | None = None  # in addition to the time rule; toy runs and tests use it
    keep_checkpoints: int = 2

    def check(self):
        if not self.job:
            raise ValueError('job missing')
        if self.micro_batches_per_step < 1:
            raise ValueError('micro_batches_per_step must be at least 1')
        if self.total_steps < 1:
            raise ValueError('total_steps must be at least 1')
        if self.warmup_steps < 0:
            raise ValueError('warmup_steps must not be negative')
        if self.precision not in PRECISIONS:
            raise ValueError(f'precision {self.precision!r} not in {PRECISIONS}')
        if self.checkpoint_every_s is None or self.checkpoint_every_s <= 0:
            raise ValueError('checkpoint_every_s must be positive (the card design: CHECKPOINT_EVERY_S)')
        if self.checkpoint_every_steps is not None and self.checkpoint_every_steps < 1:
            raise ValueError('checkpoint_every_steps must be at least 1 when given')
        if self.keep_checkpoints < 1:
            raise ValueError('keep_checkpoints must be at least 1')
        if self.num_workers < 0:
            raise ValueError('num_workers must not be negative')


def accumulation_steps(global_batch: int, micro_batch: int) -> int:
    """Micro-batches per optimizer step for a fixed global batch. A global batch the micro-batch does not divide raises:
    rounding it would change the batch the rate was tuned at (G 5.3)."""
    if global_batch <= 0 or micro_batch <= 0:
        raise ValueError('batches must be positive')
    if global_batch % micro_batch:
        raise ValueError(f'micro-batch {micro_batch} does not divide the global batch {global_batch}')
    return global_batch // micro_batch


def check_single_card(model: torch.nn.Module, device: torch.device) -> torch.device:
    """M6 point 1: one process on one card. Anything that spans devices or processes raises."""
    ws = os.environ.get('WORLD_SIZE')
    if ws is not None and int(ws) != 1:
        raise RuntimeError(f'WORLD_SIZE={ws}: the runtime has no multi-card path (M6)')
    if torch.distributed.is_available() and torch.distributed.is_initialized():
        raise RuntimeError('a process group is initialised: the runtime has no multi-card path (M6)')
    if isinstance(model, (torch.nn.DataParallel, torch.nn.parallel.DistributedDataParallel)):
        raise RuntimeError('a DataParallel or DistributedDataParallel model: the runtime has no multi-card path (M6)')
    device = torch.device(device)
    if device.type == 'cuda' and device.index is None:
        device = torch.device('cuda', torch.cuda.current_device())
    return device


def _params_on_one_device(model, device):
    devs = {p.device for p in model.parameters()} | {b.device for b in model.buffers()}
    if devs - {device}:
        raise RuntimeError(f'model tensors on {sorted(map(str, devs))}, not only {device} (M6: one card)')


def _rng_state(device):
    np_state = np.random.get_state()
    st = {'torch': torch.get_rng_state(), 'python': random.getstate(),
          'numpy': [np_state[0], np_state[1].tolist(), int(np_state[2]), int(np_state[3]), float(np_state[4])]}
    if device.type == 'cuda':
        st['cuda'] = torch.cuda.get_rng_state(device)
    return st


def _set_rng_state(st, device):
    torch.set_rng_state(st['torch'])
    random.setstate(_tuplify(st['python']))
    n = st['numpy']
    np.random.set_state((n[0], np.asarray(n[1], dtype=np.uint32), n[2], n[3], n[4]))
    if device.type == 'cuda':
        if 'cuda' not in st:
            raise RuntimeError('the checkpoint has no card random state but the run is on a card')
        torch.cuda.set_rng_state(st['cuda'], device)


def _tuplify(x):
    return tuple(_tuplify(v) for v in x) if isinstance(x, (list, tuple)) else x


def latest_checkpoint(out_dir) -> Path | None:
    p = Path(out_dir) / CKPT_DIR / LATEST
    if not p.is_file():
        return None
    d = p.parent / p.read_text().strip()
    if not (d / 'state.pt').is_file() or not (d / 'model.pt').is_file():
        raise RuntimeError(f'{p} names {d}, which is not a whole checkpoint')
    return d


def save_checkpoint(out_dir, model, optimizer, scheduler, progress, device, keep: int) -> Path:
    ck = Path(out_dir) / CKPT_DIR
    ck.mkdir(parents=True, exist_ok=True)
    name = f'step-{progress["step"]:09d}'
    tmp = ck / f'.tmp-{name}'
    if tmp.exists():
        shutil.rmtree(tmp)
    tmp.mkdir()
    _save(model.state_dict(), tmp / 'model.pt')
    _save({'optimizer': optimizer.state_dict(), 'scheduler': scheduler.state_dict(), 'rng': _rng_state(device),
           'progress': progress}, tmp / 'state.pt')
    (tmp / 'progress.json').write_text(json.dumps(progress, sort_keys=True, indent=1))
    final = ck / name
    if final.exists():
        shutil.rmtree(final)
    os.replace(tmp, final)
    lt = ck / (LATEST + f'.tmp{os.getpid()}')
    lt.write_text(name)
    os.replace(lt, ck / LATEST)
    for old in sorted(d for d in ck.iterdir() if d.is_dir() and d.name.startswith('step-'))[:-keep]:
        shutil.rmtree(old)
    return final


def load_checkpoint(d: Path, model, optimizer, scheduler, device):
    model.load_state_dict(torch.load(d / 'model.pt', map_location=device, weights_only=True))
    st = torch.load(d / 'state.pt', map_location='cpu', weights_only=True)
    optimizer.load_state_dict(st['optimizer'])
    scheduler.load_state_dict(st['scheduler'])
    _set_rng_state(st['rng'], device)
    return st['progress']


def _to_device(batch: dict, device, non_blocking: bool) -> dict:
    return {k: (v.to(device, non_blocking=non_blocking) if torch.is_tensor(v) else v) for k, v in batch.items()}


def _weight_value(w) -> float:
    if torch.is_tensor(w):
        if w.device.type != 'cpu':
            raise TypeError('the weight must come from the batch on the processor (a card tensor would synchronise)')
        w = w.item()
    return float(w)


def micro_step(model, loss_fn, weight_fn, cpu_batch, device, precision, non_blocking=False):
    """One micro-batch: forward under the step's precision, backward of the loss *sum* (gradients add up in the
    parameters' ``.grad``). Returns the detached loss sum and the micro-batch's weight."""
    w = _weight_value(weight_fn(cpu_batch))
    batch = _to_device(cpu_batch, device, non_blocking=non_blocking)
    with torch.autocast(torch.device(device).type, dtype=torch.bfloat16, enabled=precision == 'bf16'):
        loss_sum = loss_fn(model, batch)
    loss_sum = loss_sum.float()
    loss_sum.backward()
    return loss_sum.detach(), w


def finish_gradients(params, weight: float, step: int):
    """Divide the summed gradients once by the weight of the whole global batch: the gradient of its weighted mean."""
    if not weight > 0:
        raise RuntimeError(f'global batch at step {step} has weight {weight}; its gradient is undefined')
    for p in params:
        if p.grad is not None:
            p.grad.div_(weight)


def train(model, optimizer, loss_fn, weight_fn, dataset, order, cfg: TrainConfig, device, on_step_end=None,
          clock=time.time):
    """Train ``model`` until ``cfg.total_steps`` optimizer steps, resuming from ``cfg.out_dir`` if it holds a checkpoint.

    ``loss_fn(model, batch) -> loss_sum``: the sum of the micro-batch's per-example (weighted) losses, a tensor; the
    batch is on the device. ``weight_fn(cpu_batch) -> weight``: the number that sum is to be divided by, read from the
    batch on the processor before it is moved (a plain mean: the example count; weighted examples: the sum of their
    weights), so no card value is read for it. ``order(epoch)`` gives the epoch's micro-batches as index lists.
    ``on_step_end(step, record)`` is called after each step's heartbeat, checkpoint and status.
    Returns the last status record.
    """
    from transformers import get_constant_schedule_with_warmup

    cfg.check()
    device = check_single_card(model, device)
    model.to(device)
    _params_on_one_device(model, device)
    scheduler = get_constant_schedule_with_warmup(optimizer, cfg.warmup_steps)
    out = Path(cfg.out_dir)
    ck = out / CKPT_DIR
    if ck.is_dir():
        for stale in ck.glob('.tmp-*'):  # a write cut by a kill; LATEST never named it
            shutil.rmtree(stale)
    writer = StatusWriter(out, cfg.job, cfg.status_every_s, clock=clock)
    fingerprint = {k: asdict(cfg)[k] for k in _RESUME_KEYS}

    torch.manual_seed(cfg.seed)
    random.seed(cfg.seed)
    np.random.seed(cfg.seed % (2 ** 32))
    progress = {'step': 0, 'examples_seen': 0, 'position': [0, 0], 'train_s': 0.0, 'config': fingerprint,
                'restarts': 0}
    d = latest_checkpoint(out)
    if d is not None:
        progress = load_checkpoint(d, model, optimizer, scheduler, device)
        if progress['config'] != fingerprint:
            raise RuntimeError(f'checkpoint {d} was written with {progress["config"]}, this run has {fingerprint}')
        progress['restarts'] += 1
    resumed_from = None if d is None else d.name

    if progress['step'] >= cfg.total_steps:
        return writer.status('finished', progress['step'], progress['examples_seen'], checkpoint=resumed_from,
                             note='nothing to do: the checkpoint is at or past total_steps')

    pin = device.type == 'cuda'
    sampler = StreamBatchSampler(order, start=tuple(progress['position']))
    loader_gen = torch.Generator().manual_seed(cfg.seed)  # the loader's seed draw leaves the global stream alone
    loader = make_loader(dataset, sampler, num_workers=cfg.num_workers, pin_memory=pin, generator=loader_gen)
    positions = sampler.positions()
    it = iter(loader)
    params = [p for p in model.parameters() if p.requires_grad]
    win_loss = torch.zeros((), dtype=torch.float32, device=device)
    win_weight, win_examples, win_t0 = 0.0, 0, clock()
    last_ckpt_t = clock()
    t_start, train_s0 = clock(), progress['train_s']
    rec = None
    try:
        writer.status('running', progress['step'], progress['examples_seen'], resumed_from=resumed_from,
                      restarts=progress['restarts'])
        while progress['step'] < cfg.total_steps:
            model.train()
            optimizer.zero_grad(set_to_none=True)
            weight, n_ex = 0.0, 0
            for _ in range(cfg.micro_batches_per_step):
                batch = next(it)
                epoch, j, idx = next(positions)
                if batch['index'].tolist() != idx:
                    raise RuntimeError(f'loader out of step with the stream at epoch {epoch} micro-batch {j}')
                n_ex += len(idx)
                loss_sum, w = micro_step(model, loss_fn, weight_fn, batch, device, cfg.precision, pin)
                win_loss += loss_sum
                weight += w
            finish_gradients(params, weight, progress['step'] + 1)
            optimizer.step()
            scheduler.step()
            progress['step'] += 1
            progress['examples_seen'] += n_ex
            progress['position'] = [epoch, j + 1]
            progress['train_s'] = train_s0 + (clock() - t_start)
            win_weight += weight
            win_examples += n_ex
            step, seen = progress['step'], progress['examples_seen']
            writer.heartbeat(step, seen)
            last = step >= cfg.total_steps
            ck_due = last or clock() - last_ckpt_t >= cfg.checkpoint_every_s or (
                cfg.checkpoint_every_steps is not None and step % cfg.checkpoint_every_steps == 0)
            ckpt_name = None
            if ck_due:
                ckpt_name = save_checkpoint(out, model, optimizer, scheduler, progress, device,
                                            cfg.keep_checkpoints).name
                last_ckpt_t = clock()
            if ck_due or writer.due():
                now = clock()
                mean_loss = win_loss.item() / win_weight  # the one read from the card, at status time only
                state = 'finished' if last else ('checkpointed' if ck_due else 'running')
                rec = writer.status(state, step, seen, loss=mean_loss, lr=scheduler.get_last_lr()[0],
                                    epoch=epoch, examples_per_s=win_examples / max(now - win_t0, 1e-9),
                                    checkpoint=ckpt_name, restarts=progress['restarts'],
                                    train_s=progress['train_s'])
                win_loss.zero_()
                win_weight, win_examples, win_t0 = 0.0, 0, now
            if on_step_end is not None:
                on_step_end(step, progress)
    except BaseException as e:
        writer.status('failed', progress['step'], progress['examples_seen'], error=f'{type(e).__name__}: {e}')
        raise
    finally:
        del it, loader
    return rec
