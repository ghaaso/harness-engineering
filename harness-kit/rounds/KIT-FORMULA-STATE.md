# State: a speed-up formula for the kit pipeline

Session 756774db
Cap 20 M tokens

Kind analyse, Fable. Started 11 December 2026 from a card of the positions session (past its cap). Deliverable:
`docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`. Learning notes:
`docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md`. Programs and outputs: `scripts/v2/formula/` and
`runs2/formula/` in `C:\Users\User\Documents\projects\kit-sandbox`. No model test, no build, no run of a codebase,
no install, no helper, no commit.

## The owner's words (verbatim, 11 December 2026, typed to the positions session; they outrank everything here)

> So that means that the number we have computed is very subjective to the changes we selected among those 900 changes. And since we know already that parallel speed up, everything has a formula, we should be able to compute our own speed up formula for this specific pipeline itself, which we can test and see and refine such that it gives an accurate result of what type of code changes, what type of things grant how much speed up and how much we have improved that from the baseline. That would give us something publishable as well. I think that's the missing piece in the puzzle that we've yet to actually build, because we're testing side again and again. Okay, if we do this, this happens. Do this, this happens. We need a formula, an arithmetic that explains this behavior of our pipeline. Does that require the whole pipeline to be built? What type of testing it requires? What happens, etc., etc. Now that's what I need you to think on and let me know.

> would it be better for a helper session to intensively learn how such formulas are made from scratch for pipelines and how they're proven etc then be tasked with making one for this such taht we can mathmatically map out behavior and be confident on the trustability of the results and map the curve on a graph

## Teaching material: what was read, where it is, why its scope fits

The task has five parts to decide: (1) time and throughput of a pipeline of stages with shared, limited resources;
(2) the time of tasks that depend on each other, with lanes; (3) the laws of speed-up and where each comes from;
(4) retries and yield; (5) fitting a model to few runs and testing it on runs it was not fitted to. No single text
covers all five; the set below covers each at the task's depth or deeper, and each text was read in full by this
session (rule 9; the owner's ruling of 2 December 2026 on scope).

Already on this PC (fetched by earlier rounds; read here from the stored plain copies):

| text | where | read | covers |
|---|---|---|---|
| Lazowska, Zahorjan, Graham, Sevcik, "Quantitative System Performance", chapters 3 and 5 | `docs/program/evidence/round3-2026-11-18/papers/check/lazowska/chap03.txt`, `chap05.txt` | whole | the operational laws; bounds from the bottleneck; part 1 |
| Gunther, "A General Theory of Computational Scalability Based on Rational Functions" (the method section of a paper: the derivation of three laws from one queue) | `.../papers/check/usl-gunther/paper.txt` | whole | where the laws of speed-up come from; part 3 |
| Jensen, "Closed Queuing Networks" (course note, University of Texas) | `.../papers/check/utw-closedq/paper.txt` | whole | the exact curve between the bounds; part 1 |
| Blelloch and co-authors, "Introduction to Parallel Algorithms" | `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/acar/read.txt` | lines 160 to 300, 405 to 440, 2870 to 2930 | work, span, the greedy bound, maxima; part 2 |
| Williamson and Shmoys, "The Design of Approximation Algorithms", section 2.3 and exercise 2.3 | `.../kit-graph-theory-2026-12-10/wshmoys/read.txt` | lines 2340 to 2470, 3360 to 3372 | jobs of unequal length on equal machines; part 2 |

Fetched by this session on 11 December 2026 (public course pages, no sign-in; each in its own folder under
`C:/Users/User/Documents/projects/research-runs/kit-formula-2026-12-11/`; nothing of ours was sent):

| text | source | bytes | read | covers |
|---|---|---|---|---|
| Lazowska and others, chapter 2, "Conducting a Modelling Study" | homes.cs.washington.edu/~lazowska/qsp/Images/Chap_02.pdf | 1,300,731 | whole | how a model is validated, projected and verified; sensitivity; part 5 |
| Shalizi, "Evaluating Statistical Models: Error and Inference" (CMU 36-402, chapter 3 of his course text) | www.stat.cmu.edu/~cshalizi/uADA/15/lectures/03.pdf | 803,064 | whole | error in and out of sample, over-fitting, cross-validation; part 5 |
| Jain, CSE 567 (Washington University), "Simple Linear Regression Models" and "Other Regression Models" | www.cse.wustl.edu/~jain/cse567-17/ftp/k_14slr.pdf, k_15orm.pdf | 7,486,635 and 6,754,338 | whole (slide text; the formula pictures did not come through as text) | fitting with few points, intervals for a prediction, collinear inputs, transformations, the common mistakes; part 5 |
| Bindel, Cornell CS 5220, "Performance analysis" (lecture note) | www.cs.cornell.edu/courses/CS5220/2020fa/lec/2020-09-08-notes.html | 39,327 | whole | speed-up, Amdahl, Gustafson, models against experiments, how results mislead; parts 3 and 5 |
| Beasley, OR-Notes, "Network analysis - uncertain completion times" | people.brunel.ac.uk/~mastjjb/jeb/or/netpert.html | 58,503 | whole | a chain of tasks with uncertain times; part 2 |
| Tsun, University of Washington CSE 312, section 5.10, "Order Statistics" | courses.cs.washington.edu/courses/cse312/22wi/files/student_drive/5.10.pdf | 612,549 | whole | the slowest of several; part 2 |
| Gershwin, MIT 2.852, "Quality and Quantity" (lecture slides) | ocw.mit.edu, course 2-852 spring 2010, resource mit2_852s10_qq | 700,342 | the first 42,000 characters of the text as extracted, about 8,000 of them cut in the middle by the tool that printed them; the end slides read | yield, kinds of failure, yield as a property of the system; part 4 |

Also read, from this repository's own learning files: `MECHANISMS-NEURAL.md` and `MECHANISMS-DATA.md` (whole, for
the gate), `MECHANISMS-GRAPH-THEORY.md` section 5, `MECHANISMS-INTERVALS.md` sections 1, 3 and 4,
`MECHANISMS-TRIALS.md` sections 1, 3.6, 3.7 and 4.

