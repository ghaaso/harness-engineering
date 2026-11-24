"""Tests for mine.py (step R1) on made-up session files: what counts as a check, a fail, a pass and a hard find.

    uv run --python 3.12 --with pytest pytest -q scripts/test_mine.py
"""

import json
import sqlite3
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(HERE / "scripts"), str(HERE / "memory")]

import mine  # noqa: E402


class Session:
    """Writes one saved session the way Claude Code does: an assistant tool_use, then a user tool_result."""

    def __init__(self, path: Path, sid: str = "s1", cwd: str = "/r/app"):
        self.path, self.sid, self.cwd, self.n, self.lines = path, sid, cwd, 0, []

    def rec(self, kind: str, content: list, t: str, model: str | None = None) -> None:
        msg = {"role": kind, "content": content, **({"model": model} if model else {})}
        self.lines.append({"type": kind, "message": msg, "timestamp": t, "cwd": self.cwd, "gitBranch": "main",
                           "sessionId": self.sid})

    def bash(self, cmd: str, out: str, error: bool = False, t: str = "2026-11-01T10:00:00Z",
             model: str = "claude-opus-5-5") -> None:
        self.n += 1
        self.rec("assistant", [{"type": "tool_use", "id": f"t{self.n}", "name": "Bash", "input": {"command": cmd}}],
                 t, model)
        self.rec("user", [{"type": "tool_result", "tool_use_id": f"t{self.n}", "content": out, "is_error": error}], t)

    def copy(self, cmd: str, out: str, error: bool) -> None:
        """An `api-request-blob` record: Claude Code re-sending old messages, which must not count as new runs."""
        self.n += 1
        self.lines.append({"type": "api-request-blob", "sessionId": self.sid, "message": {"role": "user", "content": [
            {"type": "tool_use", "id": f"t{self.n}", "name": "Bash", "input": {"command": cmd}},
            {"type": "tool_result", "tool_use_id": f"t{self.n}", "content": out, "is_error": error}]}})

    def edit(self, file: str, t: str = "2026-11-01T10:00:00Z") -> None:
        self.n += 1
        self.rec("assistant", [{"type": "tool_use", "id": f"t{self.n}", "name": "Edit", "input": {"file_path": file}}],
                 t, "claude-opus-5-5")

    def save(self) -> Path:
        self.path.parent.mkdir(parents=True, exist_ok=True)
        self.path.write_text("".join(json.dumps(r) + "\n" for r in self.lines))
        return self.path


def finds(index: Path, hard_only: bool = False) -> list[dict]:
    q = "SELECT body FROM finds" + (" WHERE hard = 1" if hard_only else "") + " ORDER BY started"
    return [json.loads(b) for (b,) in sqlite3.connect(index).execute(q)]


def test_check_key_and_covers():
    assert mine.check_key("cd /r/app && ls; npx jest --ci src/a 2>&1 | grep Tests:", "/x")[0] == "/r/app :: jest src/a"
    assert mine.check_key("WT=/r/wt; cd $WT && .venv/bin/python -m pytest -q", "/x")[0] == "/r/wt :: pytest"
    assert mine.check_key("git status && cat x | head", "/x") is None
    assert mine.check_key("python3 - <<'EOF'\nprint(1)\nEOF", "/x") is None
    assert mine.check_key('python3 -c "import a; a.run() && 1"', "/x") is None
    wide = mine.check_key("npx jest src/a", "/r")[1]
    narrow = mine.check_key('npx jest src/a/x.test.ts -t "one name"', "/r")[1]
    assert mine.covers(wide, narrow) and not mine.covers(narrow, wide)
    assert not mine.covers(mine.check_key("npm run build", "/r")[1], mine.check_key("npm run check", "/r")[1])
    assert not mine.covers(wide, mine.check_key("npx jest src/a", "/other")[1])


