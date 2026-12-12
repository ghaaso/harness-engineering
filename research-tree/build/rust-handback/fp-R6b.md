# fp-R6b hand-back (step 5.8)

Done: commit cf485794 in C:/rust-work/units/fp-R6b. Empty ready file written.
- `lib.rs`: `read_all_from(args, app_data)` reads the app's records and calls `read_snapshot_with`. `read_all` keeps its signature (the server is unchanged). It reads `<home>/AppData/Local`.
- `main.rs`: `--app-data <dir>`, else the folder under `--home`. It never reads the LOCALAPPDATA variable, because C-090 runs on a fixture with the real variable set.

Tests: `fp_oracle` 6 of 6 pass. All 64 sessions equal facts.json, including place kinds. Status changes are in order. No fixture file changed. All of `-p reader` passes; clippy clean.

C-090 reader half, run once: 1 lie. Planted H4 has no dated record and is missing from the output, because snapshot.rs drops it. Not my file.

fmt diffs, not mine: app_records.rs, status.rs, fp_app_records.rs, fp_status.rs, fp_status_changes.rs.

Refusals: none. Tokens: 6.02 M (64 calls), over the 3.5 M limit.
