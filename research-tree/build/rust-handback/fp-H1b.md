# fp-H1b hand-back (NOT ready; waits on fp-H1a and fp-B7)
Done, committed in C:/rust-work/units/fp-H1b (a7d063a9, u/fp-H1a merged first): draw_clock only. History's clock is larger: time labels 13 to 15 px, "now" 15 px, "you away" 14 px, hit boxes 20 to 22 px high, minimum label spacing 15 to 18 px (keeps 0 overlaps). Margin x and click action (t:<start>) unchanged. Clippy -D warnings clean.
Not done: layout_tree fails against the old draw.js oracle (expected; judged only against fp-B7's remade tests). No screenshots taken. fp-H1a and fp-B7 not in _landed; no merge of build, no ready file.
Tokens: 7 calls, 0.21 M (limit 4.55 M).

## Finish
Merged u/fp-P6 (clean), then build after fp-B8 landed (clean), at b634190e. layout_tree 4/4 pass against the remade tests; picture lib 125/125; clippy -D warnings clean. Screenshot look skipped (row's tests do not drive the page). Closing_checks left for the closing run. Nothing open for other units. Tokens 0.29 M, 11 calls. Ready file written empty.