def test_mine_finds_marks_and_skips(tmp_path):
    root, index = tmp_path / "projects", tmp_path / "index.db"
    proj = root / "-r-app"

    # Hard by attempts: three failing runs of one check (two of them failed attempts), then a pass and a commit.
    s = Session(proj / "s1.jsonl")
    s.bash("cd /r/app && uv run pytest -q tests 2>&1 | tail -3", "1 failed, 2 passed in 0.1s", t="2026-11-01T10:00:00Z")
    s.edit("/r/app/app.py", t="2026-11-01T10:01:00Z")
    s.bash("pytest tests", "Permission to use Bash has been denied.", error=True, t="2026-11-01T10:02:00Z")
    s.bash("cd /r/app && .venv/bin/pytest tests -x", "Exit code 1\nE   assert 1 == 2\n1 failed in 0.1s", error=True,
           t="2026-11-01T10:03:00Z")
    s.edit("/r/app/app.py", t="2026-11-01T10:04:00Z")
    s.bash("cd /r/app && pytest tests/test_a.py", "Exit code 1\nE   assert 2 == 3", error=True, t="2026-11-01T10:05:00Z")
    s.edit("/r/app/db.py", t="2026-11-01T10:06:00Z")
    s.bash("cd /r/app && pytest tests", "3 passed in 0.1s", t="2026-11-01T10:07:00Z")
    s.bash('cd /r/app && git commit -q -m "Fix a" && git log --oneline -1', "abc1234 Fix a", t="2026-11-01T10:08:00Z")
    # Not hard: one failed attempt only. A red check on purpose and a grep that matched nothing are neither.
    s.bash("npm run lint", "Exit code 1\nerror: unused x", error=True, t="2026-11-01T11:00:00Z")
    s.bash("npm run lint", "Exit code 1\nerror: unused y", error=True, t="2026-11-01T11:00:30Z")
    s.bash("npm run lint", "", t="2026-11-01T11:01:00Z")
    s.bash("git stash && npx jest src/b; git stash pop", "Tests: 1 failed, 2 passed", t="2026-11-01T11:02:00Z")
    s.bash("npx jest src/b", "Tests: 3 passed", t="2026-11-01T11:03:00Z")
    s.bash('npx tsc --noEmit | grep -c "error TS"', "Exit code 1\n0", error=True, t="2026-11-01T11:04:00Z")
    s.bash("npx tsc --noEmit", "", t="2026-11-01T11:05:00Z")
    # Unsolved: a grep filter that hides the result, and a pass of a narrower check than the one that failed.
    s.bash("npx jest src/c", "Exit code 1\nTests: 1 failed", error=True, t="2026-11-01T11:10:00Z")
    s.bash('npx jest src/c 2>&1 | grep -A5 "Details:"', "", t="2026-11-01T11:11:00Z")
    s.bash("npx vitest run src/d", "Exit code 1\n Test Files  1 failed", error=True, t="2026-11-01T11:20:00Z")
    s.bash("npx vitest run src/d/one.test.ts", "Test Files  1 passed", t="2026-11-01T11:21:00Z")
    # Hard by a stronger model; hard as a build (its output holds a secret); a pass 4 hours later is not a solve.
    s.bash("cargo test", "Exit code 101\npanic: boom", error=True, t="2026-11-01T12:00:00Z", model="claude-sonnet-5-5")
    s.bash("cargo test", "ok", t="2026-11-01T12:05:00Z", model="claude-opus-5-5")
    s.bash("npm run build", "Exit code 1\nError: api_key=abcd1234efgh5678 rejected", error=True, t="2026-11-01T13:00:00Z")
    s.bash("npm run build", "built", t="2026-11-01T13:01:00Z")
    s.bash("make test", "Exit code 2\nmake: *** [test] Error 1", error=True, t="2026-11-01T14:00:00Z")
    s.bash("make test", "all good", t="2026-11-01T18:00:00Z")
    s.copy("npm test", "Exit code 1\nfail", error=True)
    s.copy("npm test", "ok", error=False)
    s.save()

    # A memory-bench session and its helper are never read, even though the helper holds a solve.
    bench = Session(proj / "s2.jsonl", sid="s2")
    bench.bash("cd work/memory-bench && scripts/validate.py --all", "ok")
    bench.save()
    helper = Session(proj / "s2" / "subagents" / "agent-a1.jsonl", sid="s2")
    helper.bash("npm test", "Exit code 1\nfail", error=True)
    helper.bash("npm test", "ok")
    helper.save()

    tally = mine.mine(root, index)
    assert (tally["read"], tally["skipped"]) == (1, 2)
    got = {f["check"].split(" :: ")[-1]: f for f in finds(index)}
    assert set(got) == {"pytest tests", "npm run lint", "cargo test", "npm run build"}

    hard = got["pytest tests"]
    assert hard["hard"] == ["attempts"] and len(hard["failed_attempts"]) == 2
    assert hard["first_error"]["output"] == "1 failed, 2 passed in 0.1s"  # word for word
    assert hard["failed_attempts"][0]["edited"] == ["/r/app/app.py"]
    assert hard["passed"]["edited"] == ["/r/app/db.py"]
    assert hard["commit"]["sha"] == "abc1234" and hard["span"][0] < hard["span"][1]
    assert got["npm run lint"]["hard"] == [] and len(got["npm run lint"]["failed_attempts"]) == 1
    assert got["cargo test"]["hard"] == ["stronger_model"]
    assert got["npm run build"]["hard"] == ["build"]
    assert "abcd1234efgh5678" not in index.read_bytes().decode(errors="replace")

    # A re-run reads nothing; a grown file is read again, its old finds keep their ids, and nothing doubles.
    ids = {f["id"] for f in finds(index)}
    assert mine.mine(root, index)["unchanged"] == 3
    s.bash("go test ./...", "Exit code 1\n--- FAIL: TestX\nFAIL\tapp", error=True, t="2026-11-02T09:00:00Z")
    s.bash("go test ./...", "ok  \tapp", t="2026-11-02T09:01:00Z")
    s.save()
    assert mine.mine(root, index)["read"] == 1
    again = finds(index)
    assert len(again) == 5 and ids < {f["id"] for f in again}

    report = mine.report(index)
    assert "-r-app" in report and "3 hard finds" in report and "pytest tests" in report
