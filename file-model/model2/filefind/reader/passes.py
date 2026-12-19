"""The two-pass reading with anchors and closure (plan row C26; PD 26-27, 118-119, 275-277, 296-308, 529, 565; spec M12
point 4; learning N 9.5, 9.8, 9.10, 12.7).

PD 26-27: the reader reads each shortlisted span beside the question with a facts line, twice: "after pass 1 the spans
above the cut become anchors, their change partners and linked files are pulled in, every candidate's facts are
rewritten relative to the anchors, and pass 2 reads what is new or changed". PD 296: "fixed at two passes". M12 point 4:
"Pass 2's anchors are fixed at the cost cut on pass 1". PD 565: "Pass 2 gets 48,000 tokens" (the 150 M reader); PD 118:
pass 2, "about 0.5 s for 16,000 tokens" (the 0.6 B, the reader of that table). PD 529: "the closure pulls partners in
order of tie strength inside its budget".

Built as the text reads:
- Pass 1 reads every candidate (the list as cut for the reader, M5 point 5) with the facts line without references
  (facts.py's "none" form).
- The anchors: the candidates the caller's cut puts above it on their pass-1 logits, in the candidates' order. The cut
  is mb-CALIB's cost cut on pass 1 (M12 points 1 and 4), a required argument. Nothing of pass 2 moves the anchors, and
  there is no third pass.
- The closure: every file of the store tied to an anchor's file that is not a candidate's file joins the candidates.
  A tie is a joint change (an event, merges excluded, in the store cut at the question's moment) or a link of a
  directed kind (stores.DIRECTED, either direction): the facts line's own ties (facts.ties), so a file joins exactly
  when its line would show a tie with an anchor. A path no longer in the tree has no span and does not join.
- Every candidate's line, old and joined, is rewritten in the anchor form against the anchors (facts.FactsLine: the
  span being judged is never its own anchor), and each content is cut as mb-ROWS cuts it (rows.content.cut_content).
- Pass 2 reads what is new (the joined files' spans) or changed (an old candidate whose cut content differs from the
  one pass 1 read), inside its tokens. An input's tokens are its content's tokens as cut (the measure of the frozen
  list's budget, merge/cut.py), and the budget is read as the frozen list's is: the longest prefix of the inputs, in
  the caller's order, that fits; nothing after the first input that does not fit is read.
- A span's final logit is pass 2's where pass 2 read it, else pass 1's; a joined span pass 2 did not read has none
  (it is listed in `left_out`).

Required arguments, where the designs leave the rule open (NOTES.md, "C26, second builder"): the cut; which spans of a
joined file are read; the order in which pass 2's inputs fill its tokens ("in order of tie strength", PD 529: the rule
is not given). Equal keys keep the base order: the changed candidates in the candidates' order, then the joined files
by path, each file's spans in the order `spans_of` gives.
"""
from __future__ import annotations

import dataclasses
from typing import Callable, Mapping, Sequence

import numpy as np

from filefind.rows.content import Content, cut_content
from filefind.stores import DIRECTED, neighbors
from filefind.stores.changes import joint_pairs

from .facts import Anchor, FactsLine, facts_line_for
from .templates import reader_text

PASS2_TOKENS = {"150m": 48_000,    # PD 565: "Pass 2 gets 48,000 tokens (under 0.5 s)"
                "0.6b": 16_000}    # PD 118: "reader, pass 2 | same model | ... | about 0.5 s for 16,000 tokens"


class PassError(ValueError):
    """A missing or malformed input of the two-pass reading (no silent fallback)."""


@dataclasses.dataclass(frozen=True)
class Pass2Input:
    span_id: str
    file: str
    new: bool            # a span of a file the closure joined (pass 1 did not read it)
    ties: tuple          # ((anchor file, facts.Tie), ...): the references of its line, in the anchors' order
    content: Content     # what pass 2 reads, cut as mb-ROWS cuts it
    tokens: int          # its tokens on the 150 M measure (the sum of content.n_tokens)


@dataclasses.dataclass(frozen=True)
class TwoPass:
    pass1: dict          # {candidate: its pass-1 logit} (mb-CALIB's map for the anchors is fitted on these)
    anchors: tuple       # Anchor records; `right` is None: unknown at use
    joined: tuple        # the files the closure joined, by path
    inputs: tuple        # Pass2Input of every span new or changed, in the order they fill pass 2's tokens
    read: tuple          # the span ids pass 2 read: the longest prefix of `inputs` within `budget`
    left_out: tuple      # the span ids of `inputs` after that prefix
    unchanged: tuple     # the old candidates whose content did not change, in the candidates' order
    budget: int
    tokens: int          # pass 2's tokens
    final: dict          # {span id: logit}: pass 2's where it read the span, else pass 1's


