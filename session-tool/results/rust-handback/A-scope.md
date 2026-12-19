# A-scope hand-back

Done: rule 3 of .claude/hooks/migration-gate.mjs (the commit, merge and pull gates, in-session and pre-commit) now applies only on bilal/rust-move, bilal/build and main. build, u/*, other branches and a detached HEAD pass. A checkout or switch earlier in the same command sets the branch; a target that cannot be read counts as protected. `--gate --level n` run by hand runs on any branch, because it makes the merge pass tokens. The test file has 14 scope cases both ways and the "git reset --hard" FM-05 cases.

Tests: `node --test` of migration-gate.test.mjs: 100 of 100 pass. `run.mjs --level 1 --only FM-05.refuse`: PASSED, exit 0. C:/rust-work/QUIET existed; this 10-second check has no page and no cargo.

Not done: nothing.
Refusals: none.
Tokens: build-invariant: Rust A-scope | calls 15 | tokens 0.90 M | context now 79.3 K
