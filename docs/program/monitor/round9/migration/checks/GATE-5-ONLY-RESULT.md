# GATE-5-ONLY-RESULT (l2-fix-protected-hash-2)

Targeted re-runs after the owner's approved check changes (r58-0054). Copy at build's tip 99862cdd plus this row's
protected.sha256 and targets.json. `SESSION_TOOL_WINDOW=background`, run from migration/checks, no --lanes, quiet machine.
Targets: exe and reader in C:/rust-work/target-l2-fix-layout, installedDir C:/rust-work/install-test-l2-fix-layout,
hookBin C:/rust-work/target-l3-gate-3 (built 06:30, after crates/hooks' last change at 06:22: no rebuild),
build.measureCmd now `reader.exe measure --repo "{repo}" --home "{home}"`.

## protected.sha256

41 lines (was 40): 12 renewed (rust/.cargo/config.toml, item o / C-047 c by b28670d1; bodies.test.mjs, budgets.json,
crates-allow.txt, data.mjs, floors.test.mjs, fm-more.mjs, fm.mjs, make-fixture.mjs, misc.mjs, oracle.sha256, page.mjs by
l2-fix-fm-scans, l2-fix-picture-ref, l2-fix-misc-checks), 1 added (checks/allow-list.txt). Every other line unchanged.
Before hashing: every mismatch was traced to one of those four commits; the gate commits since 274f25a4 touched only
targets.json, *-GATE-RESULT.md and runs/. Cargo.toml (lint table L, profiles) and rust-toolchain.toml (1.100.0) are
byte-identical to the files l2-fix-protected-hash verified. Same exclusions as that row, plus this file (a record).
Oracle: certutil -hashfile SHA256 on all 41 files, 0 differ.

## Results (held, or the first line of the failure; then against the last full run)

Level 1 (`--only C-047,FM-02.hash`): exit 0, 2 of 2 hold. No earlier level-1 run of these ids on the build.

Level 2 (18 ids): exit 1, 12 of 18 hold (333 s). Last full run: l2-gate-4, 2026-12-01 11:28, ab805122.
- FM-01.picture: fails, "0 elements of the 88 frozen JavaScript layouts missing in the Wasm ones; the 36 behaviour checks fail" (C-004: M6 overlaps over fanout-gate, creep-gate). Was 16 elements missing.
- FM-01.breakit: holds (held).
- FM-02.hash: holds (was config.toml changed).
- FM-02.allow, FM-03.grep, FM-25.grep: hold (were 17, 13, 5 added lines).
- FM-05.refuse, FM-07.class: hold (were: no hook log).
- FM-06.loop: fails, "1 helpers went on after an FM-06 refusal (a6d405707b3156e11 ran cargo after its refusal)" (was: no hook log).
- FM-27.count: fails, "91 cargo build runs (dde361ef 1, ...)" (was: no hook log).
- FM-09.grep: fails, "1 (crates/hooks/src/hooks/migration_gate/shell/git.rs:481) node process starts" (was 276).
- FM-09.nonode: fails, "behaviour fails, the reader exits 0 without node on the PATH" (unchanged; not on the expected list).
- FM-16.allow: holds (was wasm-bindgen unlisted).
- FM-20.csp: holds (held).
- FM-26.size: holds (failed).
- C-033: holds (was 201 facts missing).
- C-034: holds (was: no after fixture).
- C-047: fails, "e: 1 identifiers of the logic in the JavaScript (6 files given)" (a now holds).

Level 3 (15 ids): exit 1, 10 of 15 hold (116 s). Last full run: L3-GATE-RESULT.md, l3-gate-3, 978f7436.
- FM-01.hooks: fails, "215 of 215 equal; 97 runs changed files today's hooks do not (count-gate-PreToolUse_Agent.json window-ceiling: ...)" (unchanged).
- FM-02.hash: fails, "1 protected files changed (docs/program/monitor/round9/migration/checks/budgets.json)". Cause: the level-2 run's FM-26.size appended a 99862cdd size entry to budgets.json (fm-more.mjs line 161 writes it). The committed budgets.json matches its new line; a check writing a protected file is a fault in the checks, not repaired here (rule 8).
- FM-02.allow, FM-03.grep, FM-25.grep: hold (were 17, 13, 5 added lines).
- FM-05.refuse, FM-07.class: hold (did not run).
- FM-06.loop: fails, as level 2. FM-27.count: fails, as level 2.
- FM-09.grep: fails, "1 (crates/hooks/src/hooks/migration_gate/shell/git.rs:481) node process starts" (was 269).
- FM-16.allow: holds (was wasm-bindgen unlisted).
- FM-26.size: holds; FM-26.tree: holds (was: no hooksTree number).
- C-033: holds (was 201 facts missing). C-047: holds (was relay.mjs $.session.id).

Ids a level does not have: none skipped (every listed id ran at its level).

No check body, floor or baseline changed (FM-02). Not committed: the runs' budgets.json entry and work/ shots and logs.
