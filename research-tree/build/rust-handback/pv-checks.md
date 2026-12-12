# pv-checks: hand-back

Done: commit 190c46be on u/pv-checks. `checks/pv-plan.mjs` has the plan view checks C-081 to C-086: shape from the data, folding, done-summaries, plan against the transcript, a step up close, one level at a time. Each returns a `checks` list for level 2's gate. The page interface `__tool.plan(path)` is written down in CHECKS.md 3.I. SRS.md 6.9 has R-081 to R-086 and CHECKS.md has their lines, all marked owner: r58-0039. The gate accepted these edits; one count line was refused until it carried an owner line: "srs.md holds the floors of the migration: a change needs a journal record with status owner approving it (a line "owner: r57-NNNN" in the new text or in the brief)".

Tests: `node --test .../pv-plan.test.mjs`: 12 of 12 pass. Before the code, all 10 tests then written failed on empty bodies. Today's tool and both planted lies fail.

Not done: the page walk (it runs at the gate). Adding C-081 to C-086 to run.mjs's registry.

Tokens: 4.63 M, 50 calls.
