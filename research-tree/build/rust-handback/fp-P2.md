# fp-P2 hand-back (Sonnet)
Done, committed in C:/rust-work/units/fp-P2 (478da904): `tree/mod.rs` lays the boxes as a normal tree (parent over the middle of its children; too wide for maxW: children wrap into rows right of the parent's line; roots wrap too); boxes grow with the name (card to 340 wide, 6 title lines; pill name to 260); state fallback `map_or("ended")` replaced by `word_of` (reader status if known, else the page's word, else ""); heir off; `rails.rs` deleted (rails never drawn, `tree.rails` stays false). Bands made room by shifting.
Tests: clippy clean; `--lib` 84 pass (5 new). `--test layout_tree` FAILS (1912 differences from the old draw.js oracle, as expected: rails, row times); the remade sets of fp-F1b are not landed, so not compared.
Not done: ready file. Waiting on fp-P1 and fp-F1b landing; then merge build, rerun, write `_ready/fp-P2`. Limits: roots wrapped in rows make bus drops cross boxes (lines.rs, fp-P3).
Tokens: 1.82 M, 28 calls.

## Finish
Merged build (incl. fp-B2, fp-B3, fp-P1) at 49deaefa. `--lib` 97 pass; clippy -D warnings clean. `--test layout_tree` still fails (1912 differences): it reads the old input.json/tree.json; pointing it at fp-input.json/fp-tree.json fails to load (fp-input's `files` shape differs from `Inputs`), and the harness `tests/common/mod.rs` is not my file, so left unchanged. Open for another unit: adapt the layout_tree test to the fp oracle. Ready file written (empty). Tokens: 0.42 M, 15 calls.
