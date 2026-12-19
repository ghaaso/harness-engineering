"""A session's context for the checks that need it (piece 2.3b, unit ct-session-ctx; JOB.md section 8 item 2,
BINDING.md section 2 item 2):

    from hook.session import context
    ctx = context(cfg, ev)    # {"start": <commit the session began at or None>, "history": [{"command", "cwd"}, ...]}

`start` is the last session's `start` in the job's state file (`Config.state`; None when there is none). `history` is
the session's Bash calls before this act, read from the transcript (`ev["transcript_path"]`) in order: each with its
command and its working folder (the line's `cwd`, else the event's). The call being made now is not in it (matched by
`ev["tool_use_id"]`), and calls of a sub-agent (isSidechain) are not. This is the `session` argument of
newkinds.fires_new in dry/tools; hook.refuse takes it as a keyword `session` when its `refusal` has one.
"""
from __future__ import annotations

import json


def start_of(cfg):
    try:
        with open(cfg.state, encoding="utf-8") as f:
            return (json.load(f).get("sessions") or [{}])[-1].get("start")
    except (OSError, TypeError, ValueError, IndexError, AttributeError):
        return None


def history(path, now_id=None, cwd=None):
    out = []
    try:
        with open(path, encoding="utf-8") as f:
            for line in f:
                if '"tool_use"' not in line:
                    continue
                try:
                    d = json.loads(line)
                except ValueError:
                    continue
                if d.get("type") != "assistant" or d.get("isSidechain"):
                    continue
                for b in (d.get("message") or {}).get("content") or ():
                    if isinstance(b, dict) and b.get("type") == "tool_use" and b.get("name") == "Bash" \
                            and b.get("id") != now_id:
                        out.append({"command": (b.get("input") or {}).get("command") or "", "cwd": d.get("cwd") or cwd})
    except (OSError, TypeError):
        pass
    return out


def context(cfg, ev) -> dict:
    return {"start": start_of(cfg) if getattr(cfg, "state", None) else None,
            "history": history(ev.get("transcript_path"), ev.get("tool_use_id"), ev.get("cwd"))}
