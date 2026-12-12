# l1-gate-3 hand-back
Done: three programs rebuilt offline into target-l1-gate-3 only (exes 06:33, no fetch, front/index.html unchanged). targets.json points at it. `run.mjs --level 1 --lanes 4`: exit 1, 68 of 102 hold, 34 fail (3833 s). Commit f7d317ef (L1-GATE-RESULT.md, targets.json) in the copy.
Now hold: C-006, C-008, C-011, C-046, FM-base.*, FM-02.hash. Newly fail: C-010, C-012, C-017, C-018, C-021, C-025, C-027 (1071 px vs 1004), FM-22.grep, FM-26.size. C-001..004/024 still time out at 900 s; C-029 move 620 px.
No "lane 1 never free", so no --only re-run. kit-queue.exe copied into the copy's harness-kit target (untracked). budgets.json, runs/, shots changed, uncommitted. No hook refusals.
Tokens: not counted; about 50 calls.
