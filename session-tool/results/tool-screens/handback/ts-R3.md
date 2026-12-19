# ts-R3 hand-back: stopped at the token limit, repair written but not committed

Cause (reproduced on his store with the built reader): line 1 of ac010da2 names e3838c4f; line 993 names e3838c4f and 2b55d274. The old starter.rs lines 102-117 checked each entry against line 1 only, so they read as records_disagree. Two more faults: an old copy of the starter's app record (cliSessionId e3838c4f) hid priorCliSessionIds (app_records.rs line 102), and snapshot.rs line 1861 joined today's files only.

Repair, in C:/rust-work/units/ts-R3, uncommitted:
- starter.rs: launch lines that share a starter count as one record.
- app_records.rs: new one_per_session.
- snapshot.rs: applies it, and joins earlier files.

Tests: two new tests in fp_starters.rs fail on the old code; one starter.rs unit test added. Not run on the repair yet.

Left: fmt, the row's tests, clippy, commit, ready file.

Refusals: none. Tokens: 5.49 M, over the 4 M limit.

## Finisher (coordinator D8's finisher, 2026-12-09)

- fmt: four lines rewrapped by `cargo fmt --all`; check clean after. No code changed.
- Row's tests in the copy: reader all pass (the two fail-first tests in fp_starters.rs and the starter.rs unit test among them); truth 28 pass; clippy `-D warnings` clean.
- Commit bac1c57c on `u/ts-R3`. Landed on `build` at a6fe28ed (pre 70d101cc), lander check_all passed in 144 s; no conflict.
- Left: none. Refusals: none. Rests on the owner's set-up: no; the tests use records laid out like his session, not his store.
- Tokens (finisher): 0.41 M.
