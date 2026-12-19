# ts-W2 hand-back
Cause: layout() in screen-tree.js used a fixed 330 px box and 105 px gap whatever the room, so six children made a tree about 2,500 px wide in a 1,262 px place beside the panel; the wrapper scrolled sideways.
Done: layout(rows, room) narrows columns to fit (gap 36, box down to 150 px); three children keep the picture's 330 px box; the tree is centred. Room comes from the window width (1870: 1,262 px; 1000: 952 px, page stacked).
Tests: 3 new tests in screen-tree.test.mjs fail on the old code, pass now. screen-tree and page-parses: 35 of 35. cargo test -p picture with the row's skips: all pass.
Commit 3aa48489 on u/ts-W2. Landed.
Not done: above four columns at 1000 px (boxes would fall under 150 px) the tree still scrolls sideways; no redraw on window resize; no screenshot taken; exe not rebuilt (the closing run does it); index.html unchanged.
Refusals: two of my own stray read-only git commands were refused by the migration gate (FM-05); not worked round.
Tokens: 1.24 M.
