"""The retriever's recipe (spec M6 point 2): global batch, rate, warm-up and temperature from our record where it tuned
this architecture on this loss, the frozen final of unit U2 (`research-tree/build/improve/code/U2/trainlib.py`, result
file `research-tree/build/improve/results/files/U2/swerank.frozen.json`; SweRankEmbed-Small is the CodeRankEmbed
architecture, the 137 M encoder of the pipeline design). Quoted value by value, with what departs from it and why:

| setting | value | source |
|---|---|---|
| global batch | 8 examples | trainlib.py `train(..., bs=8)`; the sweep never changed it (sweep.py stages: lr, epochs, negs, filter, data) |
| learning rate | 1e-5 | swerank.frozen.json `cfg.lr` |
| optimiser | AdamW, weight decay 0.01 on every trained weight, torch's betas and eps | trainlib.py `torch.optim.AdamW(params, lr=lr, weight_decay=0.01)` |
| gradient clipping | norm 1.0 | trainlib.py `clip_grad_norm_(params, 1.0)` |
| warm-up | linear, max(1, int(0.1 x the run's steps)) | trainlib.py `warm = max(1, int(0.1 * nb * epochs))` |
| after the warm-up | constant | M6 point 2 and CP 390-392 (U2 decayed linearly to zero: the one change of schedule, on the specification's word) |
| temperature | 0.05 (scale 20 on cosine similarity) | trainlib.py `SCALE = 20.0` on normalised embeddings |
| precision | BF16 autocast over FP32 weights, all weights trained | trainlib.py for swerank; CP 152-153; M14 |
| query prompt | "Represent this query for searching relevant code: " (spans none) | runbig/card/d2/dense.py `PROMPTS['swerank']`, U2's queries |
| wrong spans | 7 drawn, in-batch right spans, M13's guard and corrections | M13 point 2 (U2: 3 drawn, `negs` frozen at 3, and a same-commit mask) |

Not taken from U2: its gradient checkpointing (the batch is reached by gradient caching, M6 point 2; the library's
cached losses and gradient checkpointing do not go together), its 256-token cut (the rows' fixed lengths are the
caller's, mb-ROWS point 8), its passes (the example order is the caller's).
"""
from __future__ import annotations

import dataclasses


@dataclasses.dataclass(frozen=True)
class Recipe:
    global_batch: int
    lr: float
    weight_decay: float
    max_grad_norm: float
    warmup_fraction: float
    scale: float
    precision: str          # "bf16" (the card) or "fp32"
    query_prompt: str

    def warmup_steps(self, total_steps: int) -> int:
        """U2's rule: max(1, int(fraction x the run's optimiser steps))."""
        if total_steps < 1:
            raise ValueError("a run has at least one step")
        return max(1, int(self.warmup_fraction * total_steps))


RECIPE = Recipe(global_batch=8, lr=1e-5, weight_decay=0.01, max_grad_norm=1.0, warmup_fraction=0.1, scale=20.0,
                precision="bf16", query_prompt="Represent this query for searching relevant code: ")
