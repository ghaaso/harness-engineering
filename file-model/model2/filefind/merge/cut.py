"""The shortlist cut (plan row C18; spec M5 point 1, M2 point 1).

The frozen shortlist is one list: the files in the merge's order, each with its two best spans, until the budget is
full (PD 255-256, 564-565). The order of the spans inside a file is M5 point 1's (`filefind.rows.draw.best_spans`,
handed in as `spans_best_first`). Tokens per span are the caller's (the item's content as cut once with the 150 M
reader's tokenizer, M5 point 2; mb-ROWS `content.py`).

"Until the budget is full" is read as M5 point 1 reads a smaller budget: the longest prefix of the span list whose
tokens fit (`filefind.eval.measure.prefix_by_tokens` reads a frozen list the same way, so the 64,000-token prefix of
the 215,000-token list is the 64,000-token cut). The cut therefore meets its budget exactly: its tokens are at most
the budget and the next span of the list would pass it. Nothing after the first span that does not fit is kept.

Recorded with every cut: the candidate files no span of which is kept (in the merge's order), the spans of the full
list that are not kept, and the files that have no span at all (they cannot enter a list of spans; handed back).
"""
from __future__ import annotations

import dataclasses
from typing import Mapping, Sequence

FROZEN_BUDGET = 215_000   # M5 point 1 (PD 564-565): the frozen list; a smaller budget is a prefix of it
SPANS_PER_FILE = 2        # PD 255, M5 point 1: each file with its two best spans


class CutError(ValueError):
    """A missing or malformed input of the cut (no silent fallback)."""


@dataclasses.dataclass(frozen=True)
class Shortlist:
    question_id: str
    budget: int
    spans: tuple            # ((file, span id, tokens), ...) in list order: what a reader reads
    tokens: int             # the kept spans' tokens
    dropped_files: tuple    # files of the order with no span kept, in the order
    dropped_spans: tuple    # ((file, span id, tokens), ...) of the full list that were not kept, in list order
    no_span_files: tuple    # files of the order that have no span at all, in the order

    @property
    def files(self) -> tuple:
        return tuple(dict.fromkeys(s[0] for s in self.spans))


def full_list(order: Sequence[str], spans_best_first: Mapping[str, Sequence[str]],
              span_tokens: Mapping[str, int]) -> tuple:
    """((file, span id, tokens), ...): every file of `order` with its first SPANS_PER_FILE spans; and the files with none."""
    if len(set(order)) != len(order):
        raise CutError("the order names a file twice")
    out, none = [], []
    seen_spans = set()
    for f in order:
        if f not in spans_best_first:
            raise CutError(f"{f}: no span order handed in (an empty list says the file has no span)")
        spans = list(spans_best_first[f])
        if not spans:
            none.append(f)
            continue
        for s in spans[:SPANS_PER_FILE]:
            if s in seen_spans:
                raise CutError(f"span {s} is listed under two files")
            seen_spans.add(s)
            if s not in span_tokens:
                raise CutError(f"span {s} of {f}: no token count")
            t = span_tokens[s]
            if isinstance(t, bool) or not isinstance(t, int) or t < 1:
                raise CutError(f"span {s} of {f}: a token count must be a positive int, got {t!r}")
            out.append((f, s, t))
    return tuple(out), tuple(none)


def cut_list(question_id: str, order: Sequence[str], spans_best_first: Mapping[str, Sequence[str]],
             span_tokens: Mapping[str, int], budget: int = FROZEN_BUDGET) -> Shortlist:
    """The shortlist of one question: the longest prefix of `full_list` whose tokens fit `budget`."""
    if isinstance(budget, bool) or not isinstance(budget, int) or budget < 1:
        raise CutError(f"a budget must be a positive int, got {budget!r}")
    spans, none = full_list(order, spans_best_first, span_tokens)
    used, n = 0, 0
    for _, _, t in spans:
        if used + t > budget:
            break
        used += t
        n += 1
    kept, dropped = spans[:n], spans[n:]
    # the budget is met exactly: within it, and the next span of the list would pass it
    assert used <= budget and (not dropped or used + dropped[0][2] > budget), "the cut is not the longest prefix"
    kept_files, no_span = {s[0] for s in kept}, set(none)
    return Shortlist(question_id, budget, kept, used,
                     tuple(f for f in order if f not in kept_files and f not in no_span), dropped, none)


def share_inside(sl: Shortlist, right) -> float:
    """CP 358: the share of the question's right files inside the shortlist (a file is inside when a span of it is)."""
    right = frozenset(right)
    if not right:
        raise CutError(f"{sl.question_id}: no rankable right file, so the share has no value (M8 point 1)")
    return len(right & set(sl.files)) / len(right)
