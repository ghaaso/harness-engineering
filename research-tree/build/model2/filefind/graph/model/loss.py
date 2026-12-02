"""The hybrid's loss (spec M11 point 4; MH M7; A7.c.1; RK section 7, mb-GMODEL points 1 and 3).

For each right file, a softmax over that file and the wrong files among the list (no sampling): no other right file
and no file that may not be a negative (M13 point 1) sits in its denominator (RK 3.5, accidental hits). A question's
loss is the mean over its right files, as A7.c.1 writes it, L(q) = -(1/|P|) sum_p log(e^s_p / (e^s_p + Z)), so its
share does not grow with its number of right files; it is weighted by its loss weight (M9 point 3: the training weight
over its kind's total). A question with no right file among the list gives no loss and is counted.

For the shared runtime (mb-TRAIN): `loss_sum(model, batch)` is the weighted sum of the questions' losses and
`batch_weight(cpu_batch)` the number that sum is divided by: the sum of the loss weights of every question of the
micro-batch, those with no right file among the list included (they are counted; NOTES.md, "Handed back").
"""
from __future__ import annotations

import torch

from .config import ModelError


def question_losses(scores: torch.Tensor, batch: dict) -> tuple:
    """(loss per question [B], right files per question [B]) from scores [B, F] (padded slots -inf)."""
    fm, right, never = batch["file_mask"], batch["right"], batch["never_negative"]
    if scores.shape != fm.shape:
        raise ModelError(f"scores {tuple(scores.shape)} do not match the file slots {tuple(fm.shape)}")
    right = right & fm
    wrong = fm & ~right & ~never
    ninf = torch.tensor(float("-inf"), dtype=scores.dtype, device=scores.device)
    has_wrong = wrong.any(dim=1)
    # log Z per question; -inf if it has no wrong file (that row is summed over zeros first, so no gradient is NaN)
    safe = torch.where(wrong, scores, torch.where(has_wrong[:, None], ninf, torch.zeros_like(scores)))
    lse_wrong = torch.where(has_wrong, torch.logsumexp(safe, dim=1), ninf)
    s_right = torch.where(right, scores, torch.zeros_like(scores))
    per_file = torch.logaddexp(s_right, lse_wrong[:, None]) - s_right             # -log(e^s_p / (e^s_p + Z))
    per_file = torch.where(right, per_file, torch.zeros_like(per_file))
    n_right = right.sum(dim=1)
    loss = per_file.sum(dim=1) / n_right.clamp(min=1).to(scores.dtype)
    return loss, n_right


def loss_sum(model, batch: dict) -> torch.Tensor:
    loss, _ = question_losses(model(batch), batch)
    return (batch["loss_weight"].to(loss.dtype) * loss).sum()


def batch_weight(cpu_batch: dict) -> float:
    return float(cpu_batch["loss_weight"].sum())


def no_right_count(batch: dict) -> int:
    """Questions of the batch with no right file among their list: no loss, counted (M11 point 4)."""
    return int(((batch["right"] & batch["file_mask"]).sum(dim=1) == 0).sum())
