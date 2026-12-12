# l3-fix-owner-guard hand-back
Done: owner-guard ported, commit ef445317 in the copy, ready file written. Its rules are in owner_guard/. The lexer, judging and checkCode are record_guard's own, reached through narrow pub(crate) edits (World::gh defaulting to None, Judge::dest, check_code_with, Repo::main). No second copy.
Tests: 18 pass (the 17 JS cases plus one pattern test). The JS hook passes the same 17. record_guard's tests pass unchanged. Clippy and fmt clean.
Oracle (release build in target-l3-gate): owner-guard differs on 0 of 18 runs. C-051 and FM-01.hooks still fail, 185 of 243 equal: hypothesis-gate 30 (its own row), plus unit-gate 27 and floor-gate 1. Those two are new hooks in the main settings with no port and no row.
Open, not my file: hooks/mod.rs test `the_entries_awaiting_their_ports_end_as_an_unknown_name` now fails, and it leaves crates/hooks/.claude/logs (removed here).
Tokens: about 4 M, 47 calls.

Landing repair (2026-12-01): in hooks/mod.rs the test `the_entries_awaiting_their_ports_end_as_an_unknown_name` now loops over ["hypothesis-gate"] only, owner-guard being ported; nothing else changed.
Checks: `cargo test -p harness-hooks --lib hooks::tests` 3 of 3 pass; rustfmt --check --edition 2024 on mod.rs clean. Commit 6e390bcb in the copy; ready file written again.
Tokens: about 0.1 M, 5 calls.

Landing repair 2 (2026-12-01): the landing at 6e390bcb failed clippy -D warnings (for loop over a single element); the test now loops over a tests-module const AWAITING_PORT = &["hypothesis-gate"], body unchanged.
Checks: clippy -p harness-hooks --all-targets --locked -D warnings clean; hooks::tests 3 of 3 pass; rustfmt --check clean. Commit 4897fde0 in the copy; ready file written again. Tokens: about 0.1 M, 8 calls.
