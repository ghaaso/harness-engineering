"""Reading with a trained reader (plan rows C23, C24, C44; spec M4, M5 point 5, M8 point 3, M10).

- `score_items`: each item's score in the reader's template (the 150 M's logit, the 0.6 B's logit(yes) - logit(no)).
- `file_scores`: a file's score is its best span's (PD 144; M4; M8 point 3).
- `graph_family_order` (M10): the graph family's reader reads 16 files, two best spans each; the order measured is the
  16 in the reader's order, then the rest of the top 200 in the order of the list it read (the linear stage's at
  training and at checkpoints; the hybrid's or model B's at 7:30 as used).
"""
from __future__ import annotations

import numpy as np
import torch

from .templates import check_length, encode, padding_side

GRAPH_READ = 16          # M10, CP 109-110: the graph family's reader reads the top 16


def pad_batch(seqs, pad_id: int, side: str):
    width = max(len(s) for s in seqs)
    ids = torch.full((len(seqs), width), pad_id, dtype=torch.long)
    att = torch.zeros((len(seqs), width), dtype=torch.long)
    for j, s in enumerate(seqs):
        a = width - len(s) if side == "left" else 0
        ids[j, a:a + len(s)] = torch.tensor(s, dtype=torch.long)
        att[j, a:a + len(s)] = 1
    return ids, att


def features(template: str, ids, att) -> dict:
    """The model's features: the causal reader is asked for the last position's logits only (the library's LogitScore
    reads position -1, which left padding makes the last real token)."""
    f = {"input_ids": ids, "attention_mask": att}
    if template == "0.6b":
        f["logits_to_keep"] = 1
    return f


def score_items(model, template: str, tok, texts, *, batch_size: int, max_tokens: int, device) -> np.ndarray:
    """texts: [(query, document)] from templates.reader_text. Eval mode, no gradient."""
    side = padding_side(template)
    if tok.pad_token_id is None:
        raise ValueError("the tokenizer has no pad token")
    model.eval()
    out = []
    with torch.no_grad():
        for a in range(0, len(texts), batch_size):
            seqs = [encode(template, tok, q, d) for q, d in texts[a:a + batch_size]]
            for s in seqs:
                check_length(s, max_tokens)
            ids, att = pad_batch(seqs, tok.pad_token_id, side)
            s = model(features(template, ids.to(device), att.to(device)))["scores"]
            out.append(s.reshape(len(seqs), -1)[:, 0].float().cpu().numpy())
    return np.concatenate(out) if out else np.zeros(0, dtype=np.float32)


def file_scores(span_scores: dict, span_file: dict) -> dict:
    """{file: the score of its best span}."""
    out: dict = {}
    for s, v in span_scores.items():
        f = span_file[s]
        if f not in out or v > out[f]:
            out[f] = float(v)
    return out


def graph_family_order(list_order, span_scores: dict, span_file: dict, n: int = GRAPH_READ) -> list:
    """M10: the first n files of `list_order` re-ordered by the reader (a file's best span; ties keep the list's
    order), then the rest of the list in its own order. Every span scored must be of one of the n files."""
    files = list(dict.fromkeys(list_order))
    head = files[:n]
    fs = file_scores(span_scores, span_file)
    outside = sorted(set(fs) - set(head))
    if outside:
        raise ValueError(f"spans scored of files outside the list's first {n}: {outside[:3]}")
    unread = [f for f in head if f not in fs]
    if unread:
        raise ValueError(f"files of the first {n} with no span read: {unread[:3]}")
    pos = {f: i for i, f in enumerate(head)}
    return sorted(head, key=lambda f: (-fs[f], pos[f])) + files[n:]
