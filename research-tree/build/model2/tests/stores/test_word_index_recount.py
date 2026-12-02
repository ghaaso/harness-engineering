"""Word-index and count queries against a brute-force recount (plan rows C04, C05, C06, C08).

The recount reads only what the test itself holds: the span texts and the replay's own commits and touches. It does not
call the store's code for what it checks (its own word splitter is a regular expression, its BM25 is written out from
FTS5's formula, its counts are loops over the replay).
"""
import math
import re
import sqlite3
from collections import Counter, defaultdict

import numpy as np
import pytest

from filefind.replay import GIT_DEFAULT_RENAMES, QuestionInput, replay
from filefind.stores import VectorStore, build_store, open_store
from filefind.stores import changes, words
from filefind.stores import text as T

K1, B = 1.2, 0.75
COLS = ("path", "symbol", "body")


# --- the splitting rule, by hand ----------------------------------------------------------------------------------------
@pytest.mark.parametrize("text,expect", [
    ("parse_file", ["parse", "file"]),                            # underscore separates
    ("parseHttp", ["parse", "http"]),                             # lower then upper
    ("HTTPServer", ["http", "server"]),                           # capitals, then a capital and a lower-case letter
    ("getID", ["get", "id"]),                                     # capitals at the end stay one word
    ("utf8Decode", ["utf8", "decode"]),                           # a digit is no break; upper after a digit is
    ("md5", ["md5"]),
    ("a.b/c-d  e", ["a", "b", "c", "d", "e"]),                    # every other character separates
    ("calc/core.py", ["calc", "core", "py"]),
    ("", []),
    ("__init__", ["init"]),
    ("Straße", ["straße"]),                                       # not ASCII: kept whole, lower-cased
])
def test_identifier_splitting_by_hand(text, expect):
    assert T.words(text) == expect


# --- BM25 by hand on three documents ------------------------------------------------------------------------------------
def _tiny(docs):
    con = sqlite3.connect(":memory:")
    con.execute("CREATE TABLE spans(n INTEGER PRIMARY KEY, id TEXT)")
    con.execute(words.CREATE)
    for i, (path, sym, body) in enumerate(docs, 1):
        con.execute("INSERT INTO spans VALUES(?,?)", (i, f"d{i}"))
        con.execute("INSERT INTO words(rowid, path, symbol, body) VALUES(?,?,?,?)",
                    (i, *words.indexed_columns(path, sym, body)))
    return con


def test_bm25_by_hand():
    # d1 body "add add sub" (3 words), d2 body "sub" (1), d3 body "mul" (1); no path or symbol words. N = 3, total 5 words,
    # average length 5/3. Query "add": n = 1 document holds it: idf = ln((3 - 1 + 0.5) / (1 + 0.5)) = ln(5/3) = 0.5108256.
    # d1: f = 2: idf * f * (k1 + 1) / (f + k1 * (1 - b + b * D / avg)) with k1 = 1.2, b = 0.75, D = 3:
    #   denominator = 2 + 1.2 * (0.25 + 0.75 * 3 / (5/3)) = 2 + 1.2 * (0.25 + 1.35) = 2 + 1.92 = 3.92
    #   score = 0.5108256 * 2 * 2.2 / 3.92 = 0.5733757.
    # d2, d3 do not hold "add": not returned.
    con = _tiny([("", "", "add add sub"), ("", "", "sub"), ("", "", "mul")])
    got = words.search(con, "add", 10)
    assert [g[0] for g in got] == ["d1"]
    assert got[0][1] == pytest.approx(0.5733757, abs=1e-6)
    # Query "sub": n = 2 documents: idf = ln((3 - 2 + 0.5) / (2 + 0.5)) = ln(0.6) < 0 -> replaced by 1e-6 (FTS5's floor).
    # d2 (D = 1, f = 1): 1e-6 * 2.2 / (1 + 1.2 * (0.25 + 0.75 * 1 / (5/3))) = 1e-6 * 2.2 / (1 + 1.2 * 0.7) = 1.1957e-6;
    # d1 (D = 3, f = 1): 1e-6 * 2.2 / (1 + 1.92) = 7.534e-7. The shorter document ranks first.
    got = words.search(con, "sub", 10)
    assert [g[0] for g in got] == ["d2", "d1"]
    assert got[0][1] == pytest.approx(1.1957e-6, rel=1e-3) and got[1][1] == pytest.approx(7.534e-7, rel=1e-3)
    # a word in no document: nothing
    assert words.search(con, "zzz", 10) == []
    assert words.doc_freq(con, "sub") == 2 and words.doc_freq(con, "sub", "path") == 0


