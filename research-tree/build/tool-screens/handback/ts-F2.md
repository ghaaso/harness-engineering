# ts-F2 hand-back (files and output file): committed, all tests pass, not landed (conflict), stopped at the limit

Commit 20ab0280 on u/ts-F2 (C:/rust-work/units/ts-F2):
- Reader: a `read` list (Read, Grep, Glob) beside `wrote`, merged per path into the data. A PowerShell comparison or a redirect to `$null` is no longer a write. Cache format is now 4.
- Picture: files drawn by path whatever the project, with read and write marks and a tip saying "recorded". The window runs from the session's start.
- Glue and page: reads and writes come from the sessions' own lists; the frozen `X.rw` is no longer sent.
- Server: new read-only `GET /session-file`, serving only paths the session's data lists from a tool call.

Tests: the 5 reader and picture fail-first tests failed on the old code (C:/rust-work/ts-F2-fail1.log). The server test did not compile there. Now fmt, the four suites and the four clippy runs all pass (C:/rust-work/ts-F2-suite1.log).

Landing: conflict with `build` a5b5bdd8 in reader convert.rs and model.rs, most likely ts-S0's new fields. Not merged; I stopped at the limit.
Left: merge `build` into u/ts-F2 keeping both sides' fields, run the reader tests and clippy, commit, write the ready file again.
Tokens: 16.03 M (limit 15.8 M).
