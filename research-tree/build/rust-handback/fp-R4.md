# fp-R4 hand-back (step 5.4)

Done, commit abdb3eec in C:/rust-work/units/fp-R4, ready file written. `snapshot.rs`: `find_parents` has no 60 s title guess (only a launch record naming a session that was read). New pure `join_files` (R-091, build.mjs section 1) plus `FileLink` and `Joined`. Each join records both sources (`Place::Both`: the fork or clear line and the app record's key). An empty `started` means this file, as fp-R2 fills it.

Tests pass: `--test fp_snapshot` 6, `--lib snapshot` 17, all of `-p reader`. Clippy and fmt are clean. On the fixture the joins equal build.mjs's (4 second files). The planted parent-guessed case has no parent.

Not done: `read_snapshot` does not join yet. That needs fp-R2's `Transcript.launches`, which has not landed. It is a small change in `snapshot.rs` (records in, `Joined` out). fp-R6b cannot make it. No refusals.

Tokens: 8.14 M (limit 6.99 M, over).
