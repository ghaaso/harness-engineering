# fp-R3 hand-back
Done: `reader/src/takeover.rs` (both named take-over rules, ported from build.mjs section 3) and `reader/tests/fp_takeover.rs`, committed in C:/rust-work/units/fp-R3 (6ab2ae88); ready file written.
Tests: `cargo test -p reader --test fp_takeover` 10 of 10 pass; on the first-page fixture all 22 take-overs (from, rule, quote) equal the oracle's, and the 42 other sessions give none. Clippy (all targets) clean, rustfmt applied. The test runs the oracle itself (about 20 s, node) or reads `FP_ORACLE_OUT`.
Notes: `from` is the caller's `id` of the predecessor; the caller must include starters not on show in the list (as build.mjs reads them). Lengths count UTF-16 units. No file but my two was touched.
Tokens: not measured (tokens-self found no transcript for the description); 40-call budget not exceeded.
