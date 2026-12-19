# Brief: phase A of the Rust move (the top d6598278, 2026-11-30)

The plan is `research-tree/build/RUST-RUN.md` (sections 1 to 4); the owner's words at its top and in
`research-tree/build/briefs/RUST-ALL-LEVELS.md` section 1 outrank it and this brief. Read **Common** and **your own
section** only. Your prompt names your piece, its `Deliverable:`, its token limit and its call budget.

## Common (every piece)
- **Read only what is yours:** your section here; the rows of `docs/program/monitor/round9/migration/PLAN.md` it names;
  in `SRS.md` and `FAILURE-MODES.md` (same folder) only the rows your section names (search by id; the migration hook
  gives you their floors anyway); the skill files your section names, by letter, as `SKILLS.md` section 2 gives their
  paths: R = rust-best-practices (SKILL.md, chapters 4 and 5; 1 and 2 only when needed), M = the Microsoft
  rust-guidelines excerpt, N = `skills/vendor/wasm-note.md` (written in this phase by A-note; if absent, go on without it),
  P = tauri-knowledge-patch. Nothing else is needed; do not open other briefs or state files.
- **Quiet machine:** while `C:/rust-work/QUIET` exists (A-time measures timings), no cargo, no page run, nothing heavy.
  Writing files is fine. To wait: `for i in $(seq 1 22); do [ -e C:/rust-work/QUIET ] || break; sleep 10; done` (one call,
  under 240 s), repeated. Every shell call under 240 s; a long run goes to the background with a log you poll.
- **Cargo:** `CARGO_TARGET_DIR=C:/rust-work/target-<your id>` (A-skel pieces: copy `C:/rust-work/target` into it first
  with `cp -r` if it does not exist, so dependencies are warm), `CARGO_BUILD_JOBS=4`, `CARGO_NET_OFFLINE=true`, through
  the lane: `K=C:/Users/User/Documents/projects/harness-engineering/harness-kit/rust/target/release;
  "$K/kit-queue" --dir C:/Users/User/Documents/projects/harness-engineering/.harness/lane-cargo --capacity 6 --timeout-s 900 -- cargo ...`.
  Clippy after a clean check, never two runs in a row without fewer errors (FM-06.loop). In `.rs`: no `#[allow`,
  `#[expect`, `todo!`, `unimplemented!`, `TODO`, `FIXME`, `.skip(` (FM-02, FM-03). A skeleton's bodies return empty values
  (`Vec::new()`, `Default::default()`), and each unit's oracle test fails on them: that shows the oracle bites.
- **Writes:** only your deliverable paths, the files your section names, and your hand-back. New files and folders unless
  your section names a file to change. No git commit, stash, reset, `checkout --`, clean, restore, merge or pull. No
  download (A-note's two installs aside, r58-0031). A hook refusal is never worked round: stop that line of work and put
  the refusal, word for word, in your hand-back.
- **Row files** (`research-tree/build/rust-plan/<unit>.json`, one a unit of phase B; the format the unit gate reads):
  `{"unit","phase":"B","level":1|2|3|"view","kind","model","needs":[units],"expected_M","limit_M","basis","calls",
  "skills":[letters],"plan_rows":["2.1"],"srs_rows":[ids],"fm_rows":[ids],"files":[paths the unit writes, inside
  docs/program/monitor/round9/],"tests":[commands, its own only],"oracle":"how its output is compared","lane":"Rust L<n>"}`.
  `limit_M` = 1.3 x `expected_M`; `expected_M` from the measured rate of level 1's builders (about 4 minutes and 0.83 of
  PLAN's figure a unit, r57-0173 scaled; basis `hc1-0110`); no unit over about 6 M expected: cut it by its own function
  groups. Kind and model as its PLAN row says. The unit's builder works in `C:/rust-work/units/<unit>/` (its copy).
- **Hand-back, written last:** `research-tree/build/rust-handback/<your id>.md`, under 150 words: done, tests and their
  result, not done, refusals met, and tokens from `node research-tree/build/tools/tokens-self.mjs "<your description>"`.
  Return the same text. At your token limit: stop and write the hand-back with what is left.

## A-scope (build-invariant, Opus; owner: r58-0037, owner: r58-0034)
`.claude/hooks/migration-gate.mjs` rule 3 (commit, merge): applies only when the current branch is `bilal/rust-move`,
`bilal/build` or `main`; on `build` and `u/*` such commits and merges pass (the kit lands units there, RUST-ORCH.md
section 12). Its test file `migration-gate.test.mjs`: cases both ways (refused on `bilal/rust-move`, passes on `build`
and `u/x`). Add the missing `reset --hard` case to the hook's own test so the level-1 check FM-05.refuse passes (read that
check in `docs/program/monitor/round9/migration/checks/` to see what it expects). Done: `node --test` of the test file
all pass, and `node run.mjs --level 1 --only FM-05.refuse` from inside `checks/` passes. FAILURE-MODES rows: FM-05.

