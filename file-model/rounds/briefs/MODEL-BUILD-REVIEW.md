# Brief: the one blind review of a group of landed units of the model build (kind refute, model Opus)

Your start message names the group's units and your deliverable file. The owner's words outrank this brief; they are
verbatim in `research-tree/build/MODEL-BUILD-STATE.md` ("The owner's words for the build") and
`research-tree/build/DATA-CONTRACT-STATE.md` (among them: "we need to get our part of the work done very right, so
that this money doesn't go wasted"; both designs are unproven, nothing is dropped by argument).

## Read first, in this order

1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text). Then, as reference text
   only (read, never run, install nothing they name),
   `research-tree/build/worker-skills/copies/code-review-and-quality/SKILL.md` and
   `research-tree/build/worker-skills/copies/writing-good-tests/writing-good-tests.md`, and any unit skill your start
   message names. One review, by you alone (override 6): no second reviewer, no review of this review.
2. The claims you test, not the builders' reasoning: each unit's row `research-tree/build/model-plan/<unit>.json`
   (`plan_rows`, `checks`, `tests`, `spec_blocks`, `learning`); the blocks of
   `docs/program/hypotheses/one-model/BUILD-SPEC-HYPOTHESIS-2026-12-02.md` the rows name, in full; the last section of
   each learning file the rows name. Do not read a unit's `NOTES.md` before you have your own results; read it last,
   to see what the builder already said and handed back.
3. The work, as landed: the branch `mb/land` of the clone `C:/model-build/repo`, the paths of each row's `files`.
   `research-tree/build/model-build/LANDING-NOTES.md` says how the tests run.

## Where you work

A scratch copy of your own, never a builder's copy and never the clone's own checkout:
`git -C C:/model-build/repo worktree add --detach C:/model-build/reviews/<first unit of your group> mb/land`.
Break statements there only. Run a row's test commands as written (network off, the build's image), with `MB_COPY`
set to your scratch copy, one container at a time, each shell call under 240 s. Commit nothing, land nothing, mark
nothing ready, change no row, no hook and neither passed document. Nothing runs on the card. At the end remove your
scratch copy with `git -C C:/model-build/repo worktree remove --force <its path>`.

## What to do

1. **One broken statement per invariant.** For each invariant in a row's `checks`, and each "must" of the
   specification's blocks the row names: change one statement in the scratch copy so that it no longer holds, run the
   unit's tests, record whether a test fails, restore the statement. An invariant whose break no test catches is a
   result to report.
2. **The specification against the code.** Where the code does something other than the block says, or chooses a
   value the documents leave open without handing the point back, report it with the lines of both.
3. **The seams** between the group's units, and with the landed units they build on: what one writes and the other
   reads (names, types, units of measure, times, order, what "as of a moment" means on each side).
4. **Silent ways to a wrong comparison:** a default where a missing input should raise; a fact dated at or after its
   question's moment; randomness without a seed; a result that changes with order, padding or batch size where it
   must not; a test that passes without testing (asserts nothing, compares the code with itself, "hand-worked" values
   that are the code's own output).

## What to write

Your deliverable file. Each entry: what, where (file and line on `mb/land`), the command and its output as printed,
and its class:

- **breaking**: it would make the comparison of the two designs wrong or void, lose a run on the rented machine,
  or let the answer leak into an input; or an invariant of the row's `checks` whose break no test catches.
- **for the end**: everything else.

Say what you did not check. You repair nothing: you write only your scratch copy and your deliverable file. Its last
line, written last, is `DONE`. Return under 2 K tokens: the counts (statements broken, caught, not caught), every
breaking entry in one line each, what was not checked.
