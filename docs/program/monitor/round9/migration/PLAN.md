# The move of the session tool to Rust: the plan, step by step

Written 2026-11-24 by helper RPLAN (analyse, Opus). His words (`../FEEDBACK-3.md`, `../MIGRATION-BRIEF.md` sections 0, 1,
2a) outrank this file. Requirements and floors: `SRS.md`; checks: `CHECKS.md`, run by
`node docs/program/monitor/round9/migration/checks/run.mjs --level <n>`; failure modes: `FAILURE-MODES.md` (FM-nn);
skills: `SKILLS.md`.

**Deliverable:** level 1, a Rust program in its own window showing the approved picture unchanged, with live answer and
stop reaching the real sessions where the app allows it, installed in one step and started from a plugin. Then level 2
(the picture's logic in Rust compiled to WebAssembly), then level 3 (the hooks run by one Rust program, if the
measurement says it pays). A level is done when `checks/run.mjs --level <n>` exits 0 as the migration hook ran it; nothing
counts as done before.

## Where things live
- **Rust workspace (source only):** `docs/program/monitor/round9/rust/`, in this repository so the commit check and the
  migration hook see every change. A source file sits about 110 characters deep, well under Windows' 260.
  `Cargo.toml` (lint table L and profiles, protected), `Cargo.lock` (committed), `rust-toolchain.toml` (1.100.0, clippy,
  rustfmt; the Wasm target added at level 2), `.cargo/config.toml` with `[build] target-dir = "C:/rust-work/target"`,
  `.gitignore` with `target/`. Members: `crates/reader` (program `reader`), `crates/server`, `app/src-tauri` (program
  `session-tool`), `crates/picture` (level 2), `crates/hooks` (level 3, program `harness-hooks`), `plugin/`, `glue/` (level 2).
- **Build output (several GB):** `C:/rust-work/target/`, and `C:/rust-work/target-<helper>/` for builders that run at the
  same time (FM-05). Outside the repository and outside Documents (synced and scanned folders slow and lock builds, FM-07).
- **Private data off the repository:** frozen session files `C:/rust-work/fixtures/<stamp>/`, the old code's outputs
  `C:/rust-work/oracle/` (hashes in `checks/oracle.sha256`), `C:/rust-work/preflight.json`, `C:/rust-work/loops/`.
- **Toolchain:** rustup's defaults, `C:/Users/User/.rustup` and `C:/Users/User/.cargo`. **Skills:** `skills/vendor/`.
- **Plugin, a thin launcher:** `rust/plugin/.claude-plugin/plugin.json` and one command, `commands/sessions.md`, that runs
  the installed `session-tool.exe` (one copy: a second start brings the open window forward). The plugin files hold no
  logic: at most 2 KB of text and no `.js`, `.mjs`, `.rs` or `.py` file (a check of step 1.5), except the one relay
  script he approved on 2026-11-24 (owner: r57-0086): a mod that carries his answers and stops from the program's local
  server into live sessions, holding none of today's logic or names (C-047). Everything else is inside
  the compiled program. What stays readable: at level 1 the page's JavaScript, embedded in the program; at level 2 only
  the drawing glue and the styles. A fully native picture is decided after level 2 from what memory and protection still
  lack (step 2.5), as he accepted.

## Models (tier routes, `.claude/hooks/tier-routes.json`; no Fable, r57-0082)
Sonnet `build` for plain code; Opus `build-invariant` for fences, checks and hooks; Sonnet `run` and `read` for
measurements and installs; one Opus `refute` review per level; the development session is Opus `orchestrate` (its helpers
have no helpers of their own). Every builder brief names the step, the skill files to read first, the FM checks it must
pass, a call budget, and its token limit; the coordinator writes each crate's types and signatures before a builder
fills the bodies (U-01, FM-06). Rule 8: the first working window is shown to him as one screenshot before the review; one
review per level; a repair round only for breaking findings.

Skill keys: **R** `rust-best-practices`, **M** Microsoft excerpt, **P** `tauri-knowledge-patch`, **C** `tauri-commands`,
**S** `tauri-security-capabilities-authoring`, **W** `tauri-bundling-windows-signing`, **N** the local Wasm note (step 2.0).
"B" is the base checks B1 to B4 of FAILURE-MODES.md, which every step passes, with FM-02, FM-03 and FM-06.

