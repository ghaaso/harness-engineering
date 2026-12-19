"""Channel P, similar past changes (plan row C16; PD 115, 219-222; spec M1 block F, "Channel P is block F's vote").

The 20 earlier events whose message is nearest to the question vote for the files they touched, each vote
    similarity * (1 / n) * 0.5 ** (age in days / 365)
(n and age as in changes.py). "Earlier events" are M1's events: commits reachable from the base that are not merges and
touch at least one path; the store holds only that history. Block F has two similarities: the frozen encoder's cosine
(`cosine_scores`, the message vectors a stores.VectorStore holds, ids = commit shas) and BM25 over the messages
(`bm25_scores`). Both give {sha: similarity}; `channel_p` takes either. Votes are for files of the tree.
"""
from __future__ import annotations

import math
from collections import defaultdict

from filefind.stores import changes, text as T

EARLIER_EVENTS = 20   # PD 220, M1 block F
_K1, _B = 1.2, 0.75   # FTS5's bm25 (stores/words.py), the same form over messages


def _events(con) -> dict:
    """{sha: (committer time, n, message)} of the events with at least one touched path."""
    rows = con.execute(
        "SELECT c.sha, c.committer_time, (SELECT count(*) FROM touches t WHERE t.sha = c.sha), c.message "
        "FROM commits c WHERE c.n_parents <= 1").fetchall()
    return {sha: (ct, n, msg) for sha, ct, n, msg in rows if n > 0}


def cosine_scores(con, message_vectors, question_vector) -> dict:
    """{sha: dot product} for the events that have a message vector. A vector id that is not an event of the store raises."""
    ev = _events(con)
    unknown = [i for i in message_vectors.ids if i not in ev]
    if unknown:
        raise KeyError(f"message vectors for commits that are not events of the store: {unknown[:5]}")
    s = message_vectors.scores(question_vector)
    return {i: float(v) for i, v in zip(message_vectors.ids, s)}


def bm25_scores(con, question_text: str) -> dict:
    """{sha: bm25} over the messages of the events, the documents being the messages' words (stores.text.words): idf =
    log((N - n + 0.5) / (n + 0.5)) with 1e-6 when not above zero, score = sum over the distinct query words of
    idf * f * (k1 + 1) / (f + k1 * (1 - b + b * D / avgD)). Only an event holding at least one query word is returned."""
    ev = _events(con)
    docs = {sha: T.words(msg) for sha, (_, _, msg) in ev.items()}
    n_docs = len(docs)
    if n_docs == 0:
        return {}
    avg = sum(len(d) for d in docs.values()) / n_docs
    terms = list(dict.fromkeys(T.words(question_text)))
    out: dict = {}
    for t in terms:
        holders = [sha for sha, d in docs.items() if t in d]
        if not holders:
            continue
        idf = math.log((n_docs - len(holders) + 0.5) / (len(holders) + 0.5))
        if not idf > 0:
            idf = 1e-6
        for sha in holders:
            d = docs[sha]
            f = d.count(t)
            out[sha] = out.get(sha, 0.0) + idf * f * (_K1 + 1) / (f + _K1 * (1 - _B + _B * len(d) / avg))
    return out


def channel_p(con, similarities, asked_at, k: int = EARLIER_EVENTS) -> dict:
    """{file: vote}, files in path order. `similarities`: {sha: similarity} for events (an id that is not an event raises);
    the best `k` by similarity (ties by sha) vote."""
    if k < 1:
        raise ValueError("k must be >= 1")
    ev = _events(con)
    unknown = [s for s in similarities if s not in ev]
    if unknown:
        raise KeyError(f"not events of this store: {unknown[:5]}")
    best = sorted(similarities.items(), key=lambda kv: (-kv[1], kv[0]))[:k]
    tree = {p for (p,) in con.execute("SELECT path FROM files")}
    votes = defaultdict(float)
    for sha, sim in best:
        ctime, n, _ = ev[sha]
        w = sim * changes.kernel(n, changes.age_days(asked_at, ctime))
        for (p,) in con.execute("SELECT path FROM touches WHERE sha = ? ORDER BY path", (sha,)):
            if p in tree:
                votes[p] += w
    return dict(sorted(votes.items()))