# --- the recount on the stand-in -----------------------------------------------------------------------------------------
def _ascii_words(text):
    out = []
    for run in re.findall(r"[A-Za-z0-9]+", text):
        out += [w.lower() for w in re.findall(r"[A-Z]+(?![a-z])|[A-Z]?[a-z0-9]+", run)]
    return out


def _recount(rows, question, columns=COLS, weights=(1.0, 1.0, 1.0)):
    """rows: [(id, path, symbol, content)]. FTS5's bm25, from the formula."""
    docs = []
    for i, p, s, c in rows:
        cols = {"path": _ascii_words(p), "symbol": _ascii_words(s), "body": _ascii_words(c)}
        docs.append((i, cols))
    terms = list(dict.fromkeys(_ascii_words(question)))
    n_docs = len(docs)
    total = sum(sum(len(v) for v in cols.values()) for _, cols in docs)
    avg = total / n_docs
    out = {}
    for i, cols in docs:
        d_len = sum(len(v) for v in cols.values())
        score, hit = 0.0, False
        for t in terms:
            n = sum(1 for _, c in docs if any(t in c[k] for k in columns))
            f = sum(w * cols[k].count(t) for k, w in zip(COLS, weights) if k in columns)
            if f == 0:
                continue
            hit = True
            idf = math.log((n_docs - n + 0.5) / (n + 0.5))
            if idf <= 0:
                idf = 1e-6
            score += idf * f * (K1 + 1) / (f + K1 * (1 - B + B * d_len / avg))
        if hit:
            out[i] = score
    return out


@pytest.fixture(scope="module")
def late(standin, cfg, questions, tmp_path_factory):
    q = questions["E1/1"]
    r = replay(standin.git_dir, QuestionInput.from_row(q), GIT_DEFAULT_RENAMES)
    p = tmp_path_factory.mktemp("late") / "s.sqlite"
    build_store(p, r, cfg)
    con = open_store(p)
    rows = con.execute("SELECT id, file, symbol, content FROM spans ORDER BY id").fetchall()
    return con, r, rows


QUERIES = ["add the values and round the result", "PRECISION", "parse split separator", "Mean of an empty list",
           "calc command line argv", "numpy pytest", "nothing matches xyzzy", "def return"]


@pytest.mark.parametrize("question", QUERIES)
def test_search_equals_the_recount(late, question):
    con, r, rows = late
    want = _recount(rows, question)
    got = words.search(con, question, 10_000)
    assert {i for i, _ in got} == set(want)
    for i, s in got:
        assert s == pytest.approx(want[i], rel=1e-9, abs=1e-12)
    scores = [s for _, s in got]
    assert scores == sorted(scores, reverse=True)           # best first


def test_ties_are_broken_by_span_id(late):
    con, r, rows = late
    got = words.search(con, "def return", 10_000)
    for (i1, s1), (i2, s2) in zip(got, got[1:]):
        if s1 == s2:
            assert i1 < i2


def test_the_limit_cuts_the_same_ranking(late):
    con, r, rows = late
    full = words.search(con, "add the values and round the result", 10_000)
    assert words.search(con, "add the values and round the result", 3) == full[:3]


