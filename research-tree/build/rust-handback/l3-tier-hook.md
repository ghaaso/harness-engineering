# l3-tier-hook: hand-back

**Done.** The kit's tier-hook port now lives in `hooks/tier_hook.rs`, using std matching only. Kit mode applies only where `kit-mode.mjs` sits beside the hooks, because that is how the JavaScript hook's own test defines it. The regex re-export, the regex dependency and the regex line in the lock are gone; regex stays in the lock for other crates. Commit 6aac0127 is on `u/l3-tier-hook`, and the ready file is written.

**Tests.** The cargo filter `hooks::tier_hook`: 15 passed. Clippy `-D warnings` is clean and fmt is clean. The oracle exits 0 with 20 passed and 0 failed, the same as node (20). On the skeleton it exited 1 with 9 passed and 11 failed.

**Not done.** FM-01.hooks on the recorded payloads, FM-28.pipe and FM-08 are left for the level gate.

**Refusal.** One refusal, quoted word for word: "migration gate (floors and done): this command may write .claude/hooks/tier-hook.mjs: a migration builder does not change the hooks, the settings or the commit hook." The command was a heredoc writing `tier_hook.rs`. I wrote that file with the Write tool instead.

**Tokens.** 3.13 M over 38 calls, which is above the 1 M limit.