def closure(con, anchor_files, candidate_files, asked_at) -> tuple:
    """The files of the store tied to an anchor file by a joint change or a directed link that are not candidates'
    files, by path."""
    if asked_at is None:
        raise PassError("asked_at is required: the ties are a view at the question's moment")
    tree = {p for (p,) in con.execute("SELECT path FROM files")}
    found: set = set()
    for a in dict.fromkeys(anchor_files):
        if a not in tree:
            raise PassError(f"anchor file {a} is not a file of this store")
        found.update(b for (_, b) in joint_pairs(con, [a], asked_at))
        for k in DIRECTED:
            found.update(neighbors(con, a, k))
    return tuple(sorted((found & tree) - set(candidate_files)))


def _logits(read, texts, what) -> np.ndarray:
    z = np.asarray(read(texts), dtype=np.float64)
    if z.shape != (len(texts),) or not np.isfinite(z).all():
        raise PassError(f"{what}: the reader gave {z.shape} values for {len(texts)} inputs, or a value not finite")
    return z


def two_pass(con, *, kind: str, question: str, asked_at, candidates: Sequence[str], span_file: Mapping[str, str],
             span_text: Mapping[str, str], facts: Mapping, read: Callable, above_cut: Callable,
             spans_of: Callable, order: Callable, offsets: Callable, template: str) -> TwoPass:
    """One question's two passes. `con`: the question's store (cut at its moment). `candidates`: the span ids the
    reader reads in pass 1, in the list's order. `facts`: {span id: facts.SpanFacts} for every span that may be read
    (the candidates and the spans of any file the closure can join). `read`: the reader, [(query, document)] -> logits
    (`read.score_items` with its model bound). `above_cut(span id, pass-1 logit) -> bool`: mb-CALIB's cost cut on pass
    1. `spans_of(file)`: the spans of a joined file pass 2 may read, in order. `order(Pass2Input)`: the key by which
    pass 2's inputs fill its tokens, ascending. `offsets`: the 150 M tokenizer's token spans of a text (M5 point 2).
    `template`: the reader's ("150m" or "0.6b"), which fixes pass 2's tokens."""
    if template not in PASS2_TOKENS:
        raise PassError(f"template {template!r} is not one of {tuple(PASS2_TOKENS)}")
    cands = list(candidates)
    if len(set(cands)) != len(cands):
        raise PassError("a candidate is listed twice")
    for s in cands:
        if s not in span_file or s not in span_text or s not in facts:
            raise PassError(f"candidate {s}: no file, text or facts")

    def content(line, s) -> Content:
        return cut_content(kind, question, span_file[s], line(s), span_text[s], offsets)

    def texts(cs) -> list:
        return [reader_text(c.kind, c.question, c.path, c.facts, c.code) for c in cs]

    # pass 1: every candidate, the line without references
    none = FactsLine({s: facts[s] for s in cands}, {}, "none")
    c1 = {s: content(none, s) for s in cands}
    pass1 = dict(zip(cands, (float(v) for v in _logits(read, texts([c1[s] for s in cands]), "pass 1"))))

    # the anchors: above the caller's cut on pass 1, fixed from here on
    anchors = []
    for s in cands:
        up = above_cut(s, pass1[s])
        if not isinstance(up, (bool, np.bool_)):
            raise PassError(f"the cut gave {up!r} for {s}: a bool is required")
        if up:
            anchors.append(Anchor(s, span_file[s], None))
    anchors = tuple(anchors)

    # the closure: the anchors' change partners and linked files join the candidates
    cand_files = set(span_file[s] for s in cands)
    joined = closure(con, [a.file for a in anchors], cand_files, asked_at)
    new: list = []
    for f in joined:
        ss = list(spans_of(f))
        for s in ss:
            if span_file.get(s) != f:
                raise PassError(f"spans_of({f}) gave {s}, which is not a span of {f}")
            if s not in span_text or s not in facts:
                raise PassError(f"joined span {s}: no text or facts")
        if len(set(ss)) != len(ss):
            raise PassError(f"spans_of({f}) gave a span twice")
        new += ss

    # every line rewritten against the anchors; what is new or changed is pass 2's input
    reading = cands + new
    line = facts_line_for(con, {s: facts[s] for s in reading}, "anchor", anchors, asked_at)
    c2 = {s: content(line, s) for s in reading}
    new_set = set(new)
    base = [s for s in cands if c2[s] != c1[s]] + new
    inputs = [Pass2Input(s, span_file[s], s in new_set,
                         tuple((r, line.tie_of[(span_file[s], r)]) for r in line.refs_of(s)),
                         c2[s], int(sum(c2[s].n_tokens))) for s in base]
    inputs = sorted(inputs, key=order)          # stable: equal keys keep the base order

    budget, used, n = PASS2_TOKENS[template], 0, 0
    for inp in inputs:
        if used + inp.tokens > budget:
            break
        used, n = used + inp.tokens, n + 1
    read_ids = tuple(inp.span_id for inp in inputs[:n])

    # pass 2: the same reader on what fits
    final = dict(pass1)
    if read_ids:
        z2 = _logits(read, texts([c2[s] for s in read_ids]), "pass 2")
        final.update(zip(read_ids, (float(v) for v in z2)))
    return TwoPass(pass1, anchors, joined, tuple(inputs), read_ids, tuple(inp.span_id for inp in inputs[n:]),
                   tuple(s for s in cands if c2[s] == c1[s]), budget, used, final)
