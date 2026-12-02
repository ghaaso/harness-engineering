"""The loss falls on fixture-size data (the row's check), through the whole training path the pod runs: mb-ROWS's
rows of the stand-in, `RetrieverData`, the order's batch sampler, the collator's masks and corrections, the cached
loss, sentence-transformers' trainer with the recipe's optimiser and schedule, mb-TRAIN's status files; then the
re-encoding step (C22) with the trained weights.

The break it catches: a path that runs without learning (a loss detached from the encoder, gradients cached but not
replayed, an optimiser over no weight, corrections or masks that make the target unreachable), and a re-encoding that
does not use the trained weights.

The encoder is a random 2-layer BERT of width 32 (conftest), so the recipe's rate, which belongs to the pretrained
137 M encoder, is replaced for this toy by 1e-3 (M6 point 4's middle rate, the optimiser's documented start); every
other setting is the recipe's (batch 8, warm-up 10 %, constant after, scale 20, AdamW with decay 0.01, clipping 1.0),
in FP32 on the processor.
"""
import dataclasses
import json

import numpy as np

from filefind.retriever.recipe import RECIPE
from filefind.retriever.reencode import reencode_store
from filefind.retriever.train import build_trainer, train_losses
from filefind.stores.vectors import VectorStore

from .conftest import PAD, tiny_model

PASSES = 12


def test_loss_falls_and_the_tuned_weights_reencode(passed, data, tmp_path):
    n = len(data)
    rng = np.random.default_rng(5)
    order = [int(i) for _ in range(PASSES) for i in rng.permutation(n)]
    model = tiny_model(tmp_path / "enc", passed.tok.words[1:], seed=0)
    qid = sorted(passed.preps)[0]
    store = passed.preps[qid].store
    before = reencode_store(store, model, out_dir=tmp_path / "v0", name="spans_untuned", batch_size=16)

    recipe = dataclasses.replace(RECIPE, lr=1e-3, precision="fp32")
    trainer = build_trainer(model, data, order, recipe, out_dir=tmp_path / "out", pad_id=PAD, mini_batch_size=4,
                            checkpoint_steps=10_000, keep_checkpoints=2, logging_steps=1,
                            status_dir=tmp_path / "status", status_every_s=0.0, seed=0, num_workers=0, use_cpu=True)
    trainer.train()
    losses = [v for _, v in train_losses(trainer)]
    steps = -(-len(order) // RECIPE.global_batch)
    print("examples", n, "steps", steps, "losses", [round(v, 3) for v in losses])
    assert len(losses) == steps
    first, last = float(np.mean(losses[:5])), float(np.mean(losses[-5:]))
    assert last < 0.5 * first, (first, last)
    assert all(np.isfinite(losses))
    status = json.loads((tmp_path / "status" / "status.json").read_text())
    assert status["state"] == "finished" and status["step"] == steps

    after = reencode_store(store, model, out_dir=tmp_path / "v1", name="spans_tuned", batch_size=16)
    back = VectorStore.load(tmp_path / "v1", "spans_tuned")
    assert back.ids == sorted(passed.preps[qid].span_file) == before.ids
    norms = np.linalg.norm(back.matrix.astype(np.float32), axis=1)
    assert np.allclose(norms, 1.0, atol=2e-3)
    assert not np.allclose(after.matrix.astype(np.float32), before.matrix.astype(np.float32), atol=1e-2)
