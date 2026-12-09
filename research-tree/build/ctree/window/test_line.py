"""The line (piece 3a.1, unit ct-line): the window's size from the session's own transcript, every act past the line
refused but the hand-over, each crossing logged, and the hook calling it from its PreToolUse event. Hand-made
transcripts; run in ctree-counts:1 with in-image.sh. Each test names the wrong version it catches."""
import json
import os

import pytest

from window import line

LINES = {"main": 1000, "helper": 800}


def usage(i, cr, cc, sidechain=False, mid="m"):
    d = {"type": "assistant", "message": {"id": mid, "usage": {"input_tokens": i, "cache_read_input_tokens": cr,
                                                                "cache_creation_input_tokens": cc, "output_tokens": 999}}}
    if sidechain:
        d["isSidechain"] = True
    return d


def write(path, rows):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        for r in rows:
            f.write(json.dumps(r) + "\n")
    return str(path)


def ev(tmp_path, tool, ti, transcript, agent=None, sid="s1"):
    d = {"session_id": sid, "hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": ti,
         "transcript_path": transcript, "cwd": str(tmp_path / "clone")}
    if agent:
        d["agent_id"] = agent
    return d


def cfg(tmp_path, **kw):
    d = dict(LINES, note=str(tmp_path / "job" / "handover.md"))
    d.update(kw)
    return d


def records(tmp_path):
    p = tmp_path / "log" / "line.jsonl"
    return [json.loads(x) for x in p.read_text().splitlines()] if p.exists() else []


# ---- the size

def test_size_is_the_last_calls_input_plus_cache_read_plus_cache_creation(tmp_path):
    """Wrong versions caught: summing every call; output tokens counted; input alone."""
    t = write(tmp_path / "t.jsonl", [usage(5, 100, 50, mid="a"), {"type": "user"}, usage(2, 600, 40, mid="b")])
    assert line.size(t) == 642


def test_size_skips_a_sub_agents_lines_in_the_main_transcript(tmp_path):
    """Wrong version caught: a helper's (sidechain) usage read as the main window's."""
    t = write(tmp_path / "t.jsonl", [usage(2, 600, 40), usage(1, 5000, 0, sidechain=True)])
    assert line.size(t) == 642


def test_no_usage_yet_is_no_size(tmp_path):
    assert line.size(write(tmp_path / "t.jsonl", [{"type": "user"}])) is None
    assert line.size(str(tmp_path / "missing.jsonl")) is None


def test_a_helpers_size_comes_from_its_own_transcript(tmp_path):
    """Wrong version caught: a helper judged by its parent's window (the event's transcript_path is the parent's)."""
    t = write(tmp_path / "p" / "s1.jsonl", [usage(0, 100, 0)])
    write(tmp_path / "p" / "s1" / "subagents" / "agent-abc.jsonl", [usage(0, 900, 0)])
    assert line.transcript_of({"transcript_path": t, "agent_id": "abc"}).endswith("subagents/agent-abc.jsonl")
    past, out = line.gate(ev(tmp_path, "Read", {"file_path": "x"}, t, agent="abc"), cfg(tmp_path), str(tmp_path / "log"))
    assert past and out["hookSpecificOutput"]["permissionDecision"] == "deny"        # 900 >= helper line 800
    past, out = line.gate(ev(tmp_path, "Read", {"file_path": "x"}, t), cfg(tmp_path), str(tmp_path / "log"))
    assert not past and out is None                                                  # parent 100 < 1000


# ---- the gate

def test_below_the_line_everything_passes_and_nothing_is_logged(tmp_path):
    t = write(tmp_path / "t.jsonl", [usage(0, 999, 0)])
    past, out = line.gate(ev(tmp_path, "Bash", {"command": "rm -rf x"}, t), cfg(tmp_path), str(tmp_path / "log"))
    assert (past, out) == (False, None) and records(tmp_path) == []


@pytest.mark.parametrize("tool,ti", [
    ("Read", {"file_path": "a.py"}), ("Grep", {"pattern": "x"}), ("Glob", {"pattern": "*"}),
    ("Edit", {"file_path": "a.py", "old_string": "a", "new_string": "b"}), ("Write", {"file_path": "other.md"}),
    ("Agent", {"prompt": "go"}), ("TodoWrite", {"todos": []}), ("WebFetch", {"url": "u"}), ("ToolSearch", {"query": "q"}),
    ("Bash", {"command": "python -m pytest"}), ("Bash", {"command": "cat a.py"}),
    ("Bash", {"command": "git status && cat a.py"}), ("Bash", {"command": "git commit -m x > /tmp/o"}),
    ("Bash", {"command": "git commit -m \"$(cat notes)\""}), ("Bash", {"command": "git log; sed -n 1p a"}),
    ("Bash", {"command": "git push"}), ("Bash", {"command": "git checkout -- ."}), ("Bash", {"command": "git reset --hard"}),
    ("Bash", {"command": "echo '{}' | sh /x/hook/ctree.sh file; rm -rf x"}),
    ("Bash", {"command": "sh /x/hook/ctree.sh file /tmp/e.json; rm -rf x"}), ("Bash", {"command": "sh /x/hook/ctree.sh show e1"}),
])
def test_past_the_line_no_act_but_the_hand_over_passes(tmp_path, tool, ti):
    """Wrong versions caught: a gate on writes only (reads grow the window too); one on known tools only; a Bash
    allow-list by first word (git status && cat ...); redirection or command substitution let through; any git; the
    filing command as a prefix (anything chained after it)."""
    t = write(tmp_path / "t.jsonl", [usage(0, 1000, 0)])                        # exactly at the line: past it
    past, out = line.gate(ev(tmp_path, tool, ti, t), cfg(tmp_path), str(tmp_path / "log"), cli="sh /x/hook/ctree.sh")
    assert past
    o = out["hookSpecificOutput"]
    assert o["permissionDecision"] == "deny" and "handover.md" in o["permissionDecisionReason"]
    assert "1,000" in o["permissionDecisionReason"]


