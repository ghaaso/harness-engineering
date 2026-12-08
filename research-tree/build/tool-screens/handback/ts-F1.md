# ts-F1 hand-back (starters, tt2-0003)

Done: a starter is one session whatever its files. Reader reads `priorCliSessionIds` and joins those files to the
record's current file (new `AppField::PriorCliSessionIds`, plus its name in picture `text.rs`, needed for the build).
Earlier files map to the current session. The entries of one launch line count as one starter. Genuine disagreement
still gives `records_disagree`.

Tests: `fp_starters` rolled-starter test and `fp_starter` no-app-records test failed before (records_disagree, as in
his data) and pass after. The disagree guard passes before and after. Row suite: fmt, reader tests, truth tests,
workspace check, clippy reader and truth all pass. The Wasm pair is stale (truth/picture changed); the closing run
renews it.

Commit 964c5588 on u/ts-F1. Ready file written. Landing not awaited: stopped at the token limit.
Not done: `compact` as a continuing record (the oracle does not join it); `startChain` not needed.
Refusals: none. Rests on his set-up: the field names of the desktop app's records.
Tokens: 6.33 M.
