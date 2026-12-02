"""ON THE CARD ONLY: not a landing test, not run by mb-TRAIN (its brief: nothing runs on the card). Handed back for the
smoke unit (mb-SMOKE), through the card gate, with the runner's --gpu. Same flow as test_resume_equals_unbroken.py on
device cuda: pinned memory, non-blocking copies, the card's random state in the checkpoint, BF16 on the card.
The card's kernels may sum in another order between processes, so losses and weights are compared at 1e-4 relative."""
import json
import signal
import subprocess
import sys
from pathlib import Path

import pytest
import torch

import toy_job

HERE = Path(__file__).parent
pytestmark = pytest.mark.skipif(not torch.cuda.is_available(), reason='needs the card')


def run(out, shards, *extra):
    return subprocess.run([sys.executable, str(HERE / 'toy_job.py'), str(out), str(shards), '12', '--device', 'cuda',
                           *extra], capture_output=True, text=True, timeout=300)


def test_card_killed_and_resumed_equals_unbroken(tmp_path):
    shards = tmp_path / 'shards'
    toy_job.make_shards(shards)
    whole, cut = tmp_path / 'whole', tmp_path / 'cut'
    assert run(whole, shards).returncode == 0
    assert run(cut, shards, '--die-after-step', '8').returncode == -signal.SIGKILL
    assert run(cut, shards).returncode == 0
    sa = json.loads((whole / 'status.json').read_text())
    sb = json.loads((cut / 'status.json').read_text())
    assert sa['examples_seen'] == sb['examples_seen'] == 96
    assert sb['loss'] == pytest.approx(sa['loss'], rel=1e-4)
    wa = torch.load(whole / 'final.pt', weights_only=True)
    wb = torch.load(cut / 'final.pt', weights_only=True)
    for k in wa:
        assert torch.allclose(wa[k], wb[k], rtol=1e-4, atol=1e-6), k