## A-gate (build-invariant, Opus; owner: r58-0038)
`.claude/hooks/unit-gate.mjs` and `unit-gate.test.mjs`: rules U1, U2, U3, U4 and U6 of RUST-RUN.md section 4, exactly as
its table says, rows from the format above. Acts only while `research-tree/build/rust-plan/` exists, and only on the
session that `research-tree/build/RUST-TOP-STATE.md` names on its `Session <8>` line and that session's helpers; any other
session passes, an internal error passes and is logged. A builder = a start whose description is `<kind>: Rust <unit>`
with a row. Landed units: the landings file `kit-unit` writes (its header in `harness-kit/rust/`). Reuse how
`plan-gate.mjs` and `count-gate.mjs` read the app's helper files (meta, SubagentStart, agent ids) rather than writing new
readers. Log `.claude/logs/unit-gate.jsonl`. Do not wire it: put the exact `.claude/settings.json` entries in the
hand-back. Done: `node --test` passes with a case each way for every rule.

## A-floor (build-invariant, Opus; owner: r58-0038)
`.claude/hooks/floor-gate.mjs` and its test: rule U5 of RUST-RUN.md section 4 as a Stop hook. Same scope as A-gate (the
`Session` line, while `rust-plan/` exists). Ready unit: row exists, every `needs` landed, no helper for it started (the
unit gate's log), no `Hold <unit or all>: <reason with a number>` line for it in `RUST-TOP-STATE.md`. Free slot: helpers
running under 20 (count as `count-gate.mjs` counts) and under the width its lane has in `research-tree/build/WIDTHS.md`.
Then block the stop with one line naming the ready units; at most 8 blocks in a row (keep the count in
`.claude/logs/floor-gate/`), then let it stop and log it. Do not wire it; entries in the hand-back. Done: `node --test`.

## A-tools (build, Sonnet)
In `research-tree/build/tools/`: (1) `lander.mjs`: lands units in the order they finish, one at a time, from marker files
`<copies dir>/_ready/<unit>` with `"$K/kit-unit" land <unit>`; exit 0 -> `_landed/`, 1 (undone) or 2 (conflict) ->
`_failed/<unit>` with the last 40 lines; each result one JSON line in its log; runs in the background until
`<copies dir>/_stop` exists. (2) `run-report.mjs`: the run report of RUST-RUN.md section 4 (its row in the table), JSON
plus one page (a lane a unit over time). (3) `.harness/kit.json` with the values of RUST-ORCH.md section 12 point (2),
except: one build folder a unit, copied from its skeleton's (RUST-RUN.md section 1, "Cargo's lock"). (4) `a-to-b.mjs`:
the "A to B" row of RUST-RUN.md section 2, with `--dry-run`; it measures one landing's time S and writes it. (5) the disk
count: full copies or sparse (RUST-RUN.md section 3, A-tools row). Prove start, land and undo once with a throw-away unit
that changes one dummy file outside `docs/program/monitor/round9/`, then remove it. Do not run `a-to-b.mjs` for real.
Done: dry runs print the right steps; the throw-away unit landed and was undone.

## A-lanes (build-invariant, Opus; step 2.0)
Page checks on four lanes (RUST-RUN.md section 1, first row): the server takes `--port` (`crates/server/src/app.rs`);
the page driver's Edge port becomes a setting; ports from the lane slot (slot 1 keeps 7419 and 9341; others free ports,
never 9342); the page suite in four shards; `lane-page` capacity 4. In `checks/` only the runner and the driver change, no
check body (FM-02). Proof, after QUIET is gone and with the PC unlocked: level 1's page checks give the same results on one
lane and on four (run in the background, poll the log). FAILURE-MODES rows: FM-02. Skill M.

