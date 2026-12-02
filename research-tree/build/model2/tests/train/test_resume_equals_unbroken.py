"""A killed and resumed toy run equals the unbroken run: the same examples seen, the same losses step by step, the same
final weights (C53; CP 162-163, 279-281). The kill is a real SIGKILL of a separate process, once between checkpoints and
once in the middle of writing one.

Worked by hand (toy_job.py): 40 examples, micro-batch 4, 2 micro-batches a step, so 8 examples a step and 5 steps an
epoch. 12 steps = 96 examples = 2.4 epochs (two epoch boundaries crossed). Checkpoints every 3 steps: 3, 6, 9, 12.
Killed after step 8: the last checkpoint is step 6 (48 examples, position epoch 1 micro-batch 2: step 6 read the 11th
and 12th micro-batches of the stream, the first two of epoch 1); steps 7 and 8 are lost and run again.
Killed while writing step 9's checkpoint: LATEST still names step 6.
"""
import json
import os
import signal
import subprocess
import sys
from pathlib import Path

import torch

import toy_job
from filefind.train.runtime import latest_checkpoint

HERE = Path(__file__).parent
TOTAL = 12


def run(out, shards, *extra):
    return subprocess.run([sys.executable, str(HERE / 'toy_job.py'), str(out), str(shards), str(TOTAL), *extra],
                          capture_output=True, text=True, timeout=200)


def per_step(out):
    """The last status record of each step (a step run twice after a kill keeps its second record)."""
    recs = {}
    for line in (Path(out) / 'history.jsonl').read_text().splitlines():
        r = json.loads(line)
        if 'loss' in r:
            recs[r['step']] = r
    return recs


def final_status(out):
    return json.loads((Path(out) / 'status.json').read_text())


def assert_same_run(a, b):
    ra, rb = per_step(a), per_step(b)
    assert sorted(ra) == sorted(rb) == list(range(1, TOTAL + 1))
    for s in ra:
        assert ra[s]['examples_seen'] == rb[s]['examples_seen'] == 8 * s
        assert abs(ra[s]['loss'] - rb[s]['loss']) <= 1e-6 * max(1.0, abs(ra[s]['loss'])), (s, ra[s], rb[s])
        assert ra[s]['lr'] == rb[s]['lr']
    wa = torch.load(Path(a) / 'final.pt', weights_only=True)
    wb = torch.load(Path(b) / 'final.pt', weights_only=True)
    for k in wa:
        assert torch.allclose(wa[k], wb[k], rtol=1e-6, atol=1e-7), k
    sa, sb = final_status(a), final_status(b)
    assert sa['state'] == sb['state'] == 'finished'
    assert sa['examples_seen'] == sb['examples_seen'] == 96


def test_killed_between_checkpoints_resumes_to_the_unbroken_run(tmp_path):
    shards = tmp_path / 'shards'
    toy_job.make_shards(shards)
    whole, cut = tmp_path / 'whole', tmp_path / 'cut'
    r = run(whole, shards)
    assert r.returncode == 0, r.stderr

    r = run(cut, shards, '--die-after-step', '8')
    assert r.returncode == -signal.SIGKILL, (r.returncode, r.stderr)
    d = latest_checkpoint(cut)
    prog = json.loads((d / 'progress.json').read_text())
    assert (d.name, prog['step'], prog['examples_seen'], prog['position']) == ('step-000000006', 6, 48, [1, 2])
    assert json.loads((cut / 'heartbeat.json').read_text())['step'] == 8  # it ran past the checkpoint before dying

    r = run(cut, shards)
    assert r.returncode == 0, r.stderr
    assert final_status(cut)['restarts'] == 1
    assert_same_run(whole, cut)


def test_killed_while_writing_a_checkpoint_resumes_from_the_previous_one(tmp_path):
    shards = tmp_path / 'shards'
    toy_job.make_shards(shards)
    whole, cut = tmp_path / 'whole', tmp_path / 'cut'
    assert run(whole, shards).returncode == 0

    r = run(cut, shards, '--die-in-save-at-step', '9')
    assert r.returncode == -signal.SIGKILL, (r.returncode, r.stderr)
    ck = cut / 'checkpoints'
    assert (ck / '.tmp-step-000000009' / 'model.pt').is_file()
    assert not (ck / '.tmp-step-000000009' / 'state.pt').exists()
    assert latest_checkpoint(cut).name == 'step-000000006'

    r = run(cut, shards)
    assert r.returncode == 0, r.stderr
    assert not any(p.name.startswith('.tmp-') for p in ck.iterdir())
    assert_same_run(whole, cut)


def test_a_resume_with_another_global_batch_is_refused(tmp_path):
    """A changed number of micro-batches per step is another run (G 5.3), not a continuation."""
    shards = tmp_path / 'shards'
    toy_job.make_shards(shards)
    cut = tmp_path / 'cut'
    assert run(cut, shards, '--die-after-step', '4').returncode == -signal.SIGKILL
    old = toy_job.K
    try:
        toy_job.K = 4
        model, opt, cfg = toy_job.build(str(cut), str(shards), TOTAL, 0, 'bf16', 3)
    finally:
        toy_job.K = old
    from filefind.train import permutation_order, train
    from filefind.train.shards import ShardDataset
    try:
        train(model, opt, toy_job.loss_fn, toy_job.weight_fn, ShardDataset(shards),
              permutation_order(toy_job.N, toy_job.MICRO, cfg.seed), cfg, 'cpu')
    except RuntimeError as e:
        assert 'was written with' in str(e)
    else:
        raise AssertionError('a resume with another global batch ran')
