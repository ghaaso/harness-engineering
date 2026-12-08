# tr-U5 hand-back: the asks read made steady; one failure count

Both parts are done. Commit 2dee5cf5 is on u/tr-U5 and the ready file is written.

Part 1: the asks read no longer reads the end of a session file that has not changed since the last read. A file that grew is read only from the end of its last whole line. A file that grew by more than 2 MB is read from its end again.

Part 2: there is now one rule for "failed" (`hooks::call_of`). The server's `/fail` answer and its live stream both use it. The page's data has one failures list with each failure counted once, and a failure stays in it.

Tests: `fp_asks.rs` (2), `fp_failures.rs` (3) and 2 unit tests are new. They do not compile on d3c7b0ae and pass now. The whole suite passes (fmt, clippy -D warnings, 1093 tests, 5 owed tests skipped).

Not done: the page and glue side (unseen failures, header count).

Rests on his set-up: hooks are named only from `.mjs` paths.

Refusals: none. Tokens: 11.44 M, over the 11 M stop line.
