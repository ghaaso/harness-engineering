# l3-gate-3 hand-back
`node run.mjs --level 3` (no --lanes), build 978f7436, release hookBin in target-l3-gate-3: **exit 1**, 22 failed of 59 (734 s). Was 25 in l3-gate-2.
Now passing: FM-base.*, FM-02.hash, C-032. C-051/FM-01.hooks now 215 of 215 equal but 97 runs change files (window-ceiling state).
Still failing: C-033 (201 facts), C-041/C-046 (ports in use), C-047, C-048/049 (Sandbox), C-050, FM-02/03/25/16/22 lines, FM-05/06/07/27 (no migration-gate log), FM-09.grep/nonode, FM-26.tree/size.
No hook refusals. settings.json, check bodies, floors untouched. Committed L3-GATE-RESULT.md and targets.json (a2d80a27); budgets.json (auto-appended by the run) left uncommitted. Ready file written.
