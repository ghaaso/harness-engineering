"""The readers' recipe (spec M6 point 2): "from the publisher's stated fine-tuning recipe for that model, which the
unit's builder reads on the model's card or paper and quotes in its report (the two readers)".

Neither card states one, as recorded from the raw cards (docs/program/hypotheses/one-model/facts/reader-cards.md):
Alibaba-NLP/gte-reranker-modernbert-base, "fine-tuning: not shown. 'Training Details' says it follows the earlier GTE
training scheme with ModernBERT as base and points to the mGTE paper; no fine-tuning recipe"; Qwen/Qwen3-Reranker-0.6B,
"fine-tuning: not stated on the card (card links blog/GitHub; no training code on it)". The papers are not on this PC
and fetching them is outside this unit (OVERRIDES point 3). So nothing is quoted and every value is a required field
with no default (handed back). What the specification fixes is built in the trainer: the rate constant after a linear
warm-up (M6 point 2, CP 390-392), the batch reached by accumulation (M6 point 2), 16-bit arithmetic (CP 152-153).
"""
from __future__ import annotations

import dataclasses

PRECISIONS = ("bf16", "fp32")


@dataclasses.dataclass(frozen=True)
class ReaderRecipe:
    global_batch: int        # questions per optimiser step (whether the recipe's batch counts questions or items: open)
    lr: float
    warmup_steps: int
    weight_decay: float
    max_grad_norm: float
    optim: str               # a transformers optimiser name (TrainingArguments.optim)
    precision: str           # "bf16" on the card (CP 152-153); "fp32" for the processor's toy runs
    source: str              # where each value was read, quoted in the report

    def __post_init__(self):
        if self.precision not in PRECISIONS:
            raise ValueError(f"precision {self.precision!r} is not one of {PRECISIONS}")
        if self.global_batch < 1 or self.lr <= 0 or self.warmup_steps < 0 or self.max_grad_norm <= 0:
            raise ValueError(f"a recipe value out of range: {self}")
        if not self.source:
            raise ValueError("a recipe without its source")
