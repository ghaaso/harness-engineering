"""Stores from a cut clone equal stores from the full clone (plan row C58 for the stores; spec M15 point 4).

M15 point 4: "the stores' rows (spans, word index, change facts, links) ... are byte-equal after sorting between the cut
clone and the full clone". The replay's own comparison (tests/replay/test_same_inputs.py) covers the files, the parser's
rows, commits, touches and encoder texts; this one covers the store built from them: every row of every table, the
word index's rows, and the answers of the queries.

The breaks it catches: a store that reads anything beyond the replay (a later commit, a ref), a row whose value depends
on the order of insertion or on the clone's configuration, and a cut that is not a cut (the comparison would be vacuous).
"""
import json

import pytest

from filefind.replay import GIT_DEFAULT_RENAMES, QuestionInput, cut_clone, replay
from filefind.stores import build_store, dump_rows, neighbors, open_store
from filefind.stores import changes, words

TOKEN = "STANDIN_FUTURE_TOKEN_7f3a9c51e2d84b06"
QIDS = ["C1/1", "C2/1", "C2/2", "E1/1", "E2/1", "I1/1", "I2/1", "I3/1"]
# commits reachable from each base, counted by hand in tests/replay/test_no_leak.py (REACHABLE)
N_REACHABLE = {"C2/1": 1, "C2/2": 1, "C1/1": 4, "I1/1": 7, "I2/1": 7, "I3/1": 11, "E1/1": 12, "E2/1": 14}


def _store(git_dir, q, cfg, tmp_path, name):
    r = replay(git_dir, QuestionInput.from_row(q), GIT_DEFAULT_RENAMES)
    path = tmp_path / f"{name}.sqlite"
    build_store(path, r, cfg)
    return open_store(path), r


@pytest.mark.parametrize("qid", QIDS)
def test_store_from_the_cut_clone_equals_store_from_the_full_clone(standin, cfg, questions, tmp_path, qid):
    q = questions[qid]
    cut = cut_clone(standin.git_dir, q.base_commit, tmp_path / "cut")
    con_cut, r_cut = _store(cut, q, cfg, tmp_path, "cut")
    con_full, r_full = _store(standin.git_dir, q, cfg, tmp_path, "full")
    a, b = dump_rows(con_cut), dump_rows(con_full)
    assert a == b
    # not vacuous: the store holds the hand-counted commits and every kind of row
    assert con_full.execute("SELECT count(*) FROM commits").fetchone()[0] == N_REACHABLE[qid]
    assert TOKEN not in "\n".join(b)
    kinds = {json.loads(x)["t"] for x in b}
    assert {"files", "spans", "symbols", "refs", "imports", "import_units", "edges", "commits", "touches",
            "words"} <= kinds
    # the answers of the queries agree too, from the same two stores
    for con in (con_cut, con_full):
        assert con.execute("SELECT count(*) FROM words").fetchone()[0] == con.execute("SELECT count(*) FROM spans").fetchone()[0]
    assert words.search(con_cut, "add the values and round", 10) == words.search(con_full, "add the values and round", 10)
    asked = r_full.question.asked_at
    assert changes.change_counts(con_cut, asked) == changes.change_counts(con_full, asked)
    assert neighbors(con_cut, "calc/core.py", "folder_sibling") == neighbors(con_full, "calc/core.py", "folder_sibling")


def test_the_first_commit_alone_by_hand(standin, cfg, questions, tmp_path):
    # C2/1 sees one commit, `init`: 8 files added (README.md, calc/__init__.py, calc/core.py, calc/util.py, calc/cli.py,
    # tests/test_core.py, requirements.lock, docs/guide.md; standin_history.COMMITS[0]) and no parent, so 8 touch rows
    # against no parent, one commit row, no parent row.
    con, r = _store(standin.git_dir, questions["C2/1"], cfg, tmp_path, "one")
    assert con.execute("SELECT count(*) FROM commits").fetchone()[0] == 1
    assert con.execute("SELECT count(*) FROM parents").fetchone()[0] == 0
    assert con.execute("SELECT count(*), count(parent) FROM touches").fetchone() == (8, 0)
    assert [e[2] for e in changes.events(con)] == [8]   # one event of size 8


def test_a_store_is_never_updated_in_place(standin, cfg, questions, tmp_path):
    con, r = _store(standin.git_dir, questions["C2/1"], cfg, tmp_path, "x")
    with pytest.raises(FileExistsError):
        build_store(tmp_path / "x.sqlite", r, cfg)


def test_a_missing_store_raises_and_a_failed_build_leaves_no_file(standin, cfg, questions, tmp_path):
    with pytest.raises(FileNotFoundError):
        open_store(tmp_path / "none.sqlite")
    r = replay(standin.git_dir, QuestionInput.from_row(questions["C2/1"]), GIT_DEFAULT_RENAMES)
    with pytest.raises(TypeError):
        build_store(tmp_path / "bad.sqlite", r, None)
    assert not (tmp_path / "bad.sqlite").exists()
