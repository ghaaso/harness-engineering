Session e6dc8264
Cap 16 M tokens

# Field session F4: lanes and waves, the chain, and the plan request (state)

His words: `research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`, section 1 (verbatim there; they outrank
the brief and this file). Brief: the same file, sections 2 to 6 and part F4 of section 7.

Kind analyse, model Fable, no helper, no session of its own. Nothing is built or run; programs compute with the
formula only. Nothing is committed.

## The field, checked (step 2 of the brief)

- The field is parallel computing, as the brief pointed: the scheduling of a graph of tasks on a fixed number of
  workers. No move to another field.
- The classical problems: the waves are the superstep of the bulk synchronous model against the greedy schedule; the
  chain is the span of the task graph, shortened by what a dependent waits for (separate compilation, the pipelined
  build); the plan request is the serial fraction in front of a parallel stage, answered by pipelining with futures,
  by dividing the producer no further than keeps the workers fed (granularity control), and by keys on interfaces so
  that a change re-runs only its readers.
- Said plainly: in the baseline cells the waves cost nothing (the design they describe already has no barrier) and
  the chain does not set the time from 350 places up. The plan request is where this field's gain is.

## Deliverables

- `docs/program/learning/MECHANISMS-PARALLEL-SCHEDULING.md`: written
- program `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/fields/F4/f4-lanes-plan.mjs`; outputs
  `kit-sandbox/runs2/formula/fields/F4/f4-lanes-plan.md` and `.json`: written and run (exit 0; self-checks in its
  section 0)
- `docs/program/hypotheses/KIT-FIELD-4-LANES-AND-PLAN-HYPOTHESIS-2026-12-11.md` (D214 to D223): written; the form
  check is the last step (see "Done")
- hand-over note for the joining session: `F4-HANDOVER.md` in the shared notes folder of this group of sessions

## Teaching material (fetched 11 December 2026 with `curl --ssl-no-revoke`; texts under `C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/F4/`)

