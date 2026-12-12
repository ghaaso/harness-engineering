# l3-creep-gate: hand-back

Done. kit-creep-gate taken over into `crates/hooks/src/hooks/creep_gate.rs` and `creep_gate/{decide,rules,session}.rs`; `main` is now `entry`. Every regex is replaced by a std matcher (FM-26), with the JavaScript's backtracking order kept for PATH_RE. Committed as 2540f61f on `u/l3-creep-gate`; the ready file is written.

Tests: `cargo test ... hooks::creep_gate` passes 18 of 18, including new cases whose expected values come from node. Clippy `-D warnings` is clean. Oracle: on the skeleton, exit 1. On this unit, exit 0, with 36 ok under node and 36 ok under Rust and identical output. Run alone, the Rust hook gave exit 0 on the recorded payload and on a malformed one, with no `panicked at`.

Not done: the node-against-Rust check on the recorded payload (FM-01.hooks). The hook refused it, word for word: "migration gate (floors and done): this command may write .claude/hooks/creep-gate.mjs: a migration builder does not change the hooks, the settings or the commit hook."

Tokens: calls 44, tokens 3.61 M. That is over the 1.3 M limit.
