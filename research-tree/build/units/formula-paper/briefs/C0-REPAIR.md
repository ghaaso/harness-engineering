# Brief: stage C0, the formula repaired and stressed again (programs only)

Kind analyse, Opus. Deliverable: `research-tree/build/units/formula-paper/REPAIR.md` (ends DONE), with the repaired
formula's program and the stress programs run again on it.
token limit 6 M (expected about 4.5 M, basis hc1-0110)
Stop at 50 tool calls. Write REPAIR.md early (its list of repairs as soon as it is set) and keep it current; if your
window passes about 300 K, write what is done and what is left into it as a checkpoint and stop.

The owner's words: `research-tree/build/units/formula-paper/OWNER-WORDS.md`. Read them first; they outrank this brief.
His go-ahead for this stage, 11 December 2026: "Yes, start it", answering "Start the formula's repair stage here under a
10 M token cap?".

## What C0 is (set by the plan; not re-planned here)

`research-tree/build/FORMULA-PAPER-PLAN.md`, section 2f (whole) and the C0 lines of sections 3, 5 and 6. In short: the
list to repair (six faults inside the range, (a) to (f); three limits that disagree with their theorems; the inputs the
program does not refuse); the pass tests (no value inside the stated range gives nonsense; every limit equals its
theorem, or the disagreement is written into the formula; the left-one-job-out error not worse than 1.81, root mean
square, over all eight runs); the stop (a repair that needs a choice no source or measurement settles: the case is
written, not put to anyone).

## Read

- `research-tree/build/units/formula-paper/STRESS.md` (whole): each finding with its program and numbers; section 5 for
  the left-one-job-out method and the f3 way round.
- The formula: `docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md` (whole); its program
  `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/formula.mjs`; the stress programs in
  `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/stress/` (lib.mjs, sweep.mjs, limits.mjs, setup.mjs,
  rivals.mjs); the fit as `FIT.md` records it (STRESS names where).
- For each law you change, its source as STRESS section 2 and `research-tree/build/units/formula-paper/READING-NOTES.md`
  name it; you are the designer of the repair, so read what a repair rests on yourself (CLAUDE.md rule 9), only as far
  as the repair needs.

## Do

1. For each item of the list, the repair: derived from the theorem or law that governs it (written out in REPAIR.md),
   or computed from the measured runs; never chosen by taste. Its basis named; numbers marked [theorem], [identity],
   [fit], [computed], [m], [assumed] as STRESS marks them. Where an item needs a choice that no source or measurement
   settles, write the case (the options, what each predicts, what measurement would settle it) and go on with the rest.
2. The repaired formula as a new program beside the old, `formula-v2.mjs`, with a guarded entry that refuses the inputs
   outside the range. `formula.mjs` and the existing stress programs stay as they are: STRESS's results were computed on
   them.
3. Stress it again with the same programs pointed at the new formula (copies named `*-v2.mjs` where a program must
   change; outputs in `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/stress-v2/`): every value (point 1),
   the limits against the theorems (point 2), the set-up out and where the bottleneck sits (points 3 and 4), and the
   left-one-job-out test against the same rivals (point 5, the f3 way round named). Refit on the eight runs as the fit
   did.
4. REPAIR.md: first an answer section (does C0 pass, test by test; the left-out error before and after; the speed-up
   with the set-up out before and after, at 16 lanes and 4 slots and at 50 and 16, and the break-even sizes); then each
   item (finding, repair, basis, result); then the repaired formula written out in full; then what was not tested; the
   last line `DONE`. If C0 does not pass, say which test fails and why.

## Rules

Programs only (Node; Python is not on this PC); no model is called; no search, download, install or commit. Write only
REPAIR.md, the new programs and their outputs; the hypothesis document and every existing program stay unchanged (a new
version of the hypothesis is written after the owner has seen the repaired formula). Each shell call under 240 s;
anything longer in the background with a log, whose end notifies you; no polling. Plain words.

Return in under 12 lines: whether C0 passes, test by test; the left-out error before and after; the speed-up with the
set-up out before and after, at 16/4 and 50/16; any case no source settles.
