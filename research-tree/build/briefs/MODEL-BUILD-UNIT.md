# Brief common to every unit of the model build (read with your row)

The owner's words outrank this brief and your row. They are verbatim in `research-tree/build/MODEL-BUILD-STATE.md`
and `research-tree/build/DATA-CONTRACT-STATE.md` (among them: nothing is dropped by argument, both designs are
unproven; "we need to get our part of the work done very right, so that this money doesn't go wasted").
His pass of the card design and the specification is the journal record r58-0069; his word on the installs r58-0070.

## Read first, in this order

1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text). Then the skill files your
   start message names, in `research-tree/build/worker-skills/copies/`: reference text only; read, never run;
   install nothing they name.
2. Your row, `research-tree/build/model-plan/<unit>.json`: what you build (`plan_rows`), the paths you own (`files`),
   what you need landed (`needs`), the landing tests (`checks`, `tests`), your limit.
3. In full, yourself, before a line of code: every block of
   `docs/program/hypotheses/one-model/BUILD-SPEC-HYPOTHESIS-2026-12-02.md` your row names (`spec_blocks`), with its
   sections "Names used here" and "What stays to be measured"; the rows of
   `research-tree/build/model-build/facts/INVENTORY.md` part A your row names, and the design lines they point to;
   the learning files your row names (`learning`), each to its last section, which says what your unit must get right.
4. `research-tree/build/model-build/LANDING-NOTES.md`: how you start your copy, run tests, and mark the unit ready.

## Rules

- **Nothing is yours to choose.** The designs plus the specification decide every form and number; where they
  differ, the specification rules. Where both leave something open, do not decide and do not ask the owner: write
  the point and its facts in your notes and hand that point back. Neither document may be edited (an edit voids his
  pass).
- **Your copy only, your paths only.** One writer per path. Code under the gated model root is written in your copy,
  never in the main checkout. Do not put that root's path in a helper's prompt.
- **Tests run with the network off**, in the build's image, through the lane, as the landing notes say. No install
  and no download of any kind: a missing library or input raises and is handed back. Nothing runs on the card unless
  your row says so, and then only through the card gate.
- **Tests are the unit's evidence.** Every landing test of your row exists and passes in your copy; for each
  invariant your row names, one test that fails when the invariant is broken (show it failing once on a broken
  copy, then passing). Hand-worked cases are worked by hand in the test's comment, not copied from the code's output.
- A done claim is the command's output read in the same step. Keep each shell call under 240 s; longer work runs in
  the background with a log. Helpers of your own only to read or run (Sonnet), each with a limit line.
- If a gate refuses a call, do not work round it: note it and hand back.

## Done

The landing tests pass in your copy (output in your notes), the work is committed in your copy, the unit is marked
ready as the landing notes say, and `NOTES.md` in your copy's unit directory says what was built, what was handed
back and why; its last line, written last, is `DONE`. Return under 2 K tokens: what was built, the tests' counts as
printed, every point handed back.
