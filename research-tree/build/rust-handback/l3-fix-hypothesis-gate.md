# l3-fix-hypothesis-gate hand-back
Done: hypothesis-gate is ported whole, using std and serde_json only: the four refusals, the transcript reads, the form check, the pass with its own SHA-256, and the check-got ledger (no node). Commits 3c967d2d, the build merge 38db40e7, then 432bd4d6, which removes the awaiting-port test and const from mod.rs as asked, plus the `unknown` import that only that test used. The ready file is written.
Tests: 26 pass. The 20 cases and three ledgers are checked against oracle.json, which oracle-gen.mjs writes from the JavaScript. Whole crate: 425 + 1 pass. clippy --all-targets -D warnings and fmt are clean.
Oracle (targets file pointed at target-l3-gate-2): 197 of 243 match. The 46 that differ are unit-gate's 28 (a new hook, not in the program) and owner-guard's 18 (from before the merge). That leaves 0 for hypothesis-gate, down from 30. The per-hook count script was refused, so this figure comes from that arithmetic.
Known difference: for non-JSON input, the error text is serde's, not V8's.
Stale: mod.rs's top comment still says two hooks are waiting for a port.
