# l3-window-ceiling: hand-back

Done: the kit's port moved under `hooks/window_ceiling/`, with `kit_core::` changed to `crate::shared::` and `main` changed to `entry`. The regex crate is gone from this hook: a new `shell.rs` matches with std only (FM-26) and holds every case of the JavaScript patterns. Commit 081fcffb on `u/l3-window-ceiling`; ready file written.

Tests: `cargo test ... hooks::window_ceiling` 22 passed. Oracle exit 0, 119 passed and 0 failed, the same as node (119). On the skeleton it exited 1. Clippy `-D warnings` is clean and fmt is applied.

Not done: FM-01.hooks did not run because `targets.json` has `build.hookBin` null (the level gate's job). The copy's index holds staged deletions under `.claude/agents/` that are not mine; I committed by pathspec only.

Hook refusal, word for word: "migration gate (floors and done): this command may write .claude/hooks/window-ceiling.mjs: a migration builder does not change the hooks, the settings or the commit hook." The command named the path only inside a doc comment.

Tokens: 3.13 M by tokens-self, 39 calls. That is over the 1.3 M limit.
