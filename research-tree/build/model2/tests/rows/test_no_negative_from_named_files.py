"""No negative from a file that M13 point 1 names (plan row C19; spec M13 points 1 and 6; PD 436-438; DC 85-88).

M13 point 1: never a negative, in any trained stage: a span of a right file; a span of the question's own files (its
patch); a file of an incidental row; on the training group only, a file that changes in one event with a right file
within `gap_days` after `asked_at`. Point 6: other groups' labels are read as they are (no later history).

The breaks these catch: a guard that misses one of the four sets (each is hand-worked below from the stand-in's history,
standin_history.py, gap_days 14); a later event outside the gap counted in; later history read for a group that is not
the training group; a stored wrong row (retriever, reader, linear stage) drawn from a guarded file.
"""
import numpy as np
import pytest
from hypothesis import example, given, settings, strategies as st

from filefind.rows.draw import linear_rows, reader_items, retriever_examples, retriever_pool
from filefind.rows.guard import RowsError, guard

from .conftest import qid, run_pass

# By hand. Later events are the non-merge commits reachable from the head (`future`) and not from the base commit.
# I1/1: base merge1, asked 2025-03-20T12:00, window to 2025-04-03T12:00. Right: calc/core.py (calc/fmt.py was created
#   after the base, not rankable). Incidental: requirements.lock (lockfile). No patch. In the window: shift
#   (03-25: core.py, fmt.py, README.md) and squash4 (04-02: core.py, fmt.py, requirements.lock), both with core.py.
#   late (04-20: core.py, __init__.py) is 31 days on: calc/__init__.py is not guarded.
# I2/1: base merge1, asked 2025-03-17T12:00. Right: calc/command.py (renamed; calc/cli.py at the base), docs/guide.md,
#   README.md. In the window: shift (03-25) with README.md -> calc/core.py, calc/fmt.py. (r1, r2 are on PR #2's branch,
#   not reachable from the head; r1x, r2x came 04-10, after the window.)
# C2/1: base init, asked 2025-03-05T10:00, patch on calc/core.py. Right: tests/test_core.py. mul (03-05T10:00, at the
#   moment) touches core.py and test_core.py -> calc/core.py (also its own file); bulk, bot, p1, p2 touch no right file.
# C2/2: base init, patch on tests/test_core.py. Right: calc/core.py; mul -> tests/test_core.py (also its own file).
GUARD = {
    "I1/1": {"right": {"calc/core.py"}, "own": set(), "incidental": {"requirements.lock"},
             "soon": {"calc/fmt.py", "README.md", "requirements.lock"}},
    "I2/1": {"right": {"calc/cli.py", "docs/guide.md", "README.md"}, "own": set(), "incidental": set(),
             "soon": {"calc/core.py", "calc/fmt.py"}},
    "C2/1": {"right": {"tests/test_core.py"}, "own": {"calc/core.py"}, "incidental": set(), "soon": {"calc/core.py"}},
    "C2/2": {"right": {"calc/core.py"}, "own": {"tests/test_core.py"}, "incidental": set(),
             "soon": {"tests/test_core.py"}},
}


@pytest.mark.parametrize("short", sorted(GUARD))
def test_the_guard_names_the_four_sets_by_hand(passed, short):
    g = passed.preps[qid(short)].guard
    want = GUARD[short]
    assert (set(g.right), set(g.own), set(g.incidental), set(g.soon)) == (
        want["right"], want["own"], want["incidental"], want["soon"])
    stored = next(q for q in passed.read["questions"] if q["question_id"] == qid(short))
    assert set(stored["guarded"]) == set().union(*want.values())
    if short == "I1/1":
        assert "calc/__init__.py" not in g.files


