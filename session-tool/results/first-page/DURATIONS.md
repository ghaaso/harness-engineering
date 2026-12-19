# Durations of the Rust move's units and level runs (measured 2026-12-01)

Read-only measurement from the files. Minutes unless marked s. Nothing built or run.

## 1. Wall-clock per unit (first admitted start to first passing landing)

Method: start = earliest `ev:"start"` row for the unit in `.claude/logs/unit-gate.jsonl` (field `t`, `unit`); landing = earliest row with `kind:"land"`, `result:"pass"` for the unit in `.harness/landings.jsonl` (field `t`); kind and model from `research-tree/build/rust-plan/<unit>.json` (`kind`, `model`). 112 plan rows; 89 have both a start and a passing landing; 13 have no start row, 10 have no passing landing (not measured). Includes queueing for the landing slot and lane waits.

| Group | n | min | Q1 | median | Q3 | max |
|---|---|---|---|---|---|---|
| All | 89 | 1.7 | 7.6 | 16.9 | 29.5 | 402.8 |
| Opus (all build-invariant) | 49 | 2.9 | 12.0 | **17.4** | 27.9 | 70.3 |
| Sonnet (all) | 40 | 1.7 | 6.6 | **12.8** | 37.7 | 402.8 |
| Sonnet, kind build | 27 | 1.7 | 6.0 | 9.6 | 18.1 | 51.0 |
| Sonnet, kind run | 13 | 1.7 | 13.2 | 51.3 | 91.7 | 402.8 |

Kind and model are not independent here: every Opus unit is build-invariant, every Sonnet unit is build or run. No Opus "analyse" unit has both rows, so none is shown.

Five longest (all Sonnet, kind run, i.e. gate runs): l1-gate-3 403 min (includes a long wait; its landing was first "not-run" at 02:39, passing 08:12), l1-gate-4 112, l2-fin-runs 108, l2-gate-4 92, l1-gate-2 75. The longest Opus unit was 70 min. Up to 21 units overlapped at once (starts to landings).

Caveat: for gate units the landing row lands only the result file (ran_s 0.2), so their time is the whole helper life, not just the run.

## 2. Full level runs

| Run | Result | Time | Source |
|---|---|---|---|
| l1-gate-2 (level 1, one lane) | 68 of 102 hold | 4205 s | rust-handback/l1-gate-2.md |
| l1-gate-3 (level 1, `--lanes 4`) | 68 of 102 | 3833 s | rust-handback/l1-gate-3.md |
| l1-gate-4 first try | ENOSPC crash after 1426 s (disk full) | 1426 s, no result | RUST-TOP-STATE.md line 984 |
| l1-gate-4 re-run (level 1) | 75 of 102 | 2761 s | rust-handback/l1-gate-4 line in RUST-TOP-STATE.md 1007 |
| l2-gate (level 2, 4 lanes) | 62 of 99 | 2697 s | rust-handback/l2-gate.md |
| l2-gate-3 (level 2) | 70 of 99 | 2662 s | RUST-TOP-STATE.md line 971 |
| l2-gate-4 (level 2) | 74 of 99 | not recorded; its first start waited 40 min on lane 1 behind l1-gate-4 and ran nothing | rust-handback/l2-gate-4.md |
| l2-fin-runs (levels 1, 2, 3 once each) | 95/99, 92/96, 55/56 | not recorded per level; unit total 108 min incl. rebuild and install | rust-handback/l2-fin-runs.md |

Level 1 about 46 to 70 min; level 2 about 44 to 45 min (n=2 timed each, 3 and 3 including the one-lane figure). The `runs/` folder holds only 2026-11-24 files and gives no durations for these runs, so the table is from hand-backs and the top state file.

Side by side: yes, but only on `--target today`. A-lanes (rust-handback/A-lanes.md) ran four lanes side by side on today's tool: 4 of 4 held, 23 min (RUST-TOP-STATE.md line 123); lane ports come from the lane-page slot (capacity 4 in `.harness/lane-page/capacity.txt`); slot 1 keeps 7419 and 9341, others use free ports, never 9342. Exact ports of lanes 2 to 4 are not recorded in the files read. With the build as target every check stays on lane 1, so two build level runs cannot run at once: levels 1 and 2 queue on lane 1 (phase Q waits at most 2400 + 900 s; RUST-TOP-STATE.md lines 864-868, l2-gate-4's 40 min wait confirms). Level 3 (no page checks) can run beside a level 1 or 2 run, if started without `--lanes`. Only one copy of the program can run (port 7449) and shoot.mjs uses debug port 9339, so two page runs collide.

## 3. Cargo

| Figure | Value | Source |
|---|---|---|
| Most cargo builders at once, as logged by the cargo lane | 2 (first at 2026-11-30 18:52 UTC); 390 gated runs (clippy/test), median 3.1 s, max 187 s, 108 waited (max 100 s) | `.harness/lane-cargo/log.jsonl` (start/end pairs) |
| Planned width | up to 7 builders, `CARGO_BUILD_JOBS=4` (28 jobs on 24 threads) | RUST-ORCH.md section 5; the cargo lane capacity file reads 6 |
| Jobs actually used in waves | 4, 6 and 8 per builder (e.g. 3 builders at once with 8, 6, 6 in the first-page plan) | RUST-L1-STATE.md lines 49, 72, 120, 135, 155 |
| Full-workspace release build | roughly 2 to 4 min typical for the program (tauri) in a fresh or touched folder: 2m18s, 2m23s, 2m51s, 3m08s, 3m26s; outliers 4m12s, 6m06s. Server about 28 s, reader about 22-25 s | `C:/rust-work/*-build.log` "Finished `release`" lines |
| Incremental rebuild | 25 to 30 s (server in same folder after a small change: 27.5 s, 25.5 s, 28.8 s) | l1-fix-contract-build.log, l1-fix-regress-build.log, l1-gate-4-build.log |
| Clean build | no run labelled clean was found; FM-27.count notes "first clean build not recorded (budgets.json firstCleanBuildMs)". The 2 to 6 min figures above are first builds in new target folders, the closest available | rust-handback/l2-fix-fm-scans.md |
| One target folder | `C:/rust-work/target-l2-fix-layout` 16 GB (measured with du). 1 folder per gate/unit; `ls` counted many target* folders (count not completed) | du, now |
| Free disk on C: now | 54.0 GB | Get-PSDrive |
| Free memory now | 10.4 GB | Win32_OperatingSystem FreePhysicalMemory |

## Cannot be measured from the files
- Pure run time of a level run inside a unit that also rebuilt and installed (l2-fin-runs, l2-gate-4).
- Exact ports of lanes 2 to 4 and any real concurrent two-run overlap on the build target (the checks refuse it).
- A true clean workspace build time (never recorded).
- Cargo concurrency beyond the gated lane log (builders outside the lane are not logged).
- Start times for 13 plan units (no admitted start row) and landings for 10.
