# l1-fix-relay hand-back
Done (commit ec13fea8 in the copy; ready file empty): the relay mod no longer calls $.clock.now (no `at`, no `ms` in reports; the program stamps each relay.jsonl line itself, answer.rs doc says so, no code change needed) or $.ui.log; "inside" reworded. A second hit, "waits" (line 6), was hidden: the search names one hit per file. Cause confirmed at b93d9424 first.
Tests: relay.test.mjs 9 of 9 (stand now has no clock.now or ui; one new test: no times in reports); cargo test -p server --locked all ok.
C-047: `run.mjs --level 1 --only C-047 --targets <scratch copy naming this copy's plugin>` fails only on "a: relay.mjs calls $.session.id", which waits on his approve:. checks/targets.json still names l1-gate-2's plugin folder: the gate must point pluginDir at build.
Refusals: none. No page run.
Tokens: 1.00 M, 23 calls.
