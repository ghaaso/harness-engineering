# l1-gate-2 hand-back
Done: three programs rebuilt offline (cargo tauri build, no fetch), exes dated 2026-12-01 02:11-02:15. targets.json paths set; C-027 baseline 1004 committed with it. `run.mjs --level 1`: exit 1, 68 of 102 hold, 34 fail (4205 s). C-027, C-041, C-044 now hold.
Still failing: C-024 and C-001..004 (900 s page-run timeout); C-006/C-011 (Now at 10x drew no frame; History frame time fine); C-008 file pane (4 faults); C-013, C-043 (no CDP answer); C-029 (106.6 px move); C-042, C-046, C-047; FM checks (no hook log, no protected.sha256, fmt/clippy/test of glue, added-lines greps); C-033/C-034/C-048/C-049 not built or not installed.
Result: L1-GATE-RESULT.md in the copy (commit above); ready file empty. budgets.json and shots changed by the run, uncommitted.
Tokens: not counted; about 45 calls.
