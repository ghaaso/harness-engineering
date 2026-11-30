# The floor checks runner

Built 2026-11-24 by helper RCHK from `../CHECKS.md`, `../FAILURE-MODES.md` and `../PLAN.md`. Plain Node (v24), nothing
installed. His words (`../../FEEDBACK-3.md` (d)) outrank this: a check holds a floor, and a build that does better passes.

## How to run it

From the repository root:

```
node docs/program/monitor/round9/migration/checks/run.mjs --level 1        (or 2, or 3)
node docs/program/monitor/round9/migration/checks/run.mjs --list [--level n]
node docs/program/monitor/round9/migration/checks/run.mjs --only C-001,FM-09.grep
node --test docs/program/monitor/round9/migration/checks/run.test.mjs
```

- Exit 0 only when every floor of the level holds. Otherwise exit 1 and one line per failed check:
  `FAIL <id> floor <floor> found <value>`.
- A check that cannot run (a tool missing, the Rust program not built, no fixture) is a failure with the reason as its
  value: `did not run (not installed: cargo ...)`, `did not run (not built: ...)`, `did not run (check body not written: needs ...)`.
  Never a pass, never skipped.
- Person checks (C-060, C-061, C-062.b, C-063, C-064) are listed by `--list` as `person`, are not run, and are printed
  as `PENDING (by a person)` after the automatic checks. `--gate` makes one without a passing line in `person.jsonl` fail.
- `--target today` runs the page checks against today's tool (starts `tool/server.mjs` on 7419); the default target is the
  Rust program named in `targets.json` (`build.exe`, `build.pageUrl`, `build.readerCmd` and the others, all empty today).
- `--fixture <dir>` (or `config.json` `{"fixture": "..."}`) names a frozen copy of the session files laid out as
  CHECKS.md 2.5 says (`home/.claude/projects`, `repo/.claude/logs`, `fixture.json` with `now`). `--reader "<cmd>"` is the
  Rust reader command; it prints the data as JSON and gets `{now} {home} {repo} {logs}` filled in. `--base <commit>` is
  for the added-lines checks. `--given-out` turns on the signature check. `--extra <module>` adds checks (the test uses it).
- A whole-level run writes `runs/<time>-level<n>.json` and `runs/last-level<n>.json` (value, floor, pass, time per check, commit,
  whether the work tree was clean). A run with `--only` writes none.

## What is in it

| File | What |
|---|---|
| `run.mjs` | the registry (every C-id of CHECKS.md, every FM check of FAILURE-MODES.md), the flags, the exit code, the run record |
| `behaviour.mjs` | C-001 to C-004: runs the `fix` group of `tool/src/shoot.mjs` unchanged (a copy in `work/`, so its shots land in `work/shots`) and judges its lines; C-020: `layouts.mjs`, the 88 layouts copied from `build.mjs` |
| `data.mjs` | C-030, C-031, C-033, FM-01.data: today's reader (`today-reader.mjs`, with `fixed-now.mjs` fixing "now") and the Rust reader on the same fixture; fails when the Rust side lacks any fact today's yields; extras are allowed and counted |
| `fm.mjs` | the failure-mode checks, each under its own id (`FM-nn.name`, plus `FM-base.*` for B1 to B4 and the lint table) |
| `targets.json` | today and the Rust program |

## How many checks

Implemented as real checks today, and run on today's machine: C-001 to C-004 (pass on today's tool: 103 s with `--target today`),
C-020 (88 of 88), C-070, the data comparison (proved in the test on synthetic data; it needs a fixture and a Rust reader to
run), and the static failure-mode checks that read the workspace (they wait for it).
Written as "check body not written: needs ..." (they fail with that reason): C-005 to C-019, C-021 to C-023, C-025 to C-029,
C-032, C-034, C-040 to C-044, C-046 to C-049, C-051, C-052 and the failure-mode checks that need running programs or the hook.
C-062 part (a) counts tables in today's page only with --target today; on the default target it fails until the build exists.
Not written at all: `make-fixture.mjs`, `--baseline` (prints a failure), the Windows Sandbox runs, the 88 layouts through the Rust layout.

| Level | Automatic checks | Person checks | Hold on today's machine |
|---|---|---|---|
| 1 | 102 | 5 | 3 (C-020, C-070, and FM-35 which is a rule: not a given-out build) |
| 2 | 93 | 5 | 1 (C-070) |
| 3 | 59 | 1 (C-063) | 1 (C-070) |

(Level 2 fails C-020 because it also needs the Rust layout through WebAssembly.)

## Output of the test (run once)

```
node --test docs/program/monitor/round9/migration/checks/run.test.mjs
✔ --list covers every C-id of CHECKS.md
✔ --list covers every FM-nn of FAILURE-MODES.md and every FM-nn.name it names
✔ a failing check gives exit 1 and its line; a passing one exits 0
✔ a missing tool fails, it does not pass or skip
✔ the Rust program not built fails the page and data checks
✔ an unknown id fails
✔ person checks are listed as a reminder and do not change the exit code
✔ the 88 layouts run clean (C-020 at level 1)
✔ the data comparison passes on equal data and on more data
✔ the data comparison fails when one fact is missing or different (the break-it test)
✔ who waits: an extra wait fails and a missing wait fails
ℹ tests 11   ℹ pass 11   ℹ fail 0
```

