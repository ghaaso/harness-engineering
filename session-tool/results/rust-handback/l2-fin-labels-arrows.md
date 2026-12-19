# l2-fin-labels-arrows hand-back
Commit b1e713c2 in the copy (arrows.rs, calls.rs). Ready file written. No hook refusals.
- C-004: when the layout moves, labels jump to their new place at once, but hooks slide there over half a second. For that moment a label sits on a hook. Repair: during play, a label also keeps clear of each moving box's path. Frame by frame on the Wasm build: 868 to 1149 overlapping frames per view before, 0 after. Not checked on the page: the fix run stopped before the labels (after a reload with level=2 the page has no #err element; not my files).
- Also: after a speed change, Rust reused old arrow paths and label places. Fixed.
- C-025: held at level 2 (4, limit 4).
- FM-01.picture, FM-09.nonode: did not run (same stop).
- Shot: before-rust-labels-hooks-panel-open-0329.png. No after shot.
- About 3.5 M tokens, 80 calls.
