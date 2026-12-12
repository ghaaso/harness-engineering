# fp-R5b hand-back

Done: reader `status.rs` `changes()` now works. It asks `status_at` at every time a rule can turn: each dated time, and each of those plus the in-turn time and plus the picked-up time, up to now. A session's list starts with its status at its start, then one entry per change. Two "not known by then" count as the same status. I did not change `status_at`. Committed as 3edacfe2 in C:/rust-work/units/fp-R5b. Ready file written.

Tests: `fp_status_changes` 4 pass: three past times use only records dated by then; every change agrees with `status_at` and is a real change; every minute of the fixture agrees; a planted turn-and-archive case. `fp_status` 4 pass. Clippy -D warnings clean. On the skeleton, three of the four new tests fail.

Note: the test file repeats fp_status.rs's loader, because one integration test cannot use another's functions.

Refusals: none. Tokens: 1.41 M, 21 calls.
