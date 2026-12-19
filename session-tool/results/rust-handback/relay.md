# relay: hand-back

Done: commit 6f31427e on u/relay. `crates/server/src/answer.rs`: entries from `/outbox` are queued for each session's mod (`GET /relay`, `POST /relay/report`, same-site fence, log `live/relay.jsonl`). A stop is held 8.5 s so Undo works and nothing after it goes first. Items expire after 60 s. Mod `plugin/hooks/relay.mjs`: polls :7419 every 2 s, answers asUser, aborts with `{ turnId }`, retries a submit refused after a stop.

Tests: `cargo test -p server` passes, including the 195-case oracle replay with the relay attached and 2 new HTTP tests. Clippy `-D warnings` is clean. `node --test plugin-test/relay.test.mjs` passes 8 of 8. answer.rs had no skeleton, so no test failed on one first.

Not done: a live session test (C-063, his click); the page's "Nothing carries it into the app yet" text; `claude plugin validate`. Not proven: the page's 8-character id is the start of `$.session.id()`. No refusals.

Tokens: build-invariant: Rust relay | calls 65 | tokens 6.37 M
