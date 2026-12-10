"""Store 2, the word index (plan row C04; PD 174-175): an FTS5 table over path words, symbol name and body, with
identifiers split, BM25 built in.

The text of each column is the span's words (text.words) joined by one space and indexed by the `unicode61` tokenizer
with diacritic folding off, so the index holds exactly the words text.words gives. A question is cut into words the same
way. A query is the OR of its distinct words (a 400-word question cannot be an AND), ranked by FTS5's own `bm25()` with
every column's weight 1 unless `weights` says otherwise; ties are broken by the span id.

FTS5's bm25 (fts5_aux.c, as read): idf = log((N - n + 0.5) / (n + 0.5)), replaced by 1e-6 when not above zero;
score = sum over query phrases of idf * f * (k1 + 1) / (f + k1 * (1 - b + b * D / avgD)), k1 = 1.2, b = 0.75, with f the
phrase's hits in the row summed over columns weighted by `weights`, D the row's word count over all columns and avgD
its mean over the table; `bm25()` returns the negative of the score. The brute-force recount in
tests/stores/test_word_index_recount.py computes this from the spans' texts alone.
"""
from __future__ import annotations

from . import text as T

CREATE = 'CREATE VIRTUAL TABLE words USING fts5(path, symbol, body, tokenize="unicode61 remove_diacritics 0")'
COLUMNS = ("path", "symbol", "body")


def indexed_columns(path: str, symbol: str, content: str) -> tuple:
    return tuple(" ".join(T.words(x)) for x in (path, symbol, content))


def query_terms(question: str) -> list[str]:
    """The distinct words of a question, in order of first appearance."""
    seen, out = set(), []
    for w in T.words(question):
        if w not in seen:
            seen.add(w)
            out.append(w)
    return out


def search(con, question: str, limit: int, columns=None, weights=None) -> list[tuple]:
    """The best `limit` spans for the question: [(span_id, bm25 score, higher is better)], best first.
    `columns`: restrict the match to some of path, symbol, body. `weights`: one weight per column (path, symbol, body)."""
    if limit < 1:
        raise ValueError("limit must be >= 1")
    terms = query_terms(question)
    if not terms:
        return []
    match = " OR ".join(f'"{t}"' for t in terms)
    if columns is not None:
        bad = [c for c in columns if c not in COLUMNS]
        if bad or not columns:
            raise ValueError(f"columns must be a non-empty subset of {COLUMNS}, got {columns!r}")
        match = "{" + " ".join(columns) + "} : (" + match + ")"
    if weights is None:
        fn = "bm25(words)"
        args = [match]
    else:
        if len(weights) != 3:
            raise ValueError("weights needs one weight for each of path, symbol, body")
        fn = "bm25(words, ?, ?, ?)"
        args = [*map(float, weights), match]
    rows = con.execute(
        f"SELECT s.id, {fn} FROM words JOIN spans s ON s.n = words.rowid WHERE words MATCH ? "
        f"ORDER BY 2, s.id LIMIT {int(limit)}", args).fetchall()
    return [(i, -score) for i, score in rows]


def doc_freq(con, word: str, column=None) -> int:
    """The number of spans that hold `word` (a single word as text.words gives it), in one column or any."""
    ws = T.words(word)
    if len(ws) != 1:
        raise ValueError(f"{word!r} is not one word")
    match = f'"{ws[0]}"' if column is None else f'{{{column}}} : "{ws[0]}"'
    return con.execute("SELECT count(*) FROM words WHERE words MATCH ?", (match,)).fetchone()[0]
