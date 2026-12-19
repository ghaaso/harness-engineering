# l2-fix-planview-lint hand-back
Done, committed in C:/rust-work/units/l2-fix-planview-lint.
- draw.rs:1336 now `js::round(size * 1.3)` (FM-04.grep: 0 matches).
- rustfmt --edition 2024 run on glue/tests/planview.rs and draw.rs only; both pass --check.
- Tests: picture planview 13 passed; glue planview --no-run builds; clippy -D warnings on picture and glue clean.
- Oracle: `run.mjs --level 2 --lanes 4` stops (kit-queue.exe not built in this copy). Without --lanes: FM-04.grep holds; FM-base.fmt still fails, but only for jump.rs, logic/mod.rs, server/src/settings.rs (l1-fix-base-lint's); no file of this row. As the row says.
- No hook refusals. Only the two files changed.
