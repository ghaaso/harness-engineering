# l3-library-start: hand-back

**Done.** library_start.rs ported (std and serde_json only; no regex). Committed 4a7f7fc8 on u/l3-library-start; ready file written.

**Tests.** `cargo test ... hooks::library_start`: 13 passed. Clippy `--all-targets -D warnings`: clean. Oracle: pass went from 87 to 90 against the skeleton; all three library-start cases now pass. Oracle exit is still 1: the 155 failures left are record-guard cases (A7, A11, F1-F4, T8) owned by another unit. Byte-for-byte against Node, stdout and exit match for startup, compact, non-JSON, empty, number, array, null and the recorded payload. Log lines read the same. With stdout closed early it exits 0.

**Not done.** No Node comparison for a missing board or a folder in its place. Unit tests cover both (ENOENT, EISDIR).

**Hook refusal:** "migration gate (floors and done): this command may write .claude/hooks/: a migration builder does not change the hooks, the settings or the commit hook." (it hit a copy into the scratchpad; that check was dropped)

**Tokens:** 1.30 M over 25 calls, above the 0.8 M limit.
