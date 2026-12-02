"""One layer of the hybrid (spec M11 point 2; plan rows C36, C37, C41): the typed, gated sum, then attention with a
bias read from the pair's exact relation. Residual connections go round both parts; layer normalisation stands before
the attention part only.

- Typed sum (N 9.5, N 13.2, N 13.3; M14): a token adds, relation by relation, its neighbours' vectors through that
  relation's matrix, a mix of 8 shared matrices; each relation's sum is divided by that relation's constant (its mean
  in-degree in the repository at the moment), never by a token's own degree; then sign(x) log(1 + |x|) and a small
  network. It is PyTorch Geometric's message-passing class with the sum set explicitly. The sum runs in 32 bits (or
  wider) also under 16-bit autocast: a count kept in bfloat16 is not exact above 256.
- Gate (MH 546-548): on a commit-to-file link the message is multiplied by 2 sigmoid(b + q' W v), q the question
  token, v the commit token, W = U V' of rank 8. It starts at rest (V = 0, b = 0): the gate is 1 and the sum is exact.
- Attention (N 12.6, N 12.7): heads of width 64; a pair's score is its content term plus a bias, each head's weight on
  a small network of the pair's exact relation; only the pairs `allowed` permits (no padding as a key; model B: no
  pair of two different candidate files, M3).
"""
from __future__ import annotations

import math

import torch
import torch.nn.functional as Fn
from torch import nn
from torch_geometric.nn import MessagePassing
from torch_geometric.nn.inits import glorot

from .config import GATE_RANK, HEAD_WIDTH, N_BASES, HybridConfig

_ACT = {"gelu": nn.GELU, "relu": nn.ReLU}


def signlog(x: torch.Tensor) -> torch.Tensor:
    """sign(x) log(1 + |x|)."""
    return torch.sign(x) * torch.log1p(torch.abs(x))


def wide(x: torch.Tensor) -> torch.Tensor:
    """At least 32 bits (16-bit values are widened; 64-bit tests stay 64-bit)."""
    return x.float() if x.dtype in (torch.float16, torch.bfloat16) else x


def small_net(n_in: int, hidden: int, n_out: int, activation: str) -> nn.Sequential:
    return nn.Sequential(nn.Linear(n_in, hidden), _ACT[activation](), nn.Linear(hidden, n_out))


def attention_allowed(file_mask: torch.Tensor, commit_mask: torch.Tensor, candidate_attention: bool) -> torch.Tensor:
    """[B, T, T] bool, query by key. A key is allowed if it is a real token; with `candidate_attention` off (model B),
    a file token does not attend to another file token (it still attends to itself, the question and the commits)."""
    B, F = file_mask.shape
    real = torch.cat([torch.ones(B, 1, dtype=torch.bool, device=file_mask.device), file_mask, commit_mask], dim=1)
    allowed = real[:, None, :].expand(B, real.shape[1], real.shape[1]).clone()
    if not candidate_attention:
        T = real.shape[1]
        is_file = torch.zeros(T, dtype=torch.bool, device=file_mask.device)
        is_file[1:1 + F] = True
        other = ~torch.eye(T, dtype=torch.bool, device=file_mask.device)
        allowed &= ~(is_file[:, None] & is_file[None, :] & other)[None]
    return allowed


class TypedSum(MessagePassing):
    """sum over relations r of W_r (sum over edges (j -> i, r) of w_e x_j), W_r = sum_b mix[r, b] bases[b].

    `w_e` is the edge's multiplier: one over its relation's constant, times the gate on gated edges. With the link kinds
    merged, a link edge also carries its kind as a one-hot feature, summed the same way and mapped by `kind_map`."""

    def __init__(self, width: int, n_relations: int, n_kinds: int = 0):
        super().__init__(aggr="sum")   # M14: the sum set explicitly (the relational layer's default is a mean)
        self.n_relations = n_relations
        self.bases = nn.Parameter(torch.empty(N_BASES, width, width))
        self.mix = nn.Parameter(torch.empty(n_relations, N_BASES))
        self.kind_map = nn.Linear(n_kinds, width, bias=False) if n_kinds else None
        glorot(self.bases)
        glorot(self.mix)

    def forward(self, x, edge_index, edge_rel, edge_w, edge_kind=None):
        with torch.autocast(device_type=x.device.type, enabled=False):
            x = wide(x)
            N, R = x.shape[0], self.n_relations
            slot = edge_rel * N + edge_index[1]            # one receiving slot per (relation, token)
            agg = self.propagate(torch.stack([edge_index[0], slot]), x=x, w=edge_w.to(x.dtype), size=(N, R * N))
            agg = agg.view(R, N, -1)
            mixed = torch.einsum("rb,rnd->bnd", self.mix.to(x.dtype), agg)
            out = torch.einsum("bnd,bde->ne", mixed, self.bases.to(x.dtype))
            if self.kind_map is not None:
                if edge_kind is None:
                    raise ValueError("kinds merged: every edge needs its kind (-1 for an edge that is not a link)")
                link = edge_kind >= 0
                hot = Fn.one_hot(edge_kind[link], self.kind_map.in_features).to(x.dtype) * edge_w[link, None].to(x.dtype)
                kinds = torch.zeros(N, self.kind_map.in_features, dtype=x.dtype, device=x.device)
                kinds.index_add_(0, edge_index[1][link], hot)
                out = out + Fn.linear(kinds, self.kind_map.weight.to(x.dtype))
        return out

    def message(self, x_j, w):
        return w.unsqueeze(-1) * x_j


