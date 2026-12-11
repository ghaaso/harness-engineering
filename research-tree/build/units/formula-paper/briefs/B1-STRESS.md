# Brief: the formula stressed by programs only (stage B, part 1)

Kind analyse, Opus. Deliverable: `research-tree/build/units/formula-paper/STRESS.md`.
token limit 9.5 M (expected about 8.1 M, basis hc1-0110)
Stop at 65 tool calls, whatever is left. You cannot see your own tokens: the calls are your limit. Write STRESS.md's
heading and its answer section early and fill them as you go; its last line `DONE` written last.

The owner's words: `research-tree/build/units/formula-paper/OWNER-WORDS.md`. Read it first; it outranks this brief. He
asks that the formula hold "across all inputs of its variables" and "not fail at any values", that it show the results
with the kit's set-up cost taken out, and where on the curve the bottleneck is.

## The formula

- `docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md` (read whole): the kit's time and its speed-up
  against a plain session, fitted and tested on eight measured runs of five jobs. Not passed by the owner.
- Its notes, with the theorems it cites: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` (sections 1 to 3, 5,
  6 and 8).
- Its programs and outputs, in `C:/Users/User/Documents/projects/kit-sandbox`: `scripts/v2/formula/formula.mjs` (the run
  table, the formula, the fits, the tests, the curves) and `runs2/formula/` (`FIT.md`, `fit.json`, `curves.json`,
  `REACH.md`, `APPLY900.md`).
- The measured runs: `research-tree/build/KIT-RESULTS-2026-12-10.md`, result 1. The faults of the build that ran them:
  `research-tree/build/units/kit-v3-audit/AUDIT.md`, section "The answer".

## Do, by programs only (Node; no model is called; Python is not on this PC)

New programs in `kit-sandbox/scripts/v2/formula/stress/`, outputs in `kit-sandbox/runs2/formula/stress/`. Import from
or copy formula.mjs; do not edit the existing programs or outputs.

1. **Every value.** Sweep every variable of the hypothesis's section 3 (n, d, s, C, a, b, p, c, t_w, t_r, v_w, v_c,
   v_r, phi, r(n), h, w, the scan, the plan request's factor and exponent) over its measured range and to its limits
   (0, 1, very large, as each allows), alone and in the pairs that interact (n with phi; p with c and s; b with u). Flag
   every value that gives nonsense: a negative, infinite or undefined time; a speed-up above a bound the formula's own
   theorems give; a curve that is not monotone where the theory says it must be; a lower bound above an upper bound; a
   band whose 10th lies above its 90th; a jump; rounds that never end. Say of each flag whether it is a fault of the
   formula, of a program, or a value outside what the formula claims to cover.
2. **The limits against the theorems.** With one resource the writing bound must reduce to the greedy bound for one
   kind of worker; for large n the speed-up must tend to b / u; the lanes the slots can feed must be p*; rounds must
   tend to one as phi goes to 0; say what happens as phi grows (does the expected number of rounds stay finite with
   r(n) as given). The special cases the hypothesis names (the positions law, the final design's laws of its parts 2
   and 9, Amdahl's form) must come out of it. Where a limit disagrees, show the numbers.
3. **The kit already set up.** The speed-up with the front set to zero, and with the front and the extra rounds both
   gone, over sizes 10 to 3,000 places, for the four kinds of job of D180, at 4, 16 and 50 lanes and 4 and 16 check
   slots, with the band.
4. **Where the bottleneck is.** For the same grid, which term sets the kit's time (the front, the lanes, the slots, the
   chain, the rounds), as regions; and the size at which each kind of job crosses the break-even line, with its band.
5. **Rival formulas.** Fitted to the same eight runs and compared by their error on jobs left out (leave one job out,
   not one run; the error as a factor; run by run, as `FIT.md` does): a serial fraction alone (Amdahl's form, the front
   as the serial part, the rest over the lanes); a fitted scalability law (the universal scalability law, or the
   strongest fitted law the eight runs can identify: say which and why); places over lanes (the positions law,
   F + max(n/p, d) t + C); a two-number curve in n (the hypothesis's own refutation clause in D174); and a model of
   phases and waves of tasks on slots, as used for data-parallel jobs, if the same counts can fit it. Give each rival
   its strongest form and the same inputs the formula gets; count the numbers each one fits. Then the formula's own
   error the same way, and say which predicts the left-out jobs best and by how much.
6. **Her per-request logs.** `git -c core.longpaths=true fetch origin`, then look for per-request run logs of the kit v3
   test (`facts.jsonl` or the like) on her branches (`git branch -r`; `git ls-tree -r --name-only origin/<branch>`).
   Her branches are read only: never check out, push to, rebase, merge or edit them; read with
   `git show origin/<branch>:<path>`, or `git archive` into your own scratch directory. If the logs are there: measure
   t_w, t_r, s and the visits per run, replace the implied numbers (the 33 s look, the 29 s wave), and run the tests of
   the hypothesis's section 6 again. If not: say so in one line.

## STRESS.md

First an answer section: does any value give nonsense; do the limits agree with the theorems; which rival predicts the
left-out jobs best; the speed-up with the set-up taken out; where the bottleneck sits; what the logs changed. Then a
section for each point above, each number marked [theorem], [identity], [fit], [computed], [m] (measured) or
[assumed]; the programs and output files named. Tables are fine in this record; under about 600 lines.

## Rules

Each shell call under 240 s; anything longer runs in the background with a log, and you do not poll (its end notifies
you). No install, no download. No commit. Write only STRESS.md, the two sandbox directories above and your scratch
directory. A design question is not put to the owner: decide it and say why.

Return in under 15 lines: the answer section's points.
