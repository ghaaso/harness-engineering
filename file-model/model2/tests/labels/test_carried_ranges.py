"""The carried ranges are stored (spec M8 point 2), with the per-question counts of point 1, and units are labelled
from the stored file alone (point 5).

Breaks caught: a stored form that loses a run, a hunk, a flag, a status or a path; a file of another form read as if it
were this one; counts that do not say how many files could not be ranked; a question with no rankable right file
counted as giving a training pair.
"""
import pyarrow as pa
import pyarrow.parquet as pq
import pytest

from filefind.labels.carry import Git, LabelError, carry_all, carry_question
from filefind.labels.store import read_carried, read_counts, write_carried, write_counts
from filefind.labels.units import right_ranges

from .minirepo import answer, lines, make_repo, question


def test_fixture_ranges_written_and_read_back_whole(standin, tmp_path):
    files, counts = carry_all(Git(standin.git_dir), standin.fixture.tables["questions"],
                              standin.fixture.tables["answers"])
    write_carried(files, tmp_path / "carried.parquet")
    write_counts(counts, tmp_path / "counts.parquet")
    assert read_carried(tmp_path / "carried.parquet") == files
    assert read_counts(tmp_path / "counts.parquet") == counts
    assert len(files) == 15 and len(counts) == 8  # the stand-in's 15 answer rows and 8 questions


def test_stored_rows_hold_the_hand_worked_ranges(standin, tmp_path):
    """Read straight from the Parquet file, not through the reader: I1/1 calc/core.py carried from `shift` to
    `merge1` as runs 3-3 and 6-7 (worked in test_label_mapping), I2/1's rename stored under both paths."""
    files, _ = carry_all(Git(standin.git_dir), standin.fixture.tables["questions"], standin.fixture.tables["answers"])
    write_carried(files, tmp_path / "c.parquet")
    rows = {(r["question_id"], r["path"]): r for r in pq.read_table(tmp_path / "c.parquet").to_pylist()}
    r = rows[("gh-0/I1/1", "calc/core.py")]
    assert r["label_base"] == standin.sha["shift"] and r["base_commit"] == standin.sha["merge1"]
    assert r["hunks"] == [{"old_start": 4, "old_len": 1, "runs": [{"start": 3, "end": 3}]},
                          {"old_start": 7, "old_len": 0, "runs": [{"start": 6, "end": 7}]}]
    r = rows[("gh-0/I2/1", "calc/command.py")]
    assert (r["old_path"], r["label_path"], r["base_path"], r["change"]) == (
        "calc/cli.py", "calc/cli.py", "calc/cli.py", "R")
    r = rows[("gh-0/I1/1", "calc/fmt.py")]
    assert (r["status"], r["base_path"], r["hunks"]) == ("created_between", None, [])
    r = rows[("gh-0/I1/1", "requirements.lock")]
    assert (r["status"], r["incidental"]) == ("masked", "lockfile")


def test_chunks_labelled_from_the_stored_file_alone(standin, tmp_path):
    files, _ = carry_all(Git(standin.git_dir), standin.fixture.tables["questions"], standin.fixture.tables["answers"])
    write_carried(files, tmp_path / "c.parquet")
    back = {(f.question_id, f.path): f for f in read_carried(tmp_path / "c.parquet")}
    # C1/1 calc/cli.py carried to 3-4 and 8 (by hand): chunks 1-2 no, 3-5 yes, 6-7 no, 8-8 yes.
    f = back[("gh-0/C1/1", "calc/cli.py")]
    assert right_ranges(f, [("a", 1, 2), ("b", 3, 5), ("c", 6, 7), ("d", 8, 8)]) == ("b", "d")


def test_a_file_of_another_form_is_refused(tmp_path):
    t = pa.Table.from_pylist([{"question_id": "q", "path": "p"}])
    pq.write_table(t, tmp_path / "x.parquet")
    with pytest.raises(LabelError):
        read_carried(tmp_path / "x.parquet")
    with pytest.raises(LabelError):
        read_counts(tmp_path / "x.parquet")


def test_a_range_carried_to_two_runs_is_stored_whole(tmp_path):
    """c0 -> c1 deletes line 3 ("# b"). A pure insertion after line 2 of c1 names lines 2 and 3 of c1, which are
    lines 2 and 4 of c0 (by hand): two runs from one hunk, and both must be stored. A binary file keeps its flags."""
    sha = make_repo(tmp_path / "r", [
        ("c0", None, {"a.py": lines("# a", "# x", "# b", "# c"), "b.bin": b"\x00\x01\n"}),
        ("c1", "c0", {"a.py": lines("# a", "# x", "# c"), "b.bin": b"\x00\x02\n"})])
    q = question("gh-9/I1/1", sha["c0"])
    files, _ = carry_question(Git(sha["git_dir"]), q, [answer("gh-9/I1/1", "a.py", "M", sha["c1"], [(2, 0, 3, 1)]),
                                                       answer("gh-9/I1/1", "b.bin", "M", sha["c1"], [])])
    write_carried(files, tmp_path / "c.parquet")
    rows = pq.read_table(tmp_path / "c.parquet").to_pylist()
    assert rows[0]["hunks"] == [{"old_start": 2, "old_len": 0,
                                 "runs": [{"start": 2, "end": 2}, {"start": 4, "end": 4}]}]
    assert rows[1]["flags"] == ["binary_between", "carried_to_nothing"]
    assert read_carried(tmp_path / "c.parquet") == files


def test_a_question_with_no_rankable_right_file_has_no_pair(tmp_path):
    """Its only answers are an added file and an incidental one: it gives no training pair, and the counts say why."""
    sha = make_repo(tmp_path, [("c0", None, {"a.py": lines("x = 1")}),
                               ("c1", "c0", {"a.py": lines("x = 2"), "b.py": lines("y = 1")})])
    q = question("gh-9/I3/1", sha["c1"])
    ans = [answer("gh-9/I3/1", "c.py", "A", sha["c1"], [(0, 0, 1, 1)]),
           answer("gh-9/I3/1", "a.py", "M", sha["c1"], [(1, 1, 1, 1)], incidental="generated")]
    _, c = carry_question(Git(sha["git_dir"]), q, ans)
    assert (c.n_right, c.n_masked, c.n_added, c.has_pair) == (0, 1, 1, False)
    write_counts([c], tmp_path / "n.parquet")
    assert read_counts(tmp_path / "n.parquet") == (c,)
