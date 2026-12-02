"""The re-encoding step (plan row C22): the tuned retriever encodes the spans of a question's store again, into a vector
store of its own beside the base vectors. Which stores are encoded is the caller's: the card design encodes the
evaluation repositories' spans only (CP 184-186 rules out encoding the training spans again; CP 192, 3:40-4:20).

The text is the span's content as the store holds it (mb-REPLAY's `encoder_text` for a span, unchanged); spans take no
prompt (U2: the prompt is the queries'). Vectors are unit length: the retriever was trained on cosine similarity, so
the store's exact dot product with any query vector ranks as that cosine did."""
from __future__ import annotations

from pathlib import Path

import numpy as np

from filefind.stores.build import open_store
from filefind.stores.vectors import VectorStore


def encode_spans(model, ids, texts, *, batch_size: int) -> VectorStore:
    ids, texts = list(ids), list(texts)
    if len(ids) != len(texts) or not ids:
        raise ValueError("one text per span id, and at least one span")
    v = model.encode(texts, batch_size=batch_size, normalize_embeddings=True, convert_to_numpy=True,
                     show_progress_bar=False)
    return VectorStore.from_vectors(ids, np.asarray(v, dtype=np.float32))


def reencode_store(store_path, model, *, out_dir, name: str, batch_size: int) -> VectorStore:
    """Encode every span of the store at `store_path` and save the vectors as `name` in `out_dir`."""
    con = open_store(store_path)
    try:
        rows = con.execute("SELECT id, content FROM spans ORDER BY id").fetchall()
    finally:
        con.close()
    vs = encode_spans(model, [r[0] for r in rows], [r[1] for r in rows], batch_size=batch_size)
    Path(out_dir).mkdir(parents=True, exist_ok=True)
    vs.save(Path(out_dir), name)
    return vs
