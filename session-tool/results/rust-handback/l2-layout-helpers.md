# l2-layout-helpers hand-back

Done: helpers.rs (lay_helpers, lay_parts, draw_helpers; signatures widened: tree, a HelperLayout) and layout/mod.rs wired in draw.js order (focus_helpers; level 2 helpers/parts/draw; group; level 3 lay_files, draw_files, draw_tracks, draw_file_labels; header.sel). Committed e4f58084 on u/l2-layout-helpers; ready file empty.

Tests: oracle helpers.mjs (16 layouts) ran; layout_helpers, layout_tree, hooks, lines, cards, group all pass; picture lib tests 63 pass; clippy -D warnings clean for picture; fmt ok. Not shown: the oracle failing on the skeleton (I wrote the code before running the test; the skeleton returns nothing, so it could not match hp: nodes). level-3 stubs untouched, so the wiring there is unexercised. cargo fmt touched logic/jump.rs and logic/mod.rs; I restored them.

Hook refusals: none. Tokens: 1.79 M, 23 calls.
