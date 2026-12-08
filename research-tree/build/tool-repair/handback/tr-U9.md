# tr-U9 hand-back: actions that say only what happened

Done: commit 6a7986f8 on u/tr-U9; ready file written. History draws and sends no Answer or Stop. The server checks the latest read: 409, nothing written or queued. Replies give id and state; receipt events on /live carry the rest. The program and the mod share one port list.

Tests: fp_history, the four relay.rs tests and receipts.test.mjs fail on b446f74a and pass now; also answer.rs unit tests and a port test in plugin-test. fmt and workspace clippy are clean; workspace test: 1,079 pass, 0 fail, with the four owed tests and the_committed_stamp_matches_the_committed_sources skipped (owed to U12). A run under load failed U2's a_hook_line_arrives_within_20_ms (40 ms); it passed alone.

Not done: port file. C-047 a lets the mod read no files. oracle_replay now runs without the relay.

Refusals: none. Own set-up: none. Tokens: 27.22 M, over the 20 M limit.
