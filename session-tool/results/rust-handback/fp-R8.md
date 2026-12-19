# fp-R8 hand-back (step 8.4)

Done: commit 93ae6c4f in C:/rust-work/units/fp-R8. Merging build changed nothing. Empty ready file written.
- `convert.rs`: when a session has no dated record, its last activity is now "not known" instead of 0. The `shown` filter keeps that session. Its end is NaN (null in JSON), never a time.
- `fp_oracle.rs`: a new test checks that H4 is in `sessions`, with status not known and start and end null. Break-it done: with the old filter back, it fails.

Tests: all of `-p reader` pass. Clippy and fmt are clean. On the real fixture, no session lacks a dated record, so nothing changes there.

C-090 reader half, run once: 0 lies.

Breaking risk, not my files: the page reads `start` as a number (`picture/src/layout/input.rs:37`). A null start would stop the glue (`glue/src/lib.rs:299`) from reading any session, so the planted page would not load. I worked this out from the code; I did not run it. Also, `end: null` already means "open".

Refusals: none. Tokens: 2.09 M (36 calls), over the 2.0 M limit.
