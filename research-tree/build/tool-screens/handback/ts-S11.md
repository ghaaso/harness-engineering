# ts-S11 hand-back: While you were away and Hand over

**Done.** `away.rs` and `handover.rs` (picture crate), `screen-away.js` and `screen-handover.js`; away and handover are in the BUILT list. The head count now comes from `Away::entry_count` (one line in `screens/mod.rs`). Commit 7a8aaf2b, merge a433997e on u/ts-S11.

**R-092 against picture 04.** The picture holds: a report stays new until he marks it seen, and a later message from him does not end it. ts-S3 followed R-092; the screen does not.

**Tests.** 11 Rust tests for away, 8 for hand over, 12 JS tests. The Rust ones fail on the old code, which has no `away_at` or `handover_at`. Fmt, the row's picture and glue suites, clippy and the four node tests pass. No model writes any text.

**Not done.** Entries have no per-entry button, because the statements carry no session id (the tree has "See its session"). "Went on" has no source. A stop cannot be dated. The page must call loadLive on the `screens:seen` event. Not run in the browser.

**Landing.** First try conflicted on screens.js and its test; merged once and landed again (see the lander).

**Refusals:** one. My own command that removed the old `_failed/ts-S11` marker was denied by auto mode (nothing under C:/rust-work is deleted); I did not work round it. Rests on nothing of his set-up. Tokens: about 6.0 M of 11.9 M.
