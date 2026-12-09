"""The line (piece 3a.1; VERDICT-0.6 section 3, D8 point 6): the trigger and the backstop of a window.

    from window.line import gate, crossed, size
    past, out = gate(ev, {"main": 133532, "helper": 128708, "note": "<job>/handover.md"}, log_dir, cli="sh .../ctree.sh")

The window's size is the last model call's input + cache read + cache creation, read from the session's own
transcript (a helper's from its own file under `<session>/subagents/`). At or past the line every act is refused but
the hand-over, as kit v1's `kit-window-ceiling` does (RULES.md K7): for a main session, writing the note file
(`note`), committing (git status, diff, log, show, add, commit, rev-parse; cd) and filing through the store's command
(`<cli> file <path>`, 2.8's form, or `echo '<json>' | <cli> file`;
the entry file a Write outside the clone `root` holding one JSON object
with the `file` command's fields and an entry kind); a helper may only return its result (every tool refused). Each act past the line is
one line of `<log_dir>/line.jsonl`; `crossed(log_dir, session)` is what the relay reads.
"""
from __future__ import annotations

import datetime as dt
import json
import os
import re

LINE = {"main": 133_532, "helper": 128_708}   # VERDICT-0.6 section 3: W* = F + sqrt(2Rg), routing.json's constants
LOG = "line.jsonl"
WRITE_TOOLS = ("Write", "Edit", "MultiEdit", "NotebookEdit")
_SEG = re.compile(r"&&|\|\||;|\||\n")
_OK = re.compile(r"^(cd(\s+\S+)?|git(\s+-C\s+\S+)?\s+(status|diff|log|show|add|commit|rev-parse)\b.*)$", re.S)
_UNSAFE = re.compile(r"[>`<]|\$\(")


def size(path):
    """The window's size in tokens from the transcript at `path`, or None before the first call."""
    last = None
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            for raw in f:
                if '"usage"' not in raw:
                    continue
                try:
                    d = json.loads(raw)
                except ValueError:
                    continue
                if d.get("type") != "assistant" or d.get("isSidechain"):
                    continue
                u = (d.get("message") or {}).get("usage")
                if isinstance(u, dict):
                    last = u
    except (OSError, TypeError):
        return None
    if last is None:
        return None
    return sum(int(last.get(k) or 0) for k in ("input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens"))


def transcript_of(ev):
    """The transcript of the window that makes the call: a helper's own file, else the session's."""
    tp, agent = ev.get("transcript_path") or "", ev.get("agent_id")
    if not agent:
        return tp
    if tp.endswith(f"agent-{agent}.jsonl"):
        return tp
    return os.path.join(tp[:-len(".jsonl")] if tp.endswith(".jsonl") else tp, "subagents", f"agent-{agent}.jsonl")


def _same(p, note, cwd):
    if not p or not note:
        return False
    return os.path.realpath(os.path.join(cwd or "/", p)) == os.path.realpath(note)


def entry_fields():
    """The `file` command's fields (hook/place.py's own set; imported late so the host can import this module)."""
    from hook.place import ALLOWED
    return ALLOWED


def _entry_ok(ti, root):
    """A Write of one entry for 2.8's filing form: outside the clone, one JSON object, fields the `file` command takes,
    a kind the gate takes."""
    p = ti.get("file_path")
    if not p or not root or not os.path.isabs(p):
        return False
    r, f = os.path.realpath(root), os.path.realpath(p)
    if f == r or f.startswith(r.rstrip(os.sep) + os.sep):
        return False
    try:
        d = json.loads(ti.get("content") or "")
    except ValueError:
        return False
    from lookup import ENTRY_KINDS
    return isinstance(d, dict) and d.get("kind") in ENTRY_KINDS and set(d) <= entry_fields()


def _command_ok(cmd, cli):
    if not isinstance(cmd, str) or not cmd.strip():
        return False
    if cli:   # the store's filing command, alone: one quoted JSON piped into it (its text may hold any character)
        c = re.escape(cli.strip())
        if re.fullmatch(rf"\s*{c}\s+file(\s+[^\s;&|<>`$]+)?\s*", cmd) or \
                re.fullmatch(rf"\s*echo\s+'[^']*'\s*\|\s*{c}\s+file\s*", cmd):
            return True
    if _UNSAFE.search(cmd):
        return False
    return all(_OK.match(s.strip()) for s in _SEG.split(cmd) if s.strip())


def allowed(ev, note, cli=None, helper=False, root=None):
    """Whether the call is part of the hand-over."""
    if helper:
        return False
    tool, ti = ev.get("tool_name"), ev.get("tool_input") or {}
    if tool in WRITE_TOOLS:
        return _same(ti.get("file_path") or ti.get("notebook_path"), note, ev.get("cwd")) or \
            (tool == "Write" and _entry_ok(ti, root))
    if tool == "Bash":
        return _command_ok(ti.get("command"), cli)
    return False


def reason(w, ln, note, helper):
    if helper:
        return (f"[session tree] This helper's window is at {w:,} tokens, past its line of {ln:,}. No tool runs now: "
                "return your result as your final message.")
    return (f"[session tree] This window is at {w:,} tokens, past its line of {ln:,}. Only the hand-over runs now:\n"
            "1. commit finished work (git add, git commit; nothing else);\n"
            f"2. write the step in flight to {note}, exactly these lines, each one line:\n"
            "   step: <the step you were doing>\n   next: <the first thing the next window should do>\n"
            "   files: <the files it touches, comma-separated>   (optional)\n"
            "3. stop: end your turn with a one-line summary. A program starts a fresh window with the hand-over packet.")


def gate(ev, cfg, log_dir, cli=None, now=None, root=None):
    """(past the line, the hook's output or None). `cfg`: {"main", "helper", "note"}; missing lines are LINE's."""
    helper = bool(ev.get("agent_id"))
    kind = "helper" if helper else "main"
    w = size(transcript_of(ev))
    ln = int((cfg or {}).get(kind) or LINE[kind])
    if w is None or w < ln:
        return False, None
    note = (cfg or {}).get("note")
    ok = allowed(ev, note, cli, helper, root)
    rec = {"t": (now or dt.datetime.now(dt.timezone.utc)).isoformat(timespec="milliseconds"),
           "session": ev.get("session_id"), "agent": ev.get("agent_id"), "kind": kind, "window": w, "line": ln,
           "tool": ev.get("tool_name"), "allowed": ok}
    os.makedirs(log_dir, exist_ok=True)
    with open(os.path.join(log_dir, LOG), "a", encoding="utf-8") as f:
        f.write(json.dumps(rec, sort_keys=True) + "\n")
    if ok:
        return True, None
    return True, {"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny",
                                         "permissionDecisionReason": reason(w, ln, note, helper)}}


def crossed(log_dir, session):
    """Whether the main window of `session` reached its line (a record in line.jsonl)."""
    try:
        with open(os.path.join(log_dir, LOG), encoding="utf-8") as f:
            for raw in f:
                try:
                    r = json.loads(raw)
                except ValueError:
                    continue
                if r.get("session") == session and r.get("kind") == "main":
                    return True
    except OSError:
        pass
    return False
