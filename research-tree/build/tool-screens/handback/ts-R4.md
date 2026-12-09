ts-R4 hand-back (builder, coordinator D8)

Done: Find was never in the head. The old Jump control (#jumpb) is hidden by `body.scr-head` once the screens head is drawn, at every width, not only about 1000 px. Find is now a button in the screens head's end group (`Screens.END` in glue/js/screens.js), which wraps and is never hidden at 1150 or 1000 px. Ctrl+K and Cmd+K open Find as well as `/`, also from a text box (glue/js/screen-find.js). The key sheet lists both. index.html needed no change. screens.js and screen-find.js are outside the files the row lists, but the head button and the key live there.

Tests: the new head test and the new Ctrl+K test fail on the old code and pass now. node tests head, screen-find, screens, screens-wrap, page-parses, screen-now and screen-handover pass. The row's cargo test -p glue passes with the five skips.

Commit: 9dea7106 on u/ts-R4. Ready file written; landing not yet awaited, check _landed/ts-R4.

Not done: no browser look at 1000 to 1870 px, since the tests are logic only.

Refusal met: the migration gate refused `git stash list` (FM-05). I did not work round it.

Nothing here rests on his own set-up.

Tokens: 1.11 M.
