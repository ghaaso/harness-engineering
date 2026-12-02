"""One content per reader item, cut once (spec M5 point 2 and point 3; PD 439-441, 566-568).

M5 point 2: the kind, the question's first 200 tokens, the path and the facts line in about 70, the code in 430, cut
once on the text with the 150 M reader's tokenizer as the measure; each reader puts the same text in its own template
(mb-READ). Built: each part is the longest prefix of its text that holds at most its budget of tokens, measured by
`offsets(text)` (the 150 M tokenizer's token spans in characters, a required argument). "About 70" is built as 70; the
path comes first and the facts line takes what the path leaves of the 70 (the join of the two is handed back).

M5 point 3 (PD 439-441): half the examples with anchor facts; the facts line dropped in 15 %. Built as draws stored
with their probabilities: `with_anchors` once per question (an example = a question's items), probability 1/2;
`facts_dropped` once per item, probability 0.15. What an anchor is and how "one wrong anchor in ten" is drawn are
mb-READ's facts line and are handed back; only the flags are written here.
"""
from __future__ import annotations

import dataclasses

import numpy as np

from .guard import RowsError

BUDGET_QUESTION, BUDGET_PATH_FACTS, BUDGET_CODE = 200, 70, 430   # PD 566-568
P_ANCHORS, P_FACTS_DROPPED = 0.5, 0.15                            # PD 439-441


def cut_tokens(text: str, n: int, offsets) -> tuple:
    """(the longest prefix of `text` with at most n tokens, its number of tokens)."""
    spans = list(offsets(text))
    for a, b in spans:
        if not (0 <= a <= b <= len(text)):
            raise RowsError(f"a token span {(a, b)} outside a text of {len(text)} characters")
    if len(spans) <= n:
        return text, len(spans)
    return (text[:spans[n - 1][1]] if n > 0 else ""), n


@dataclasses.dataclass(frozen=True)
class Content:
    kind: str
    question: str
    path: str
    facts: str
    code: str
    n_tokens: tuple      # (question, path, facts, code)


def cut_content(kind: str, question_text: str, path: str, facts_line: str, code: str, offsets) -> Content:
    q, nq = cut_tokens(question_text, BUDGET_QUESTION, offsets)
    p, np_ = cut_tokens(path, BUDGET_PATH_FACTS, offsets)
    f, nf = cut_tokens(facts_line, BUDGET_PATH_FACTS - np_, offsets)
    c, nc = cut_tokens(code, BUDGET_CODE, offsets)
    return Content(kind, q, p, f, c, (nq, np_, nf, nc))


def item_draws(n_items: int, rng) -> tuple:
    """(with_anchors for the question, facts_dropped per item), drawn with P_ANCHORS and P_FACTS_DROPPED."""
    if not isinstance(rng, np.random.Generator):
        raise RowsError("rng must be a numpy Generator")
    return bool(rng.random() < P_ANCHORS), tuple(bool(u < P_FACTS_DROPPED) for u in rng.random(n_items))
