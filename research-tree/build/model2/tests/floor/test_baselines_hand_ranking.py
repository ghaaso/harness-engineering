"""Each of the eight baselines of the floor against a hand-worked ranking (plan rows C45, C46; spec M1 "The floor").

The tree and the history are in conftest.py. Asked at 2025-06-01T00:00:00Z. Events (n = paths touched):
  c1 age 365 d (2024-06-01): src/a.py src/c.py lib/d.py            n = 3, kernel 1/3 * 0.5^1 = 1/6
  c2 age 730 d (2023-06-02): src/a.py lib/d.py                     n = 2, kernel 1/2 * 0.5^2 = 1/8
  c3 age  10 d (2025-05-22): src/b.py lib/sub/e.py                 n = 2, kernel 1/2 * 0.5^(10/365)
  c4 age   2 d (2025-05-30): src/c.py                              n = 1
  c5 age   5 d (2025-05-27): lib/sub/e.py                          n = 1
top.py is never changed. Imports (found in the store): a -> c, a -> d, b -> e, d -> a, d -> e.

Ties are broken by the one shared key `tie_key`; a tied group's expected order is that key's order, which is the
definition (M1), not a number to work by hand. Every expected order below is written out so that only tied groups use it.
"""
import numpy as np
import pytest

from filefind.eval.measure import tie_key
from filefind.floor import (BASELINES, Question, counting, frozen_similarity, import_neighbours, named_files, rank,
                            recently_changed, run_all, same_folder, text_search, trace_files)
from filefind.stores import VectorStore, words

from .conftest import ASKED

A, B, C, D, E, TOP = "src/a.py", "src/b.py", "src/c.py", "lib/d.py", "lib/sub/e.py", "top.py"
QID = "hand/1"


def tied(*paths):
    """A tied group in the shared key's order."""
    return sorted(paths, key=lambda p: tie_key(QID, p))


def Q(**kw):
    return Question(question_id=QID, asked_at=ASKED, **kw)


# ------------------------------------------------------------------ 1. counting
def test_counting_hand_worked(con):
    # Start a (weight 1). Events holding a: c1 (n 3), c2 (n 2). Partners:
    #   d: c1 1/6 + c2 1/8 = 7/24;  c: c1 1/6;  b, e, top: none, 0.
    v = counting(con, Q(start={A: 1.0}))
    assert v[D] == pytest.approx(7 / 24) and v[C] == pytest.approx(1 / 6)
    assert v[B] == v[E] == v[TOP] == 0.0
    assert rank(QID, v, [A]) == [D, C] + tied(B, E, TOP)


def test_counting_weighted_two_starts(con):
    # Starts a (weight 1) and b (weight 2): b's only event is c3 (n 2), kernel k3 = 1/2 * 0.5^(10/365); e gets 2 * k3.
    k3 = 0.5 * 0.5 ** (10 / 365)
    v = counting(con, Q(start={A: 1.0, B: 2.0}))
    assert v[E] == pytest.approx(2 * k3)          # 0.98114...
    assert rank(QID, v, [A, B]) == [E, D, C, TOP]  # 0.9811 > 0.2917 > 0.1667 > 0


def test_counting_needs_a_start_set(con):
    with pytest.raises(ValueError, match="no start files"):
        counting(con, Q())


# ------------------------------------------------------------------ 2. recently changed
def test_recently_changed_hand_worked(con):
    # Age since the last change: c 2 d (c4), e 5 d (c5), b 10 d (c3), d 365 d (c1), a 365 d (excluded); top never.
    # Never changed is no value, not age 0: it goes after every real value.
    v = recently_changed(con, Q())
    assert v[TOP] is None and v[C] == -2.0 and v[E] == -5.0 and v[B] == -10.0 and v[D] == -365.0
    assert rank(QID, v, [A]) == [C, E, B, D, TOP]


# ------------------------------------------------------------------ 3. same folder
def test_same_folder_hand_worked(con):
    # Start src/a.py, folder (src,), depth 1. Distance = depth(a) + depth(f) - 2 * common prefix:
    #   b, c: folder (src,): 1+1-2 = 0;  top.py: folder (): 1+0-0 = 1;  d: (lib,): 1+1-0 = 2;  e: (lib,sub): 1+2-0 = 3.
    v = same_folder(con, Q(start={A: 1.0}))
    assert v == {A: 0.0, B: 0.0, C: 0.0, D: -2.0, E: -3.0, TOP: -1.0}
    assert rank(QID, v, [A]) == tied(B, C) + [TOP, D, E]


