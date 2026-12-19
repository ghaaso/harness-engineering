# fp-K5 hand-back (header and page)
Cause as named: the four-step ladder with Wider/Narrower, a click handler that split every `data-ev` as a failure tag (the chevron `open|<id>` threw), a red banner wrapping the header to three rows, blue waiting, no key.
Changed (index.html only, commit 85f06d41): one-row header at 1870 (switch All sessions | Hooks, one step button saying where it goes, Jump, waits count in amber at the right), two rows at 600; no failure banner; key of the three marks; chevron calls the glue's `chevron`, failure tags open what failed; `__tool.counts()` and `statements()` added; the count and its words are K4's `counts()`, nothing counted in the page.
Tests: glue tests 23+5 pass; fp-page.test 7 of 7; own headless check of the page (counts, switch, step, failure tag, no cut text, no sideways scroll).
Not run: page checks C-008, C-090, C-094 (they need the built app; closing run). C-007 reads `#chips` for "N working" and `[data-evs]` (C-... page.mjs 194): will fail with the approved header unless ruled. Picture waiting fill (shapes.rs) still blue: K2. Replay data not remade.
Shots: C:/rust-work/units/fp-K5/shots/{before,after}-{1870,600}.png. The wasm pair is rebuilt in the copy, not committed.
Tokens 6.71 M, 68 calls.

## Second finish
Commit 4e33ec70 (build with fp-K1 merged, a6937dfd), index.html only. #chips now holds "N working"/waits as .chip.wait (counts() of the glue) and one small red failures chip [data-evs] read from the picture's failure tags; no banner; one row at 1870. C-021: the side panel sits beside the picture at 800 (stacked under it at 760 or less), so no block is under it. fp-page.test 7/7, glue 23+5. Shots after-2-{1870,600,800-panel,800-hooks}.png. Not run: C-007, C-008, C-090, C-094, C-021. The 600 chip text is clipped with an ellipsis. Tokens about 0.6 M.
