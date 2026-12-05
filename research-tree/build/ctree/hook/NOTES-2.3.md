# Piece 2.3b: the entry at the place boundary, the witness feed, the latest-wins arm

(Written in steps; the full notes end with DONE.)

## The interface 2.3c's checks read (landed first, unit ct-place-entry, first commit)

`hook/session.py`: `context(cfg, ev) -> {"start": <commit or None>, "history": [{"command", "cwd"}, ...]}`, the
`session` argument `dry/tools/newkinds.py` calls `fires_new` with. `start` is the last session's `start` in the state
file named by `Config.state`; `history` is the session's Bash calls before this act (the call being made is left out,
a sub-agent's are left out), read from the transcript.

How `hook/core.py` passes it to the refusal: `refuse.refusal(store, checks, tool, ti, root, cwd)` is called as before,
and with `session=<that dict>` added when `refuse.refusal` has a parameter named `session` (so 2.3c may add it
and nothing here changes). The checks passed are the armed ones only (see "The checks file").
