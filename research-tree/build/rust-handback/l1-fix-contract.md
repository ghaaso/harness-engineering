# l1-fix-contract hand-back
Cause: the glue page differs from today's page in five places. It also runs in a background window of 1600 x 1000, but every floor is measured at 1870 x 1050.
Changed in one commit (8d6f69d6; ready file written):
- a click on a failure or refusal tag no longer also acts on the node under it (C-010);
- the wheel and resize use today's 2 px tolerance;
- `__tool.push` feeds the failure pane;
- an instant set clears the arrows' hide;
- the background window is now 1870 x 1050 and still out of sight (C-012 b, C-027).
The Wasm pair and the programs were rebuilt offline. Glue, picture --lib, session-tool tests and clippy pass.
Oracle (exit 1, 5 of 9 hold; log C:/rust-work/l1-fix-contract-oracle.log): C-010, C-012, C-017, C-018 and FM-22.grep hold. C-021 still fails (3 things not shown: the BR1 helpers, `tool:agent`). C-025 still fails (6 arrows against a cap of 4). C-027 still fails (1071 px against 1004). C-029 did not run because drive C: is full. targets.json is still pointed at this build, uncommitted.
No hook refusals.
