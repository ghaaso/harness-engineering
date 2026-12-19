# l2-fix-protected-hash hand-back

Done: `checks/protected.sha256` written at build's tip 05f8017a: 40 lines (Cargo.toml, rust-toolchain.toml, .cargo/config.toml, SRS, CHECKS, FAILURE-MODES, and every tracked checks/ file except the ones the row excludes; release-config.json is included). Committed 274f25a4 on u/l2-fix-protected-hash. Ready file is empty.

Floors checked before hashing: the lint table matches table L (33 deny names, unsafe_code forbid), [profile.release] matches FM-13, the toolchain pins 1.100.0, no clippy.toml. Since f3fbccaa, every change to a listed file came from a row that names the file (build-invariant or gate run), and each was an addition. Nothing was weakened.

Tests: before, the l2-gate result said "did not run (protected.sha256 is missing)". After, `run.mjs --level 2 --only FM-02.hash` passed 1 of 1. certutil matched all 40 lines.

Not done: none. No hook refusals.

Tokens: 0.94 M, 24 calls.
