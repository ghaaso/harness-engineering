"""ingest.py without models: runner extraction, the session excerpt, and the gate on a tiny repo with stub draft and review.

    uv run --python 3.12 --with pytest pytest -q scripts/test_ingest.py
"""

import json
import subprocess
import sys
from pathlib import Path

import pytest

sys.path[:0] = [str(Path(__file__).resolve().parent), str(Path(__file__).resolve().parents[1] / "memory")]
import ingest  # noqa: E402
import mem  # noqa: E402

PYTHON = str(Path(__file__).resolve().parents[1] / "clinic-lite" / ".venv" / "bin" / "python")
UPHELD = lambda entry, diff, model: {"verdict": "upheld", "reason": "ok", "model": model, "usage": None}  # noqa: E731
LESSON = {"usable": True, "why_not": "", "cause": "add() subtracts", "fix": "use + in add()",
          "failed_approaches": [{"approach": "abs() of the result", "why_failed": "still wrong for 1 + 2"}]}


def test_runner_script_keeps_only_runners_and_plain_filters():
    s = ingest.runner_script('cd /x/wt && export PATH=/a:$PATH && npx jest src/a 2>&1 | grep -E "Tests:|FAIL" | head -5;'
                             ' git push origin main; rm -rf build; sed -i "" s/a/b/ f.ts; echo "$(npx tsc)"')
    assert s == 'export PATH="/a:$PATH"\nnpx jest src/a 2>&1 | grep -E \'Tests:|FAIL\' | head -5'
    s = ingest.runner_script("(npx tsc --noEmit -p tsconfig.json 2>/dev/null | tail -3; echo done) & npx vitest run x | xargs rm")
    assert s == "npx tsc --noEmit -p tsconfig.json 2>&1 | tail -3\nnpx vitest run x 2>&1"
    assert ingest.runner_script(f"{PYTHON} -m pytest -q t.py | tail -2").startswith(PYTHON)
    assert ingest.runner_script("NODE_OPTIONS=--x caffeinate -i timeout 60 npx jest a") == 'export NODE_OPTIONS="--x"\nnpx jest a 2>&1'
    for none in ("git commit -m x && ls", "sed -i '' s/a/b/ f.ts", "export PATH=/a", "xargs npx eslint < files", "echo 'x"):
        assert ingest.runner_script(none) is None, none


def test_span_text_reads_only_real_turns_in_the_span(tmp_path):
    recs = [{"type": "user", "message": {"content": "before the span"}},
            {"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "Bash", "input": {"command": "npx jest"}}]}},
            {"type": "api-request-blob", "message": {"content": [{"type": "text", "text": "a copy"}]}},
            {"type": "user", "message": {"content": [{"type": "tool_result", "is_error": True, "content": "x" * 5000}]}},
            {"type": "assistant", "message": {"content": [{"type": "text", "text": "token=abcd1234efgh"}]}},
            {"type": "user", "message": {"content": "after the span"}}]
    path = tmp_path / "s.jsonl"
    path.write_text("".join(json.dumps(r) + "\n" for r in recs))
    text = ingest.span_text(str(path), 2, 5)
    assert "[Bash]" in text and "[result error]" in text and "3000 more characters" in text
    assert "before" not in text and "after" not in text and "a copy" not in text and "abcd1234efgh" not in text
    assert len(ingest.span_text(str(path), 2, 5, limit=1000)) < 1100


def git(repo, *args):
    return subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True, check=True).stdout.strip()


@pytest.fixture
def repo(tmp_path):
    r = tmp_path / "proj"
    r.mkdir()
    git(r, "init", "-q", "-b", "main")
    git(r, "config", "user.email", "t@t")
    git(r, "config", "user.name", "t")
    (r / "test_calc.py").write_text("from calc import add\n\ndef test_add():\n    assert add(1, 2) == 3\n")
    (r / "calc.py").write_text("def add(a, b):\n    return a - b\n")
    git(r, "add", ".")
    git(r, "commit", "-qm", "bug")
    (r / "calc.py").write_text("def add(a, b):\n    return a + b\n")
    git(r, "commit", "-qam", "fix")
    (r / "README").write_text("docs\n")
    git(r, "add", ".")
    git(r, "commit", "-qm", "docs")
    return r


def a_find(repo, commit_rev, find_id):
    command = f"cd {repo} && {PYTHON} -m pytest -q -p no:cacheprovider test_calc.py 2>&1 | tail -15; git status"
    script = ingest.runner_script(command)
    out = subprocess.run(["bash", "-c", script], cwd=repo, capture_output=True, text=True).stdout
    sha = git(repo, "rev-parse", commit_rev) if commit_rev else None
    return {"id": find_id, "project": "proj", "path": "", "span": [1, 1], "session_id": "s", "agent": None,
            "cwd": str(repo), "started": "2026-10-01T00:00:00Z", "solved": "2026-10-01T00:05:00Z", "hard": ["attempts"],
            "check": f"{repo} :: pytest test_calc.py", "first_error": {"command": command, "output": out},
            "commit": sha and {"sha": sha[:8], "folder": str(repo), "subject": "x"}}


def test_gate_verifies_with_a_control_pair_and_seeds_without(repo, tmp_path, monkeypatch):
    git(repo, "checkout", "-q", "HEAD~2")  # the find's error is from the buggy code
    finds = {"fixed": a_find(repo, "main", "f1"), "none": a_find(repo, None, "f2"), "docs": a_find(repo, "main", "f3")}
    git(repo, "checkout", "-q", "main")
    finds["fixed"]["commit"]["sha"] = git(repo, "rev-parse", "HEAD~1")[:8]  # the fix commit
    assert "1 failed" in finds["fixed"]["first_error"]["output"]
    other = finds["fixed"]["first_error"]["output"].replace("assert -1 == 3", "assert x == 3")
    finds["other"] = {**finds["fixed"], "id": "f5", "first_error": {**finds["fixed"]["first_error"], "output": other}}
    monkeypatch.setattr(ingest, "LESSONS", tmp_path / "lessons")
    store = tmp_path / "s.db"
    mem.connect(store, create=True).close()
    write = lambda find: {"lesson": {**LESSON, "cause": f"add() subtracts ({find['id']})"}, "cost_usd": 0.01}  # noqa: E731
    done = {k: ingest.ingest_one(f, store, write, UPHELD) for k, f in finds.items()}
    assert done["fixed"]["gate"]["status"] == "verified" and done["fixed"]["gate"]["check"] == "control pair checked"
    assert done["none"]["gate"]["status"] == "unverified_seed" and done["none"]["gate"]["check"] == "no commit after the pass"
    # The docs commit's parent already has the fix: the check doesn't fire there, so no control pair.
    assert done["docs"]["gate"]["status"] == "unverified_seed" and "does not fire" in done["docs"]["gate"]["check"]
    # The fix commit's parent fails, but with another error than the find's: no control pair.
    assert done["other"]["gate"]["status"] == "unverified_seed" and "fires with another error" in done["other"]["gate"]["check"]
    db = mem.connect(store, read_only=True)
    rows = dict(db.execute("SELECT status, count(*) FROM entries GROUP BY status").fetchall())
    assert rows == {"verified": 1, "unverified_seed": 3}, rows
    assert ingest.ingest_one(finds["fixed"], store, None, None) == done["fixed"]  # done once; a re-run reads the record
    unusable = {**LESSON, "usable": False, "why_not": "flaky"}
    r = ingest.ingest_one(a_find(repo, None, "f4"), store, lambda f: {"lesson": unusable}, UPHELD)
    assert r["gate"] == {"stored": False, "step": "draft", "reason": "flaky"}
