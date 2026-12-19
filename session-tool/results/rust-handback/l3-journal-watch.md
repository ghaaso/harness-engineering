# l3-journal-watch: hand-back

Done: `crates/hooks/src/hooks/journal_watch.rs` ports journal-watch.mjs and the journal-rules.mjs parts it uses (checkouts, listing, git, seal read/write in key order, lock, judgeFile, lineDiff), plus SHA-256/SHA-1 using std only (FM-26). Commit 7285e657 on u/l3-journal-watch. The ready file is written.

Tests: 31 of 31 unit tests pass. Clippy -D warnings is clean. Oracle: exit 0, 12 passed (Node 12; the skeleton gave 8 passed, 4 failed). Rust-side run on the 45 recorded payloads plus 7 malformed inputs: no panics, exit 1 only on `null` (as Node). The seal's mtime equals Node's statSync, and the JS tool appends on a seal the Rust hook wrote.

Not done: the Node-vs-Rust comparison on recorded payloads is left to C-051. Hook refusal, word for word: "migration gate (floors and done): this command may write .claude/hooks/journal-watch.mjs: a migration builder does not change the hooks, the settings or the commit hook."

Tokens: 4.24 M, over the 1.6 M limit.
