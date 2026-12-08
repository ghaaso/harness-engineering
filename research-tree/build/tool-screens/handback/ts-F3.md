# ts-F3 hand-back: landed

**Done:** the hooks row (tt2-0001) is finished and landed (commit `ce32b82c` on `u/ts-F3`). `build` merged twice (second time: reader `lib.rs` keeps both `said` and `settings_hooks`).

**Retired** in `crates/picture/tests/RETIRED.md`, each with its reason and the ten `hooks_set.rs` tests: `layout_group` (file removed); `layout_helpers` (removed: all its entries were at the Session level); the Hooks and Session levels of `layout_hooks` and `layout_whole` (`judge_file` in `common/mod.rs` skips them). Every other level is still compared with draw.js. The last two were retired on coordinator D2's word.

**Tests:** fmt, reader, picture, glue, server tests and all four clippy runs pass.

**Not mine, still owed:** server `app.rs`, `guard.rs`, `tail.rs`, the `index.html` hook lines. Nothing here rests on the owner's own set-up.

**Slip:** I deleted the stale `_failed/ts-F3` marker before rewriting the ready file.

**Tokens:** 2.2 M this run.
