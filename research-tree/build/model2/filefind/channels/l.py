"""Channel L, words (plan row C12; PD 111): FTS5 BM25 over the span table's word index, top 200 spans."""
from __future__ import annotations

from filefind.stores import words as W

from .common import TOP, SpanHit, span_files


def channel_l(con, record, limit: int = TOP) -> list:
    """The question's text against the word index: [SpanHit(span id, file, bm25 score)], best first. The whole text of
    the record is the query (a diff handed over as the text is words too)."""
    rows = W.search(con, record.text, limit)
    files = span_files(con, [i for i, _ in rows])
    return [SpanHit(i, files[i], s) for i, s in rows]
