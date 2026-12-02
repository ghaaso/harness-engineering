"""The retriever job as the smoke test runs it: unbroken, killed and resumed, and compared (plan row C56).

`run_retriever` is mb-RETR's `build_trainer` plus one callback that stops the run (an exception in a processor test, a
real SIGKILL on the card) at the end of a given optimizer step, before that step's save, and a resume from the last
checkpoint the trainer wrote. Nothing of the training is written here: the job, its loss, its recipe, its data order and
its status files are mb-RETR's and mb-TRAIN's. The model comes from the caller's factory (a tiny random BERT in the
processor test, the local SweRankEmbed-Small on the card), built identically for each run.
"""
from __future__ import annotations

import os
import signal
from pathlib import Path

import torch
from transformers import TrainerCallback

from filefind.retriever.train import build_trainer, train_losses


class Died(BaseException):
    """The run was cut at a step end (a processor test's stand-in for a kill; not an Exception, so nothing catches it)."""


class DieAt(TrainerCallback):
    def __init__(self, step: int, mode: str):
        if mode not in ("raise", "kill"):
            raise ValueError(f"mode {mode!r} is not raise or kill")
        self.step, self.mode = step, mode

    def on_step_end(self, args, state, control, **kw):
        if state.global_step == self.step:
            if self.mode == "kill":
                os.kill(os.getpid(), signal.SIGKILL)
            raise Died(f"cut at the end of step {self.step}")
        return control


class StepLog(TrainerCallback):
    """The optimizer steps this process ran, in order (a resumed run must run only the steps after its checkpoint)."""

    def __init__(self):
        self.steps = []

    def on_step_end(self, args, state, control, **kw):
        self.steps.append(state.global_step)
        return control


def last_checkpoint(out_dir):
    cks = sorted((p for p in Path(out_dir).glob("checkpoint-*") if p.is_dir()), key=lambda p: int(p.name.split("-")[1]))
    return str(cks[-1]) if cks else None


def run_retriever(make_model, data, order, recipe, out_dir, *, pad_id, mini_batch_size, checkpoint_steps, use_cpu, seed,
                  die_at=None, die_mode="raise", resume=False, logging_steps=1, num_workers=0, keep_checkpoints=2):
    """-> (trainer, [(step, loss)]). `resume`: continue from the last checkpoint of `out_dir` (none: raises). The model
    is `make_model()` each time, so a run and its resumed twin start from the same weights."""
    model = make_model()
    trainer = build_trainer(model, data, order, recipe, out_dir=out_dir, pad_id=pad_id, mini_batch_size=mini_batch_size,
                            checkpoint_steps=checkpoint_steps, keep_checkpoints=keep_checkpoints, logging_steps=logging_steps,
                            status_dir=Path(out_dir) / "status", status_every_s=0.0, seed=seed,
                            num_workers=num_workers, use_cpu=use_cpu)
    trainer.step_log = StepLog()
    trainer.add_callback(trainer.step_log)
    if die_at is not None:
        trainer.add_callback(DieAt(die_at, die_mode))
    ck = None
    if resume:
        ck = last_checkpoint(out_dir)
        if ck is None:
            raise FileNotFoundError(f"{out_dir}: no checkpoint to resume from")
    trainer.train(resume_from_checkpoint=ck)
    return trainer, train_losses(trainer)


def state_vector(model) -> torch.Tensor:
    return torch.cat([p.detach().float().cpu().reshape(-1) for _, p in sorted(model.named_parameters())])


def weights_close(a, b, rtol: float, atol: float = 1e-7) -> tuple:
    """(equal within rtol, the largest relative difference) of two models' weights."""
    va, vb = state_vector(a), state_vector(b)
    if va.shape != vb.shape:
        return False, float("inf")
    diff = (va - vb).abs()
    rel = float((diff / (vb.abs() + atol)).max())
    return bool(torch.allclose(va, vb, rtol=rtol, atol=atol)), rel
