# Level 2: every page run, in order, on the four page lanes

Written by A-skel-checks (step 2.0 of PLAN.md, 2026-11-30). The runs level 2 needs: its JavaScript baselines (B), the
proofs of its new checks (P) and its gate (G). Lanes as A-lanes sets them (RUST-RUN.md section 1): lane 1 keeps 7419 and
9341, lanes 2 to 4 take free ports, never 9342; `lane-page` capacity 4. Commands are from the repository root with
`CK=docs/program/monitor/round9/migration/checks`; `--only` lists work with today's runner and with A-lanes' shards alike.
Times marked "est." come from the timings in `$CK/README.md` (fix group 103-115 s, states walk 43 s, C-044 ten minutes a
side), not from a level-2 run: none has run yet.

## Three rules that set the order

1. **Frames and timings run alone.** RCHK3 saw today's own tool fail the frame floor 3 tries of 3 at 51 % CPU (README,
   "Floors that look wrong" 1) and timing floors fail about half the time against themselves. So the frame and timing
   checks (C-004, C-006, C-011, C-013, C-040, C-041, C-043, and FM-01.picture, whose fix-group half judges C-004) run in a
   **quiet slot**: lanes 2 to 4 idle, no cargo, `C:/rust-work/QUIET` absent. C-044 (memory) plays the picture for ten
   minutes a side and loads the CPU, so it never overlaps the quiet slot either.
2. **One fix group at a time.** C-001 to C-004, C-024, FM-01.picture and FM-09.nonode run `shoot.mjs`'s `fix` group, whose
   Edge port 9339 is fixed (shoot.mjs is run unchanged; A-lanes moves only `drive.mjs`'s port). In one `run.mjs` call the
   build's and today's fix runs are made once each and shared (`fixRun` in `behaviour.mjs`), so they go in one call.
3. **Baselines before the gate, on today's tool.** They read the frozen JavaScript, so a later change of `tool/` cannot
   move a floor (today's tool is not committed, F-08).

## Before the units land (phase B, as each unit finishes)

| Run | When | Lane | Command | Writes | Est. |
|---|---|---|---|---|---|
| R0 | before level 1's gate (not level 2's own; listed because level 2 needs it) | 1, quiet | `node $CK/run.mjs --baseline --target today` | `$CK/baseline.json`; absent on 2026-11-30. Without it the 13 baseline checks of level 2 fail "no baseline". Making it is CHECKS.md 2.6; replacing it needs the owner (r57-0083) | 15 min |
| B1 | when `l2-checks-2` lands | none (node only) | `node $CK/l2-baselines.mjs --sets` | `C:/rust-work/oracle/l2-sets.json` (the 88 element lists and configurations) and its line in `$CK/oracle.sha256` | 1 min |
| B2 | when `l2-checks-2` lands, quiet slot | 1 alone | `node $CK/l2-baselines.mjs --frames --runs 3` (C-004, C-006, C-011 with `--target today`, three times) | `C:/rust-work/oracle/l2-frames-today.json` and its line | 10 min |
| B3 | when `l2-checks-1` lands, quiet slot (may share B2's) | none (node only) | `node $CK/l2-sets.mjs --time --out C:/rust-work/oracle/l2-layout-time.json` | today's layout time over the 88 layouts, five runs | 1 min |
| P1 | when `l2-checks-3` runs, after `l2-glue` landed | 2, 3 or 4 (not timing) | `node $CK/l2-page.mjs --damage calls --out <temp>` then `run.mjs --level 2 --only FM-15.calls --targets <targets with frontDir = the copy>`: **must exit 1**; same with `--damage stale` and `--only FM-29.grow`: **must exit 1**; then both on the build: exit 0 | the unit's hand-back | 4 min |

## The gate (step 2.4, after the last level-2 unit lands)

| Run | Phase | Lane | Command (`--level 2 --only ...`) | Est. |
|---|---|---|---|---|
| G1 | 1, before any page | none | every check of `run.mjs --list --level 2` not named in G2 to G4 (cargo B1 to B4, lints, greps, FM-17.wbg, FM-20.csp, FM-24.wasm, FM-29.grep, FM-30.hook, C-030 to C-035, C-045, C-047, C-070, the reader checks). Cargo loads every core: it ends before G2 starts | 10 min |
| G2 | 2, quiet slot | 1 alone | `C-001,C-002,C-003,C-004,C-024,FM-01.picture,FM-01.breakit,C-020` (one call: the build's and today's fix runs once each, shared), then `FM-09.nonode` (a second fix run, node off the PATH) | 6 min |
| G3 | 2, quiet slot | 1 alone | `C-006,C-011,C-013,C-040,C-041,C-043` (each runs today's tool in the same run as the build, CHECKS.md 2.6) | 4 min |
| G4 | 3, four lanes at once | 1 | `C-046,C-005,C-007,C-008,C-009,C-010` (C-046 reads the loopback address: lane 1's 7419) | 4 min |
|  |  | 2 | `C-012,C-014,C-015,C-016,C-017,C-018,C-019` | 5 min |
|  |  | 3 | `C-021,C-022,C-023,C-025,C-026,C-027,C-028,C-029,C-034,C-062,C-042` | 6 min |
|  |  | 4 | `FM-15.calls,FM-20.ready,FM-29.grow,FM-30.errors`, then `C-044` | 23 min |
| G5 | after G4 | any | a whole-level `run.mjs --level 2` is not run again: the gate's record is the union of G1 to G4's lines, each exit 0; a failed id is re-run alone in its own phase's conditions (a frame or timing id only in a quiet slot) | |

Gate: about 10 + 10 + 23 = **43 min est.**, C-044 the long pole (twenty minutes of the two sides at ten minutes each;
`--minutes` is part of its floor and is not shortened). Without lanes the same runs in a row are about 70 min est.
Person checks (C-060, C-061, C-062.b, C-064) are not page runs here; `--gate` fails without their lines in `person.jsonl`.

## What each new check needs of the build (the units that make it)

- FM-01.picture, C-020 at level 2: `targets.json build.wasmLayoutCmd` = `node $CK/l2-sets.mjs --pkg <the page's Wasm build>`
  (set by `l2-checks-3`), the picture crate's flat draw list documented (`l2-layout-*`).
- FM-15.calls: the glue counts its boundary calls in `window.__wasmCalls` (`l2-glue`).
- FM-29.grow: `window.__wasm.memory`, `__tool.drawList()` and `__tool.freshDrawList()` (`l2-glue`); the check grows the
  memory itself and compares in node, so the glue's own verdict is never the oracle.
