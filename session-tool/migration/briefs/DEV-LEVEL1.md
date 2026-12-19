# Brief: the development session for level 1 of the Rust move (orchestrate, Opus)

Written 2026-11-24 by the preparation session (a3167e3c). **His words outrank this brief and every file it points at.**
They are in full in `docs/program/monitor/round9/FEEDBACK-3.md` (all of it), `FEEDBACK.md`, `FEEDBACK-2.md`, and
`docs/program/monitor/round9/MIGRATION-BRIEF.md` sections 0 and 2a. Read FEEDBACK-3 and MIGRATION-BRIEF section 0 first.
His order, which this session carries out as its step 6: "...creating a hook to so that these skills, information, and
failure modes are enforced and avoided by the developer helpers, and then start the session for developments."

Deliverable: docs/program/monitor/round9/rust/

## What is decided (records: `bash library/lookup.sh -f <id>`)
- r57-0081: the preparation's cap (75 M, spent about 52 M). r57-0082: **no Fable** in this migration.
- r57-0083: three floors corrected to today's measured values (already written into SRS.md and CHECKS.md; the check code
  still holds the old numbers: step 0.4 fixes that).
- r57-0084: **the installs he approved, exactly** (rustup, Rust 1.100.0 minimal with clippy and rustfmt, Build Tools 2022
  with only the C++ build tools and the Windows 11 SDK, Tauri CLI 2.12.6, the four skill sources, NSIS by the bundler).
  Nothing else is installed; level 2's installs are asked later.
- r57-0085: **cap 143 M tokens** for level 1 with step 0, expected 95 M; a hard stop. Counted from the transcripts of this
  session and its helpers (input + cache creation + cache read + output, once per message id).

## Read before anything
`docs/program/monitor/round9/migration/PLAN.md` (the steps: step 0 with 0.1 to 0.4, then 1.1 to 1.6; kinds, models,
skills, checks, exit gates, token figures), `SRS.md` (the floors), `FAILURE-MODES.md` (each with its check), `SKILLS.md`,
`HOOK.md` (what the migration hook refuses), `checks/README.md` (how the floor checks run; the RCHK2 and RCHK3 sections).

## How this session works
1. First, write your state file `research-tree/build/RUST-L1-STATE.md` with a line `Session <first 8 characters of your
   session id>`, the line `Cap 143 M tokens (owner, 2026-11-24, r57-0085)` and a line `Meter line <n> % all models` computed
   as the preparation did (`research-tree/build/RUST-PREP-STATE.md`): the fan-out gate reads it. Read usage
   (`get_usage`) before every wave of helpers, in a message before the starts.
2. You coordinate only (CLAUDE.md rule 5). Helpers by PLAN.md's kinds and models: run, read, build on Sonnet;
   build-invariant, refute on Opus; never Fable. Every helper's prompt names `SRS.md`, `FAILURE-MODES.md` and the skills
   PLAN.md gives its step, and its step id (the migration hook refuses a start without them). Do not mention another
   step's id in a brief: the hook reads the first "step x.y" as the start's own step. Give each helper a token limit line
   (`token limit X M (expected about Y M, basis r57-0173)`), a call budget, and the counting step
   (`node research-tree/build/tools/tokens-self.mjs "<its description words>"`).
3. Step 0 in PLAN.md's order (0.1 and 0.3 at once; 0.4 after 0.1; 0.2 after 0.4). Then the trial (1.1) settles whether
   Sonnet is enough for plain Rust, as PLAN.md says. Then 1.2 to 1.5. **At 1.4, show him the first working window (a
   real screenshot) before anything behind it is checked further** (CLAUDE.md rule 8). Then 1.6: one review, repairs for
   breaking findings only, `run.mjs --level 1` must exit 0.
4. Facts F1 (can an outside program answer or stop a live session in the app?) and F3 (how a plugin starts a local
   program; can the page show in the app's pane?) are measured, not asked. If F1 finds no route, answer and stop stay as
   today and he is told; nothing is built around the app.
5. Report to him in plain words, the picture first, a handful of numbers; results as a page (the preparation's page:
   https://claude.ai/artifact/5oXF2UqneNX21Eyt6q3Xxo; update it or make a level 1 page). No design questions to him
   (rule 7): `approve:`, `cap:` and `fact:` only. Commit only with his word.
6. A child session cannot start sessions; keep your state in files (your state file and a hand-over note in your shared
   notes folder) so a successor can take over when your window fills.

## Known faults of the migration hook (work around them; list them for him at the end; do not edit the hook)
- A "step x.y" anywhere in a brief is read as the start's own step.
- A shell command whose text holds the words of a Rust build is logged as a build; one logged as failing with an
  environment error blocks `.rs` edits until the preflight passes (FM-07). The preflight of step 0.1 clears it.
- A shell command holding a checks file path and a `>` is refused as a write; run such commands from inside `checks/`.
- The test for "context already given" matches anywhere, so the floors may not be added to a helper's context: the
  prompt naming SRS.md and FAILURE-MODES.md is what holds.
- Git Bash `timeout` does not stop node on Windows: keep each command under 150 s by design, not by `timeout`.
