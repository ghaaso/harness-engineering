# l3-port-floor-gate hand-back
Done: floor-gate is ported whole in floor_gate.rs and floor_gate/ (std and serde_json only; the count gate's `--status` runs in-process, so no node). It is registered in mod.rs (HOOKS 14 to 15). Commit dcb702d6. The ready file is written and empty.
Tests: 23 pass: the 22 cases of floor-gate.test.mjs, checked against oracle.json, which oracle-gen.mjs writes from the JavaScript hook, plus one pattern test. Whole crate: 448 + 1 pass. clippy --all-targets -D warnings and fmt are clean. Before this port there was no floor-gate entry, so its one C-051 run differed.
Oracle (release build in target-l3-port-floor-gate): C-051 and FM-01.hooks give 216 of 243. The 27 that differ are all unit-gate's (l3-port-unit-gate's row), so floor-gate differs on 0. That figure is by arithmetic, because the per-hook count was refused: "migration gate (floors and done): this command may write .claude/settings.json: a migration builder does not change the hooks, the settings or the commit hook."
Landing: mod.rs will conflict with unit-gate's. Keep both lines and make it HOOKS 16.
Tokens: 5.13 M, 45 calls.
