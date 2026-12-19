"""Heartbeat and status files are written (C53; CP 279-281): the heartbeat after every step, the status at checkpoints,
at the end, on a failure and when due; the same for jobs on the transformers trainer."""
import json
import types

import pytest
import torch

import toy_job
from filefind.train import TrainConfig, heartbeat_age_s, permutation_order, train, trainer_callback
from filefind.train.shards import ShardDataset


def lines(p):
    return [json.loads(x) for x in p.read_text().splitlines()]


class FakeClock:
    def __init__(self):
        self.t = 1000.0

    def __call__(self):
        self.t += 1.0  # one second per read
        return self.t


def run_toy(tmp_path, total, status_every_s, clock=None, loss_fn=toy_job.loss_fn, hb=None):
    shards = tmp_path / 'shards'
    if not shards.exists():
        toy_job.make_shards(shards)
    model, opt, cfg = toy_job.build(str(tmp_path / 'out'), str(shards), total, 0, 'bf16', 2)
    cfg.status_every_s = status_every_s
    kw = {} if clock is None else {'clock': clock}
    return train(model, opt, loss_fn, toy_job.weight_fn, ShardDataset(shards),
                 permutation_order(toy_job.N, toy_job.MICRO, cfg.seed), cfg, 'cpu', on_step_end=hb, **kw)


def test_heartbeat_every_step_and_status_at_checkpoints_and_end(tmp_path):
    beats = []
    out = tmp_path / 'out'
    rec = run_toy(tmp_path, 5, status_every_s=10_000.0, clock=FakeClock(),
                  hb=lambda s, p: beats.append(json.loads((out / 'heartbeat.json').read_text())))
    # 5 steps of 8 examples; a heartbeat after each, naming its own step.
    assert [(b['step'], b['examples_seen']) for b in beats] == [(s, 8 * s) for s in range(1, 6)]
    assert all(b['job'] == 'toy' for b in beats)
    # With a status period far above the run, statuses come only at the start, the checkpoints (2, 4) and the end (5).
    hist = lines(out / 'history.jsonl')
    assert [(h['state'], h['step']) for h in hist] == [('running', 0), ('checkpointed', 2), ('checkpointed', 4),
                                                         ('finished', 5)]
    st = json.loads((out / 'status.json').read_text())
    assert st == hist[-1] == rec
    assert st['examples_seen'] == 40 and st['checkpoint'] == 'step-000000005'
    assert st['loss'] > 0 and st['lr'] == pytest.approx(1e-2)  # warm-up of 3 steps is over: the constant rate
    assert hist[1]['loss'] > 0 and hist[1]['examples_per_s'] > 0


def test_status_every_step_when_due(tmp_path):
    run_toy(tmp_path, 3, status_every_s=0.0)
    hist = lines(tmp_path / 'out' / 'history.jsonl')
    assert [h['step'] for h in hist] == [0, 1, 2, 3]
    assert heartbeat_age_s(tmp_path / 'out') < 120


def test_failure_writes_a_failed_status_and_raises(tmp_path):
    def broken(model, batch):
        raise ValueError('boom')
    with pytest.raises(ValueError, match='boom'):
        run_toy(tmp_path, 3, status_every_s=0.0, loss_fn=broken)
    st = json.loads((tmp_path / 'out' / 'status.json').read_text())
    assert st['state'] == 'failed' and st['error'] == 'ValueError: boom' and st['step'] == 0


def test_missing_heartbeat_raises(tmp_path):
    with pytest.raises(FileNotFoundError):
        heartbeat_age_s(tmp_path)


def test_trainer_callback_writes_heartbeat_and_status(tmp_path):
    cb = trainer_callback(tmp_path, 'reader', global_batch=32, status_every_s=0.0)
    state = types.SimpleNamespace(global_step=3, log_history=[{'loss': 0.5}])
    cb.on_step_end(None, state, None)
    hb = json.loads((tmp_path / 'heartbeat.json').read_text())
    assert (hb['job'], hb['step'], hb['examples_seen']) == ('reader', 3, 96)
    cb.on_save(None, state, None)
    cb.on_train_end(None, state, None)
    hist = lines(tmp_path / 'history.jsonl')
    assert [(h['state'], h['examples_seen']) for h in hist] == [('running', 96), ('checkpointed', 96),
                                                                 ('finished', 96)]
    assert hist[0]['loss'] == 0.5 and hist[1]['checkpoint'] == 'checkpoint-3'
