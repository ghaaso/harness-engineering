# ts-S14 hand-back: the question screen (03) and the stop dialog (11)

Done and landed on `build` (`_landed/ts-S14`); commit 6b7b45e1 on u/ts-S14.
Rust: `question.rs` (asks-you word needed, report before the ask, wait counted from the reading, tz via `question_at`; mod.rs dispatch only) and `stop.rs` (step from the plan, helpers counted, left open where a start or state is not known). The answer/stop state is not known in Rust; the page shows server receipts only. JS: both renderers, send to /outbox, Undo, "Open in the app" says why it cannot act.
Tests: screen_question (8), screen_stop (8) failed on the old code (compile error, 5 failures) and pass; node tests 18 new, 43 in all pass; picture and glue suites, fmt, clippy pass.
Not done: not seen in a browser; delivery unproven in his sessions. Nothing rests on his set-up; each source tested removed. Refusals: none.
Tokens: about 4.7 M of 7.4 M.
