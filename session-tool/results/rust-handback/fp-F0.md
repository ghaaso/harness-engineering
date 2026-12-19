fp-F0 (build-invariant, Opus): done. Commit 8a3c2a11 on u/fp-F0; ready file set.

Done: `crates/truth` whole (Known: recorded, worked out, not known; no Default, value(), unwrap_or or From<Option>); six compile_fail doc tests prove "not known" cannot be used as a value. Types and signatures with empty bodies in the reader, picture and glue. `_cut/`: 21 rows (9 Opus, 12 Sonnet), largest 5.44 M; sums equal the parents' 81.1 M.

Tests: workspace check, clippy -D warnings, fmt, wasm32 check: clean. truth 10 unit + 7 doc tests; picture, reader, glue unchanged tests all pass.

Not done: FM-16 waits on fp-F1a's `truth` line. truth depends on serde (orphan rule).

For fp-F1a: statements() is empty on the skeleton, so C-090 must also fail when it lists fewer statements than texts drawn.

Refusal: "unit gate (U3): the helper of unit fp-F0 writes only in its copy ... its build folder c:/rust-work/target-fp-f0/ ..." (scratchpad write; no work-round needed).

Tokens: 5.64 M, 45 calls.