def test_columns_and_weights_equal_the_recount(late):
    con, r, rows = late
    q = "core calc add"
    for cols in (("path",), ("symbol",), ("body",), ("path", "symbol")):
        want = _recount(rows, q, columns=cols)
        got = dict(words.search(con, q, 10_000, columns=cols))
        assert set(got) == set(want) and want
        for i in want:
            assert got[i] == pytest.approx(want[i], rel=1e-9)
    want = _recount(rows, q, weights=(2.0, 5.0, 0.5))
    got = dict(words.search(con, q, 10_000, weights=(2.0, 5.0, 0.5)))
    assert set(got) == set(want)
    for i in want:
        assert got[i] == pytest.approx(want[i], rel=1e-9)
    with pytest.raises(ValueError):
        words.search(con, q, 5, columns=("title",))
    with pytest.raises(ValueError):
        words.search(con, q, 5, weights=(1.0, 2.0))


def test_doc_freq_equals_a_count(late):
    con, r, rows = late
    for w in ["add", "core", "py", "precision", "return", "mean", "zzz"]:
        by_any = sum(1 for _, p, s, c in rows if w in _ascii_words(p) or w in _ascii_words(s) or w in _ascii_words(c))
        assert words.doc_freq(con, w) == by_any
        assert words.doc_freq(con, w, "path") == sum(1 for _, p, s, c in rows if w in _ascii_words(p))
    assert words.doc_freq(con, "core") > 0
    with pytest.raises(ValueError):
        words.doc_freq(con, "two words")


def test_the_index_holds_one_row_per_span_and_the_stored_text_is_the_split_text(late):
    con, r, rows = late
    assert con.execute("SELECT count(*) FROM words").fetchone()[0] == len(rows)
    for (n, p, s, b), (i, f, sym, content) in zip(con.execute(
            "SELECT w.rowid, w.path, w.symbol, w.body FROM words w JOIN spans s ON s.n = w.rowid ORDER BY s.id"), rows):
        assert p == " ".join(_ascii_words(f)) and s == " ".join(_ascii_words(sym)) and b == " ".join(_ascii_words(content))


# --- counts of the change facts against a loop over the replay --------------------------------------------------------
def _brute_counts(r, asked):
    t0 = changes.parse_time(asked)
    by_commit = defaultdict(list)
    for t in r.touches:
        by_commit[t.commit].append(t)
    events = []
    for c in r.commits:
        if len(c.parents) > 1:
            continue
        paths = sorted({t.path for t in by_commit[c.sha]})
        age = max(0.0, (t0 - changes.parse_time(c.committer_time)).total_seconds() / 86400.0)
        events.append((paths, age))
    own, pairs = {}, {}
    for paths, age in events:
        n = len(paths)
        k = (1.0 / n) * 0.5 ** (age / 365.0)
        for p in paths:
            o = own.setdefault(p, [0, 0.0])
            o[0] += 1
            o[1] += k
            for q in paths:
                if q != p:
                    v = pairs.setdefault((p, q), [0, 0.0, 0.0])
                    v[0] += 1
                    v[1] += 1.0 / n
                    v[2] += k
    return own, pairs


@pytest.mark.parametrize("qid", ["E1/1", "E2/1", "I3/1", "C1/1"])
def test_change_counts_equal_the_recount(standin, cfg, questions, tmp_path, qid):
    q = questions[qid]
    r = replay(standin.git_dir, QuestionInput.from_row(q), GIT_DEFAULT_RENAMES)
    build_store(tmp_path / "s.sqlite", r, cfg)
    con = open_store(tmp_path / "s.sqlite")
    asked = r.question.asked_at
    own, pairs = _brute_counts(r, asked)
    got_own = changes.change_counts(con, asked)
    assert set(got_own) == set(own) and own
    for p, (n, k) in got_own.items():
        assert n == own[p][0] and k == pytest.approx(own[p][1], rel=1e-12)
    starts = sorted(own)
    got = changes.joint_pairs(con, starts, asked)
    assert set(got) == set(pairs)
    for key, s in got.items():
        assert (s.events, s.sum_inv_n) == (pairs[key][0], pytest.approx(pairs[key][1], rel=1e-12))
        assert s.kernel == pytest.approx(pairs[key][2], rel=1e-12)


