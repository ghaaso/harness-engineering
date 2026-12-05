"""The window's manifest from the session's own transcript (D5 point 6; J3). Hand-made transcript lines."""
from hook.fixture import (t_compact, t_context, t_edit_result, t_prompt, t_read_result, t_result, t_tool_use,
                          write_jsonl)
from hook.manifest import marker, read_window

R = "/r/proj"


def test_places_deliveries_and_edits_of_the_window(tmp_path):
    tr = write_jsonl(tmp_path / "t.jsonl", [
        t_prompt("start"),
        t_tool_use("Read", {"file_path": f"{R}/pkg/a.py"}),
        t_read_result(f"{R}/pkg/a.py"),
        t_context("some delivery\n" + marker(["e1", "e2"], ["pkg/b.py#function:beta"])),
        t_read_result("/elsewhere/x.py"),
        t_edit_result(f"{R}/pkg/c.py", 10, 3),
        {"type": "user", "message": {"content": [{"type": "tool_result", "is_error": True,
                                                   "content": "PreToolUse:Edit hook error: Refused ... "
                                                   + marker(["r9"])}]}},
    ])
    w = read_window(tr, R)
    assert w.manifest.places == {"pkg/a.py", "pkg/c.py"}
    assert w.manifest.entries == {"e1", "e2", "r9"}
    assert w.manifest.spans == {"pkg/b.py#function:beta"}
    assert w.edits == {"pkg/c.py": [(10, 12)]}


def test_a_compaction_starts_a_new_window(tmp_path):
    """Wrong version caught: the manifest read over the whole file, so nothing is delivered again after a
    compaction although the window no longer holds it."""
    tr = write_jsonl(tmp_path / "t.jsonl", [
        t_read_result(f"{R}/pkg/a.py"), t_context(marker(["e1"])), t_compact(),
        t_read_result(f"{R}/pkg/b.py"), t_context(marker(["e2"])),
    ])
    w = read_window(tr, R)
    assert w.manifest.places == {"pkg/b.py"} and w.manifest.entries == {"e2"}


def test_recent_text_starts_at_the_last_prompt(tmp_path):
    tr = write_jsonl(tmp_path / "t.jsonl", [
        t_prompt("old prompt about fn_01"), t_tool_use("Grep", {"pattern": "fn_02"}), t_result("pkg/big.py:12:x"),
        t_prompt("new prompt about fn_03"), t_prompt("<meta>", meta=True),
        t_tool_use("Grep", {"pattern": "fn_04"}), t_result("pkg/big.py:22:y"),
    ])
    text = "\n".join(read_window(tr, R).named)
    assert "fn_03" in text and "fn_04" in text and "pkg/big.py:22:" in text
    assert "fn_01" not in text and "fn_02" not in text and "<meta>" not in text


def test_no_transcript_is_an_empty_window(tmp_path):
    for p in (None, str(tmp_path / "missing.jsonl")):
        w = read_window(p, R)
        assert not w.manifest.places and not w.manifest.entries and w.named == [] and w.lines == 0
