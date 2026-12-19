# l2-layout-cards hand-back
Done: `layout/cards.rs` (card, pill, draw_sessions with rails dot and s: boxes, draw_focus_ops with op: and tm:), committed e462b939 on u/l2-layout-cards; ready file empty.
Tests: oracle written (88 layouts); `layout_cards` failed before my code (0 nodes in Rust), passed after (1 of 1). clippy -D warnings --all-targets on picture clean; rustfmt applied.
Caveat: layout_picture in `layout/mod.rs` does not yet call `cards::draw_sessions` / `draw_focus_ops` (row names only cards.rs). I wired them locally to run the test, then put mod.rs back unchanged. Until l2-layout-whole wires them, `layout_cards` fails on the landed tree.
Hook refusals: none.
Tokens: 1.33 M, 20 calls.

## Repair 2026-12-01

Done: `layout_picture` in `layout/mod.rs` now calls, in draw.js order, `lines::draw_tree_lines`, `draw_hook_lines`, `draw_waiting`, `cards::draw_sessions`, `cards::draw_focus_ops` between `wall::lay_wall` and `wall::draw_wall`, then `group::draw_group` after it, its string going into the header's `rel`. Committed 17047e98 on u/l2-layout-cards; ready file empty. lines.rs and group.rs untouched.
Tests: `layout_cards`, `layout_tree`, `layout_hooks` each 1 of 1 pass; 45 layout lib tests pass; clippy -D warnings --all-targets on picture clean; cargo fmt applied (it also touched two logic files, which I restored).
Note: oracle/expected is git-ignored; tree.json and hooks.json had to be generated in this copy (`node .../oracle/tree.mjs`, `hooks.mjs`) before the regression tests could run.
Hook refusals: none. Tokens: about 0.2 M, 9 calls.