class Gate(nn.Module):
    """2 sigmoid(b + q' U V' v) per commit token (one value per event, read with the question)."""

    def __init__(self, width: int):
        super().__init__()
        self.u = nn.Linear(width, GATE_RANK, bias=False)
        self.v = nn.Linear(width, GATE_RANK, bias=False)
        self.b = nn.Parameter(torch.zeros(()))
        nn.init.zeros_(self.v.weight)   # W = U V' = 0 at the start: the gate rests at 1

    def forward(self, q: torch.Tensor, c: torch.Tensor) -> torch.Tensor:
        """q [B, D], c [B, C, D] -> [B, C]."""
        return 2.0 * torch.sigmoid(self.b + (self.u(q).unsqueeze(1) * self.v(c)).sum(-1))


class PairSoftmax(nn.Module):
    """Softmax over the allowed keys of each query; a pair that is not allowed gets weight exactly 0."""

    def forward(self, logits: torch.Tensor, allowed: torch.Tensor) -> torch.Tensor:
        return logits.masked_fill(~allowed[:, None], float("-inf")).softmax(dim=-1)


class PairAttention(nn.Module):
    def __init__(self, width: int, heads: int, pair_dim: int, bias_hidden: int, activation: str, use_bias: bool):
        super().__init__()
        self.heads = heads
        self.qkv = nn.Linear(width, 3 * width)
        self.out = nn.Linear(width, width)
        self.bias_net = small_net(pair_dim, bias_hidden, heads, activation) if use_bias else None
        self.softmax = PairSoftmax()

    def forward(self, x: torch.Tensor, allowed: torch.Tensor, pair: torch.Tensor) -> torch.Tensor:
        B, T, D = x.shape
        q, k, v = self.qkv(x).view(B, T, 3, self.heads, HEAD_WIDTH).permute(2, 0, 3, 1, 4)
        logits = q @ k.transpose(-1, -2) / math.sqrt(HEAD_WIDTH)          # the content term, [B, H, T, T]
        if self.bias_net is not None:
            logits = logits + self.bias_net(pair).permute(0, 3, 1, 2)     # the head's weight on the pair's network
        w = self.softmax(logits, allowed)
        return self.out((w.to(v.dtype) @ v).transpose(1, 2).reshape(B, T, D))


class HybridLayer(nn.Module):
    def __init__(self, cfg: HybridConfig, n_kinds: int):
        super().__init__()
        d, s, D = cfg.dims, cfg.switches, cfg.width
        self.typed_sum = TypedSum(D, len(cfg.relations), n_kinds)
        self.gate = Gate(D) if s.gate else None
        self.after_sum = small_net(D, d.sum_hidden, D, d.activation)
        self.norm = nn.LayerNorm(D)
        self.attn = PairAttention(D, cfg.heads, d.pair_dim, d.bias_hidden, d.activation, s.bias)

    def forward(self, h: torch.Tensor, ctx: dict) -> torch.Tensor:
        B, T, D = h.shape
        w = ctx["edge_w"]
        if self.gate is not None and ctx["gated"].any():
            F = ctx["n_file_slots"]
            g = self.gate(h[:, 0], h[:, 1 + F:])                            # [B, C]
            src = ctx["edge_index"][0, ctx["gated"]]
            g_e = g[src // T, src % T - 1 - F]
            w = w.clone()
            w[ctx["gated"]] = w[ctx["gated"]] * g_e.to(w.dtype)
        s = self.typed_sum(h.reshape(B * T, D), ctx["edge_index"], ctx["edge_rel"], w, ctx.get("edge_kind"))
        h = h + self.after_sum(signlog(s).to(h.dtype)).view(B, T, D)
        return h + self.attn(self.norm(h), ctx["allowed"], ctx["pair"])
