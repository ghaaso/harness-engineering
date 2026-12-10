"""The hybrid, model B and the card arms: one code with switches (spec M11, M3, M7; plan rows C35 to C43).

Tokens (M11 point 1). The question token: a linear map of the question's vector plus a learned vector per kind of
question. A file token: a linear map of its row of exact columns (gone in the arm without exact columns), plus a linear
map of the vectors of its best span and its skeleton span, plus a learned mark vector per start kind times the file's
start weight (gone in the arm without marks). A commit token: a linear map of its message's vector and of its size and
ages. No token carries an identity, and nothing depends on a token's slot: reordering or padding changes no score.

Score (M11 point 3; D 7.2): the file's offset b plus one linear read-out of its last vector, set to zero at the start,
so an untrained model ranks exactly as the baseline. The read-out is computed in 32 bits or wider.
"""
from __future__ import annotations

import torch
from torch import nn

from .config import LINK_RELATIONS, MERGED, QUESTION_KINDS, RELATIONS, START_KINDS, HybridConfig, ModelError
from .layers import HybridLayer, attention_allowed, wide

KEYS = ("kind", "question_vec", "columns", "span_vec", "skeleton_vec", "start_w", "offset", "file_mask",
        "commit_vec", "commit_feat", "commit_mask", "edge_index", "edge_type", "rel_const", "pair")


class Hybrid(nn.Module):
    def __init__(self, cfg: HybridConfig):
        super().__init__()
        self.cfg = cfg
        d, s, D = cfg.dims, cfg.switches, cfg.width
        self.question_map = nn.Linear(d.enc_dim, D, bias=False)
        self.kind_vec = nn.Embedding(len(QUESTION_KINDS), D)
        self.column_map = nn.Linear(d.n_columns, D, bias=False) if s.exact_columns else None
        self.span_map = nn.Linear(2 * d.enc_dim, D, bias=False)
        self.mark_map = nn.Linear(len(START_KINDS), D, bias=False) if s.marks else None   # column k: start kind k's mark
        self.commit_map = nn.Linear(d.enc_dim + d.commit_dim, D, bias=False)
        n_kinds = len(LINK_RELATIONS) if s.kinds_merged else 0
        self.layers = nn.ModuleList(HybridLayer(cfg, n_kinds) for _ in range(cfg.layers))
        self.readout = nn.Linear(D, 1, bias=False)
        nn.init.zeros_(self.readout.weight)
        rel = cfg.relations
        # the 19 relations -> the relations this model keeps (with the kinds merged, every link relation -> "link")
        self.register_buffer("rel_map", torch.tensor([rel.index(MERGED if (s.kinds_merged and r in LINK_RELATIONS)
                                                                else r) for r in RELATIONS]), persistent=False)
        self.register_buffer("link_kind", torch.tensor([LINK_RELATIONS.index(r) if (s.kinds_merged and r in
                                                        LINK_RELATIONS) else -1 for r in RELATIONS]), persistent=False)

    def tokens(self, batch: dict) -> torch.Tensor:
        """[B, T, D] starting state; padded slots are zero."""
        s = self.cfg.switches
        fm, cm = batch["file_mask"], batch["commit_mask"]
        q = self.question_map(batch["question_vec"]) + self.kind_vec(batch["kind"])
        f = self.span_map(torch.cat([batch["span_vec"], batch["skeleton_vec"]], dim=-1))
        if s.exact_columns:
            f = f + self.column_map(batch["columns"])
        if s.marks:
            f = f + self.mark_map(batch["start_w"])
        c = self.commit_map(torch.cat([batch["commit_vec"], batch["commit_feat"]], dim=-1))
        f = f * fm[..., None].to(f.dtype)
        c = c * cm[..., None].to(c.dtype)
        return torch.cat([q[:, None, :], f, c.to(f.dtype)], dim=1)

    def context(self, batch: dict, dtype) -> dict:
        s = self.cfg.switches
        fm, cm = batch["file_mask"], batch["commit_mask"]
        B, F = fm.shape
        T = 1 + F + cm.shape[1]
        ei, et = batch["edge_index"], batch["edge_type"]
        if ei.numel() and (int(ei.min()) < 0 or int(ei.max()) >= B * T):
            raise ModelError("an edge's end lies outside the batch's tokens")
        const = wide(batch["rel_const"]).to(torch.promote_types(dtype, torch.float32))
        link = torch.tensor([r in LINK_RELATIONS for r in RELATIONS], device=const.device)
        if s.kinds_merged:   # the merged relation's mean in-degree: the sum of its kinds' (every link kept as an edge)
            const = torch.where(link[None, :], const[:, link].sum(dim=1, keepdim=True), const)
        c_e = const[ei[1] // T, et]
        if (c_e <= 0).any() or not torch.isfinite(c_e).all():
            raise ModelError("an edge's relation has no positive constant to divide its sum by")
        ctx = {"edge_index": ei, "edge_rel": self.rel_map[et], "edge_w": 1.0 / c_e, "n_file_slots": F,
               "gated": et == RELATIONS.index("commit_to_file"),
               "allowed": attention_allowed(fm, cm, s.candidate_attention), "pair": batch["pair"]}
        if s.kinds_merged:
            ctx["edge_kind"] = self.link_kind[et]
        return ctx

    def forward(self, batch: dict) -> torch.Tensor:
        """Scores [B, F]: offset + correction for every file slot; padded slots are -inf (never ranked)."""
        missing = [k for k in KEYS if k not in batch]
        if missing:
            raise ModelError(f"the batch lacks {missing}")
        h = self.tokens(batch)
        ctx = self.context(batch, h.dtype)
        for layer in self.layers:
            h = layer(h, ctx)
        F = batch["file_mask"].shape[1]
        with torch.autocast(device_type=h.device.type, enabled=False):
            hf = wide(h[:, 1:1 + F])
            corr = nn.functional.linear(hf, self.readout.weight.to(hf.dtype)).squeeze(-1)
            score = wide(batch["offset"]).to(corr.dtype) + corr
        return score.masked_fill(~batch["file_mask"], float("-inf"))