def test_the_bulk_event_has_fifty_one_paths(late):
    # `bulk` (standin_history.BULK, README_2): 50 data tables and README.md in one commit: n = 51, by hand.
    con, r, rows = late
    sizes = sorted(n for _, _, n in changes.events(con))
    assert 51 in sizes
    assert changes.file_events(con, "data/table_00.txt")[0][2] == 51


# --- vectors: float16 on disk, exact dot product ---------------------------------------------------------------------------
def test_vectors_roundtrip_and_dot_product_by_hand(tmp_path):
    # three vectors of two values: a = (1, 2), b = (0.5, 0.25), c = (-1, 3); query (2, 1): dots 1*2+2*1 = 4,
    # 0.5*2+0.25*1 = 1.25, -1*2+3*1 = 1. Order best first: a, b, c. Rows are kept sorted by id whatever the input order.
    vs = VectorStore.from_vectors(["c", "a", "b"], [[-1, 3], [1, 2], [0.5, 0.25]])
    assert vs.ids == ["a", "b", "c"] and vs.matrix.dtype == np.float16 and vs.dim == 2
    assert vs.topk([2, 1], 3) == [("a", 4.0), ("b", 1.25), ("c", 1.0)]
    assert vs.topk([2, 1], 1) == [("a", 4.0)]
    vs.save(tmp_path, "span_vectors")
    back = VectorStore.load(tmp_path, "span_vectors")
    assert back.ids == vs.ids and np.array_equal(back.matrix, vs.matrix) and back.matrix.dtype == np.float16
    assert (tmp_path / "span_vectors.npy").stat().st_size == 128 + 3 * 2 * 2     # npy header + 6 float16 values


def test_vectors_are_float16_not_more(tmp_path):
    # 1/3 stored as float16 is 0.333251953125 (nearest float16: 0x3555); the dot with (3, 0) is that, not 1.
    vs = VectorStore.from_vectors(["a"], [[1 / 3, 0.0]])
    assert float(vs.matrix[0, 0]) == 0.333251953125
    assert vs.topk([3, 0], 1)[0][1] == pytest.approx(0.999755859375, rel=1e-6)


def test_vector_ties_by_id_and_bad_input_raises():
    vs = VectorStore.from_vectors(["b", "a"], [[1, 1], [1, 1]])
    assert [i for i, _ in vs.topk([1, 1], 2)] == ["a", "b"]
    with pytest.raises(ValueError):
        VectorStore.from_vectors(["a"], [[float("nan"), 0]])
    with pytest.raises(ValueError):
        VectorStore.from_vectors(["a"], [[1e6, 0]])
    with pytest.raises(ValueError):
        vs.topk([1, 2, 3], 1)
    with pytest.raises(ValueError):
        VectorStore(["a", "a"], np.zeros((2, 2), dtype=np.float16))


def test_vectors_match_a_loop_on_random_data():
    rng = np.random.default_rng(7)
    m = rng.normal(size=(40, 16)).astype(np.float32)
    q = rng.normal(size=16).astype(np.float32)
    ids = [f"s{i:02d}" for i in range(40)]
    vs = VectorStore.from_vectors(ids, m)
    h = m.astype(np.float16).astype(np.float64)
    qh = q.astype(np.float16).astype(np.float64)
    want = sorted(((float(sum(h[i, j] * qh[j] for j in range(16))), ids[i]) for i in range(40)), key=lambda x: (-x[0], x[1]))
    got = vs.topk(q, 40)
    assert [i for i, _ in got] == [i for _, i in want]
    for (i, s), (w, _) in zip(got, want):
        assert s == pytest.approx(w, rel=1e-4, abs=1e-5)
