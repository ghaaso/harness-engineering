# First-page build: wiring into the gates (helper W1, build-invariant, Opus, 2026-12-01)

**Answer first: the unit gate and the floor gate do not hold this build yet.** The migration gate refused my edits of
`.claude/hooks/`, so the hooks are unchanged. In force now: the migration gate knows the build's steps (PLAN.md 4.0 to
5.0). Ready to apply: the code changes and their tests (`GATES-PATCH.md`) and the 18 rows (`rows/`). None of that patch
code has been run.

## Refusals, word for word
1. Edit of `.claude/hooks/migration-gate.mjs` (the pattern widening of item 4): `migration gate (floors and failure modes):
   a migration builder does not change the hooks, the settings or the commit hook that hold it to the floors (an owner
   record is needed).`
2. and 3. Two shell commands that only read the hooks to copy them into a work folder (`cp`, then `cat >`):
   `migration gate (floors and done): this command may write .claude/hooks/: a migration builder does not change the
   hooks, the settings or the commit hook.`

Why: my brief names `round9/migration`, so the gate classes me as a migration caller. Such a caller may change the hooks
only with an owner record its pattern reads, and today that pattern reads `r5\d-NNNN` ids only. The owner's order for
this work is fp1-0013 ("have it enforced, make it be followed"), and that id is not in a form it reads. No `r5\d-` record
covers this change. I did not work round the gate. After the third refusal I stopped writing to or copying the hooks.

## What is done (in force)
- **PLAN.md**, new section "First page of the session tool" (owner lines fp1-0011, fp1-0012, fp1-0013): 11 steps. 4.0 is
  F0, 4.1 F1a, 4.2 F2, 4.3 F3, 4.4 F4, 4.5 F5, 4.6 F1b, 4.7 F7, 4.8 F8, 4.9 F9 and 5.0 L. Each has kind and model,
  skills, checks and its limit. I checked the gate's parse of every row: kinds and skills come out as planned (for
  example 4.3 gives build with R and N; 4.9 gives build-invariant or build). So the migration gate now:
  - refuses a build start on the Rust folders that names no step;
  - refuses a step whose skill files are not named;
  - refuses a work kind the step does not allow. Build may still be raised to build-invariant here; only the unit gate's
    row check refuses that raise, and it is not in force yet.
- **ENFORCEMENT-TABLE.md**: legend entries UG and FG, and a row "R5e for the first-page build" that says what is in
  force, what is prepared and what is not seen.

## Ready, not in force
- **Rows** (`research-tree/build/units/first-page/rows/`, 18 files):
  - fp-F0, F1a, F1b, F2, F3, F4, F5, F7, F8 and fp-L. Each row holds kind, model, needs, skills, expected and limit
    (from FIRST-PAGE-ORCH.md (c) and the step-0 decisions), lane, copy (`C:/rust-work/units/<unit>`) and target. F3, F4
    and F5 are Sonnet; F0, F1a, F1b, F2 and L are Opus.
  - The coordinator's changes are in: fp-L (build-invariant, Opus, limit 9.2 M); F7 needs F4 and F5; F8 needs F4, F5 and
    L; the reused target folders. Cargo jobs: 8 for F2, 6 each for F3 and F4.
  - F9 is one row per unit it may repair (fp-F9-F0 to fp-F9-L). Each carries that unit's kind, model and skills, has no
    needs, and is marked `on_finding`. So the unit gate holds a repair to the right model, and the floor gate never
    demands one. With a single F9 row, one model would have to stand for both Opus and Sonnet repairs.
  - Staged outside `rust-plan/` on purpose. The Rust top's floor gate (b680340f, last written 22:02) would otherwise
    see fp-F0, fp-F1a and fp-L as ready and block its stop. They go into `rust-plan/` in the same step as patch F-d.
- **Patch** (`GATES-PATCH.md`), in exact old and new text:
  - M-a: the owner pattern takes any journal id. It is still only good with status owner in a day folder from 2026-11-24
    on, so it is never weaker.
  - U-a to U-g, unit gate:
    - holds every session on a `Session` line of FIRST-PAGE-BUILD-STATE.md;
    - for those sessions, only fp- rows count, so an old Rust unit is refused as not this build's;
    - counts one helper a unit over all those sessions' helper folders.
  - F-a to F-g, floor gate:
    - holds the session on the last `Session` line, which is the coordinator running the waves; an earlier one has
      handed over;
    - against fp- rows only, with holds read from FIRST-PAGE-BUILD-STATE.md;
    - counts unit-gate starts of any named session;
    - skips `on_finding` rows;
    - the Rust top never sees fp- rows, so its behaviour is unchanged.
  - Item 5 needs no extra code. Once the rows are in, the unit gate's existing U1 compares the started kind and model
    with the row.
- **Order to apply** (also in GATES-PATCH.md):
  1. M-a, by a session the migration gate does not class as a migration caller, or by the owner.
  2. The rest, with a brief line `owner: fp1-0013`. Copy the rows with F-d.
  3. Run the four test commands.

## Tests
- Run now on the unchanged hooks, after the PLAN.md change. Nothing broke:
  - `node .claude/hooks/unit-gate.test.mjs`: 15 of 15 pass.
  - `floor-gate.test.mjs`: 22 of 22.
  - `migration-gate.test.mjs`: 106 passed, 0 failed. It copies the real PLAN.md, so this covers the new section.
  - `selftest.mjs`: 245 passed, 0 failed.
- Written in GATES-PATCH.md, **not run**. Expected after applying: 20 unit, 27 floor, 113 migration, 245 selftest.
  - 5 unit cases:
    - a wrong model is refused, and so is build raised to build-invariant on Opus; the right kind and model pass;
    - needs not landed are refused, then pass once landed;
    - a second helper is refused, also when the first runs under another named session;
    - an old Rust row is refused for this build, while the Rust top still passes it and another session is untouched;
    - every named session is held, and without the state file the session passes.
  - 5 floor cases:
    - stop is blocked while an fp- unit is ready and a slot is free, and passes when none is;
    - a ready old Rust row is never demanded, nor an F9 row;
    - the Rust top never sees fp- rows, and its own row still blocks it;
    - an earlier named session passes, and so does another session;
    - an earlier named session's start counts and another session's does not; a Hold in the state file holds.
  - 7 migration cases:
    - an fp1- owner record passes; one that is not the owner's, or not in the journal, is refused;
    - a shell append naming an fp1- owner record passes;
    - step 4.3 raised to build-invariant passes this gate;
    - step 4.3 without wasm-note is refused;
    - step 5.0 is known.

## Not enforced, even after applying
- A wrong row: the gates trust the row files.
- F3 and F4 landing only after F1b. That is a landing order, not a start need; the coordinator keeps it.
- An F9 row starting only on a breaking finding of F7 or F8. It has no needs, by the coordinator's change; one round
  holds because there is one row a unit.
- Cargo jobs and the reused target folders. These are brief text. U3 allows tool writes in `target-<unit>`, not the
  reused folder, but cargo writes through the shell, which U3 does not see.
- At most three cargo builders at once. This follows from the needs: F2, F3 and F4 are the only three that can overlap.
  No WIDTHS.md line was added, because that file is outside my brief.
- A second helper in another named session within its first 16.7 s, before its meta file shows.
- A builder whose prompt hides its paths. Writes through the shell or by scripts.
- From now until the patch is applied: everything above except the migration gate's step check.

Calls: 33. Done: steps in PLAN.md (in force) and 18 rows plus the gate patch with 17 planted tests (prepared, not run);
the unit and floor gates do not hold the first-page build until GATES-PATCH.md is applied by a session the migration gate
allows.
