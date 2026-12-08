# ts-F4 hand-back

Done, commit 4a3eccad on u/ts-F4. lines.rs: a line's kind comes from the session (the box's starter, a record naming any joined file), so a child recorded against a starter's current file gets its line (B1). tree/mod.rs: children narrow 240 to 145 px, then the gap 26 to 9, before a row wraps; one column where two would wrap; 44 px under a box to its children. The reason sits beside each constant.

Tests in fp_now_layers.rs: three fail on 4afd394a and pass now. The fourth (starter not in the data) passes on both: it guards the repair. Each runs with joins, starters or the first file's state removed. Suites (reader, picture, glue), clippy, fmt: pass.

Landed 18:23 UTC (the lander took this file while it still had placeholders). No refusals. Not done: the live-page px check. B1's shape (one session on two files) comes from the desktop app. Tokens: 10.4 M of 12 M.