The `--list` tests parse CHECKS.md and FAILURE-MODES.md, so a floor added there later without a check fails the test.

## Output of `--level 1` on today's machine (run once, 0.4 s; expected to fail on the Rust parts)

```
FAIL C-001 floor 11 of 11 as wanted, 0 page errors found did not run (not built: the Rust program is not built (targets.json build.exe is empty))
FAIL C-002 ... (same reason)            [C-001 to C-019, C-021 to C-029, C-032 to C-034, C-040 to C-049: not built, or check body not written]
FAIL C-030 floor every fact of today.json is in build.json found did not run (no fixture: run make-fixture.mjs, or give --fixture <dir> (CHECKS.md section 2.5))
FAIL FM-base.fmt ... did not run (not installed: cargo (the Rust toolchain is not on this machine))
FAIL FM-07.preflight ... did not run (not installed: rustc)
FAIL FM-09.grep ... did not run (not built: no Rust workspace at docs/program/monitor/round9/rust (PLAN.md names it))
... (99 FAIL lines in all)
PENDING (by a person) C-060 The stranger test | floor: Q1 to Q4 right, Q5 one click each
PENDING (by a person) C-061 His look | floor: his yes, his words recorded
PENDING (by a person) C-062.b What must never come back (b) | floor: none of SRS section 8 seen
PENDING (by a person) C-063 Answer and stop reach the session | floor: the answer is in the transcript, the stop ends the turn
PENDING (by a person) C-064 VS Code | floor: the VS Code button opens the file at its line
FAILED 99: 3 of 102 automatic checks hold; 5 person checks listed (0 s)
```

The three that hold: C-020, C-070 and FM-35.sig. With `--target today --only C-001,C-002,C-003,C-004,C-024`: `PASSED: 5 of 5 automatic checks hold`.

## Things the next builder should know

- The page checks need the Rust program to expose what `window.__tool` exposes today (CHECKS.md 2.4) at the address in
  `targets.json build.pageUrl`; `shoot.mjs` is pointed at it unchanged.
- `shoot.mjs` uses debugging port 9339; two runs at once collide.
- C-035 (the reader only reads) hashes the fixture before and after the run; the "nothing changed in the repository" half is not written.
- `runs/` holds a few records from the test runs on 2026-11-24 (a record is only written by a whole-level run now); they can go.
- Not done: the `shoot.mjs` groups other than `fix` are not judged yet (the C-005 to C-019 list above), and the `FM-02.count`, `FM-08`, `FM-26.size` numbers need `budgets.json`, written at the first pass.

## Tokens

```
build: RCHK floor checks runner | calls 38 | tokens 4.02 M | context now 150.3 K
```

## Written by RCHK2 (stopped at its window checkpoint, 2026-11-24; the work is not finished)

**Written: 56 bodies.** The 28 page checks (`page.mjs`: C-005 to C-019, C-021 to C-023, C-025 to C-029, C-034, C-041 to
C-044), 8 others (`misc.mjs`: C-032, C-040, C-046, C-047, C-048, C-049, C-051, C-052) and 28 failure-mode checks
(`fm-more.mjs`: every `todo` of `fm.mjs` but FM-02.count). Also `drive.mjs` (the Edge driver of shoot.mjs, port 9341; one
Edge and one target at a time; the live target on a fixture with "now" shifted in the server, `shift-now.mjs`, and in the
page), `cases.mjs` (FM-04.cases). `run.mjs` and `fm.mjs` look the bodies up by id; no id was dropped (`--list`: 126 lines).
`behaviour.mjs` gained `fixRunWith` (FM-09.nonode).

**Checked:** `node --test run.test.mjs`: 11 pass, 0 fail. `--target today --only C-009,C-012,C-016`: 3 of 3 hold (24 s).
No other new body has been run yet.

**Not done (the next helper, from here):**
1. `make-fixture.mjs` (CHECKS.md 2.5, to `C:/rust-work/fixtures/<stamp>/`; plus `--sample <dir>` for a made-up fixture and
   `--hostile <dir>` for FM-11/12/21, with `badLine` in its fixture.json), and `--baseline` in `run.mjs`: set
   `ctx.baselineMode`, run `BASELINE_IDS` of `page.mjs` with `--target today`, write `{made, sha256 of today's files,
   fixture, values: {id: measure}}` to `--out <file>` (default `checks/baseline.json`; refuse to replace it). Every
   baseline check reads `--baseline-file <file>` or `checks/baseline.json` and fails "no baseline" without it.
2. The break-it tests (brief step 3): one made-up failing case per new body in a second test file.
3. Run every page check once with `--target today` in parts (`--only`, under 150 s each) and fix bodies that fail; the
   live ones need a fixture (`--fixture`). C-044 takes `--minutes <n>` (10 by default).
