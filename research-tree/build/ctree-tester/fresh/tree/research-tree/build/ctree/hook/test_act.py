"""The act's features: which hook event makes which Act (hand-made events, no repository needed but the root)."""
from hook.act import act_of
from hook.fixture import NOW, event

R = "/r/proj"


def a(name, tool=None, ti=None, **kw):
    return act_of(event(name, tool, ti, root=R, **kw), R, NOW)


def test_reads_writes_commands_prompts_errors():
    x = a("PreToolUse", "Read", {"file_path": f"{R}/pkg/a.py"})
    assert (x.kind, x.path, x.range) == ("place", "pkg/a.py", None)
    assert a("PreToolUse", "Read", {"file_path": f"{R}/pkg/a.py", "offset": 10, "limit": 5}).range == (10, 14)
    assert a("PreToolUse", "Read", {"file_path": f"{R}/pkg/a.py", "limit": 5}).range == (1, 5)
    assert a("PreToolUse", "Read", {"file_path": f"{R}/pkg/a.py", "offset": 7}).range == (7, 2006)
    e = a("PreToolUse", "Edit", {"file_path": f"{R}/pkg/a.py", "old_string": "o", "new_string": "def beta():"})
    assert (e.kind, e.path, e.text) == ("edit", "pkg/a.py", "def beta():")
    m = a("PreToolUse", "MultiEdit", {"file_path": f"{R}/b.py", "edits": [{"new_string": "x1"}, {"new_string": "x2"}]})
    assert m.text == "x1\nx2"
    assert a("PreToolUse", "Write", {"file_path": f"{R}/n.py", "content": "c"}).text == "c"
    c = a("PreToolUse", "Bash", {"command": "pytest -q"}, cwd=f"{R}/pkg")
    assert (c.kind, c.command, c.cwd) == ("command", "pytest -q", f"{R}/pkg")
    assert a("UserPromptSubmit", prompt="fix alpha").text == "fix alpha"
    err = a("PostToolUseFailure", "Bash", {"command": "make"}, error="Error: boom")
    assert (err.kind, err.text, err.command) == ("error", "Error: boom", "make")


def test_outside_the_root_and_unknown_tools_make_no_act():
    assert a("PreToolUse", "Read", {"file_path": "/etc/hosts"}) is None
    assert a("PreToolUse", "Read", {"file_path": "/r/projX/a.py"}) is None      # a sibling with the root as prefix
    assert a("PreToolUse", "Bash", {"command": "ls"}, cwd="/tmp") is None
    assert a("PreToolUse", "WebFetch", {"url": "x"}) is None
    assert a("PostToolUse", "Read", {"file_path": f"{R}/a.py"}) is None
    r = a("PreToolUse", "Read", {"file_path": "pkg/a.py"}, cwd=f"{R}")           # relative to cwd
    assert r.path == "pkg/a.py"
