# l3-count-gate hand-back

**Done.** count-gate now runs in harness-hooks. The kit-count-gate modules were copied into `hooks/count_gate/` (count, text, widths). `kit_core::` became `crate::shared::`, and `real_of` now comes from `shared::guard`. `main` became `entry`. In kit mode, the command a refusal names is now `"<exe>" count-gate`. The two regexes in count.rs were replaced by hand matchers, with unit tests (FM-26). Commit 0171dc3e on u/l3-count-gate. Ready file written.

**Tests.** `cargo test hooks::count_gate`: 21 passed. Oracle: 25 passed, 0 failed, the same count as under node. FM-01.hooks for count-gate only: 8 of 8 recorded payloads equal, reasons included. Clippy `-D warnings`: clean.

**Not done.** I did not run the oracle on the skeleton before my code. A stray log was written to `C:/rust-work/target-l3-count-gate.test.log`, outside my folders.

**Hook refusals.** "migration gate (floors and done): this command may write .claude/hooks/count-gate.mjs: a migration builder does not change the hooks, the settings or the commit hook." A heredoc of mine named that path in a doc comment. "unit gate (U3): the helper of unit l3-count-gate writes only in its copy ... not c:/users/user/appdata/local/temp/.../scratchpad/head.txt." That was the scratchpad file. The header was then written inside the copy. The hook file was never touched.

**Tokens.** 2.63 M across 42 calls, over the 1.3 M limit.
