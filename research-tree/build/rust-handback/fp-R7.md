# fp-R7 hand-back (step 8.1)

Done: commit 5930bf92 in C:/rust-work/units/fp-R7. Empty ready file written.
- `snapshot.rs` no longer drops a session with no dated record. It comes after the dated sessions, its times are NaN (not known), and the base counts dated sessions only. H4 is on the first page with status not known, now and through the day.
- `fp_oracle.rs`: a new test plants C-090's own fixture and names H4. It fails when the drop is put back (break-it done).
- Formatting only in the five other files (whitespace, commas, braces round one closure).

Tests: all of `-p reader` pass, including the 64 sessions against facts.json. Clippy and fmt are clean.

Not done: C-090's reader half still finds 1 lie. In `convert.rs` (line 292, not my file), the `shown` filter drops H4 from `sessions`: with no dated record, its last activity counts as 0.

Refusals: none. Tokens: 2.94 M (42 calls), over the 2.6 M limit.