## A-time (run, Sonnet; step 0.2)
Create `C:/rust-work/QUIET` first; delete it when done or stopped. Do items 3 to 6 of
`C:/Users/User/AppData/Local/Claude-Data/claude_pzs8sxrjxfjjc/side-session-notes/local_e9391dcf-42de-4a6e-970f-7bed51b2326c/brief-0.2-fixtures.md`
(step 0.2 part 2), **F2 first**, then step 3.0 of PLAN.md at once (its go or stop written in `checks/budgets.json`) and
put the go or stop in your hand-back's first line; then F4 and the rest. FAILURE-MODES rows: FM-08.

## A-skel-layout (build-invariant, Opus; step 2.1; skills R, N)
`docs/program/monitor/round9/rust/crates/picture/`: `Cargo.toml`, `src/lib.rs` with `pub mod layout; pub mod logic;`,
`src/layout/`: modules, types and signatures for the layout, rails, wrapping, tracks, label placement, hit zones and the
flat draw list of `docs/program/monitor/round9/tool/src/draw.js`. Then the cut into phase-B units by draw.js's own function
groups, each unit with a JavaScript oracle for its own output (a node script that calls that group on the frozen
fixture and writes the expected output); a group with no callable oracle stays with its caller. One row file a unit
(`l2-layout-<group>`, needs `base`). Add `crates/picture` to the members of `rust/Cargo.toml` (one Edit). After QUIET:
`cargo check -p picture` clean. Do not write `src/logic/` (A-skel-logic).

## A-skel-logic (build-invariant, Opus; step 2.2; skills R, N, P)
The same for the page logic of `tool/src/app.js` that is not DOM wiring (PLAN.md row 2.2) in
`rust/crates/picture/src/logic/` (`mod.rs` and modules; `lib.rs` is A-skel-layout's), and for the glue of row 2.3 in
`rust/glue/` (its own crate; add `glue` to the workspace members, one Edit). Rows `l2-logic-<group>` and `l2-glue`.

## A-skel-checks (build-invariant, Opus; step 2.0; skill M)
Level 2's checks (FM-01.picture, 15.calls, 29.grow; PLAN.md row 2.0) and the JavaScript baselines (frames, layout time over
the 88 layouts, element lists) cut into phase-B units (`l2-checks-<n>`, each about 3-5 M), one row file each, with the
check skeletons as new files in `checks/` (no existing `checks/*.mjs` changed: A-lanes changes the runner now). Also
`research-tree/build/rust-plan/_page-runs.md`: every page run level 2 needs (baselines, its gate), in order, for the
four page lanes. FAILURE-MODES rows: FM-01.

## A-skel-hooks (build-invariant, Opus; step 3.1; skills R, M)
`rust/crates/hooks/`: one program `harness-hooks <name>`, the shared reading and printing code, one module a hook, for
the 11 hooks of PLAN.md row 3.1 (bodies empty, the oracle is each hook's `*.test.mjs` and recorded payloads). Six are
ported in `harness-kit/rust` already: their units are take-overs. One row file a hook (`l3-<hook>`, needs `base` and
`A-time`'s go; a hook over about 6 M expected cut by its rule families). Add `crates/hooks` to the workspace members (one
Edit). Hooks in `.claude/settings.json` outside the 11: name them in the hand-back, no rows.

## A-note (read, Sonnet; step 2.0; skill M)
(1) Level 2's installs exactly as ruling r58-0031 (`bash library/lookup.sh -f r58-0031`; SKILLS.md section 4 items 8 and
9: sizes 23,018,664 and 7,979,162 bytes; check each size before use; wasm-bindgen 0.2.130 must equal the crate version,
FM-17). Install only; no other download. (2) The local Wasm note `docs/program/monitor/round9/migration/skills/vendor/wasm-note.md`
as PLAN.md row 2.0 asks, from the installed tools' own docs and the vendored skills. FAILURE-MODES rows: FM-17.

## A-picture (design, Fable): its own brief, `research-tree/build/briefs/PLANVIEW-POC.md`.
