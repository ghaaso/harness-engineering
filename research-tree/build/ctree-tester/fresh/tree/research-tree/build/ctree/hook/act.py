"""The act's features (J9 step 1's input): a Claude Code hook event made into a lookup `Act`, before the tool runs.

Which events make which act (NOTES-1.2.md, choice 1):
  PreToolUse Read                       -> place (path, range from offset/limit; None = the whole file)
  PreToolUse Grep with a file as path   -> place (the whole file)
  PreToolUse Edit, MultiEdit, Write, NotebookEdit -> edit (path, the new text)
  PreToolUse Bash                       -> command (command, cwd)
  UserPromptSubmit                      -> prompt (text)
  PostToolUseFailure                    -> error (the error text; a Bash call's command)
Anything else, or a path outside the root, makes no act (the event is still logged).
"""
from __future__ import annotations

import os
import posixpath

from lookup import Act

READ_DEFAULT_LIMIT = 2000   # the Read tool's own default number of lines (its tool description)
WRITE_TOOLS = ("Edit", "MultiEdit", "Write", "NotebookEdit")
READ_TOOLS = ("Read", "Grep", "Glob")


def rel(path, root, cwd=None):
    """`path` relative to `root` (POSIX), or None when it lies outside it."""
    if not path:
        return None
    p = path if path.startswith("/") else posixpath.join(cwd or root, path)
    p = posixpath.normpath(p)
    r = posixpath.normpath(root)
    if p == r:
        return None
    return p[len(r) + 1:] if p.startswith(r + "/") else None


def read_range(ti):
    """The lines a Read asks for, (first, last) inclusive, or None for the whole file."""
    off, lim = ti.get("offset"), ti.get("limit")
    if off is None and lim is None:
        return None
    first = max(1, int(off or 1))
    return first, first + max(1, int(lim or READ_DEFAULT_LIMIT)) - 1


def edit_text(tool, ti):
    if tool == "Write":
        return ti.get("content") or ""
    if tool == "NotebookEdit":
        return ti.get("new_source") or ""
    if tool == "MultiEdit":
        return "\n".join(e.get("new_string") or "" for e in ti.get("edits") or ())
    return ti.get("new_string") or ""


def target(tool, ti):
    return ti.get("notebook_path") if tool == "NotebookEdit" else ti.get("file_path") or (
        ti.get("path") if tool == "Grep" else None)


def act_of(ev, root, now):
    """The Act for a hook event `ev` (the hook's JSON, a dict), or None. root: the repository root, absolute."""
    name, tool, ti, cwd = ev.get("hook_event_name"), ev.get("tool_name"), ev.get("tool_input") or {}, ev.get("cwd")
    if name == "UserPromptSubmit":
        return Act("prompt", root, now, text=ev.get("prompt") or "")
    if name == "PostToolUseFailure":
        err = ev.get("error") if isinstance(ev.get("error"), str) else str(ev.get("tool_response") or "")
        return Act("error", root, now, text=err, command=ti.get("command") if tool == "Bash" else None,
                   cwd=cwd if tool == "Bash" else None)
    if name != "PreToolUse":
        return None
    if tool == "Bash":
        if rel(cwd, root) is None and posixpath.normpath(cwd or "/") != posixpath.normpath(root):
            return None
        return Act("command", root, now, command=ti.get("command") or "", cwd=cwd)
    p = rel(target(tool, ti), root, cwd)
    if p is None:
        return None
    if tool == "Read":
        return Act("place", root, now, path=p, range=read_range(ti))
    if tool == "Grep":
        return Act("place", root, now, path=p) if os.path.isfile(os.path.join(root, p)) else None
    if tool in WRITE_TOOLS:
        return Act("edit", root, now, path=p, text=edit_text(tool, ti))
    return None
