# l2-layout-lines hand-back

Done: lines.rs (draw_tree_lines incl. you node, rails/tree/opened-chain lines; draw_hook_lines; draw_waiting) in C:/rust-work/units/l2-layout-lines, committed adc73413. Ready file written (empty).
Tests: oracle/lines.mjs wrote 88 layouts; `cargo test -p picture --locked --test layout_lines` passes (1 of 1). Clippy -D warnings clean for lines.rs; rustfmt applied.
Not done / notes: I did not run the test on the skeleton's empty bodies before coding (the row says it fails there). For the test I added the three calls in layout/mod.rs between lay_wall and draw_wall, then restored mod.rs exactly (only lines.rs is committed; l2-layout-cards owns the wiring). No hook refusals.
Tokens: 1.10 M (19 calls), limit 2.38 M.
