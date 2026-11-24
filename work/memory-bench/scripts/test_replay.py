"""replay.py without real sessions: undoing edits, the replay of a tiny repo's find, and the pre-cut-off store.

    uv run --python 3.12 --with pytest pytest -q scripts/test_replay.py
"""

import json
import sqlite3
import subprocess
import sys
from datetime import datetime, timedelta
from pathlib import Path

import pytest

sys.path[:0] = [str(Path(__file__).resolve().parent), str(Path(__file__).resolve().parents[1] / "memory")]
import ingest  # noqa: E402
import mem  # noqa: E402
import replay  # noqa: E402

PYTHON = str(Path(__file__).resolve().parents[1] / "clinic-lite" / ".venv" / "bin" / "python")
UPHELD = lambda entry, diff, model: {"verdict": "upheld", "reason": "ok", "model": model, "usage": None}  # noqa: E731


def test_undo_goes_newest_first_and_refuses_what_it_cannot_place():
    edits = [{"rel": "a.py", "changes": [("x = 1", "x = 2", False)]},
             {"rel": "b.py", "write": "new\n", "created": True, "before": None},
             {"rel": "c.py", "write": "all new\n", "created": False, "before": "old\n"},
             {"rel": "a.py", "changes": [("x = 2", "x = 3", False), ("y", "z", True)]}]
    texts = {"a.py": "x = 3\nz z\n", "b.py": "new\n", "c.py": "all new\n"}
    assert replay.undo(texts, edits) is None
    assert texts == {"a.py": "x = 1\ny y\n", "b.py": None, "c.py": "old\n"}
    for text, why in (("x = 2\nx = 2\n", "2 times in a.py"), ("q\n", "not in a.py"), (None, "a.py is not there")):
        assert why in replay.undo({"a.py": text}, edits[:1])
    assert "earlier text was not recorded" in replay.cannot_undo([{**edits[2], "before": None}])
    assert "deleted text" in replay.cannot_undo([{"rel": "a.py", "changes": [("x", "", False)]}])
    assert replay.cannot_undo(edits) is None


def test_same_error_compares_failure_lines_in_any_order():
    first = "  ● Console\nFAIL src/a.test.tsx (5.546 s)\n  ● a › works\nFAIL src/b.test.tsx\n  ● b › works\n"
    again = "FAIL src/b.test.tsx\n  ● b › works\n  ● Console\nFAIL src/a.test.tsx\n  ● a › works\n"
    assert replay.same_error(first, again) is None
    assert "missing 2: FAIL src/b.test.tsx | ● b › works" in replay.same_error(first, again.split("  ● Console")[1])
    assert "new 1: src/x.ts(<n>,<n>): error TS<n>:" in replay.same_error("src/y.ts(1,2): error TS2339: no",
                                                                       "src/y.ts(3,4): error TS2339: no\nsrc/x.ts(1,1): error TS1: z")
    assert replay.same_error("× engine > locks 16ms", "× engine > locks 3ms") is None
    assert replay.same_error("plain words", "plain words") is None and "another error" in replay.same_error("a", "b")


def git(repo, *args):
    return subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True, check=True).stdout.strip()


@pytest.fixture
def repo(tmp_path):
    """bug, then fix (the session's Edit), then docs. Returns the repo and the bad state's pytest output."""
    r = tmp_path / "proj"
    r.mkdir()
    git(r, "init", "-q", "-b", "main")
    git(r, "config", "user.email", "t@t")
    git(r, "config", "user.name", "t")
    (r / "test_calc.py").write_text("from calc import add\n\ndef test_add():\n    assert add(1, 2) == 3\n")
    (r / "test_other.py").write_text("def test_ok():\n    pass\n")
    (r / "test_broken.py").write_text("def test_no():\n    assert False\n")
    (r / "calc.py").write_text("def add(a, b):\n    return a - b\n")
    git(r, "add", ".")
    git(r, "commit", "-qm", "bug")
    out = subprocess.run(["bash", "-c", ingest.runner_script(command(r))], cwd=r, capture_output=True, text=True).stdout
    (r / "calc.py").write_text("def add(a, b):\n    return a + b\n")
    git(r, "commit", "-qam", "fix")
    (r / "README").write_text("docs\n")
    git(r, "add", ".")
    git(r, "commit", "-qm", "docs")
    return r, out


def command(repo, test="test_calc.py"):
    return f"cd {repo} && {PYTHON} -m pytest -q -p no:cacheprovider {test} 2>&1 | tail -15; git status"


