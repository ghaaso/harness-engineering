"""The readers' loss (plan rows C23, C24, C44; spec M4 choice (b), M13 point 3, M9 point 3; PD 428-430, 439-441).

A yes-or-no cross-entropy on each item read, on the reader's score (the 150 M's classification logit, the 0.6 B's
logit(yes) - logit(no)): one recipe and one code for both families (M4). Each item is weighted by one over its
probability (M13 point 3: a wrong span drawn with probability p stands for 1/p spans of its pool) and by its question's
weight (M9 point 3: within a kind a question weighs its training weight, each kind's loss divided by its total; the
caller passes the ratio, mb-ROWS's `loss_weight`). Per item, with no denominator over the list: one item's loss does
not move when another item's score moves (MH 659, kept by M4).

The terms are summed and divided by the global batch's divisor, which the trainer computes once per optimiser step over
all its micro-batches (so k micro-batches give the gradient of the one global batch). Which divisor the designs mean
is not stated (handed back); the three readings are built and one must be named: "questions" (the number of questions
in the global batch), "question_weight" (the sum of their weights), "item_weight" (the sum of the items' weights).
"""
from __future__ import annotations

import torch
import torch.nn.functional as F
from torch import nn

DIVISORS = ("questions", "question_weight", "item_weight")


class ReaderLossError(ValueError):
    pass


def item_terms(scores: torch.Tensor, labels: torch.Tensor, weights: torch.Tensor) -> torch.Tensor:
    """weight_i x the yes-or-no cross-entropy of item i: w (log(1 + e^-s) if right, log(1 + e^s) if wrong)."""
    if not (scores.shape == labels.shape == weights.shape) or scores.dim() != 1:
        raise ReaderLossError(f"one score, label and weight per item: {scores.shape} {labels.shape} {weights.shape}")
    if torch.any(weights <= 0):
        raise ReaderLossError("an item weight that is not positive")
    return weights.to(scores.dtype) * F.binary_cross_entropy_with_logits(scores, labels.to(scores.dtype),
                                                                         reduction="none")


def divisor_of(rule: str, question_weights, item_weights) -> float:
    """The global batch's divisor by the named rule, from all its micro-batches' question and item weights."""
    if rule not in DIVISORS:
        raise ReaderLossError(f"divisor {rule!r} is not one of {DIVISORS}")
    qw = torch.cat([torch.as_tensor(x, dtype=torch.float64).reshape(-1) for x in question_weights])
    iw = torch.cat([torch.as_tensor(x, dtype=torch.float64).reshape(-1) for x in item_weights])
    d = float(len(qw)) if rule == "questions" else float(qw.sum() if rule == "question_weight" else iw.sum())
    if not d > 0:
        raise ReaderLossError(f"a global batch with divisor {d}")
    return d


class WeightedYesNoLoss(nn.Module):
    """The loss as a loss class over a sentence-transformers CrossEncoder (the library's model; its trainer needs
    `datasets`, which the image lacks, so the transformers Trainer calls this directly). `forward` takes the model's
    features (pre-tokenized), the labels and the weights, and returns the sum of the item terms over `divisor`."""

    def __init__(self, model):
        super().__init__()
        self.model = model

    def scores(self, features: dict) -> torch.Tensor:
        out = self.model(features)["scores"]
        if out.dim() == 2 and out.shape[1] == 1:
            out = out[:, 0]
        if out.dim() != 1:
            raise ReaderLossError(f"the reader gives {tuple(out.shape)} scores per item, not one")
        return out.float()

    def forward(self, features: dict, labels: torch.Tensor, weights: torch.Tensor, divisor: float) -> torch.Tensor:
        return item_terms(self.scores(features), labels, weights).sum() / divisor
