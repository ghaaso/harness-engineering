# l1-fix-regress hand-back
Cause: l1-gate-2 served today's page. Since l2-fix-glue-page the window serves the glue page. The glue page does not keep today's `__tool` contract.
Changed (commit fbbca31a, ready file empty):
- `applySet`: a level of 2 or 3 given without a session now keeps the open one, as `setLevel` does (C-017).
- The glue's state header now carries `sel` with the link counts (C-018).
- FM-22: measure.rs joins paths with `Path::join`, and draw.rs builds the box key in a named helper.
- The Wasm pair is rebuilt with wasm-bindgen 0.2.130 and `--remove-name-section`. The three programs are rebuilt offline.
Tests: glue, picture --lib and reader measure pass; clippy is clean.
Oracle: still running at the 60-call stop. Its log is C:/rust-work/l1-fix-regress-oracle.log; no id is confirmed. targets.json is still pointed at my build, uncommitted. Put it back after the run.
Not fixed: C-010, C-012, C-021, C-025, C-027, C-029. These are separate port faults (pane words, wheel, arrow cap, live height and data jumps).
Tokens: tokens-self found no transcript. No hook refusals.