@pytest.mark.parametrize("tool,ti", [
    ("Write", {"file_path": "JOB/handover.md", "content": "step: x\nnext: y\n"}),
    ("Edit", {"file_path": "JOB/handover.md", "old_string": "a", "new_string": "b"}),
    ("Bash", {"command": "git add -A && git commit -q -m 'P2: half done'"}),
    ("Bash", {"command": "git status --short"}), ("Bash", {"command": "cd CLONE && git diff --stat"}),
    ("Bash", {"command": "git -C CLONE log --oneline -3"}),
    ("Bash", {"command": "sh /x/hook/ctree.sh file"}), ("Bash", {"command": "sh /x/hook/ctree.sh file /tmp/e1.json"}),
    ("Bash", {"command": "echo '{\"kind\": \"fact\", \"claim\": \"a > b\"}' | sh /x/hook/ctree.sh file"}),
])
def test_past_the_line_the_hand_over_passes(tmp_path, tool, ti):
    """Wrong version caught: a line that refuses everything (the session could not hand over)."""
    t = write(tmp_path / "t.jsonl", [usage(0, 5000, 0)])
    ti = json.loads(json.dumps(ti).replace("JOB", str(tmp_path / "job")).replace("CLONE", str(tmp_path / "clone")))
    past, out = line.gate(ev(tmp_path, tool, ti, t), cfg(tmp_path), str(tmp_path / "log"), cli="sh /x/hook/ctree.sh")
    assert past and out is None


def test_the_note_is_matched_by_its_resolved_path(tmp_path):
    """Wrong version caught: a name match (any handover.md anywhere passes)."""
    t = write(tmp_path / "t.jsonl", [usage(0, 5000, 0)])
    rel_ok = os.path.relpath(tmp_path / "job" / "handover.md", tmp_path / "clone")
    assert line.gate(ev(tmp_path, "Write", {"file_path": rel_ok}, t), cfg(tmp_path), str(tmp_path / "log"))[1] is None
    out = line.gate(ev(tmp_path, "Write", {"file_path": "handover.md"}, t), cfg(tmp_path), str(tmp_path / "log"))[1]
    assert out["hookSpecificOutput"]["permissionDecision"] == "deny"


def test_a_helper_past_its_line_may_only_return(tmp_path):
    """Wrong version caught: the main session's hand-over acts allowed to a helper (it has no note to write)."""
    t = write(tmp_path / "p" / "s1.jsonl", [usage(0, 10, 0)])
    write(tmp_path / "p" / "s1" / "subagents" / "agent-h.jsonl", [usage(0, 800, 0)])
    past, out = line.gate(ev(tmp_path, "Write", {"file_path": str(tmp_path / "job" / "handover.md")}, t, agent="h"),
                          cfg(tmp_path), str(tmp_path / "log"))
    assert past and "return" in out["hookSpecificOutput"]["permissionDecisionReason"]


def test_every_act_past_the_line_is_logged_with_its_size_and_outcome(tmp_path):
    """Wrong version caught: only the first crossing logged (the relay and the counts read every one)."""
    t = write(tmp_path / "t.jsonl", [usage(0, 1200, 0)])
    log = str(tmp_path / "log")
    line.gate(ev(tmp_path, "Read", {"file_path": "a"}, t), cfg(tmp_path), log)
    line.gate(ev(tmp_path, "Write", {"file_path": str(tmp_path / "job" / "handover.md")}, t), cfg(tmp_path), log)
    r = records(tmp_path)
    assert [(x["tool"], x["allowed"], x["window"], x["line"], x["kind"], x["session"]) for x in r] == [
        ("Read", False, 1200, 1000, "main", "s1"), ("Write", True, 1200, 1000, "main", "s1")]
    assert line.crossed(log, "s1") and not line.crossed(log, "s2")


