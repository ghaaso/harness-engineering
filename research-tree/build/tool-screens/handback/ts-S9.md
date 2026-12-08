# ts-S9 hand-back: the screen One coordinator (02)

Done: `screens/tree.rs` (columns by take-over, words, times, plans, briefs, continued-by, tokens against caps; the panel), `glue/js/screen-tree.js` (the tree laid out, each mark drawn), `tree` added to BUILT. Small additions outside the row's list: `ScreensInput.take_overs` (reads `firstPage[].takes`), one dispatch line in mod.rs.
Tests: `screen_tree.rs` (11) and `screen-tree.test.mjs` (8). They failed on the stub (no `tree_at`, no renderer) and pass now. The picture and glue suites, clippy -D warnings, fmt and the three node files all pass.
Commit 0ebb3fd1 on u/ts-S9. Ready file written. I did not wait for the landing because I was over the limit.
Not done: layout/boxes, cards and lines were left unchanged (the screen is DOM; glue/src was outside the row). Last-record time, side chat and its 9.5 M are not in the data. Not seen in a browser. No refusals.
Tokens: 14.7 M, over the 11.5 M limit.
