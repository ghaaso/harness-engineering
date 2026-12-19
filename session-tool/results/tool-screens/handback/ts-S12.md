# ts-S12 hand-back: screens 06 (refused calls) and 07 (tokens)

**Done:** `refused.rs` and `tokens.rs` (picture), `screen-refused.js` and `screen-tokens.js` (glue), and both added to the BUILT list in `screens.js`.
- Refused calls: groups by the hook that refused, with the hook's own words, the sessions, the time span, and what each session did next. A refusal with no later allowed call in the record is never called passed or stuck.
- Tokens: each top session and the sessions it started against the cap a record quotes, else "No cap in its records". It also shows the 24-hour total and the meter with the time it was read.
- Every source removed reads as not known.

**Tests:** 16 new Rust tests, 19 new node tests, and the old BUILT line in `screens.test.mjs` updated. The stubs gave only "not known", so every test of a drawn fact fails on the old code. Passing: fmt, clippy `-D warnings`, the picture and glue suites, and the three node suites.

**Commit:** 3d9c64f4 on u/ts-S12. Landed (`_landed/ts-S12` exists, no conflict).

**Not done:** the picture's group titles ("A helper was started without the kind of job...") and its "labels it refused" column. The data holds neither, so a group is titled by the hook's name. No page screenshot was taken.

**Refusals:** none. **Owner's set-up:** none.

**Tokens:** 5.0 M of 11.9 M.
