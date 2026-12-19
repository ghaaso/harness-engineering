# ts-R2 hand-back

Done. Commit 476a8019 on u/ts-R2. Landed on `build` (_landed/ts-R2).
1. Jump at drop: nothing changes the scale while a box is held (Page::camera from F8 holds it). The jump came at the drop, when the refit takes the scale to 0.95: the scroll kept the first box in view in place, not the box he dropped. glue.js now keeps the point he held under the hand at the drop.
2. B4 cause found: the scroll-bar guard used offsetX/Y. On a box, Edge measures these from the picture's corner (probe: 1585, 1369 on a 1855 x 943 stage). So presses on a scrolled stage were dropped. The guard now measures from the stage's edge.
3. cards.rs now_face: the last line is shortened by the room the chevron and failure mark take.
Tests: 2 in drag-scroll.test.mjs, 1 in cards.rs. All fail before, pass after. fmt, picture, glue, clippy, node 152/152 pass.
Refusal: a stray `git stash list` (FM-05); removed.
Nothing rests on his set-up. Tokens 4.84 M of 5 M.
