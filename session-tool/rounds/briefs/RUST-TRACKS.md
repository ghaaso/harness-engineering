# Briefs of the three track coordinators of the Rust move (orchestrate, Opus, child sessions of the top 5fad4d6f)
**Re-evaluation of 2026-11-30 (RUST-ORCH.md section 11): no child coordinators. The top starts every helper itself; the
sections A, C and D below are its work lists; the "Common" rules apply to the top and to every helper brief it writes;
reviews of levels 2 and 3 are dropped; caps L1 146 M, L2 104 M, L3 46 M; meter line 28 %. The top does not read the
requirement, checks or failure-mode files itself: its helpers do (section 11 point 3).**


Written 2026-11-30 by the top coordinator. **His words outrank this file**: `research-tree/build/briefs/RUST-ALL-LEVELS.md`
section 1, in full. The tree, the numbers, the queues, the copies and landing, the kit: `research-tree/build/RUST-ORCH.md`
(read all of it; your rows are in its section 6). Approvals of 2026-11-30: r58-0031 (level-2 installs), r58-0032 (relay
settings, written), r58-0033 (picture design), r58-0034 (hook test fix), r58-0035 (commit each level on `bilal/rust-move`
when its gate passes), r58-0036 (caps). Read with `bash library/lookup.sh -f <id>`.

## Common to A, C and D
- Read before starting helpers: `harness-kit/ORCHESTRATION.md`; `docs/program/monitor/round9/migration/PLAN.md` (your
  level); `SRS.md` and `FAILURE-MODES.md` (floors and failure modes; each migration helper's brief names them, its skills
  and a `Deliverable:` line); `CHECKS.md` and `checks/README.md` as your steps need; skills (SKILLS.md): R
  rust-best-practices, M the Microsoft rust-guidelines excerpt, P tauri-knowledge-patch, C tauri-commands, S
  tauri-security-capabilities-authoring, W tauri-bundling-windows-signing, N the local Wasm note.
- Your state file first (`research-tree/build/RUST-L1-STATE.md`, `RUST-L2-STATE.md`, `RUST-L3-STATE.md`), with the lines
  `Session <your first 8>, kind orchestrate`, `Cap <N> M tokens`, `Meter line 38 %` at its top; the gates read them.
- You coordinate only. Helper descriptions start with the kind and `Rust L<n> step <x.y>` (the widths in
  `research-tree/build/WIDTHS.md` match on it); each brief carries `token limit N M (expected about E M, basis <id>)`, a
  call budget, and `node research-tree/build/tools/tokens-self.mjs "<description>"` at its end. Read `get_usage` in a
  message before each wave; nothing starts past 38 %.
- Builders: `CARGO_TARGET_DIR=C:/rust-work/target-l<n>-<unit>`, `CARGO_BUILD_JOBS=4`, `CARGO_NET_OFFLINE=true`; every
  cargo command through the kit's queue: `K=C:/Users/User/Documents/projects/harness-engineering/harness-kit/rust/target/release`,
  `"$K/kit-queue" --dir C:/Users/User/Documents/projects/harness-engineering/.harness/lane-cargo --capacity 6 --timeout-s 900 -- cargo ...`;
  every run using ports 7419 or 9341 through `.harness/lane-page --capacity 1`; landings through `.harness/lane-land
  --capacity 1`. No cargo command while `C:/rust-work/QUIET` exists. Clippy before check is counted as a loop by the gate.
- Before a crate's builders start, you write its `Cargo.toml` and a compiling skeleton with the types and signatures
  (PLAN.md "Models"), so the globbed workspace always loads.
- Never stop, pause or remove a container or WSL. No download beyond r58-0031. Never work round a hook's refusal: write it
  in your state file and your note. Tripwires: `RUST-ORCH.md` section 9.
- Counting: `"$K/kit-tokens" --project C:/Users/User/Documents/projects/harness-engineering` lists each helper's tokens.
- **Hand-over:** at about 250 K of your window, or at the window line, write the state file and a hand-over note
  (`research-tree/build/RUST-L<n>-HANDOVER.md`), then end your turn with a note to the top saying so. You cannot start
  your successor; the top does.
- **Your turn-end note to the top** (it reaches it in 400 characters): what finished, what runs, what waits on him (a
  click, a restart, an approve:), tokens spent of the cap. Put anything he must see (a screenshot) as a file path.
- Commits: only your level's, on `bilal/rust-move`, once `node run.mjs --level <n>` exits 0 on the committed tree (the
  migration hook checks it). Nothing pushed; `bilal/build` untouched.

