# l2-fix-planview-content hand-back
Done (commit 6853667f, ready file empty). Cause: the reader read plans differently from the check. It moved plan calls to their message's earliest time, joined reworded steps, and sorted time order. It now reads as planOfTranscript does. The JavaScript oracle changed with it; expected.json comes from the JavaScript. Steps with the same text are now numbered in the order they were added.
Tests: picture planview:: 13, glue planview 5, reader 64+5, clippy clean.
Oracle: the page run waited 20 min for lane 1 (gate holding it) and was stopped at the token limit. The same judge, run natively on this server's data for the gate session, passes C-081 to C-086 (before the fix: 9 and 51 lies).
Not done: front/wasm's picture pair (not my files) is not rebuilt, so the page keeps the old step numbering.
Tokens: 17.4 M, 117 calls (over the 3.9 M limit).
