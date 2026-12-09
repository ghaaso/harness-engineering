"""The three arms of 3a.4, one config value apart (piece 3a.1): the run's `window` key.

    from window.arms import apply
    spec = apply({"window": "line", "note": "<run>/job/handover.md"}, env, settings, hook)
    spec["env"], spec["settings"], spec["hook"], spec["relay"]

  stock    as shipped: every compaction variable removed from the session's environment; settings and hook unchanged;
           no relay. Claude Code 2.1.328 then compacts Sonnet 5.5 at 980,000 - 13,000 = 967,000 tokens (probe: the debug
           log's effectiveWindow=980000).
  compact  the same, plus CLAUDE_CODE_AUTO_COMPACT_WINDOW = compact_window(133,532) = 166,532: the platform's threshold
           is the window less min(max output, 20,000) less 13,000 (the installed code's LY and QQ), so it compacts at
           the first call boundary at or past 133,532 (probe: effectiveWindow=146532, level=compact). No relay.
  line     DISABLE_COMPACT=1 (auto and manual compaction off for this process only); the hook's `line` key
           ({"main", "helper", "note"}) so that past the line only the hand-over runs; every PreToolUse hook entry's
           matcher widened to "*" (the line must see every tool); the relay replaces the window at its line.
Optional run keys, read by the line arm only: `line_main`, `line_helper` (default window.line.LINE), `note`.
Nothing here writes a file: the caller passes the env to the process, the settings to `--settings`, the hook config
to the daemon. The user's settings, ~/.claude.json and any project's .claude/ are never touched.
"""
from __future__ import annotations

import copy

from .line import LINE

ARMS = ("stock", "compact", "line")
COMPACT_VARS = ("DISABLE_COMPACT", "DISABLE_AUTO_COMPACT", "CLAUDE_CODE_AUTO_COMPACT_WINDOW",
                "CLAUDE_AUTOCOMPACT_PCT_OVERRIDE", "CLAUDE_CODE_BLOCKING_LIMIT_OVERRIDE")
OUTPUT_RESERVE = 20_000   # Claude Code 2.1.328: min(the model's max output, 20,000) comes off the window
BUFFER = 13_000           # and 13,000 more: the threshold


def compact_window(at):
    """The CLAUDE_CODE_AUTO_COMPACT_WINDOW value whose threshold is `at` tokens (at least 100,000 is accepted)."""
    return int(at) + OUTPUT_RESERVE + BUFFER


def apply(run, env, settings, hook):
    arm = run.get("window")
    if arm not in ARMS:
        raise ValueError("run['window'] must be one of %s, not %r" % (ARMS, arm))
    env = {k: v for k, v in dict(env).items() if k not in COMPACT_VARS}
    settings, hook = copy.deepcopy(settings), dict(hook)
    if arm == "compact":
        env["CLAUDE_CODE_AUTO_COMPACT_WINDOW"] = str(compact_window(LINE["main"]))
    if arm == "line":
        if not run.get("note"):
            raise ValueError("the line arm needs run['note'], the path of the hand-over note")
        env["DISABLE_COMPACT"] = "1"
        hook["line"] = {"main": int(run.get("line_main") or LINE["main"]),
                        "helper": int(run.get("line_helper") or LINE["helper"]), "note": run["note"]}
        for h in (settings.get("hooks") or {}).get("PreToolUse") or ():
            h["matcher"] = "*"
    return {"arm": arm, "env": env, "settings": settings, "hook": hook, "relay": arm == "line"}