## A. Level 1 finished (child "Rust L1 finish", main checkout, Cap 20 M)
Deliverable: docs/program/monitor/round9/rust/ with `node run.mjs --level 1` exiting 0 from inside
`docs/program/monitor/round9/migration/checks`, then committed on `bilal/rust-move`.
Read also: `research-tree/build/RUST-L1-STATE.md` (from "Session cf4dea8a"), the notes folder
`C:\Users\User\AppData\Local\Claude-Data\claude_pzs8sxrjxfjjc\side-session-notes\local_e9391dcf-42de-4a6e-970f-7bed51b2326c\`
(`HANDOVER-L1.md` "CHECKPOINT 2" and both updates, `step1.3-relay.md`, `brief-0.2-fixtures.md`), `C:/rust-work/probe/relay/PROBE.md`.
1. **First, alone on the machine:** step 0.2 part 2 (run, Sonnet; `brief-0.2-fixtures.md` items 3 to 6; it creates
   `C:/rust-work/QUIET` at its start and deletes it at its end; page work through lane-page). Add to it level 3's step 3.0
   figure: today's hook time per tool call (median, all hooks of that call, per kind of call) against the empty-Rust floor
   in `checks/budgets.json`, go if at least twice, and the time saved per day at 6,586 calls. Write both into
   `checks/budgets.json` and one line in your state file ("0.2 part 2 done: ..., 3.0 go|stop"); level 3 reads them there.
2. **Relay:** the settings entries are written (r58-0032); the test server runs on 7459 (log
   `C:/rust-work/probe/relay/server-2026-11-30.log`); the top has opened the probe session (its id is in the top's state
   file `research-tree/build/RUST-TOP-STATE.md`). Run PROBE.md tests 1 and 2 by command line; test 3 needs his click:
   say exactly what in your note. If the probe works: one build-invariant Opus helper builds `answer.rs` and the plugin's
   mod (step 1.3, `step1.3-relay.md`). If not: answer and stop stay as today and the report says so.
3. **Gate:** `targets.json` readerCmd to the newest reader build; FM-05.refuse's missing "reset --hard" case in the
   migration hook's test (owner: r58-0034, that line in the helper's brief and its command); the 19 page break-its re-run
   with the PC unlocked (a locked Windows session gives 0 frames: check first); C-048 and C-049 need Windows Sandbox active
   (check `C:/Windows/System32/WindowsSandbox.exe`; if a restart is still needed, say so in your note: the top asks him at
   a quiet point, since a restart kills every helper); raise testsAtBase (`node run.mjs --tests-at-base`). No review
   (r57-0096). Then `node run.mjs --level 1` exits 0, then the commit (r58-0035).

## C. Level 2 (child "Rust L2", own copy C:/rust-work/wt-l2, Cap 180 M)
Deliverable: C:/rust-work/wt-l2/docs/program/monitor/round9/rust/ (crates/picture, glue/) with `node run.mjs --level 2`
exiting 0 in the copy, landed in the main checkout through lane-land, committed on `bilal/rust-move` after level 1's commit.
1. Make the copy (`RUST-ORCH.md` section 4: detached worktree of `bilal/build`, then copy the main checkout's untracked
   `docs/program/monitor/round9/rust/` and `.../migration/`, with the hash manifest), read, write the crate skeletons.
2. PLAN.md rows 2.0 to 2.5, side by side where they can run together: the installs exactly as r58-0031; the Wasm note N
   (read, Sonnet); the level-2 checks and the JavaScript baselines (build-invariant, Opus; baselines through lane-page);
   2.1 in two units and 2.2 (plain Rust on Opus as build-invariant, r57-0087); 2.3; at 2.3 the first working picture as a
   real screenshot path in your note (the top shows him). One review at 2.4 (it names the reviewed folder first; its
   output file avoids the words review and findings); repairs for breaking findings only.
3. **The plan view:** nothing of it until the top sends you his yes on the picture (a ruling id). Then: its requirements
   into SRS.md and CHECKS.md (each edit with the line `owner: r58-NNNN`), the reader learns plan-tool changes and step
   windows (the tool calls and files of each window), the view in `crates/picture`; its checks. The picture he approved is
   in `C:/planview-poc/`.

## D. Level 3 (child "Rust L3", own copy C:/rust-work/wt-l3, Cap 132 M)
Deliverable: C:/rust-work/wt-l3/docs/program/monitor/round9/rust/crates/hooks/ with `node run.mjs --level 3` exiting 0 in
the copy if step 3.0 says go, landed through lane-land, committed after level 1's.
1. Make the copy as C does; read; write the `crates/hooks` skeleton (one program `harness-hooks <name>`).
2. Step 3.0 from A's figure (its state-file line and `checks/budgets.json` in the main checkout). Stop and record if it
   says stop.
3. **Reuse before building** (r57-0040): `harness-kit/rust/crates/` already holds Rust ports of window-ceiling, tier-hook,
   count-gate, fanout-gate, creep-gate and the start hook, each passing its JavaScript hook's test file case for case
   (`harness-kit/README.md` "What holds your sessions"). Units (a), (b), (c) of step 3.1 take those ports over (checked
   against this repository's hooks, which may have changed since) and port only what is missing; re-price the units from
   that before starting them and write the figures in your state file.
4. 3.2 switches one hook at a time in `.claude/settings.json` only on his approve: (ask him with a question that starts
   "approve:"); 3.3 one review (refute, Opus).
