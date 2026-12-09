# ts-R3 hand-back: stopped at the token limit, repair written but not committed

Cause (reproduced on his store with the built reader): line 1 of ac010da2 names e3838c4f; line 993 names e3838c4f and 2b55d274. The old starter.rs lines 102-117 checked each entry against line 1 only, so they read as records_disagree. Two more faults: an old copy of the starter's app record (cliSessionId e3838c4f) hid priorCliSessionIds (app_records.rs line 102), and snapshot.rs line 1861 joined today's files only.

Repair, in C:/rust-work/units/ts-R3, uncommitted:
- starter.rs: launch lines that share a starter count as one record.
- app_records.rs: new one_per_session.
- snapshot.rs: applies it, and joins earlier files.

Tests: two new tests in fp_starters.rs fail on the old code; one starter.rs unit test added. Not run on the repair yet.

Left: fmt, the row's tests, clippy, commit, ready file.

Refusals: none. Tokens: 5.49 M, over the 4 M limit.