def test_no_stored_wrong_row_is_of_a_guarded_file(passed):
    guarded = {q["question_id"]: set(q["guarded"]) for q in passed.read["questions"]}
    for short, w in GUARD.items():                                 # and the hand-worked sets, not only the stored
        guarded[qid(short)] |= set().union(*w.values())
    span_file = {q: p.span_file for q, p in passed.preps.items()}
    n = {"retriever": 0, "reader": 0, "linear": 0}
    for e in passed.read["retriever"]:
        for s in e["negatives"]:
            n["retriever"] += 1
            assert span_file[e["question_id"]][s] not in guarded[e["question_id"]]
    for it in passed.read["reader"]:
        if it["label"] == 0:
            n["reader"] += 1
            assert it["file"] not in guarded[it["question_id"]]
    for r in passed.read["linear"]:
        if r["label"] == 0:
            n["linear"] += 1
            assert r["file"] not in guarded[r["question_id"]]
    assert min(n.values()) > 20                                    # not vacuous
    # every candidate file outside the guard is a wrong row of the first stage here (all kept: fewer than 200)
    for q, p in passed.preps.items():
        rows = {r["file"] for r in passed.read["linear"] if r["question_id"] == q and r["label"] == 0}
        assert rows == set(passed.inputs[q].table.candidates) - set(p.guard.files)


def test_other_groups_read_no_later_history(standin, passed, tmp_path):
    i1 = [q for q in standin.fixture.tables["questions"] if q.question_id == qid("I1/1")]
    p = run_pass(standin, tmp_path, questions=i1, group="valid", edges=passed.edges)
    g = p.preps[qid("I1/1")].guard
    assert (set(g.files), set(g.soon)) == ({"calc/core.py", "requirements.lock"}, set())
    wrong = {r["file"] for r in p.read["linear"] if r["label"] == 0}
    assert "README.md" in wrong and "calc/fmt.py" not in wrong       # fmt.py is not in the tree at merge1
    prep = p.preps[qid("I1/1")]
    with pytest.raises(RowsError):
        guard(prep.question, prep.labels, "valid", later=(), gap_days=14)
    with pytest.raises(RowsError):
        guard(prep.question, prep.labels, "train", gap_days=14)
    with pytest.raises(RowsError):
        guard(prep.question, prep.labels, "train", later=(), gap_days=0)


@st.composite
def _pools(draw):
    files = [f"f{i}" for i in range(draw(st.integers(1, 12)))]
    spans = {f"s{i}": draw(st.sampled_from(files)) for i in range(draw(st.integers(1, 80)))}
    ids = sorted(spans)
    banned = set(draw(st.lists(st.sampled_from(files), max_size=len(files))))
    bm25 = draw(st.permutations(ids))
    enc = draw(st.permutations(ids))
    right = [s for s in ids if spans[s] in banned][:3]
    return spans, banned, bm25, enc, right, draw(st.integers(0, 2 ** 31 - 1))


@settings(max_examples=200, deadline=None)
@given(_pools())
@example(({"s0": "f0", "s1": "f1"}, {"f0"}, ["s0", "s1"], ["s1", "s0"], ["s0"], 0))
def test_no_draw_takes_a_guarded_file(case):
    spans, banned, bm25, enc, right, seed = case
    rng = np.random.default_rng(seed)
    pool = retriever_pool(bm25, enc, [], spans, banned)
    assert all(spans[s] not in banned for s in pool)
    for e in retriever_examples("q", right, pool, rng):
        assert all(spans[s] not in banned for s in e.negatives)
    for it in reader_items("q", bm25, spans, right, banned, rng):
        assert it.label == 1 or spans[it.span_id] not in banned


def test_linear_rows_keep_their_files_and_never_take_a_guarded_one():
    from filefind.graph.first_stage.stage import QuestionTable
    files = tuple(f"d/f{i:03d}.py" for i in range(450))
    X = np.arange(450 * 2, dtype=np.float64).reshape(450, 2)
    whole = np.array([i < 30 for i in range(450)])
    t = QuestionTable("q", "issue", files, X, np.zeros(450), whole, frozenset({files[0]}))
    banned = {files[1], files[40], files[41]}
    r = linear_rows(t, banned | {files[0]}, np.random.default_rng(7), 0.5)
    assert not set(f for f, lab in zip(r.files, r.rows.label) if lab == 0) & banned
    assert r.files[0] == files[0] and r.rows.label[0] == 1
    # each row's file is the one its columns came from (row i of X holds 2i, 2i+1)
    for f, x in zip(r.files, r.rows.X):
        i = files.index(f)
        assert list(x) == [2 * i, 2 * i + 1]
