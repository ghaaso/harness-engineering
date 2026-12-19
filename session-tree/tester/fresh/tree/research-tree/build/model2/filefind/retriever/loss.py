"""The retriever's loss (plan row C21; spec M13 points 1 and 2, M14; learning RK 3.4, 3.5, N 13.6).

InfoNCE over one global batch reached by gradient caching (sentence-transformers' `CachedLossMixin`, the library's own
GradCache), the publisher's scale and cosine similarity (recipe.py), with M13's departures written into the batch:

- the candidates of example i are its own right span (the target, its score as it is), the right spans of the batch's
  other examples (each lowered by the log of its expected count in a batch: M13 point 2), and its own drawn wrong spans
  (each lowered by the log of its inclusion probability);
- a candidate that is never a negative for i's question (M13 point 1: a span of one of its guarded files, among them
  another right span of the same question) is out of i's denominator: its logit is minus infinity, so it adds nothing
  to the softmax and takes no gradient from row i (RK 3.5, accidental hits; N 13.6).

The batch carries all of this in one matrix, built by `data.RetrieverCollator` and handed through the trainer's label
column: `corrections[i, c]` is subtracted from row i's score of candidate c, and `+inf` marks a candidate that is not
one of row i's. Candidate columns: the b right spans of the batch in batch order, then every example's drawn spans in
batch order.
"""
from __future__ import annotations

import math

import torch
from torch import Tensor, nn

from sentence_transformers.base.losses.gradcache import CachedLossMixin

EXCLUDED = math.inf   # a correction of +inf: the candidate is not one of this row's


def _excluded(corrections: Tensor) -> Tensor:
    return torch.isposinf(corrections)


def corrected_logits(queries: Tensor, docs: Tensor, corrections: Tensor, scale: float) -> Tensor:
    """(b, n) logits: scale x cosine(query i, candidate c) minus corrections[i, c]; -inf where the correction is +inf.

    `queries` (b, d), `docs` (n, d) with n >= b (the first b are the batch's right spans), `corrections` (b, n). Computed
    in float32 whatever the embeddings' precision. Raises if a row's own right span is excluded or corrected (its target
    is the score as it is), or if any correction is NaN or -inf."""
    b, n = corrections.shape
    if queries.shape[0] != b or docs.shape[0] != n or n < b:
        raise ValueError(f"shapes do not agree: queries {tuple(queries.shape)}, docs {tuple(docs.shape)}, "
                         f"corrections {tuple(corrections.shape)}")
    corrections = corrections.to(device=queries.device, dtype=torch.float32)
    if torch.isnan(corrections).any() or torch.isneginf(corrections).any():
        raise ValueError("a correction is NaN or -inf")
    diag = torch.diagonal(corrections[:, :b])
    if not torch.equal(diag, torch.zeros_like(diag)):
        raise ValueError("a row's own right span must be in its softmax with its score as it is (correction 0)")
    q = nn.functional.normalize(queries.float(), dim=-1)
    d = nn.functional.normalize(docs.float(), dim=-1)
    scores = scale * (q @ d.T)
    out = _excluded(corrections)
    return (scores - corrections.masked_fill(out, 0.0)).masked_fill(out, -math.inf)


def example_losses(queries: Tensor, docs: Tensor, corrections: Tensor, scale: float) -> Tensor:
    """(b,) cross-entropy of each row with its own right span (column i) as the target."""
    logits = corrected_logits(queries, docs, corrections, scale)
    target = torch.arange(logits.shape[0], device=logits.device)
    return nn.functional.cross_entropy(logits, target, reduction="none")


class CorrectedCachedInfoNCE(CachedLossMixin, nn.Module):
    """A loss class of sentence-transformers (M14): the library's gradient caching, M13's masks and corrections.

    Inputs as the trainer hands them: two features, the questions and the candidates (`data.RetrieverCollator`), and
    the label column holding the (b, n) corrections. The loss is the mean of the rows' cross-entropies, as the
    library's MultipleNegativesRankingLoss; the gradient of the whole global batch is exact (GradCache)."""

    def __init__(self, model, *, scale: float, mini_batch_size: int) -> None:
        nn.Module.__init__(self)
        if not scale > 0:
            raise ValueError("scale must be positive")
        if mini_batch_size < 1:
            raise ValueError("mini_batch_size must be at least 1")
        self.model = model
        self.scale = float(scale)
        self.mini_batch_size = int(mini_batch_size)

    def calculate_loss(self, reps, labels=None, *, with_backward: bool = False) -> Tensor:
        if labels is None:
            raise ValueError("the corrections matrix is missing: the batch must come from data.RetrieverCollator")
        if len(reps) != 2:
            raise ValueError(f"expected two inputs (questions, candidates), got {len(reps)}")
        queries = torch.cat(reps[0])
        docs = torch.cat(reps[1])
        loss = example_losses(queries, docs, labels, self.scale).mean()
        if with_backward:
            loss.backward()
            loss = loss.detach()
        return loss

    def forward(self, sentence_features, labels) -> Tensor:
        return self.forward_cached(list(sentence_features), labels)

    def get_config_dict(self) -> dict:
        return {"scale": self.scale, "mini_batch_size": self.mini_batch_size, "similarity_fct": "cos_sim",
                "corrections": "M13 point 2 (log expected count in a batch, log inclusion probability)",
                "excluded": "M13 point 1 (never-negatives, +inf)"}

    @property
    def temperature(self) -> float:
        return 1.0 / self.scale
