# tr-U2 hand-back: change reports instead of polling

Done: commit b87f3ee1 on u/tr-U2. notify 8.2.2 watches the logs and session folders; rescan every 250 ms; delete-and-recreate fixed. Only notify and notify-types fetched; crates-allow line added.

Tests: 5 failed on the base, pass now: idle (1,222 looks, limit 12), 20 ms hook line (24 ms), transcript 100 ms, two delete-and-recreate. 4 FM-10 cases added; server lib 72/72; `tail_` passes.

Suite: fmt passes. Clippy fails on three lints already on the base, not my files: reader convert.rs:38, server app.rs:223, picture page.rs:1355. 29 tests fail because C:/rust-work/oracle and fixtures are missing, plus glue fp_waits_counts (does not use server). So no ready file.

Not done: ready file, until those clear.

Refusals: none. His set-up: none.

Tokens: 8.92 M, 68 calls.
