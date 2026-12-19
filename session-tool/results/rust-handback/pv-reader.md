# pv-reader: hand-back

Done. `crates/reader/src/plan.rs` ports C:/planview-poc/v2/extract2.mjs and structure.mjs as `reader::plan::read_group`. Commit 4bee1e31 on u/pv-reader. Ready file written.

Oracle: `oracle/plan/` holds a frozen fixture of the drawing's six sessions with their helpers (4.1 MB; only the fields the extractor reads are kept), the two JS files copied unchanged, and `expected.json` from `run-oracle.mjs`. The test requires the full data.json to match: nothing missing, nothing extra, no value different.

Tests: `cargo test -p reader --locked plan` passes: 4 oracle tests and 6 unit tests. All 4 oracle tests failed on a stub body first. Clippy with `-D warnings` is clean.

Outside the row: one line in `src/lib.rs` (`pub mod plan;`), which the module needs.

Hook refusals, word for word: "the change adds #[expect(clippy::trivially_copy_pass_by_ref, ...: a lint or test switched off (FM-02.allow)" and "the change adds for b in steps.iter().skip(i.saturating_add(1)) {: ... (FM-02.allow)". Both rewritten, not worked round.

Tokens: 4.41 M, 43 calls.
