# Brief: the model build's own landing line, and one dry landing (stage P, beside mb-G0; kind build-invariant, model Opus)

Deliverable: `research-tree/build/model-build/LANDING-NOTES.md` (what was set up, the exact commands a builder and the
top session use to start, mark ready and land a unit, every command run with its output, what is left open; written
as you go; its last line, written last, is `DONE`) and the set-up it describes.

The owner's words outrank this brief; they are verbatim in `research-tree/build/MODEL-BUILD-STATE.md`. This unit
changes no gate and installs nothing.

## Read first, in this order

1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text). Then, as reference text
   only (read, never run, install nothing they name), in `research-tree/build/worker-skills/copies/`:
   `verification-before-completion/SKILL.md`, `writing-good-tests/writing-good-tests.md`, `diagnosing-bugs/SKILL.md`,
   `property-based-testing/SKILL.md`.
2. `research-tree/build/model-build/facts/EXISTING.md` part 4 (how a build lands units today); `.harness/kit.json`;
   `harness-kit/rust/crates/kit-unit/src/main.rs`; `research-tree/build/tools/lander.mjs`; `harness-kit/README.md`
   lines 160 to 190; `research-tree/build/MODEL-BUILD-ORCH.md` sections 3, 7 and 9; CLAUDE.md "Branches and owners".

## Why

The plan lands every unit through the kit's unit tool and a check. Another build is running today on the same
`.harness/kit.json`, the same lander, the landing line `build` and the copies directory `C:/rust-work/units` (two of
its units waited to land on 2 Dec at 06:55 UTC), and its check is for Rust crates. The model build must not land on
that line or through that queue, and whether the check passes a unit that touches no Rust crate is not known.

## What to build

- **A landing set-up of the model build's own**: a landing line and unit branches whose names cannot collide with
  the other build's (`build`, `u/fp-*`, `u/base`), local and never pushed; a copies directory of its own (not under
  `C:/rust-work/units`); a check for a Python unit: the `tests` commands of the unit's row
  (`research-tree/build/model-plan/<unit>.json`, the Rust plan's row format of EXISTING.md part 4), each a
  `docker run --network none` on the build's image, run through the lane with 4 slots for CPU test runs. Find how
  from the code: `kit-unit` takes `--project DIR` and reads `<project>/.harness/kit.json`.
- **Nothing the other build reads changes**: its `.harness/kit.json`, its lander, its landing line, its copies
  directory, its lanes. Do not edit or rebuild anything under `harness-kit/rust`. If the set-up cannot be had within
  these two limits, stop and hand back with exactly what is needed.
- **One dry landing**: an empty Python unit (one module, one test with the standard library's unittest on the image
  `d2-embed-gpu:3`; pytest is not in the image yet) under `research-tree/build/model-build/dry-landing/`, taken
  through start, commit, ready and land. It stays on the landing line as its record. And **one unit whose test
  fails**: its landing is undone and the line's head is where it was.
- Docker Desktop is stopped: start it for the dry landing and stop it after (with it up, free memory fell to 3.8 GB;
  six containers that are the owner's own come up with it and are left alone).

## Invariants (show each in the notes with the command and its output)

- The other build's `.harness/kit.json` has the same hash before and after; its branches and its ready directory are
  untouched by you.
- A landed unit's tests ran with the network off (the command line as run).
- A failing unit leaves the landing line's head unchanged.
- The landing line and the unit branches exist only locally.

## How to work

Do not put the path of the gated model root in a shell command or a helper's prompt. If a gate refuses a call, do not
work round it: note it and go on or hand back. Commit only on the model build's own lines, never on `bilal/build`,
`build` or a `u/fp-*` line; never stash, reset or switch the main checkout's branch. Keep each shell call under 240 s.
A done claim is the command's output read in the same step, not a memory of it.

token limit 15.9 M (expected about 10.6 M, basis r58-0110)

Return under 2 K tokens: the set-up in five lines, the commands for a builder's brief and for the top session, the
two landings' outcomes as printed, and anything left open.
