# ts-S10 hand-back: the one-session screen (05)

Done: `screens/session.rs` (+ `session_at` for the time zone), `glue/js/screen-session.js`; `ScreenSession` now reads helpers, wrote, tokensTotal, plan (input.rs); planted session extended; `question::clock` made pub(super); one dispatch line in mod.rs.
Tests: `screen_session.rs` (14) and `screen-session.test.mjs` (8) failed on the empty stub (not compiled / no renderer) and pass. Picture and glue suites, node js tests (51), fmt, clippy -D warnings pass in the copy.
Commit f3c66e97 on u/ts-S10; landed (`_landed/ts-S10`).
Not done: not seen in a browser; "Open in the app" only says why it cannot act. Cap needs the brief's `cap` fact (not read by the reader yet): else not known. Helper tokens of 0 and a missing refusal join read as not known. Nothing rests on his set-up; each source tested removed. Refusals: none.
Tokens: about 4.6 M of 10.4 M.