| folder | source and address | bytes | read | why the scope fits |
|---|---|---|---|---|
| `acar-tapp` | Acar, "Parallel Computing: Theory and Practice", Carnegie Mellon 15-210 course book; www.cs.cmu.edu/afs/cs/academic/class/15210-f15/www/tapp.html | 1,540,040 (text 203,713) | chapters 4 to 8, 11, 12 whole (lines 334 to 2755, 4428 to 5240 of `tapp.txt`) | a course on scheduling task graphs: work and span, level-by-level and greedy schedules, the online scheduler and its friction, futures and pipelining, work efficiency, the size of a piece; wider than the bottleneck |
| `bsp` | Bisseling, "Parallel Scientific Computation", lecture 1.2 slides; webspace.science.uu.nl/~bisse101/Book/PSC/psc1_2.pdf | 534,718 (text 14,786) | whole | the cost model of waves with a barrier |
| `tail-at-scale` | Dean and Barroso, "The Tail at Scale", CACM February 2013; the public archive's copy of www.barroso.org/publications/TheTailAtScale.pdf (web.archive.org/web/2020id_/...) | 4,363,787 (text 33,176) | whole | slow requests under fan-out and every remedy in use |
| `wirth-cc` | Wirth, "Compiler Construction", part 2; people.inf.ethz.ch/wirth/CompilerConstruction/CompilerConstruction2.pdf | 318,294 | chapter 15 whole (lines 2712 to 3150 of `cc2.txt`) | interfaces first, separate compilation, keys |
| `rustc-metadata` | rustc development guide, "Libraries and metadata"; raw.githubusercontent.com/rust-lang/rustc-dev-guide/master/src/backend/libs-and-metadata.md | 9,548 | whole | a dependent started on its producer's early output |
| `rustc-pipelining` | Crichton, "Evaluating pipelined rustc compilation"; internals.rust-lang.org/raw/10199 | 64,016 | lines 1 to 140 of 1,724 (the opening post, which states the mechanism and its conditions, and four replies); the rest is users' timings and was not read | the conditions of that mechanism, by its author |
| `ijar` | Bazel, `third_party/ijar/README.txt`; raw.githubusercontent.com/bazelbuild/bazel/master/third_party/ijar/README.txt | 5,251 | whole | what an interface must leave out and keep |
| (F3's copy) | Dean and Ghemawat, "MapReduce", section 3.6; `.../F3/mapreduce/mapreduce.txt` | 77,879 | the section | backup tasks |

Together they cover every part the task had to decide (the hand-out, the slow request, the chain, the serial stage,
the size of a piece, interfaces) at the task's depth or deeper; no single text does, and none is taken alone.

Fetches that failed (not found, refused, or a bot check; none was got round): the tail article at its own address
(a reload page), at two Google addresses and at seven course addresses; Blelloch and Reid-Miller, "Pipelining with
futures", at four addresses; lecture 1.1 of the BSP slides. Small error pages from those tries are left in
`tail-at-scale/` and `pipelining-futures/` (a removal was refused by the app's safety check and was not forced);
only `wayback.pdf` and `wayback.txt` there are the article.

## Read, of the record (in full unless said)

The brief; the library board; `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`; `units/formula-paper/REPAIR.md`
and `STRESS.md`; `formula-v2.mjs`; `KIT-RESULTS-2026-12-10.md`; the formula hypothesis (D174 to D183);
`MECHANISMS-PERFORMANCE-MODELS.md`, `MECHANISMS-GRAPH-THEORY.md`, `MECHANISMS-CODE-POSITIONS.md`; both gate learning
files (`MECHANISMS-NEURAL.md`, `MECHANISMS-DATA.md`). In part: `harness-kit-final/ARCHITECTURE.md` parts 3 to 8; the
audit's B2, B4 and "costs of the design"; the positions hypothesis D157, D161, section 6; F3's D208 and D212; the
first 80 to 110 lines of the three field programs (their formula functions); `FORMULA-PAPER-PLAN.md` section 3; the
hand-over notes of F1 and F2. Not read: the rest of the three field hypotheses; the positions recheck; her branch.

## Done

- 11 Dec: brief and record read; the field checked; texts fetched and read; notes written.
- Program written and run twice. The first run split the plan into sqrt(n) parts; the second uses the fewest parts
  that keep the lanes fed (the rule the hypothesis takes, D219). Self-checks at 3,000 places: baseline 0.24, 0.58,
  1.33, 0.82 and 0.54, 1.37, 2.50, 2.02 against formula-v2's 0.24, 0.58, 1.33, 0.81 and 0.54, 1.35, 2.49, 2.00; F1
  and F3 alone agree with their printed cells to the draw.
- Hypothesis written (D214 to D223).
- Result in one line: only this field's terms changed, 3,000 places at 50/16 go from 0.54, 1.37, 2.50, 2.02 to 0.98,
  2.29, 4.70, 3.29 (careful end 0.89, 2.11, 4.10, 3.07); with F1 to F3 in place from 0.72, 1.92, 3.04, 2.97 to 1.47,
  3.75, 5.98, 5.76; after all four the lanes are the largest demand everywhere.

## Tokens

Counted with `tools/sum-session.mjs e6dc8264`: 2.88 M after the first texts; 5.25 M after the program's second run
(21 messages, largest window 433 K). The count at the end is in the last lines of this file.

## Left

- nothing of the task once the form check has passed and the count is written below.

## Closing lines

- Form check: `node tools/check-hypothesis.mjs docs/program/hypotheses/KIT-FIELD-4-LANES-AND-PLAN-HYPOTHESIS-2026-12-11.md` gave `ok` (11 December 2026).
- Token count before the last messages: e6dc8264 claude-fable-5-2 own 6.71 M messages 24 largest window 511 K helpers 0 0.00 M all 6.71 M 2026-12-11T11:01 to 2026-12-11T11:27
