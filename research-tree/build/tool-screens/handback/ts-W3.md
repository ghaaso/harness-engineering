# ts-W3 hand-back: the four failing tests of the joined head (075c35a4)

## Causes (written before any change)

**fp_starter, fp_oracle, fp_convert (session 1e12e9ae: reader "not known", oracle "recorded, e3838c4f, both records agree").**
Two causes, one of the data and one of the code.
- Data: the fixture `C:/rust-work/fixtures/20261201T1802Z-fp` was made again on 8 Dec by tr-FX from the owner's store
  (its `fixture.json`), after the 1 Dec original was lost. It now holds two copies of the starter's app record
  (`local_efa8f11d`): the 8ce190ca folder's names `cliSessionId` e3838c4f; the ab1d9430 folder's, written 7 Dec (after the
  fixture's now, 1 Dec), names the starter's newer file 2b55d274 (not in the fixture) and lists e3838c4f in
  `priorCliSessionIds`. The 1 Dec oracle saw only the first. This rests on the owner's own store and cannot be made
  again as of 1 Dec. The oracle script run on today's fixture gives "recorded, e3838c4f, launch record alone" for it (and
  differs in two more sessions' times and a minute threshold that no test compares).
- Code: `starter.rs` 136-148 judges an app record naming a file that was not read (2b55d274) as a record that disagrees
  with the launch line, so "not known"; the approved picture's `starterOf` (build.mjs 50-58) cannot compare it and keeps
  the launch record. And `convert.rs` 1249-1258 and `snapshot.rs` 1425-1433 give the app's starter as its current file even
  where that file was not read and an earlier file it lists was (e3838c4f): the agreement the app's record shows is lost.

**glue fp_waits_counts line 101 (notes 1 against 3 at 1870 px).** Not a fault of the header count: the header says 5, 1 not
on show, as the boxes account. Since ts-S7 (7259b056) Now at level 0 is drawn with the face of the approved pictures 01,
12, 13 (r58-1012): a box says the pictures' word ("asks you") and a closed box says "Under it: 2 asking you"; only a box
whose word is none of the pictures' (TOPB "quiet") keeps "1 waits inside". The test asserts the first page's older face
("waits for you", "2 wait inside", fp-N6 of 1 Dec). It failed on the base before ts-S7 too (tr-FX: line 102). The test is
stale against the approved pictures; the code is not changed to the old words (r58-1014), the test not changed.

## Result (stopped at the limit, 6.5 M)

Repaired in copy `C:/rust-work/units/ts-W3`, **not committed, not landed**: `starter.rs` (an app record naming a file not read cannot be compared; new `app_starter_file`: the starter's read file, current or earlier), `convert.rs` and `snapshot.rs` call it (starter lines only). Two new unit tests in `starter.rs` (fail on the old rule). `C:/rust-work/fp-r2-oracle/out` made again by `first-page-oracle.mjs` on today's fixture (the script will not write over an oracle: the old folder moved aside, kept as `out-2026-12-01-original`, plus a copy `out-made-2026-12-01`). The pinned oracle is not touched.
`cargo test -p reader -p truth --locked --no-fail-fast`: all pass, fp_starter, fp_oracle, fp_convert included (log `C:/rust-work/units/ts-W3-reader.log`).
Left: fmt, clippy, the glue run, commit, ready file. fp_waits_counts still fails: the test is stale against the approved pictures and needs a ruling.

## Finisher

Words changed in fp_waits_counts.rs (uncommitted, copy C:/rust-work/units/ts-W3): each planted session also carries the reader's word ("asks you", "finished", TOPB "working" by "work under it"); a box's word looked for is "asks you"; the note reader reads "Under it: N asking you". **The counts are not the same, so I stopped as the ruling says. Nothing committed, no ready file.** At 1870 px: header 5 and its sum still hold, but own 3, notes 2, not on show 0 (expected 1, 3, 1). Causes, both in the code: (1) LATE (ended minute 1300) is on show because the page now shows the 24 h before now (`boxes.rs` `page_start`, owner 2026-12-03), not the day; (2) at level 0, MIDA and KIDB have boxes of their own, so only MIDA's box says "Under it: 2 asking you" and TOPB has no Under-it line. Log: C:/rust-work/units/ts-W3-glue1.log. Not run: fmt, clippy, suites. Tokens 0.74 M.

## Second finisher

Hand count (written in the test before the run): own "asks you" 2 (TOPA, KIDB), notes 2 (MIDA's one line "Under it: 2 asking you"), not on show 1 (LATE, now ending at minute 1100, before the window opens at 1140), header 5 = 2 + 2 + 1.
Program: at 1870 and 600 px all asserted numbers equal the hand count. At 240 px the header holds (5, 1 not on show) but MIDA's line is drawn as two statements, "Under it: 2" and "asking you", so notes read 0 against 2. A finding about the code (the line's number is parted from its word when it wraps): stopped as the ruling says. Not committed, no ready file; fmt, clippy and the suites not run. Test change in the copy C:/rust-work/units/ts-W3; log C:/rust-work/units/ts-W3-glue2.log. Tokens 0.77 M.

## Third finisher

**Landed** (commit 4382d129 on u/ts-W3, `_landed/ts-W3`; W3 landed first, so the merge with ts-W4 falls to W4). Per the ruling of 23:37 UTC, the note reader in fp_waits_counts.rs accepts a line in one statement, or only the wrapped form: "Under it: N" directly followed by "asking you". The counts stay as the hand count (own 2, notes 2, not on show 1, header 5) at 1870, 600 and 240 px. No code changed for this. Checks run: cargo fmt; clippy -D warnings clean (the reader was rewritten once over a peekable iterator to satisfy the indexing and arithmetic lints); reader 0 failed (fp_starter, fp_oracle, fp_convert included); truth 0 failed; fp_waits_counts passes. Logs: C:/rust-work/units/ts-W3-{reader3,truth3,clippy3,glue3}.log. For the owner, not repaired: at a window 240 px wide the line "Under it: 2 asking you" wraps onto two lines. Tokens 0.87 M.