def test_same_folder_nearest_of_two_starts(con):
    # Starts a and e (folder (lib,sub), depth 2): d (lib,): to e 1+2-2*1 = 1, to a 2 -> 1;
    # top: to a 1, to e 2 -> 1; b, c: to a 0.
    v = same_folder(con, Q(start={A: 1.0, E: 1.0}))
    assert v[D] == -1.0 and v[TOP] == -1.0 and v[B] == 0.0
    assert rank(QID, v, [A, E]) == tied(B, C) + tied(D, TOP)


# ------------------------------------------------------------------ 4. import neighbours
def test_import_neighbours_hand_worked(con):
    # Start a (1.5) and e (1.0). Edges: a->c, a->d, d->a, b->e, d->e. Neighbours (either direction):
    #   c: a (1.5);  d: a (out and in: once) + e = 1.5 + 1.0 = 2.5;  b: e = 1.0;  top: 0.
    v = import_neighbours(con, Q(start={A: 1.5, E: 1.0}))
    assert (v[C], v[D], v[B], v[TOP]) == (1.5, 2.5, 1.0, 0.0)
    assert rank(QID, v, [A, E]) == [D, C, B, TOP]


def test_import_neighbours_both_directions(con):
    # Start b: b->e (out). Start e: b->e (in), d->e (in). One direction each; the other files get 0.
    assert import_neighbours(con, Q(start={B: 1.0}))[E] == 1.0
    v = import_neighbours(con, Q(start={E: 1.0}))
    assert v[B] == 1.0 and v[D] == 1.0 and v[C] == 0.0


# ------------------------------------------------------------------ 5. text search
def test_text_search_hand_worked(con):
    # The word "zebra" is in two spans' bodies: the function gamma of src/c.py (2 lines) and the function eps of
    # lib/sub/e.py (a docstring of 12 more words). Same word, same document frequency, one hit each; BM25 falls as the
    # span's word count D grows (b = 0.75), so c's span scores higher than e's. Every other file has no matching span:
    # no value (not zero).
    v = text_search(con, Q(text="zebra"))
    assert v[C] > v[E] > 0 and all(v[p] is None for p in (A, B, D, TOP))
    assert rank(QID, v, []) == [C, E] + tied(A, B, D, TOP)


def test_text_search_takes_the_best_span_of_a_file(con):
    # The file's value is the larger of its spans' scores (the function span and the skeleton span).
    per = dict(words.search(con, "zebra", 100))
    spans = [i for (i,) in con.execute("SELECT id FROM spans WHERE file = ?", (C,))]
    assert text_search(con, Q(text="zebra"))[C] == max(per[i] for i in spans if i in per)


# ------------------------------------------------------------------ 6. named files
def test_named_files_hand_worked(con):
    v = named_files(con, Q(named={B: 1.0, D: 0.5}))
    assert v == {A: 0.0, B: 1.0, C: 0.0, D: 0.5, E: 0.0, TOP: 0.0}
    assert rank(QID, v, []) == [B, D] + tied(A, C, E, TOP)


# ------------------------------------------------------------------ 7. trace files
def test_trace_files_hand_worked(con):
    # Frame depth 1 is the innermost: d (1), b (2), top (3) in that order; files outside the trace have no value.
    v = trace_files(con, Q(trace={B: 2, D: 1, TOP: 3}))
    assert v[D] == -1.0 and v[B] == -2.0 and v[TOP] == -3.0 and v[C] is None
    assert rank(QID, v, [A]) == [D, B, TOP] + tied(C, E)


