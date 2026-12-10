"""The session's context (piece 2.3b, unit ct-session-ctx): `start` from the state file and the earlier Bash calls from
the transcript. Hand-made files. Each test names the wrong version it catches."""
import json

from hook import Config
from hook.fixture import t_tool_use, write_jsonl
from hook.session import context


def line(name, inp, cwd=None, tuid="tu", **kw):
    d = t_tool_use(name, inp)
    d["message"]["content"][0]["id"] = tuid
    d.update(kw)
    if cwd:
        d["cwd"] = cwd
    return d


def cfg(tmp_path, state=None):
    p = None
    if state is not None:
        p = tmp_path / "state.json"
        p.write_text(json.dumps(state))
    return Config(root="/r", map="m", store="s", log_dir="l", state=str(p) if p else None)


def test_start_is_the_last_sessions_and_missing_state_gives_none(tmp_path):
    """Wrong versions: the first session's start; an error where there is no state file."""
    st = {"sessions": [{"n": 1, "start": "aaa"}, {"n": 2, "start": "bbb"}]}
    assert context(cfg(tmp_path, st), {})["start"] == "bbb"
    assert context(cfg(tmp_path), {})["start"] is None
    assert context(Config(root="/r", map="m", store="s", log_dir="l", state=str(tmp_path / "none.json")), {})["start"] is None


def test_history_is_the_earlier_bash_calls_with_their_folders_not_this_one_not_a_sub_agents(tmp_path):
    """Wrong versions: Edits listed; the act's own call listed; a sub-agent's call listed; the folder lost."""
    tr = write_jsonl(tmp_path / "t.jsonl", [
        line("Bash", {"command": "uv run pytest memory"}, "/r/work/memory-bench", "a"),
        line("Edit", {"file_path": "/r/x"}, None, "b"),
        line("Bash", {"command": "ls"}, "/r", "c", isSidechain=True),
        line("Bash", {"command": "git status"}, None, "d"),
        line("Bash", {"command": "rm x"}, "/r", "now")])
    h = context(cfg(tmp_path), {"transcript_path": tr, "tool_use_id": "now", "cwd": "/r/e"})["history"]
    assert h == [{"command": "uv run pytest memory", "cwd": "/r/work/memory-bench"},
                 {"command": "git status", "cwd": "/r/e"}]
    assert context(cfg(tmp_path), {"transcript_path": str(tmp_path / "gone")})["history"] == []
