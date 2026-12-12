# fp-K8 hand-back (History): stopped at the token limit, nothing changed

**Not done.** No code changed, no commit, no ready file. Before shots only: `C:/rust-work/units/fp-K8-live/shots/before-history-{1870,600}.png`.

**Causes found** (the live build, after fp-K1):
1. At its own end, History shows "not known" for almost every session. `clock.rs` `set_page` fixes the end at opening. The next read, about 4 s later, then makes the end a past minute. Fix in clock.rs: when History is live and resting at its end, it moves to each new read.
2. The clock is out of order (Tue 14:54 under the 16:34 band), and only one time is drawn per row. That causes C-021's tm: misses. The fault is in `place_bands` and `lay_normal`, which are fp-K1's part of the file, not mine.
3. At 600 px, the band and the "waited for you" chip are 709 px wide. Fixing it needs the band to wrap and get its height in `place_bands`.
4. The band says "nothing ran". It should say "no record read".
5. HERW is still drawn as its own box (R-091).

Tokens: 8.15 M (limit 6.75 M).

## Second helper

**Stopped at the stop line** (7.93 M by tokens-self). Not committed, no after shots, no ready file.

Changed in `C:/rust-work/units/fp-K8` (unstaged): `clock.rs`: live History resting at its end follows each new read (cause 1). `tree/mod.rs`: History stands its boxes one under another by start, each with its own time, so a band always falls between rows; band words wrap and the band takes their height (causes 2, 3); "no record read for" (cause 4). New `tests/fp_history.rs`: 6 pass; on the old code 5 fail (the guard passes).

Not run: `--lib`, `layout_tree`, clippy, fmt, page checks. Open: cause 5 (R-091, HERW), files not mine; History not yet larger.

## Finish

Merged build (fast-forward to ef7478a7: fp-K2, fp-K6 in); repair committed at 3ba063f7 (clock.rs, tree/mod.rs, tests/fp_history.rs). Tests: picture lib 154, layout_tree 4 (no frozen History layout changed), fp_history 6, all pass; clippy -D warnings and fmt clean. History larger: not done; needs camera.rs `fit_cam` (scale held at 1 or less once the picture scrolls down), not my file. Stopped at the stop line: after shot at 1870 taken, not looked at; 600 not taken; no ready file. Open: cause 5 (HERW, R-091). Tokens: 3.9 M.