## Token figures (bases)
Run helper 1.55 M, read helper 2.05 M (r57-0188, averages). Build unit 14 M: the low end of a first builder helper's
14 to 28 M (r57-0173), because each unit ports one module against a ready oracle. Invariant unit 21 M, the middle of that
range. Review 10.6 M (r57-0173, blind Opus refuter median). Coordinator 9.6 M a level (40 calls at 0.24 M a root call,
r57-0173). **Limit = 1.5 x expected:** r57-0173's largest builder unit was 48.0 M against its median 32.3 M (1.49x), and a
sum of several units spreads less than one unit. The meter took about 62 M tokens a point (r57-0173).

## Step 0: before level 1 (inside level 1's cap)
| Step | What | Files | Kind, model | Skills | Checks | Exit gate | Tokens |
|---|---|---|---|---|---|---|---|
| 0.1 | On his approve: the installs of SKILLS.md section 4 for level 1; read the Build Tools parts' size from the installer before it runs (F5); copy the skills; preflight | `C:/rust-work/preflight.json`, `skills/vendor/` | run, Sonnet | none (reads the rustup and Tauri prerequisite pages) | FM-07.preflight; the empty-Rust-main floor of FM-08.floor | preflight passes | 1.55 M (r57-0188) |
| 0.2 | Freeze the fixtures; run today's reader on them for the oracle; measure what SRS lacks (F4: memory, start to first picture, `/data.json` delivery) and the hook cost per tool call today (F2) | `C:/rust-work/fixtures`, `oracle`, `checks/budgets.json` | run, Sonnet | none | FM-01.oracle; FM-08.floor | the figures are written | 1.55 M (r57-0188) |
| 0.3 | Facts F1 and F3: what an outside program can use to answer or stop a live session in the app; how a plugin starts a local program and whether it can show a page in the app's pane. Read the official docs, then one probe from the development session itself (a child cannot start sessions) | `migration/facts/F1-F3.md` | read, Sonnet | none | none | both facts written with their source | 2.05 M (r57-0188) |

| 0.4 | Finish the floor checks before the baseline of 0.2 is taken: apply his corrected floors (r57-0083) to the check bodies (C-004, C-006, C-011, C-013 e, C-022, C-040, C-041, C-043, C-044, C-052); the "Not done (next)" list of `checks/README.md` (section "Written by RCHK3"): FM-02.count, `layouts.mjs --sets` and `--configs`, the C-044 run, the page break-it tests, `--baseline` against `tool/NOTES.md` | `migration/checks/` | build-invariant, Opus | none (Node check code) | FM-02 (no check weakened, no id dropped) | `node --test` on the checks' tests passes; every page check holds on today's tool | 8 M (r57-0173: RCHK2 and RCHK3 used 6.1 and 11.9 M for 64 bodies and their run) |

Order of step 0: 0.1 and 0.3 at once; 0.4 after 0.1; 0.2 after 0.4 (the baseline uses the corrected checks).
His approvals of 2026-11-24: r57-0083 (the three corrected floors), r57-0084 (the installs, exactly), r57-0085 (cap 143 M).

