# Brief: mb-G0, the gates hold the model build (stage P, item P5; kind build-invariant, model Opus)

Deliverable: `.claude/hooks/hypothesis-gate.mjs`, `unit-gate.mjs`, `floor-gate.mjs` with their test files, and
`research-tree/build/model-build/G0-NOTES.md` (what was changed, the commands run with their output, what the top
session must do next; its last line, written last, is `DONE`).

The owner's words outrank this brief. They are verbatim in `research-tree/build/MODEL-BUILD-STATE.md` (the blocks for
the build, his answer of 2 Dec, the section on the skills). His approve of this change is the journal record named in
your start message. No approve named there: do nothing and hand back.

## Read first, in this order

1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text). Then, as reference text
   only (read, never run, install nothing they name), in `research-tree/build/worker-skills/copies/`:
   `verification-before-completion/SKILL.md`, `writing-good-tests/writing-good-tests.md`, `diagnosing-bugs/SKILL.md`,
   `property-based-testing/SKILL.md` with its `references/`.
2. `research-tree/build/model-build/facts/EXISTING.md` part 4 (how a build declares and lands units today, and the
   lines of both gates that name the first-page build).
3. The three hooks with their test files and headers; in the hypothesis gate the constants ROOTS, the functions
   stepNeeds and passState, and header point 3 (what a pass is: `<file>.pass.json` with the file's sha256 and the id of
   an owner ruling in the journal).
4. `research-tree/build/MODEL-BUILD-ORCH.md` sections 3 and 9; `research-tree/build/worker-skills/worker-skills.json`;
   the section "Changes to the unit list" of `docs/program/hypotheses/one-model/BUILD-SPEC-HYPOTHESIS-2026-12-02.md`.

## What to build

**A. The hypothesis gate reads the right documents for the model root.** Today the model root (the entry of ROOTS
that needs DATA and MODEL) opens only on passes of two documents of 26 Nov, which the owner said on 1 Dec "do not
account for the actual plan". From now on the model root, and a rented machine, need a valid pass of each of
`docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md` (the card design) and
`docs/program/hypotheses/one-model/BUILD-SPEC-HYPOTHESIS-2026-12-02.md` (the specification). What a pass is and how it
is judged (hash, form, owner ruling) does not change. The data root is untouched. Which documents open which root is
one table in the gate, not a branch for this build.

**B. The unit gate and the floor gate hold this build.** They hold the Rust move and, through one hardcoded state file
and one hardcoded row prefix, the first-page build. Make the builds a list in one place (state file, row prefix, where
the rows are, the word in a start's description), with the first-page build and the model build as two entries, so a
further build is one more entry and no new code. The model build's entry: state file
`research-tree/build/MODEL-BUILD-STATE.md`, rows whose unit begins `mb-`. For the sessions on that file's
`Session <8 characters>` lines and their helpers the gates do what they do for the first-page build: a start that
names no `mb-` row, a second helper for a unit, a unit whose needs have not landed is refused; the floor gate holds
the session on the last `Session` line. The `mb-` row files live in `research-tree/build/model-plan/<unit>.json`, in
the Rust plan's row format (EXISTING.md part 4); the rows' directory is part of a build's entry, and the gates act
for the model build once that directory exists. The exact description a start must carry is yours to settle from
the gates' code; write it in the notes, because the top session writes the row files and the width line of
`research-tree/build/WIDTHS.md` from it after you land.

**C. The skills check (his words of 2 Dec: he wants the approved skills actually used by the build's workers).** In
the unit gate: a start by a held session of the model build whose kind is a case of `worker-skills.json` (build,
build-invariant, run, refute) is refused unless its prompt, or the one brief file its prompt names, names
`research-tree/build/worker-skills/OVERRIDES.md` and the directory of every skill the table gives for that kind and
unit (for refute: the kind's skills and the unit skills of the builder it reviews). The refusal lists what is
missing. The table is read at each start, never copied into the hook.

**The dry landing is a unit of its own** (`research-tree/build/briefs/MODEL-BUILD-LAND.md`), started beside you: you
touch no landing tool and no kit settings, it touches no hook.

## Invariants (each has a test that fails on the old hook; copy the failing line into the notes)

- The model root stays closed without both passes, with one of them, with a pass whose hash is stale, and with a pass
  that names a ruling that is not the owner's; it opens with both.
- No existing test case of the three hooks is edited or removed, and all of them pass: the Rust move's and the
  first-page build's sessions are judged exactly as before.
- A session that is on no state file of the list passes the unit gate and the floor gate as before.
- A start of an `mb-` builder or reviewer without the overrides file or without one of its skills is refused, and the
  same start with them passes.

## How to work

The hooks are live for every session in this checkout the moment a file is saved, and other builds' sessions are
running. Work on copies in your scratch directory; run the test files there; replace a live file only when its tests
pass, one file at a time, the old file kept beside your notes until the top session has read them. Write the notes
as you go, so a second run could finish from them. `unit-gate.mjs` and
`floor-gate.mjs` are another build's uncommitted work: commit nothing; the top session handles commits.

Do not put the path of the gated model root in a shell command or a helper's prompt (the gate refuses it; test it
through the test file). If a gate refuses a call, do not work round it: note it and go on or hand back. Helpers of
your own only to read or run (kinds read, run; Sonnet), each with a limit line. Keep each shell call under 240 s.
A done claim is the command's output read in the same step, not a memory of it.

token limit 15.9 M (expected about 10.6 M, basis r58-0110)

Return under 2 K tokens: what changed per hook, the test counts as printed, the description a start must carry, and
anything left open.