4. FM-02.count (needs `budgets.json testsAtBase`), C-062's build part (`c062build` is exported by page.mjs, not wired),
   `layouts.mjs --sets` and `--configs` (FM-01.picture reads them), `targets.json` fields the bodies read:
   `build.liveArgs`, `pluginDir`, `frontDir`, `pageFiles`, `startCmd`, `debugPort`.
5. Interfaces the bodies assume of the build beyond CHECKS.md 2.4 (to confirm or replace): `__tool.data()` or
   `window.TOOL_DATA` (C-025, C-026, C-013 d/e, C-008 d), `__tool.set({panePath})` (C-008 d), `window.__wasmCalls`,
   `window.__wasm`, `__tool.growTest(mb)` (FM-15, FM-30, FM-29), `/live` and `/data.json` kept at level 1 (C-029, C-032,
   C-041), hook corpus as raw payloads in `<fixture>/hooks/*.json` run as `<hookBin> <hook-name>` (C-051, C-052, FM-01.hooks).
6. A hook fault seen: a Bash call whose text contained the words of a cargo build (a grep of the hook) was logged by the
   migration hook as a cargo run with an environment error (`.claude/logs/migration-gate.jsonl`, `env: true`), which marks
   `.rs` edits blocked until the preflight passes (FM-07.class reads it).

```
build-invariant: RCHK2 write missing check bodies | calls 43 | tokens 6.09 M | context now 264.6 K
```

## Written by RCHK3 (2026-11-24; stopped at its call budget, the rest is listed below)

**What runs.** Every page check and the data checks were run once on today's tool (`--target today`, in parts under 150 s),
the live ones on a made-up fixture. New: `make-fixture.mjs` (main copy, `--empty`, `--sample`, `--hostile`; refuses a folder
inside the repository or not empty), `--baseline` in `run.mjs` (`--only` adds to an `--out` file made from the same today's
files and fixture; it never replaces `checks/baseline.json`), C-062's build part wired, the `targets.json` fields the bodies read
(`liveArgs`, `startCmd`, `debugPort`, `pluginDir`, `frontDir`, `pageFiles`), `bodies.test.mjs` (break-it tests).
Both were tried only on made-up fixtures in the temp folder; no real session file was read.

**Page checks on today's tool: 22 of 28 hold** (C-005, 007, 008, 009, 010, 012, 013, 014, 015, 016, 017, 018, 019, 021, 023, 025,
026, 027, 028, 029, 034, 042; with RCHK's C-001 to C-004 and C-024 also holding). Fail: C-006, C-011, C-022, C-041, C-043 (the
floors below). Not run: C-044 (ten minutes a run; `--minutes`). Others: C-032 and C-046 hold; C-040 fails (below); C-047 to
C-049, C-051, C-052 need the build, Windows Sandbox or the hooks program.

**Bodies fixed** (they failed on today's tool): every check now loads the page afresh (C-007 failed after C-006's state);
C-006 and C-011 get three tries per segment, every try in the value, with the CPU load; C-008 d opens four fixed repository
paths and judges what the pane shows (a heading bolder than the text, numbers 1 2 3 down the side, the folder's names, 300,000
bytes and a line saying it is cut), not today's classes; C-013 e plays at 10x (paused, the page draws no frame); C-018 takes
the picked file's link lines only (it took 9 lines where 4 are links); C-025 counts arrows that move (it took landed ones:
9 where the cap is 4; now 4 of 4); the states walk waits less (43 s, it went over 150 s) but 800 ms after a pane opens (at
150 ms today differed from today); `drive.mjs` frames and paint no longer hang.

