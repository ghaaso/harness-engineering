# ts-S6 hand-back: the frame

Done: `screens::say` (by name or picture 01-14), head count, `is_quote`; Wasm `screen(name, args)` (says, how, quote); address keeps `screen=..&sy=..`; `screens.js` (head, marks footer, keys sheet `?`, Esc back with place); 11 served slot scripts; index.html head, mount, boot. C-015/016/023: scope moved out of `#chips` into its own wrapping `#scope`. C-010: data with no `failures` list (the replay) now lists the picture's failed marks.

Tests: new ones failed before (missing functions; C-010 glue test: no list gave 0 items, by reading, not re-run). Suite: fmt, picture, glue, server tests, three clippy, node 8/8 all pass.

Commit c85072c5 on u/ts-S6. Landed (10:14 UTC).

Not done: level-2 run (port held); stamp test owed to the closing run; screens draw "not known" until their units. Refusals: none. Owner set-up: none.

Tokens: about 17 M (limit 17.3 M).
