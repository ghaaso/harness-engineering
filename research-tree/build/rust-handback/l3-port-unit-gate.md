# l3-port-unit-gate hand-back
Done: unit-gate is ported whole, using std and serde_json only and no node: U1, U2, U3, U4 (git run as the JS runs it), U6 and the PostToolUse start log. Commit 8f856bbb. mod.rs registers unit-gate (HOOKS is now 15 long, so it may conflict with floor-gate's line when they land; keep both). Empty ready file written.
Tests: 15 of 15 pass. They are checked against oracle.json, which oracle-gen.mjs writes from the JS hook. clippy --all-targets -D warnings and rustfmt are clean. There was no skeleton for this module. Before the port, all 28 unit-gate runs differed.
Oracle (C-051, FM-01.hooks, hookBin from this build): 242 of 243 runs equal. The one that differs is floor-gate (the other unit's hook), so unit-gate has 0 differing runs.
Known difference: a row that cannot be read is named with a different JSON error text.
Hook refusal, word for word: "unit gate (U4): git commit in c:/users/user/documents/projects/harness-engineering, which is on build; the landing branch build moves only through kit-unit land (RUST-RUN.md section 4)." It was set off by heredoc text, so I wrote oracle-gen.mjs with Write instead.
Tokens: 5.96 M, 43 calls.