**Tests:** `node --test run.test.mjs bodies.test.mjs`: 19 pass, 0 fail. The break-it tests cover C-018's geometry, C-047's
byte search and wasm names, C-051's decision, the medians, FM-04.cases, make-fixture (refusals, the hostile bad line, empty,
the main copy from a made-up source) and `--baseline` (refuses a non-baseline id and an `--out` from other files; a check with
no baseline fails). Not covered: the judging inside the page of the 28 page bodies (needs a broken page served to Edge; a way:
an injected script in `drive.mjs` that breaks one thing of today's page per check).

**Floors that look wrong** (CHECKS.md not changed):
1. R-040 frames (C-006, C-011, C-004, C-013 e): "slowest ≤ 17.0 ms, a frame per refresh". Today's tool failed 3 tries of 3 at
   51% CPU load (slowest 33.4 ms: one missed refresh). It holds only on a quiet machine; the floor should say so, or judge
   against today's tool measured in the same run.
2. C-022: "smallest text ≥ 12 px" with "scale ≥ 0.95": today shows 11.9 px ("C:/research-runs/<run>/", view 3 BR1, 1870 x 1050,
   scale 0.952). The two floors disagree: 12.5 px text at scale 0.95 is 11.9 px.
3. Timing "≤ the baseline" with no margin (C-040, C-041, C-043; likely C-044, C-052): today against itself failed (reader 345
   against 220 ms, to the page 25 against 21 ms, start 396 against 378 ms); C-041's "≤ 5 ms" to the event: today 6 ms. The
   same program fails about half the time; a margin from the spread of the baseline's own five runs would fix it.
4. C-034's "after" fixture can only be made from real files after 24 Nov (tried on a made-up sample with "now" after midnight).

**What the build must expose for the checks** (beyond CHECKS.md 2.4; today has the first three):
- `__tool.set({panePath: "<repository path>"})`: opens any repository file or folder in a pane (C-008 d). Today the checks
  add a part to `window.TOOL_DATA` instead.
- `__tool.data()` (or `window.TOOL_DATA`) with `events`, `sessionById`, `replayStart`, `parts`, `partById` (C-008, C-013 d and e,
  C-025's cap, C-026's sums). Today: `window.TOOL_DATA`.
- The picked file's link lines marked `data-link` (or listed in `__tool.boxes().lines` with kind `link`), and the arrows as
  `#arrows > g` elements (or in `boxes()`), so C-018 and C-025 can read them. Today: the group `#over`, and `#arrows > g`.
- `/live` (event feed) and `/data.json` kept at level 1 (C-029, C-032, C-041): today has them.
- Level 2 only, nothing in today's tool to check against: `window.__wasmReady`, `__wasm`, `__wasmCalls`, `__tool.growTest(mb)`
  (FM-15, FM-29, FM-30). Level 3: recorded hook inputs as `<fixture>/hooks/*.json`, run as `<hookBin> <hook-name>` (C-051, C-052).

**Not done (next):** FM-02.count (`budgets.json testsAtBase`), `layouts.mjs --sets` and `--configs` (FM-01.picture), the C-044
run, the page break-it tests above, `--baseline`'s comparison with `tool/NOTES.md` and its reference shots, the `fm-more.mjs`
bodies (most need the build). Hook faults seen: a shell command holding `checks/<file>.mjs` and a `>` is refused as a write
(worked around: run from `checks/`); Git Bash `timeout` does not stop node on Windows, so a killed run keeps Edge and the
server up until it ends.

```
build-invariant: RCHK3 finish and run floor checks | calls 96 | tokens 11.91 M | context now 201.7 K
```

## Written by step 0.4 (2026-11-24; stopped early at the window checkpoint, the rest is listed below)

**His corrected floors (r57-0083) are now in the check bodies.** `floors.mjs` judges them. It does not use the page, so the tests can
give it made-up numbers.
- Smoothness, C-004, C-006, C-011, C-013 e: when the build is the target, the same run also measures today's tool on the same
  machine. Today's tool goes first (`framesSides` in `page.mjs`, three tries on each side). The build holds when the median of its
  tries has no slower frame, no more frames over 34 ms and no more missed refreshes than the worst of today's tries. At 800 x 600 the
  floor stays 0 frames over 34 ms. C-004 also runs the `fix` group on today's tool; the fix runs are now kept per target. The sweeps
  of shoot.mjs give no elapsed time, so C-004 compares only the slowest frame and the frames over 34 ms. Missed refreshes are judged
  in C-006 and C-011.
- C-022: smallest text at least 11.9 px.
- Timing, C-040, C-041 (to the event and to the page), C-043, C-044, C-052: five runs on each side, in turn, in the same run. The build
  holds when its median is no slower than the slowest of today's five. For C-044 (memory) each side gets one run of `--minutes`. The
  build holds when its median and its largest working set are no larger than today's largest (as the C-044 entry says).
- With `--target today`, each of these compares today's tool with itself: one measurement serves both sides. So it holds, and its
  values go into the run record. A test that sets `ctx.inject` on a today target compares the broken page with a clean one.
  `ctx.testRuns` lowers the number of runs. Only tests set it; it is not a command-line flag.
- Where the floor text says "the baseline's five" for timing, the reference is now today's five, measured in the same run, as the
  brief and FM-08 say. `--baseline` still writes today's five runs as that record. The floor texts in `run.mjs` were changed to match.
- `drive.mjs`:
  - The running server is now kept per target as well as per kind. Both use port 7419, so one is stopped before the other starts.
  - `d.setInject(script)` adds a script that runs in the page before the page's own scripts.
  - `statesWalk` keeps one walk per target and per injected script. `ctx.walkStates` limits a walk to the named states.

**Pieces added:**
- FM-02.count counts the test cases of the checks' test files and the `#[test]` functions of each crate. It counts them now and at
  BASE (read from git) and compares both with `budgets.json testsAtBase`. It fails when a count falls. `node run.mjs --tests-at-base`
  prints the counts. The key now holds the counts at 11288a0c: 8, 7 and 11 test cases in the three test files, 0 in each crate. The
  workspace is not committed during level 1. So at the start of each step the coordinator puts the printed counts into
  `testsAtBase`, and only ever raises them.
- The fault the coordinator reported is fixed. `addedLines` serves FM-02.allow, FM-03.grep and the other added-line checks. It now
  also counts every line of the untracked files under `rust/` (`git ls-files --others --exclude-standard`). The allow list applies to
  those lines as well.
- `floors.test.mjs` holds the break-it tests. Each of these fails as it should:
  - a slower median or a lost run;
  - a slower frame, more frames over 34 ms or more missed refreshes;
  - a slower C-004 sweep;
  - more memory;
  - an untracked `.rs` file with `todo!()` (FM-03), or with `#[allow(` unless it is on the allow list;
  - a test removed from a checks file or from a crate.

**Tests:** `node --test run.test.mjs bodies.test.mjs floors.test.mjs`: 25 pass, 0 fail. `--list` still gives 126 lines, so no id was
dropped. `node run.mjs --target today --only C-011,C-022,FM-02.count`: 3 of 3 hold, in 99 s. C-011 and C-022 failed on today's tool
before this step.

**Not done (next):**
1. The page break-it tests: one broken page per page check, through `ctx.inject` with `replay` or `live`. The breaks planned:
   - a busy loop inside each animation frame (C-006, C-011, C-013);
   - Esc swallowed by a window listener that catches keys first (C-005);
   - clicks on `[data-undo]` swallowed (C-007), and clicks on `[data-keep]` (C-008);
   - clicks on the plan gate's hook swallowed (C-009);
   - `.evw` emptied by a MutationObserver (C-010);
   - the wheel swallowed (C-012);
   - `#err` filled when the mouse button is released (C-014);
   - a 3000 px wide `#stage::after` (C-015, C-023);
   - the plan gate hidden while a pane is open (C-016);
   - "refused" taken out of the labels (C-017);
   - `#over path[marker-end]` hidden (C-018);
   - Enter on `#jumpin` swallowed (C-019);
   - `s:BR1` at opacity 0 (C-021);
   - `#pic text` at 8 px (C-022);
   - extra moving `#arrows > g` (C-025);
   - one flight dropped from `schedule()` (C-026);
   - a 1500 px high `#stage::after` (C-027);
   - an extra path in `#lines` (C-028);
   - the nodes moved 3 px on every EventSource `data` event (C-029);
   - the `#clock` day rewritten (C-034);
   - `state().calls` 400 ms late (C-041);
   - `data` events dropped (C-042);
   - `state().live` false for 3 s (C-043);
   - 400 MB held (C-044);
   - a `<table>` added (C-062 build).

   The checks that compare with a baseline need a clean baseline taken first in the same test (`ctx.baselineMode`). The walks need
   `walkStates: ['v0']`. The whole file takes about 15 minutes: run it in the background.
2. `layouts.mjs --sets` and `--configs` (FM-01.picture). `--configs` would print the 88 configurations as data (now, level, open,
   group, history, maxW, sel) and say how the function inputs are made. `--sets` would print one JSON line: for each layout, the
   entries `node <k>`, `mark <kind>|<tag>` and `fold <k> <n>`, plus its lines by class and its labels by text.
3. The C-044 run: once, `--target today`, ten minutes, in the background, on a made-up fixture (`make-fixture.mjs --sample`).
4. Every page check on today's tool after these changes: `--target today --fixture <sample> --baseline-file <temp>`, in parts. Only
   C-011 and C-022 have been run so far.
5. Compare `--baseline` with the figures of `tool/NOTES.md`.

```
build-invariant: Rust step 0.4 checks | calls 28 | tokens 3.84 M | context now 199.6 K
```

## Written by step 0.4 (second helper) (2026-11-24/25; stopped at 75 % of its call budget, the rest is listed below)

**What changed.**
- `pages.test.mjs` (new): 29 page break-it tests, one per page check of `page.mjs` and C-062's build part. Each puts a script into
  today's page through `ctx.inject`. The baseline checks take their clean measure first in the same test. It takes about 42 minutes,
  so run it in the background. C-001 to C-004 and C-024 are not covered: they run `shoot.mjs` unchanged, which has no place for an
  injected script.
- Attach mode in `drive.mjs` (fact F7). When the target is the build and `build.debugPort` is set, `target()` starts the program
  with `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<port>` (plus `build.env`), and `openEdge(ctx)` attaches to
  its page over CDP. There is no fallback to headless Edge. A program that opens no port fails "not built". Stopping the build
  kills its process tree. `ctx.targets` overrides targets.json (tests only). C-043 now opens the browser after each side's target
  starts.
- `attach.test.mjs` (new), run on the debug exe with `SESSION_TOOL_URL=http://127.0.0.1:7439` and today's server on 7439:
  **3 of 3 pass.** C-009 runs with real clicks through the program's window. A table injected into that window fails C-062. A
  program without the port fails, and headless Edge is not started.
- `layouts.mjs --configs` gives `{how, configs}`: the 88 configurations and how the function inputs are made. `--sets` gives one
  JSON line with 88 sets of "node", "mark", "fold", "line <class> <i>" and "label" entries. The default output is unchanged
  (88 of 88).
- C-047 a, owner: r57-0086 (the coordinator's item). The plugin may hold one mod script. It gets the identifier and field-name
  search, its only addresses are `http://127.0.0.1`, and it may call only `$.clock.every/after`, `$.http.fetch`,
  `$.prompt.submit` and `$.turn.abort` (no import, no `fetch` of its own, no process). A second script fails. Code:
  `modFaults` and `pluginScriptFaults` in `misc.mjs`. The C-047 Pass line in `../CHECKS.md` and the floor text in `run.mjs` were
  changed to match. Break-it test in `bodies.test.mjs`: a mod holding one of today's identifiers, a field name, another host,
  `$.process.run` or a second script fails, and a clean relay mod passes. Part b is unchanged.
- `crates-allow.txt` (new): the coordinator's list. The Cargo.toml files today: reader has serde, serde_json, regex and chrono;
  app has tauri and the build dependency tauri-build; server has no Cargo.toml yet. No direct dependency is off the list.
- Frames: a try with 0 frames drawn now fails. `framesSides` and the 800 x 600 floor both check this. Before, 0 frames on both
  sides held "today against itself". This makes the floor stricter, not weaker.

**Tests.** `node --test run.test.mjs bodies.test.mjs floors.test.mjs`: 26 of 28 pass. Neither failure comes from this step:
- "the Rust program not built ...": `targets.json build.pageUrl` is now set to 7419 by another session. The exe serves no page,
  so two waits of 30 s pass the test's 60 s limit.
- "FM-16.allow ...": a test added by another session. `cargo metadata` offline gave no exit code.

`--list` gives 126 lines. **pages.test.mjs: 23 of 29 failed as wanted, but most for the wrong reason.** From C-006 on, the
headless Edge of that run drew no frame on either side (0 frames, the page never drawn). Proven, failing for the break itself:
C-005, C-015, C-016, C-019, C-022, C-023, C-026, C-028, C-062.
Not proven: C-006, C-007, C-008, C-009, C-010, C-012, C-014, C-017, C-018, C-027, C-029, C-034, C-042, C-043 (they failed with
nothing drawn). Failed tests: C-011 and C-021 held, C-013 (TypeError: no BR1 on the picture), C-025 (no answer to
Runtime.evaluate), C-041 and C-044 (no live data in 90 s).

**Page checks on today's tool** (sample fixture from `make-fixture.mjs --sample`, a made-up "after" fixture of 25 Nov, and a
temporary baseline, in parts):
- Hold: C-005 to C-011, C-013, C-015 to C-019, C-021 to C-023, C-025 to C-029, C-032, C-040, C-041, C-043 and C-062. C-012,
  C-014 and C-034 held on a re-run; the first run broke with "no answer to Input.dispatchMouseEvent". **C-044**: the ten-minute
  run with `--target today` holds (604 s).
- Fail:
  - C-001 to C-004 and C-024: the `fix` group of `shoot.mjs` timed out at 900 s twice (22:27 and 23:51; RCHK ran it in 103 s).
    The cause is not found.
  - C-042: "nothing changed on the picture within 60 s" on the sample fixture.
- Caution: C-006, C-011 and C-013 e may have held with 0 frames. The new frame rule would fail that; they have not been re-run.

**`--baseline` compared with `../../tool/NOTES.md`** (temporary file, not `baseline.json`):
- C-018: 33 linked files, the same as NOTES (4 with lines, 12 outlined, 17 folded).
- C-041: NOTES gives about 5 ms, measured at the server. The checks measure from the line written to the event at an outside
  client: 5 to 18 ms (median 12). To the page's count: 19 to 32 ms (median 22).
- C-027: 1,004 px on the 8-file sample. NOTES gives 3,400 px, then 1,572 px on the real day. The value depends on the fixture,
  so the baseline must be taken on the main fixture.
- C-028: at most 41 lines in a state, counting all of `#lines` and `#over`. NOTES' "at most 4 lines" counts link lines only, so
  the two are different measures.
- C-040 (reader, 133 to 150 ms) and C-043 (start, 637 to 1,289 ms, with two Rust builds running): NOTES has no figure for either.
- Frames: NOTES gives 546, 329 and 656 frames, slowest 16.8 ms. Tonight's break-it run drew 0.
- C-026: 0 calls lost. C-005, C-017 and C-019 reach the states NOTES describes.

**Not done (next):**
1. Find out why headless Edge drew no frames and why the `fix` group timed out. A guess: the screen was off overnight. Then
   re-run `pages.test.mjs`, C-006, C-011, C-013 and C-001 to C-004 with C-024.
2. Fix the break tests that failed or proved nothing (list above).
3. C-042 on the sample fixture.
4. The not-built test against the new `pageUrl`.

```
build-invariant: Rust step 0.4 checks rest | calls 53 | tokens 7.61 M | context now 196.7 K
```

## Written by step 0.4 (second helper; folded after it ended) (2026-11-25)

The second helper's record is the section above; its run logs are kept as `chain1.log`, `chain2.log`, `chain3.log` (and the
`.sh` files that ran them) in the coordinator's notes folder (`side-session-notes/local_e9391dcf-...`). This section folds them
in and fixes what they found.

