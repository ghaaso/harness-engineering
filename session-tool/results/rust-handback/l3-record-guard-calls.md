# l3-record-guard-calls: hand-back

Not done: stopped by the migration gate. Not committed, no ready file.

Done (uncommitted in the copy): calls.rs, mod.rs (entry), calls/{git,ps,code,glob,tests}.rs. JS lines 801-1095 ported with std matchers.

Tests: the oracle ran on the skeleton: exit 1, 90 passed, 155 failed (it catches the missing code). cargo check on my code was clean. Clippy (-D warnings) found 4 faults: glob.rs loaded twice through #[path], two or_fun_call, one clone in a test. I fixed all four (shell's glob is private, so calls/glob.rs is its own). The fix was not compiled: the next cargo run was refused, word for word:

"migration gate (FM-06): FM-06: the last cargo runs left 0, 0, 6 errors, two runs in a row without fewer; stop and report, a restart from the brief with the error added beats more repair."

Left: clippy, cargo test, the oracle, commit, ready file.

Tokens: 4.57 M, 40 calls.

## Repair 2026-12-01

Done: committed 4312b5e1 on u/l3-record-guard-calls (calls.rs, mod.rs entry, calls/{code,git,glob,ps,tests}.rs); empty ready file written.

Tests: clippy -D warnings on harness-hooks (all targets) clean, the first builder's four fixes compiled. `cargo test hooks::record_guard`: 104 passed, 0 failed. Oracle `run.mjs record-guard` (selftest.mjs): exit 0, 245 passed, 0 failed (skeleton: 90 passed, 155 failed). rustfmt (edition 2024) applied to the unit's files only, then clippy and the tests ran again, both clean.

Not done: nothing. No hook refusal; the loop rule did not trigger.

Tokens: about 0.5 M, 21 calls (tokens-self: 0.47 M at 18 calls).
