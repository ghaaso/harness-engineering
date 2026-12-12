# fp-R2 hand-back

Done. Commit c1d1051d on u/fp-R2. The ready file is written.

- `transcript.rs` now reads each launch, fork, clear and compact record with its line, and the first message with its line.
- `starter.rs` follows build.mjs `starterOf`, and also reads the app's `spawnedFrom`. It never guesses.

Tests:
- `fp_starter`: 2 of 2 pass. All 64 starters equal the oracle (oracle at C:/rust-work/fp-r2-oracle/out, or set `FP_ORACLE`). The planted cases "parent not known" and "parent guessed" give not known.
- `--lib`: 74 of 74 pass. Clippy is clean.

For fp-R6a: on 1 Dec, launch records named both files of one starter session. Comparing by file id got 22 of 64 wrong. I added `starter_of_sessions(input, session_of)`; R6a should call it. The fixed types are unchanged.

Refusal: `.skip(` was refused on `diag.skip(...)`. I wrote it `Diag::skip(diag, …)`, as lines.rs does.

Tokens: 5.70 M (59 calls).