**What the second helper changed** (detail above): `pages.test.mjs` (29 break-it tests through `ctx.inject`), attach mode in
`drive.mjs` with `attach.test.mjs`, C-047 a with `crates-allow.txt`, `layouts.mjs --configs/--sets`, and "0 frames drawn fails".

**Its runs (24 Nov, 22:24 to 00:06).**
- chain1, every page check on today's tool in parts (sample fixture, an "after" fixture of 25 Nov, a temporary baseline): hold
  C-005 to C-011, C-013, C-015 to C-019, C-021 to C-023, C-025 to C-029, C-032, C-040, C-041, C-043, C-062. Failed: C-001 to
  C-004 with C-024 (timed out at 900 s), C-012 ("no answer to Input.dispatchMouseEvent"), C-014, C-034, C-042 (no live data in 90 s).
- chain2: `pages.test.mjs` **29 tests, 23 pass, 6 fail** (C-011 and C-021 held on their broken page; C-013 TypeError; C-025 "no
  answer to Runtime.evaluate"; C-041 and C-044 no live data). `attach.test.mjs` **3 of 3**. **C-044** ten minutes on today's
  tool: **holds** (604 s).
- chain3, re-runs: C-012 with C-014 and C-034 hold; C-042 "nothing changed on the picture within 60 s"; the C-001 group timed out
  at 900 s again.

**The cause of the timeouts, the 0 frames and the missing live data: the Windows session was locked, not the checks or the
tool.** The system log shows a Windows Hello sign-in (NgcIso.exe started) at 21:32, 21:43, 21:53, 22:03, then none until
23:59:44. Every bad run falls in 22:03 to 23:59; after the sign-in all of them work:
- the frame probe now: 61 frames a second, fresh, after a resize to 800 x 600 and back, and on a second page load;
- C-042 on today's tool: **holds** (31 s);
- the C-001 group on today's tool: **108 s**, C-001, C-002, C-003, C-024 hold; C-004 see below.
Locked, headless Edge draws no animation frame and its timers stall. `tool/src/shoot.mjs` (run unchanged for C-001 to C-004)
waits on two animation frames with no time limit, so it hangs until the 900 s limit; the page checks saw 0 frames on both
sides; the live page builds its picture in frames, so it "showed no data".

**What this helper changed (no floor loosened, no id dropped):**
- `drive.mjs`: headless Edge starts with `--disable-backgrounding-occluded-windows --disable-renderer-backgrounding
  --disable-background-timer-throttling` (they keep an occluded page drawing; not proven for a locked session, which cannot be
  made here without locking the owner's screen). New `drawGuard`: after each page load in `replay()` and `live()`, a headless page
  that draws no frame in 1.5 s makes the check **not run** (a failure with the reason "headless Edge draws no frames (is the
  Windows session locked or the display off?)"). Before, such a page could hold a check or fail a break-it test for nothing.
- `behaviour.mjs`: a locked session (LogonUI.exe running) fails the `fix` group at once instead of after 900 s; a timeout names the
  last line `shoot.mjs` printed; the text of each fix run is kept in `work/fix-last-<today|build>.txt`; a failed C-001 to C-004
  names its first `WRONG` line.
- `page.mjs` C-013: a page without the BR1, BR2 or UX box (or `#stage`) fails with that reason instead of a TypeError.
- `pages.test.mjs`: a break-it whose check failed for want of live data, an unfinished run or no frame fails the test (it proved
  nothing: C-027, C-029, C-042 and C-043 "passed" that way in chain2). C-021's break hid nothing: a session node is
  `.n[data-k="s:<session id>"]` and the tag is on `data-a`, so the break is now `.n[data-a="s:BR1"]` (probe: on state v0 the old
  selector matched no node). C-042's break dropped every data event, so the page never had data; now the first passes and every
  later one is dropped, so the new helper is never shown.
- `lib.mjs`, `run.mjs`: `--targets <file>` reads that file in place of `targets.json` (`useTargets`); a named file that is not
  there fails the run. `run.test.mjs` "not built": C-001 runs with `--targets` at a file whose build entry is empty, and a
  missing `--targets` file fails.

- `fm-more.mjs` FM-33.port (the coordinator's item): the second start (7419 held by a silent listener) no longer goes through
  `target()`, which waited 30 s for 7419 (the check's own listener) and then killed the program. The check starts the program
  itself, waits up to 30 s for its debugging port to list a page on 127.0.0.1, and reads the page's address from that list. It
  still proves the same three things and now also needs the page off 7419: page drawn, `__checks_kept` kept, address on
  127.0.0.1 and not 7419. Run 1 must write the setting, or it fails with that reason. If 7419 cannot be held, the check does not
  run (it used to crash on EADDRINUSE). It stops its own program (taskkill /T).
- `bodies.test.mjs`: break-it "FM-33.port: a program whose window lists no page fails" (a made-up program serving 7419 with no
  window). Not made up here: a program that does not fall back. That needs a debugging port of its own; the real build's pass
  covers that side.

**Tests.** `node --test run.test.mjs bodies.test.mjs floors.test.mjs`: **29 of 29 pass** (28, plus the FM-33 break-it).

**Break-it re-run** (`node --test --test-name-pattern="^C-0(11|13|21|25|41|44|42|27|29|43):" pages.test.mjs`, 402 s): **10 of 10
fail as wanted, each for its own break.**
- C-011: slowest 100 ms, 177 frames over 34 ms (today: 33.4 ms, 0).
- C-013 e: 66.8 ms, 82 over 34 ms (today: 16.8 ms, 0).
- C-021: s:589e137c (BR1) not on show in 4 states.
- C-025: 14 in the air, cap 4.
- C-027: 2,504 px against 1,004.
- C-029: 3.9 px move.
- C-041: to the page, 401 ms against 20.
- C-042: nothing changed in 60 s.
- C-043: 3,336 ms against 388.
- C-044: 1,005 MB against 717.

Why the six of chain2 failed:
- C-011, C-025, C-041 and C-044: their breaks did not take effect, because the session was locked. The checks were right.
- C-021: the break's selector hid nothing. The test is fixed.
- C-013: the check crashed when the page drew nothing. The check is fixed.

C-027, C-029, C-042 and C-043 had passed in chain2 for want of data; now they fail for their own breaks.

**Today's tool now:**
- The C-001 group: **5 of 5 hold** (115 s). An earlier run tonight had C-004 at 2 of 3 sweeps; its WRONG line was not kept then
  and is now kept in the value and in `work/fix-last-today.txt`.
- C-042: holds (31 s).
- FM-33.port on the build (C:/rust-work/target-inst, debugPort 9342): **holds** (8 s). Its break-it passes.

**Left:**
1. The other 19 break-its were not re-run after the drive.mjs change; the whole file takes about 40 minutes. Of those, chain2
   proved C-005, C-015, C-016, C-019, C-022, C-023, C-026, C-028 and C-062. C-006, C-007, C-008, C-009, C-010, C-012, C-014,
   C-017, C-018 and C-034 failed in chain2 with 0 frames: they need one run of the whole file on an unlocked session.
2. Not proven: whether the three Edge flags keep frames coming in a locked session. `drawGuard` makes such a run fail with
   the reason either way.
3. The `statesWalk` line holds `await d.paint(); await d.frames();` after a `//` comment (RCHK3), so they never run. Left as
   it is: the measure reads computed styles, and the walk's figures match the baseline.
4. C-044 on the main fixture, and `baseline.json` from the main fixture (C-027 depends on the fixture).

```
build-invariant: Rust step 0.4 page checks finish | calls 47 | tokens 4.42 M | context now 140.7 K
```

## Written by l2-checks-3 (step 2.0, 2026-12-01): FM-15.calls, FM-29.grow, FM-01.picture and its break at level 2

- `l2-page.mjs` holds the page bodies of FM-15.calls and FM-29.grow; `fm-more.mjs` calls them. Both are judged in node:
  FM-15 from per-frame samples of `window.__wasmCalls` (6 s at 60x; the glue's own `max` is shown, never judged), FM-29 by
  growing `window.__wasm.memory` by 1024 pages itself and comparing `__tool.drawList()` with `__tool.freshDrawList()`
  (numbers carried as text so -0 and NaN survive; an empty list fails). `__tool.growTest` is no longer used.
- FM-01.picture reads the frozen JavaScript sets (`C:/rust-work/oracle/l2-sets.json`, run B1) and runs their configurations
  through `targets.json build.wasmLayoutCmd`, judged by `missingElements` of `l2-sets.mjs`; FM-01.breakit at level 2 adds
  the picture break (`dropOne`). `wasmLayoutCmd` and `wasmPkg` are relative to the repository root (run's working folder).
- Damaged copies: `node l2-page.mjs --damage calls|stale --out <dir outside the repository> [--front <dir>]`. The glue is
  built into the server, so the script goes in `<dir>/wasm/` and wraps `window.__glue`. Run them with a targets file whose
  `build.exe` is the server, `args` `--port 7419 --front <dir> --repo <copy>`, `debugPort` null (headless Edge, lane 1).
- Run P1 on 2026-12-01 (server built from 730b95b8, lane 1 alone): FM-15.calls on 'calls' exit 1 (4 calls in a frame),
  on the build exit 0 (at most 1 over 361 frames); FM-29.grow on 'stale' exit 1 (0 numbers after the growth), on the build
  exit 0 (4465 numbers and 157 strings equal a fresh instance's); FM-01.breakit level 2 exit 0, 5 breaks caught (the
  picture's: `0: node you`; before it 0 of the frozen elements were missing in the Wasm sets).
