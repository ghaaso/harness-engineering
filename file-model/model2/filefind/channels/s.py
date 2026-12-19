"""Channel S, meaning (plan row C13; PD 112): the question vector against the span vectors, dot product, top 200."""
from __future__ import annotations

from .common import TOP, SpanHit, span_files


def channel_s(con, span_vectors, question_vector, limit: int = TOP) -> list:
    """[SpanHit(span id, file, dot product)], best first, ties by span id. `span_vectors` is a stores.VectorStore of span
    ids; `question_vector` comes from the encoder (a later unit) and is passed as given."""
    top = span_vectors.topk(question_vector, limit)
    files = span_files(con, [i for i, _ in top])
    return [SpanHit(i, files[i], s) for i, s in top]
