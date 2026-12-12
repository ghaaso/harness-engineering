# fp-R6a hand-back (step 5.7)

Done, commit 9a6cdbbc in C:/rust-work/units/fp-R6a; ready file written.
- `model.rs`: Session drops `parent` and gains `starter` and `status` (Known). ToolData gains `firstPage` and `statusTimes`. Snapshot gains `first_page` (today's files and the starters' files).
- `snapshot.rs`: new `read_snapshot_with(.., records, ..)` reads the inputs for each file as measure.mjs does, then calls `join_files`. Plain `read_snapshot` does not read them, so lib.rs is unchanged. fp-R6b should switch it to `read_snapshot_with`.
- `convert.rs`: `first_page` works out starters with `starter_of_sessions`. Starters not on show are kept and passed to `take_overs`; statuses come from `status_at` and `changes`.

Tests: `fp_convert` 3 of 3 pass. All 64 sessions (files, starter, take-over, status) and the two times equal the frozen oracle. Today's facts unchanged; all of `-p reader` passes, clippy clean.
Not done: `needs_action` stays a bool (app_records.rs is not mine). Sessions not on the first page get `NotSent`.
Tokens: 5.82 M (46 calls).
