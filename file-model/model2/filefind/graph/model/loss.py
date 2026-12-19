"""The hybrid's loss (spec M11 point 4; MH M7; A7.c.1; RK section 7, mb-GMODEL points 1 and 3).

For each right file, a softmax over that file and the wrong files among the list (no sampling): no other right file
and no file that may not be a negative (M13 point 1) sits in its denominator (RK 3.5, accidental hits). A question's
loss is the mean over its right files, as A7.c.1 writes it, L(q) = -(1/|P|) sum_p log(e^s_p / (e^s_p + Z)), so its
share does not grow with its number of right files; it is weighted by its loss weight (M9 point 3: the training weight
over its kind's total). A question with no right file among the list gives no loss and is counted.

For the shared runtime (mb-TRAIN): `loss_sum(model, batch)` is the weighted sum of the questions' losses, and
`BatchWeight(per_micro_batch=...)` the runtime's `weight_fn`: every micro-batch adds the same fixed number to its
step's divisor, whatever questions it holds and whatever they weigh (review B1; NOTES.md, "Repair of 2 Dec"). The
runtime adds a step's loss sums and divides the summed gradient once by the sum of `weight_fn` over the step's
micro-batches, of which it holds a fixed number. Were that divisor the sum of the step's loss weights, a step of one
repository's questions (M11 point 5) would be the plain mean of their gradients, M9's repository factor would divide
out, and a repository's share of training would follow its number of questions. With a fixed number per micro-batch
every step of a run is divided by the same number, so a question's share of the run's summed gradient is its loss
weight over the sum of them all (M9 point 3: every repository's total the same, each kind's loss divided by its total
weight), however the questions fall into steps; a question with no right file adds nothing to the loss sum and nothing
to the divisor.
"""
from __future__ import annotations

import dataclasses
import math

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


@dataclasses.dataclass(frozen=True)
class BatchWeight:
    """The runtime's `weight_fn` for the graph family: `per_micro_batch` for every micro-batch, never read from its
    questions. The value sets the gradient's scale only, not any repository's or question's share; it is the job's,
    required, and must stay the same through a run (handed back: NOTES.md, "Repair of 2 Dec")."""
    per_micro_batch: float

    def __post_init__(self):
        v = self.per_micro_batch
        if isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v) or v <= 0:
            raise ModelError(f"per_micro_batch {v!r} is not a positive finite number")

    def __call__(self, cpu_batch: dict) -> float:
        return float(self.per_micro_batch)


def no_right_count(batch: dict) -> int:
    """Questions of the batch with no right file among their list: no loss, counted (M11 point 4)."""
    return int(((batch["right"] & batch["file_mask"]).sum(dim=1) == 0).sum())