## Level 1: the Rust program with its own window (expected 95 M, limit 143 M)
| Step | What is built | Files | Kind, model | Skills | FM checks | Exit gate | Tokens |
|---|---|---|---|---|---|---|---|
| 1.1 **Trial** | The reader: session files to the page's data, ported from `monitor/build/snapshot.mjs`, `tool/live/convert.mjs`, `tool/live/asks.mjs` (47,870 bytes of JavaScript) | `rust/crates/reader` | build, **Sonnet** | R | B; FM-01.data, .breakit, .oracle; 04; 07; 08.reader; 09.grep; 11; 12; 13; 16; 17.lock; 21; 22; 23; 24; 25 | `run.mjs --level 1 --only <these>` exits 0 | 14 M (r57-0173) |
| 1.2 | The store, the tail of `.claude/logs/*.jsonl`, the read step at most once per 30 s, `/data.json` and `/live`, ported from `tool/server.mjs` | `rust/crates/server` | build, Sonnet (Opus if the trial says so) | R | B; 05; 08; 09.grep; 10; 12; 13; 14; 16; 21; 22; 23; 25 | the step's checks | 14 M (r57-0173) |
| 1.3 | The fences: `/file` (read-only, 300 KB, inside the repository by real path, never `.git` or env files, same site only), `/fail`, `/open`, `/outbox`; live answer and stop through the route F1 found. If F1 finds none, answer and stop stay as today (written to the outbox, the page says so) and the step reports it; nothing is built around the app | `rust/crates/server/src/guard.rs`, `outbox.rs`, `answer.rs` | build-invariant, Opus | R, M | B; FM-01 (same answers as today's server on recorded requests); 12; 19.guard, .bind; 21; 22; 23; 25 | the step's checks | 21 M (r57-0173) |
| 1.4 | The window: Tauri 2 shell loading the unchanged page from the program's own server on 127.0.0.1:7419, as today (so `shoot.mjs` runs unchanged); no Tauri permissions beyond the window's own; F7 and F8 measured here | `rust/app/src-tauri` | build, Sonnet | R, P, S (C only if a command is added) | B; 09.nonode; 14.cmd; 18; 19.caps, .asset; 20 (if a policy is set); 24; 25; 31.emit; 33.port; 34; the behaviour checks of CHECKS.md in the window | the step's checks; **first working window shown to him** | 14 M (r57-0173) |
| 1.5 | The installer (NSIS, per user, WebView2 `embedBootstrapper`) and the plugin launcher | `rust/app/src-tauri/tauri.conf.json`, `rust/plugin/` | build, Sonnet | P, W | 09.install; 26.size; 32; 33.conf; 35 (given-out copies only); 36; the plugin check above | the step's checks | 7 M (half a unit: configuration and a launcher) |
| 1.6 | Level gate, one blind review of the level's diff against SRS and the U-list, repairs for breaking findings only | — | run (gate), refute Opus | M | all of level 1 | **`run.mjs --level 1` exits 0** | 10.6 M (r57-0173) |
| — | Development session, level 1 | — | orchestrate, Opus | — | — | — | 9.6 M (r57-0173) |

Level 1 sum: 5.15 M (step 0) + 14 + 14 + 21 + 14 + 7 + 10.6 + 9.6 = **95.4 M expected, limit 143 M** (about 1.5 meter
points expected, 2.3 at the limit).

**The trial settles Sonnet for plain Rust.** Sonnet is enough when, in one helper run within 21 M (1.5 x 14 M): the data
check passes on the release program (no fact of today's reader missing or different; more is allowed) and fails on the
damaged copy; every check of step 1.1 passes with FM-02.hash unchanged; and FM-06.loop never stopped it. Then Sonnet
builds the plain steps (1.2, 1.4, 1.5, 2.1 to 2.3). Otherwise one fresh Opus helper gets the same brief and the failure
report; if it passes, the result goes into the journal as a fact (`tools/journal.mjs`) and the change of route for Rust
is shown to him with both token figures (the routes file changes on his approve:). If both fail, level 1 stops and is
reported: the brief or the check is wrong, not the model. After the trial, steps 1.2 to 1.5 are re-priced by the trial's
tokens per KB of JavaScript; the cap does not move.

## Level 2: the picture's logic in Rust, compiled to WebAssembly (expected 83 M, limit 125 M)
| Step | What is built | Files | Kind, model | Skills | FM checks | Exit gate | Tokens |
|---|---|---|---|---|---|---|---|
| 2.0 | The level-2 installs (SKILLS.md items 8, 9); the JavaScript baselines (frames, layout time over the 88 layouts, element lists); the level-2 checks (FM-01.picture, 15.calls, 29.grow); a read helper writes the local Wasm note N | `checks/`, `skills/vendor/wasm-note.md` | build-invariant Opus (checks); read Sonnet (note) | M | FM-01.breakit on the new checks | the new checks run and fail on a damaged copy | 10.5 M (half an invariant unit) + 2.05 M (r57-0188) |
| 2.1 | Layout, rails, wrapping, tracks, label placement and hit zones from `tool/src/draw.js` (69,993 bytes), returning a flat draw list | `rust/crates/picture` | build, Sonnet (or Opus by the trial) | R, N | B; 01.picture; 04; 15; 17.wbg; 24.wasm; 30 | the step's checks | 28 M (two units, r57-0173) |
| 2.2 | The page logic of `tool/src/app.js` that is not DOM wiring: views, steps, the wheel rule, the dragged box, playback | `rust/crates/picture` | build, Sonnet | R, N | B; 01.picture; 04; 15; 30 | the step's checks | 14 M (r57-0173) |
| 2.3 | The glue: one `update`, one `frame`, views made fresh, the draw-list walker, the panic hook, the content policy | `rust/glue/`, `crates/server` (policy header) | build, Sonnet | N, P | B; 15.calls; 20; 26.size; 29; 30 | the step's checks; first working picture shown to him | 7 M (half a unit) |
| 2.4 | Level gate and one review | — | run, refute Opus | M | all of level 2 | **`run.mjs --level 2` exits 0** | 10.6 M (r57-0173) |
| 2.5 | Measure what decides a native picture: the window's memory (all its processes) and the bytes still readable in the install | `migration/facts/native.md` | run, Sonnet | none | none | written | 1.55 M (r57-0188) |
| — | Development session, level 2 | — | orchestrate, Opus | — | — | — | 9.6 M (r57-0173) |

Level 2 sum: 10.5 + 2.05 + 28 + 14 + 7 + 10.6 + 1.55 + 9.6 = **83.3 M expected, limit 125 M**.

## Level 3: the hooks run by one Rust program (expected 86 M, limit 129 M)
| Step | What is built | Files | Kind, model | Skills | FM checks | Exit gate | Tokens |
|---|---|---|---|---|---|---|---|
| 3.0 | **Gate:** take F2 (step 0.2) and the empty-Rust floor (0.1). Go only if today's hook time per tool call (median, all hooks of that call) is at least twice the Rust floor, so level 3 can at least halve it; report the time saved per day at today's 6,586 calls (`tool/NOTES.md`). Otherwise stop, record the result, build nothing | `checks/budgets.json` | run, Sonnet | none | FM-08.floor | the go or stop is written | 1.55 M (r57-0188) |
| 3.1 | One program `harness-hooks <name>` for the 10 hooks of `.claude/hooks/` and the migration hook, in three units: (a) window-ceiling, tier-hook, record-guard (every call); (b) plan-gate, count-gate, fanout-gate, creep-gate, the migration hook; (c) owner-report, journal-watch, library-start. Oracle: each hook's `*.test.mjs` and recorded payloads | `rust/crates/hooks` | build-invariant, Opus | R, M | B; FM-01.hooks, .breakit; 04; 08.hooks; 12; 22; 23; 26.tree, .async; 28 | the step's checks per unit | 63 M (three units, r57-0173) |
| 3.2 | Switch over one hook at a time in `.claude/settings.json`, the Node script kept until its parity passes (FM-09); the settings change on his approve: | `.claude/settings.json` | run, Sonnet | none | FM-01.hooks on live payloads | **`run.mjs --level 3` exits 0** | 1.55 M (r57-0188) |
| 3.3 | One review | — | refute, Opus | M | all of level 3 | — | 10.6 M (r57-0173) |
| — | Development session, level 3 | — | orchestrate, Opus | — | — | — | 9.6 M (r57-0173) |

Level 3 sum: 1.55 + 63 + 1.55 + 10.6 + 9.6 = **86.3 M expected, limit 129 M**.

## Development cap per level (his cap is the hard stop; these are the computed figures)
| Level | Expected | Limit (1.5x) | Meter points at the limit (62 M a point) |
|---|---|---|---|
| 1 (with step 0) | 95 M | 143 M | 2.3 |
| 2 | 83 M | 125 M | 2.0 |
| 3 | 86 M | 129 M | 2.1 |

## Open facts (measured, not asked)
- **F1** What an outside program can use to answer or stop a live session in the app (today nothing carries the outbox
  into the app, `tool/NOTES.md` section 4). Step 0.3; step 1.3 depends on it.
- **F2** What the hooks cost per tool call today: each hook's whole-process time, 30 runs on recorded payloads, summed
  per kind of call (a Bash call runs window-ceiling, tier-hook, record-guard and journal-watch). Step 0.2; level 3 depends on it.
- **F3** How a plugin starts a local program, and whether it can show the page in the app's own pane (the page is kept
  under the pane's 500,000 bytes). Step 0.3; step 1.5 depends on it.
- **F4** Today's values the SRS has none for: memory of server and page, time from start to first picture, `/data.json`
  delivery time. Step 0.2; the level 1 gate depends on them.
- **F5** Download size of the Build Tools parts and of the NSIS fetch, read from the installers before they run. Step 0.1.
- **F6** Size of the build output and time of a clean build. Step 1.1; sets the disk budget.
- **F7** Whether `shoot.mjs` can drive the real window through WebView2's remote debugging. Step 1.4; if not, the checks
  run on the same address in headless Edge (the same engine) and one screenshot of the real window is looked at.
- **F8** Whether `unsafe_code = "forbid"` holds in the Tauri crate (its macros). Step 1.4; if not, `deny` there only.
- **Needed from the checks builder:** `run.mjs --only <check ids>`, so a step inside a level can be gated on its own checks.

## Tokens of this helper

Output of `node research-tree/build/tools/tokens-self.mjs "RPLAN"`, taken after the three files were written:

analyse: RPLAN skills, failure modes, plan | calls 22 | tokens 2.06 M | context now 196.6 K