def a_find(repo, out, tmp_path, **over):
    """A find whose session made one Edit (calc.py: a - b -> a + b), one refused Edit and one shell edit between the
    error and the pass."""
    recs = [{"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "t0", "content": out}]}},
            {"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "t1", "name": "Edit", "input": {
                "file_path": f"{repo}/calc.py", "old_string": "a - b", "new_string": "a + b"}}]}},
            {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "t1", "content": "updated"}]}},
            {"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "t4", "name": "Edit", "input": {
                "file_path": f"{repo}/calc.py", "old_string": "nothing", "new_string": "never written"}}]}},
            {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "t4", "is_error": True,
                                                      "content": "String to replace not found"}]}},
            {"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "t2", "name": "Bash", "input": {
                "command": "sed -i '' s/a/b/ notes.txt"}}]}},
            {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "t3", "content": "1 passed"}]}}]
    path = tmp_path / "s.jsonl"
    path.write_text("".join(json.dumps(r) + "\n" for r in recs))
    fix = git(repo, "rev-parse", "HEAD~1")
    find = {"id": "f1", "project": "proj", "path": str(path), "span": [1, 7], "session_id": "s", "agent": None,
            "cwd": str(repo), "started": "2026-10-01T00:00:00Z", "solved": "2020-01-01T00:00:00Z", "hard": ["attempts"],
            "check": f"{repo} :: pytest test_calc.py", "first_error": {"command": command(repo), "output": out},
            "passed": {"command": command(repo)}, "commit": {"sha": fix[:8], "folder": str(repo), "subject": "fix"}}
    return {**find, **over}


def test_replay_keeps_a_find_that_fails_at_bad_and_passes_at_good(repo, tmp_path):
    r, out = repo
    assert "1 failed" in out
    fix = git(r, "rev-parse", "HEAD~1")
    p = replay.replay_one(a_find(r, out, tmp_path), "entry-1")
    assert p["kept"], p["why"]
    assert p["replay"]["good"] == fix and p["replay"]["bad_files"] == {"calc.py": "def add(a, b):\n    return a - b\n"}
    assert p["shell_edits"] == 1 and p["lesson"] == "entry-1" and list(p["runs"]) == ["bad, first check", "good, hidden test"]
    # No fix commit: the first commit after the pass that holds the fixed code is used.
    made = datetime.fromisoformat(git(r, "log", "-1", "--format=%cI", fix))
    p = replay.replay_one(a_find(r, out, tmp_path, commit=None, solved=(made - timedelta(seconds=30)).isoformat()))
    assert p["kept"] and p["replay"]["good"] == fix, p["why"]


def test_replay_drops_with_the_stage_that_failed(repo, tmp_path):
    r, out = repo
    stage = lambda **over: replay.replay_one(a_find(r, out, tmp_path, **over))["stage"]  # noqa: E731
    assert stage(commit=None) == "no commit holds the fix"  # no fix commit, and none in the 3 days after 2020
    assert stage(span=[4, 7]) == "no edits"  # the Edit is outside the span
    assert stage(passed={"command": command(r, "test_other.py")}) == "hidden test at bad"
    assert stage(passed={"command": command(r, "test_broken.py")}) == "hidden test at good"
    other = out.replace("assert -1 == 3", "assert x == 3")
    assert stage(first_error={"command": command(r), "output": other}) == "bad state"
    assert stage(passed={"command": "git status"}) == "no runner"
    assert stage(check="/nowhere/at/all :: pytest", cwd="/nowhere", commit=None) == "repo gone"


def test_pre_store_keeps_only_lessons_from_before_the_cutoff(tmp_path):
    src = tmp_path / "sessions.db"
    db = mem.connect(src, create=True)
    for find, started in (("early", "2026-10-01T00:00:00Z"), ("late", "2026-11-01T00:00:00Z")):
        mem.add(db, {"symptom": f"Error: {find} broke", "cause": f"{find} cause", "fix": f"{find} fix",
                     "failed_approaches": [], "author_model": "m", "source": "session",
                     "provenance": {"find": find, "started": started}}, review=UPHELD)
    db.close()
    got = replay.pre_store(replay.when("2026-10-17T00:00:00Z"), src, tmp_path / "pre.db")
    assert len(got["entries"]) == 1 and replay.lessons(tmp_path / "pre.db") == {"early": got["entries"][0]}
    with pytest.raises(sqlite3.OperationalError):  # read-only
        sqlite3.connect(tmp_path / "pre.db").execute("INSERT INTO events (entry_id, kind) VALUES ('x', 'recorded')")