Not read, and what leans on it: Eijkhout's "Introduction to High-Performance Scientific Computing", section 2.2
(two fetches failed; the Cornell note and Gunther's derivation stand in); the Iowa notes on PERT (a scanned file with
no text); Lazowska's chapter 6 (the exact solution; only the bounds of chapter 5 are used, and Jensen's note gives the
recursion); Denning and Buzen's tutorial (stored here; chapter 3 of Lazowska is built on it). The joint failure of
tries rests on a few lines of probability worked out here, since the yield slides do not prove it.

## Record read

`CLAUDE.md`; the board; `RESEARCH-METHOD-RULES-2026-11-25.md`; `HYPOTHESIS-GATE.md`; `KIT-RESULTS-2026-12-10.md`;
the kit v3 audit; `KIT-POSITIONS-STATE.md` from "The ceiling run"; `harness-kit-final/ARCHITECTURE.md`; section 6 of
the positions hypothesis; the block on work over the heaviest chain of the recheck; the record-book rows c1-0300,
c1-0301, c1-0310 to c1-0317, c1-0400 to c1-0405, c1-0408, r57-0414, o2-0403. From her branch (read only, commit
aba7737c, unchanged on the remote on 11 December): `REPORT.md`, `MORNING_SUMMARY.md` (first 7,000 characters),
`TEMPLATE.md`, `LOOKS.md`, `NEEDS.md`, `UNIT.md` (first 5,000 characters), lines of `config.json`; the seven-page
PDF. Her per-request run logs are not on the remote.

## Progress

- 11 Dec, request 10: reading done; state file written.
- 11 Dec, request 21: done. Nothing committed.
  - Learning notes: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md`.
  - Deliverable: `docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`;
    `node tools/check-hypothesis.mjs` prints ok and its last line is DONE. Not passed by the owner.
  - Programs (sandbox, `scripts/v2/formula/`): `formula.mjs` (the run table of the kit v3 test, the formula, the
    fits, the tests, the curves), `reach.mjs` (which tests reach a changed place, on the real test runs),
    `apply900.mjs` (the formula on the 900 counted changes), `page.mjs` with `page.template.html` (the owner's page).
    Outputs (`runs2/formula/`): `FIT.md`, `fit.json`, `curves.json`, `REACH.md`, `reach.json`, `APPLY900.md`,
    `apply900.json`. Run from the sandbox root: `node scripts/v2/formula/formula.mjs`, then `reach.mjs`, then
    `apply900.mjs`.
  - The page for the owner was published privately as an artifact (its link is in this session's report); its
    source is built by `page.mjs`. One look was taken at 1,870 pixels before publishing; one claim was corrected
    after it (the limit of 4 to 6 times belongs to jobs far larger than any measured).
- Gate refusals met: none.
- Downloads: the seven fetched texts in the table above, 17.7 MB together, each in its own folder under
  `C:/Users/User/Documents/projects/research-runs/kit-formula-2026-12-11/`. Two fetches of Eijkhout's book failed
  and left nothing usable.
- A hidden Edge started for the one screenshot was closed by its profile folder (`checks-edge-formula` in this
  session's scratchpad).

## The result in five lines

1. Kit time = front + for each round (writing + whole check); the writing lies between the largest and the sum of
   three demands (requests over lanes, checks over slots, the longest chain): proved. Fitted: the scan (145 s), the
   plan request (17.1 x places^0.55 s), the look (33 s, implied), the share of places left in a round (0.33 %), the
   plain session's start (150 s) and seconds a place (1.5 to 10 by kind of job).
2. Against the eight measured runs: a factor 1.37 given a run's counts, 1.75 from the job's size alone (1.45 without
   e1); four of eight measured speed-ups inside the band.
3. By the formula no kind of job is clearly won at the sizes measured. Best case (places that need thought, quick
   checks, 50 lanes): level at about 100 places, 1.3 times at 350, 1.7 at 1,000. At 4 lanes 0.10 to 0.43 everywhere.
4. On the 900 counted changes (median 6 places; 2.1 % with 100 or more): median 0.14 to 0.24.
5. It does not need the whole pipeline: six inputs measured stage by stage, then one verification on chosen jobs.
   The seven missing measurements with their costs are in the hypothesis, section 10.
