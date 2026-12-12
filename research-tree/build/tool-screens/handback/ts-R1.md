# ts-R1 hand-back

Done and LANDED on build (c83f6826; one conflict in page-parses.test.mjs merged, faa592c7).
- B1: body class renamed `scr-head` (index.html 232, 926; head.test.mjs follows). Test in page-parses.test.mjs (fails on the old page, passes).
- B2: page `__tool.state()` now carries `view` (the layer control reads it). Page-parses test.
- B3: `ScreensInput` reads `firstPage[].files` (`joined`, `owner_of`); `now()` lists a joined session once, starters resolved through the owner. screen_now.rs tests. The list follows the layer through B2.
- (d): head count rests on the stretch plus the counting rule, not each entry's gaps (real data gave "9" not known; now worked out).
- (e): `overflow-wrap:anywhere` on Hand over, Refused calls, Away; screens-wrap.test.mjs.
Suites: node 155 pass; picture and glue cargo test pass (row's skips), fmt and clippy clean. The (d) test was not run against the old code; the fault was reproduced on real data.
Not done: no live look at the page. Nothing rests on his set-up. No refusals (one stray git-stash call of mine was refused). Tokens about 5.0 M by tokens-self.
