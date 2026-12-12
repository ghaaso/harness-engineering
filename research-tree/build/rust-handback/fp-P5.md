# fp-P5 hand-back (step 6.3)

Done, committed in my copy (u/fp-P5, 729fb3b9): `say` draws recorded plain, worked out with class `wo` (the one dash), not known with class `nk` plus the words "not known"; mark = weakest fact under it; text sits in a `<g>` whose `<title>` gives its provenance (I7). text.rs: `said`, provenance words, one type scale (N6, N9). `statements()` JSON: text, how, mark, record, under; no record when nothing is under it.
Tests: fp_say 11/11, glue 13 + 5, picture lib 79, wasm check, clippy: all clean.
Not done: no ready file. fp-B2, fp-B3 not landed; I stopped at my token limit. Left: once both land, merge build, rerun the row's tests, write `_ready/fp-P5`.
For others: index.html needs CSS for `text.wo` (dashed underline) and `text.nk` (C1b). `truth::Statement` has no `about`, so C-090's K1/G starter check cannot pass (F0 type).
Refusals: `.skip(` in a test (FM-02); rewritten.
Tokens: 3.76 M of 3.77 M; calls 40.

## Finish
Merged build into u/fp-P5 after fp-B2 and fp-B3 landed: merge commit 2482d117, no conflicts, nothing to fix. Reran the row's tests in target-pv-view-2 through the lane, offline, jobs 4: fp_say 11/11, glue 13 + 5, the wasm32 check of glue clean, clippy `-D warnings` on picture and glue (all targets) clean. Ready file `_ready/fp-P5` written empty. No page screenshots: the row's tests do not drive the page. Still open for other units: CSS for `text.wo` and `text.nk` (fp-C1b); `about` on statements (fp-T1). Tokens: 0.45 M, 12 calls (finish only).
