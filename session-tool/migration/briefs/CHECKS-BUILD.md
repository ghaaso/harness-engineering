# Brief: build the floor checks runner (build, Sonnet, helper RCHK)

token limit 7 M (expected about 4 M, basis r57-0173 and r57-0188)

## His words (they outrank this brief)
`docs/program/monitor/round9/FEEDBACK-3.md` (d): the new version must not fall below the benchmarks and may go as far
above as it can. `MIGRATION-BRIEF.md` section 2.2 (the floor checks).

## Read
`docs/program/monitor/round9/migration/CHECKS.md` (every check, its floor, its level), `FAILURE-MODES.md` (every FM
entry's check: the exact command, lint or measurement), `PLAN.md` (where the Rust workspace lives, the steps and levels),
`SRS.md` only to settle a doubt. Today's tool: `docs/program/monitor/round9/tool/src/shoot.mjs` (headless Edge, no
install), `tool/server.mjs`, `tool/live/convert.mjs`, `tool/NOTES.md`.

## Build
`docs/program/monitor/round9/migration/checks/run.mjs`, plain Node (v24), nothing installed:
- `node docs/program/monitor/round9/migration/checks/run.mjs --level <1|2|3>` runs every check of that level (a check
  marked for several levels runs at each). Exit 0 only when every floor holds. Otherwise exit 1 and one line per failed
  check: `FAIL <id> floor <floor> found <value>`. A check that cannot run (a tool missing, the Rust program not built
  yet) is a failure with the reason as its value, never a pass and never skipped silently.
- `--list` prints every check id it implements with its level; it must include every C-id of CHECKS.md and every FM-id
  of FAILURE-MODES.md that has a check. `--only <id>` runs one check.
- Reuse `shoot.mjs` for the behaviour checks and the numbers (call it, or move its check functions into a module both
  use; do not change what it checks). Write a level-1 data check that runs today's reader and a given Rust reader
  command on the same session files and fails when the Rust side lacks any fact today's yields (more is allowed).
- The failure-mode checks that need the Rust toolchain (cargo fmt, clippy with named lints, tests, release-profile
  settings, banned patterns) run against the workspace PLAN.md names; until the toolchain and workspace exist they fail
  with "not installed" or "not built".
- Person checks (the stranger test) are listed by `--list` with "person" and are not run; run.mjs prints them as a
  reminder after the automatic checks.
- A test file `checks/run.test.mjs` that shows: a failing check gives exit 1 and its line; a missing tool fails, not
  passes; `--list` covers every id in CHECKS.md and FAILURE-MODES.md (it parses both files, so a new floor added later
  without a check fails the test).
Run the test once, and run `--level 1` once on today's machine (it is expected to fail on the Rust parts); put both
outputs in `checks/README.md` with how to run it.

## Rules
Plain words in every message and file. Write only under `docs/program/monitor/round9/migration/checks/` (and a small
change to `tool/src/shoot.mjs` only if you move its checks into a shared module, behaviour unchanged). Headless Edge runs
are short; keep any one command under 150 s (memory note: helper commands over about 180 s are moved to the background).
Call budget about 60 tool calls. Last, run `node research-tree/build/tools/tokens-self.mjs "RCHK"` and put it at the end
of `checks/README.md`. Final reply under 120 words: what runs, how many checks per level, the test result, tokens.
