# l3-gate-2 hand-back
Level 3 gate (`run.mjs --level 3 --lane 1`, release harness-hooks at C:/rust-work/target-l3-gate-2): exit 1, 34 of 59 hold (546 s). The undici crash did not recur.
Main fail: C-051 and FM-01.hooks, 154 and 158 of 215 recorded payloads equal (e.g. tier-hook node allow, rust deny).
Also failing: C-046, C-047, C-050 (no count), FM-base fmt/test/release (2 tests fail), FM-02/03/09/16/25 greps.
Did not run: C-032 and C-041 (port 7419 in use by another run, not stopped), C-033 (no measureCmd), C-048/049 (Sandbox), FM-02.hash, FM-05/06/07/27 (no hook log), FM-26 (no hooksTree).
Result: L3-GATE-RESULT.md in the copy, commits ad30fb79 and one after; targets.json hookBin set. Ready file empty. Run side effects uncommitted. No settings, check body, floor or baseline changed. Tokens: not counted; about 20 calls.
