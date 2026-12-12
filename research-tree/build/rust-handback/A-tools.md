A-tools: done. In research-tree/build/tools/: lander.mjs (loop plus `check` mode, the landing check), run-report.mjs (JSON plus one page; ran on today's logs, no error), a-to-b.mjs (--dry-run prints the right steps; not run for real); .harness/kit.json.
Proof: throw-away unit started, landed (exit 0, via lander --once), then a failing test landed exit 1 and was undone; unit, branches, copies and landing state removed.
Disk: sparse is chosen by a-to-b automatically (24 units x 644 MB passes 60 % of 26 GB free). Larger problem: the skeleton's target is 3.1 GB; a copy a unit cannot fit, so a-to-b defaults to hard links (cp -al), which cargo's in-place writes are NOT proven safe for.
Not done: run-report tokens come only from an optional --tokens map. Landing check for page-free run.mjs checks is only the row's `tests`.
Refusals: none. Tokens: tokens-self found no transcript for this description.
