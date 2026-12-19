"""The relay (piece 3a.1, D8 point 9 "the keeper that starts successors without anyone typing"; probe 1.0): when a
window ends at its line, a program starts a fresh headless window in the same clone with the hand-over packet as its
first input, and repeats until the job's done check passes or a cap is reached. 3a.4's runner calls it.

    from window.relay import relay
    out = relay(first_prompt, launch=..., crossed=..., packet=..., done=..., cap=4, line=133532)
    out["stop"]      # "done" | "cap" | "ended" (a window ended below its line: not the relay's to replace) | "no_room"
    out["windows"]   # one record per window, in order: n, sid, crossed, and what launch returned

The functions are the caller's (so the relay runs on the host with the standard library, Python 3.9):
  launch(sid, prompt) -> dict   start one window with that session id and first input; return when it has ended
                                (keys read here: "first_window", the size of its first call, if known)
  crossed(sid) -> bool          did that window reach its line (window.line.crossed on the hook's log)
  packet(prev_sid, next_sid) -> str   build the packet from the state file, the store and prev's note, seed next's
                                hook files (window.packet.seed), return its text
  done() -> bool                the job's done check
Each packet goes to exactly one window, as its first input, once. The relay never starts a window after a done check
passes, after a window that ended below its line, after one that began at or past its line (no room to work), or
past `cap` windows.
"""
from __future__ import annotations

import uuid


def relay(first_prompt, launch, crossed, packet, done, cap, line=None, new_sid=None, log=None):
    if cap < 1:
        raise ValueError("cap must be at least 1")
    new_sid = new_sid or (lambda: str(uuid.uuid4()))
    say = log or (lambda msg: None)
    windows, prompt, sid = [], first_prompt, new_sid()
    for n in range(1, cap + 1):
        say("window %d start sid=%s" % (n, sid))
        rec = dict(launch(sid, prompt) or {})
        rec.update(n=n, sid=sid, crossed=bool(crossed(sid)), packet=n > 1)
        windows.append(rec)
        say("window %d end crossed=%s" % (n, rec["crossed"]))
        if done():
            return {"stop": "done", "windows": windows}
        if not rec["crossed"]:
            return {"stop": "ended", "windows": windows}
        first = rec.get("first_window")
        if n > 1 and line and first is not None and first >= line:
            return {"stop": "no_room", "windows": windows}
        if n == cap:
            break
        nxt = new_sid()
        prompt, sid = packet(sid, nxt), nxt
    return {"stop": "cap", "windows": windows}