# ------------------------------------------------------------------ 8. frozen similarity
def _vectors(con):
    # Query (1, 0). Cosine = dot / (|q| |v|):  c (1,1): 0.70710678;  d (3,4): 3/5 = 0.6;  e: its function span (5,12):
    # 5/13 = 0.384615, its skeleton span (0,2): 0; the file's value is the larger, 0.384615;  b (-1,0): -1;
    # a (1,0): 1 (excluded);  top.py has no vector: no value.
    by_file = {C: (1, 1), D: (3, 4), B: (-1, 0), A: (1, 0)}
    ids, vecs = [], []
    for sid, f, kind in con.execute("SELECT id, file, kind FROM spans ORDER BY n"):
        if f == E:
            ids.append(sid)
            vecs.append((5, 12) if kind == "function" else (0, 2))
        elif f in by_file:
            ids.append(sid)
            vecs.append(by_file[f])
    return VectorStore.from_vectors(ids, vecs)


def test_frozen_similarity_hand_worked(con):
    sv = _vectors(con)
    v = frozen_similarity(con, Q(vector=np.array([1.0, 0.0])), sv)
    assert v[C] == pytest.approx(0.70710678, abs=1e-3) and v[D] == pytest.approx(0.6, abs=1e-3)
    assert v[E] == pytest.approx(5 / 13, abs=1e-3) and v[B] == pytest.approx(-1.0, abs=1e-3)
    assert v[TOP] is None
    assert rank(QID, v, [A]) == [C, D, E, B, TOP]


def test_frozen_similarity_is_a_cosine_not_a_dot(con):
    sv = _vectors(con)
    v1 = frozen_similarity(con, Q(vector=np.array([1.0, 0.0])), sv)
    v7 = frozen_similarity(con, Q(vector=np.array([7.0, 0.0])), sv)
    assert {p: round(x, 3) for p, x in v1.items() if x is not None} == {p: round(x, 3) for p, x in v7.items() if x is not None}


def test_frozen_similarity_refuses_missing_or_zero_vector(con):
    sv = _vectors(con)
    with pytest.raises(ValueError, match="no question vector"):
        frozen_similarity(con, Q(), sv)
    with pytest.raises(ValueError, match="zero"):
        frozen_similarity(con, Q(vector=np.zeros(2)), sv)
    with pytest.raises(ValueError, match="finite values"):
        frozen_similarity(con, Q(vector=np.ones(3)), sv)


# ------------------------------------------------------------------ the shared pieces
def test_run_all_gives_the_eight_orders(con):
    q = Q(text="zebra", start={A: 1.0}, named={B: 1.0}, trace={D: 1}, vector=np.array([1.0, 0.0]))
    out = run_all(con, q, _vectors(con), [A])
    assert list(out) == list(BASELINES) and len(out) == 8
    assert out["counting"] == [D, C] + tied(B, E, TOP)
    assert out["recently_changed"] == [C, E, B, D, TOP]
    assert out["same_folder"] == tied(B, C) + [TOP, D, E]
    assert out["import_neighbours"][:2] == tied(C, D)      # a->c and a->d (d also d->a: once): both 1.0
    assert out["text_search"][:2] == [C, E]
    assert out["named_files"][0] == B
    assert out["trace_files"][0] == D
    assert out["frozen_similarity"] == [C, D, E, B, TOP]
    for o in out.values():
        assert sorted(o) == sorted([B, C, D, E, TOP])       # every file but the excluded one, once


def test_tie_order_is_the_shared_key_and_changes_with_the_question(con):
    # Nothing named: all six values 0, so the order is the key's alone.
    everyone = [A, B, C, D, E, TOP]
    assert rank(QID, named_files(con, Q()), []) == sorted(everyone, key=lambda p: tie_key(QID, p))
    other = rank("hand/2", named_files(con, Q()), [])
    assert other == sorted(everyone, key=lambda p: tie_key("hand/2", p))


def test_exclude_is_required_and_applied():
    with pytest.raises(TypeError):
        rank(QID, {A: 1.0})
    assert rank(QID, {A: 1.0, B: 0.5}, [A]) == [B]


def test_a_value_that_is_not_finite_raises():
    with pytest.raises(ValueError, match="not finite"):
        rank(QID, {A: float("nan")}, [])
    with pytest.raises(ValueError, match="not finite"):
        rank(QID, {A: float("inf")}, [])


def test_a_missing_value_is_never_a_zero():
    # A file with value 0.0 beats a file with none; a negative real value beats none too.
    assert rank(QID, {A: None, B: 0.0, C: -50.0}, []) == [B, C, A]
