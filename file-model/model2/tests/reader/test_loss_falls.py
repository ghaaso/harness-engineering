"""The loss falls on fixture-size data, through the one reader recipe and code with its two list sources (the row's
checks; spec M4: one recipe and one code for both families' readers; M5 point 3: one example order for both readers).

The whole training path the pod runs, for each list source (the pipeline's frozen list with the anchor form; the graph
family's 16 files with the start form) and each reader (the 150 M's classification logit; the 0.6 B's
logit(yes) - logit(no) through the library's LogitScore): mb-ROWS's rows of the stand-in, the shards pre-tokenized in
the reader's template, the example order (mb-ROWS's two passes, drawn with the training weights) with the questions'
loss weights, the collator's item weights, the global batch reached by accumulation with its divisor computed per step,
the loss class, the transformers Trainer with the recipe, mb-TRAIN's status files.

The break it catches: a path that runs without learning (the scores detached, an optimiser over no weight, labels or
weights not reaching the loss, a step that sees one micro-batch of its global batch), and a list source or reader the
one code cannot take.

The readers are random 2-layer models of width 32 (toys.py), so the recipe here is a toy's: no publisher's recipe is on
file (recipe.py; handed back). Rate 1e-3 (M6 point 4's middle rate, the optimiser's documented start), warm-up 2 steps
then constant, AdamW with decay 0.01, clipping 1.0, FP32 on the processor; global batch 4 questions as 2 micro-batches
of 2. The divisor reading used here is "question_weight" (one of the three; handed back).
"""
import json

import numpy as np
import torch

from filefind.reader.recipe import ReaderRecipe
from filefind.reader.shards import ReaderCollator
from filefind.reader.train import build_trainer, train_losses

PASSES = 40
TOY = ReaderRecipe(global_batch=4, lr=1e-3, warmup_steps=2, weight_decay=0.01, max_grad_norm=1.0, optim="adamw_torch",
                   precision="fp32", source="a toy's (tests/reader/test_loss_falls.py docstring); no recipe on file")


def _scores_by_label(model, col, questions):
    model.eval()
    right, wrong = [], []
    with torch.no_grad():
        for q in questions:
            b = col([q])
            s = model({k: v for k, v in b.items() if k in ("input_ids", "attention_mask", "logits_to_keep")})
            s = s["scores"].view(-1).numpy()
            lab = b["labels"].numpy()
            right += list(s[lab == 1])
            wrong += list(s[lab == 0])
    return float(np.mean(right)), float(np.mean(wrong))


def test_one_recipe_two_list_sources_both_readers_the_loss_falls(pipeline, graph, shards, reader, tmp_path):
    ran = []
    for name, ps in (("pipeline", pipeline), ("graph", graph)):
        order = (tuple(ps.orders.first) + tuple(ps.orders.second)) * PASSES
        for template in ("150m", "0.6b"):
            sh = shards[(name, template)]
            col = ReaderCollator(sh, ps.loss_weight)
            model = reader(template, seed=1)
            r0 = _scores_by_label(model, col, sh.question_ids)
            out = tmp_path / f"{name}-{template}"
            trainer = build_trainer(model, col, order, TOY, questions_per_micro=2, divisor="question_weight",
                                    out_dir=out / "run", checkpoint_steps=10_000, keep_checkpoints=2, logging_steps=1,
                                    status_dir=out / "status", status_every_s=0.0, seed=0, num_workers=0,
                                    use_cpu=True, name=f"reader-{name}-{template}")
            trainer.train()
            losses = [v for _, v in train_losses(trainer)]
            steps = -(-len(order) // TOY.global_batch)
            first, last = float(np.mean(losses[:5])), float(np.mean(losses[-5:]))
            r1 = _scores_by_label(model, col, sh.question_ids)
            print(name, template, "items", len(sh.span_ids), "steps", steps, "loss first5", round(first, 3),
                  "last5", round(last, 3), "right-wrong score gap before", round(r0[0] - r0[1], 3),
                  "after", round(r1[0] - r1[1], 3))
            assert len(losses) == steps and all(np.isfinite(losses))
            assert last < 0.5 * first, (name, template, first, last)
            assert r1[0] - r1[1] > 0.5 + (r0[0] - r0[1]), (name, template, r0, r1)
            status = json.loads((out / "status" / "status.json").read_text())
            assert status["state"] == "finished" and status["step"] == steps
            ran.append((name, template))
    assert len(ran) == 4
