# ts-F8 hand-back (drag anywhere, canvas grows)

Done: commit 53334d71 on u/ts-F8; ready file written; landing not awaited (token limit reached: 8.37 M of 8.3 M).
Cause: drag_places' top-left wall and push off hooks on the way; plus a camera refitted every held frame (box ran from the hand: 2x on a wide stage, endless when scroll anchored the held box). Bounds and glue.js clamp already grow (cards drawn after apply_places).
Repair: no wall (drag and arrow keys); fixed things push only at the drop; Page::camera holds the camera while held; glue.js skips scroll anchoring while held.
Outside the row's files: one call in glue/src/lib.rs (needed for the camera hold).
Tests: glue/tests/drag_anywhere.rs, 3 of 4 fail on 4afd394a (scrolling stage, right/down passed before); page.rs drag tests; glue/js/drag-scroll.test.mjs fails before. After: fmt, picture, glue, reader, clippy all pass; node glue/js 116/116.
Refusals: one (.skip( in a test, rewritten). Nothing rests on his set-up.