def test_crossed_reads_the_main_session_only(tmp_path):
    """Wrong version caught: a helper's crossing read as its parent's (the relay would replace a window that has room)."""
    t = write(tmp_path / "p" / "s1.jsonl", [usage(0, 10, 0)])
    write(tmp_path / "p" / "s1" / "subagents" / "agent-h.jsonl", [usage(0, 900, 0)])
    line.gate(ev(tmp_path, "Read", {"file_path": "a"}, t, agent="h"), cfg(tmp_path), str(tmp_path / "log"))
    assert records(tmp_path) and not line.crossed(str(tmp_path / "log"), "s1")


def test_the_real_lines():
    """VERDICT-0.6 section 3: W* = F + sqrt(2Rg) from routing.json's constants."""
    import math
    assert line.LINE == {"main": 133_532, "helper": 128_708}
    # routing.json holds the unrounded constants; the verdict's rounded ones land within 3 tokens
    assert abs(40_903 + math.sqrt(2 * 1_739_525 * 2_466.3) - line.LINE["main"]) < 3
    assert abs(41_763 + math.sqrt(2 * 1_728_932 * 2_186.1) - line.LINE["helper"]) < 3


# ---- through the hook's own PreToolUse event

def test_the_hook_refuses_past_the_line_before_any_lookup(tmp_path, monkeypatch):
    """Wrong versions caught: the line not wired into the hook; wired after the lookup (a delivery past the line grows
    the window); a hook with the line off (Config.line None) that still refuses."""
    from hook import Config, handle
    from hook.fixture import Spy, make_repo, write_jsonl
    root, mp = make_repo(tmp_path, monkeypatch)
    t = write(tmp_path / "t.jsonl", [usage(0, 2000, 0)])
    st = write_jsonl(tmp_path / "store.jsonl", [])
    ev_ = ev(tmp_path, "Read", {"file_path": f"{root}/pkg/small.py"}, t)
    ev_["cwd"] = root
    on = Config(root=root, map=mp, store=st, log_dir=str(tmp_path / "log"), line=cfg(tmp_path))
    spy = Spy()
    out = handle(ev_, on, deliver=spy)
    assert out["hookSpecificOutput"]["permissionDecision"] == "deny" and spy.calls == []
    rec = json.loads((tmp_path / "log" / "s1.jsonl").read_text().splitlines()[-1])
    assert rec["refused"] == "line"
    off = Config(root=root, map=mp, store=st, log_dir=str(tmp_path / "log2"))
    out = handle(ev_, off, deliver=Spy())
    assert "permissionDecision" not in (out or {}).get("hookSpecificOutput", {})


# ---- 2.8's filing form past the line: the entry file (unit ct-line-entry)

ENTRY = {"kind": "finding", "claim": "slugify cuts at 40", "body": "rule 4", "places": ["textkit.py"]}


def entry_ev(tmp_path, path, content):
    t = write(tmp_path / "t.jsonl", [usage(0, 5000, 0)])
    (tmp_path / "clone").mkdir(exist_ok=True)
    return ev(tmp_path, "Write", {"file_path": str(path), "content": content}, t)


@pytest.mark.parametrize("where,content,ok", [
    ("out", json.dumps(ENTRY), True),
    ("out", json.dumps(dict(ENTRY, supersedes=["e1"], because="newer")), True),
    ("in", json.dumps(ENTRY), False),                                      # an entry file inside the clone
    ("out", "step: x\nnext: y\n", False),                                  # not JSON
    ("out", json.dumps([ENTRY]), False),                                   # not one object
    ("out", json.dumps(dict(ENTRY, kind="essay")), False),                 # a kind the gate refuses
    ("out", json.dumps({"claim": "no kind"}), False),                      # no kind
    ("out", json.dumps(dict(ENTRY, script="rm x")), False),                # a field the file command does not take
    ("out", json.dumps({"name": "pkg", "version": "1"}), False),           # a JSON file that is not an entry
])
def test_past_the_line_an_entry_file_outside_the_clone_may_be_written(tmp_path, where, content, ok):
    """Wrong versions caught: any Write outside the clone (a non-entry file passes); any JSON with a kind (fields the
    file command refuses); the entry check without the place check (a JSON file inside the clone passes)."""
    path = (tmp_path / "scratch" / "e1.json") if where == "out" else (tmp_path / "clone" / "e1.json")
    past, out = line.gate(entry_ev(tmp_path, path, content), cfg(tmp_path), str(tmp_path / "log"),
                          root=str(tmp_path / "clone"))
    assert past and (out is None) == ok
    assert records(tmp_path)[-1]["allowed"] == ok and records(tmp_path)[-1]["tool"] == "Write"


def test_an_entry_file_needs_the_clone_known(tmp_path):
    """Wrong version caught: with no root every path counts as outside the clone."""
    past, out = line.gate(entry_ev(tmp_path, tmp_path / "scratch" / "e1.json", json.dumps(ENTRY)), cfg(tmp_path),
                          str(tmp_path / "log"))
    assert past and out is not None


def test_the_entry_fields_are_the_file_commands_own():
    """Wrong version caught: a copied field list that drifts from hook/place.py's."""
    from hook import place
    assert line.entry_fields() is place.ALLOWED
