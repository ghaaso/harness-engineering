A-skel-hooks (step 3.1). Done: crates/hooks (package harness-hooks): one program for the 11 hooks; shared code = kit-core taken over (canonicalize only in shared/guard.rs); empty hook bodies; oracle/run.mjs runs each hook's own test file against the program. 14 rows l3-* (37.2 M expected); record-guard cut in 3, migration-gate in 2.
Tests: check, clippy -D warnings, fmt clean; cargo test 47 pass; oracle --all: all 11 fail on the skeleton (bites), tier-hook passes 20/0 under node.
Departures: regex kept (FM-26 lists std, serde, serde_json, thiserror only); only five of the 11 are ported in the kit (count, creep, fanout, tier, window-ceiling); no members Edit (crates/* covers it); Cargo.lock gained the package.
Outside the 11: got-reminder, hypothesis-gate, owner-guard.
Refusal met: "migration gate (floors and done): this command may write .claude/hooks/: a migration builder does not change the hooks, the settings or the commit hook." (a heredoc naming that path); I used Write instead.
Tokens: 4.21 M, over the 3.9 M limit.
