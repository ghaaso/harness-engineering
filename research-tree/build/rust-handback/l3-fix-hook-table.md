# l3-fix-hook-table hand-back
Done: got-reminder ported in std alone; the three names added to HOOKS; new doc line; hypothesis_gate.rs and owner_guard.rs created as entries that end through the new `unknown()`. Commit ec2fcb40 in the copy. Ready file written (empty).
Tests: both of the row's test lines pass (6 tests, expected values from the JavaScript hook); clippy and fmt clean on these files.
Oracle, with a --targets file that points at this build: C-051 155 of 215 (was 154), FM-01.hooks 159 (was 158). got-reminder 0 of 1 differ. hypothesis-gate (30) and owner-guard (18) end as l3-gate-2's program ends: exit 1, the same line, which now also lists the three new names. Before my code, got-reminder failed the oracle (1 run, l3-gate-2).
Not done: the other 60 runs (other rows). Cargo.toml still says "11 hooks" (not my file).
Refusals: two Bash writes refused, "this command may write .claude/hooks/": their text named that folder. Redone with Write and Edit on my files only.
Tokens: 1.82 M, 31 calls. Over the 1.7 M limit.
