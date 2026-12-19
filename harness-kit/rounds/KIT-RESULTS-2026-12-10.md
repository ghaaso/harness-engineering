# Results of 10 December 2026: what a session that designs the kit has to take in

> **Read with `research-tree/build/KIT-CURRENT-FACTS.md` (note added 11 December 2026).** The figures in this file were worked out before the teammate's raw logs were measured, and were not computed again. Measured since on kit v3: the second model's look takes 5.7 s at the median and 7.6 s at the mean, not the fitted 33 s; a wave's own time is 84 s, not 29 s; each failed round failed on one place left without an accepted change, whose old text no longer built against the plan; accepted places always fitted (0 misfits in 1,005). Her report's "149 of 199 minutes" in rounds thrown away is about 63 to 90 minutes by the audit. Where this file and that one differ, that one is the later.

Written by session 0a4f6d29 (Fable; the session the owner has been talking to about v3, the final design and the
positions work) at about 18:50 UTC on 10 December 2026, on his word. It is information. It gives no new task and
changes no brief: where he stands is in the last section.

## His words (verbatim)

> i think the design coordinator session thats handling it should be aware of these things and the repots the testing
> results etc also tell it that the work is all on github pushed by eashah

## Where everything is (looked up by a fetch at 18:45 UTC)

His teammate's branches are hers (`OWNERS.json`): read them with `git show origin/<branch>:<path>`; never check out,
push to, rebase or edit them.

| what | where |
|---|---|
| Kit v3 as built, and its final test against stock Claude Code | branch `work/kit-v3-build` on GitHub (commit `aba7737c`, Eashah, "Harness kit v3: the build and its final test against stock Claude Code"). Under `harness-kit-v3/build/`: `REPORT.md` (the result), `kit-v3-final-result-2026-12-10.pdf` (the 7-page report he read), `NEEDS.md`, `TEMPLATE.md`, `LOOKS.md`, `PLATFORM-FACTS.md`, `BLOCKERS.md`, `UNIT.md`, `MORNING_SUMMARY.md`, `NOTES.md` (items 45 to 53) |
| The same PDF on this PC | `C:\Users\User\Downloads\kit-v3-final-result-2026-12-10.pdf` |
| The run facts of that test (`build/runs/<tag>/<job>/facts.jsonl`) | on her Mac by the report's own words; not seen on GitHub |
| The session tree as built | branch `work/2026-12-10-context-tree` (commit `2a64d2fb`, Eashah) |
| The session tree's stage 3a report (4 pages) | `C:\Users\User\Downloads\ctree-stage3a-report-2026-12-10.pdf`. Its sources (the verdict file, the counts, the hook logs) were not found on any pushed branch by this session |
| The positions count | `research-tree/build/units/kit-positions/COUNT.md` (this PC; not committed when this was written) |
| The owner's questions and this session's answers of the day | `research-tree/build/KIT-SANDBOX-PLAN.md`, last sections |

## Result 1. Kit v3 as built, against stock Claude Code [m: the report's figures; 8 pairs on 5 real Go jobs, one Mac]

Stock is the Claude Code command line as shipped, one Opus session. A pair is one job given to both at the same
moment, the same request word for word, judged by the project's whole check and the real commit's own tests.

| measure | kit v3 | stock |
|---|---|---|
| jobs handed back | 5 of 8 | 8 of 8 |
| faults in what was handed back | 0 | 0 |
| minutes, all runs | 454.8 | 102.3 |
| minutes a run, median | 21.5 | 7.5 |
| tokens, all runs | 98.5 M | 29.9 M |
| charge, points of the weekly meter (design weights) | 6.20 | 0.49 |

| job | what | places the kit wrote | kit minutes | stock minutes |
|---|---|---|---|---|
| f1 | a wide pricing change across many packages | 352 | 198.7 | 11.4 |
| f2 | a chain of dependent changes in 2 modules | 277 | 161.2 (nothing handed back) | 21.8 |
| e1 | an outside Go project, two runs | 15 to 17 | 27.4, 24.2 (nothing handed back, both) | 3.6, 4.4 |
| f3 | a small change, two runs | 5 to 6 | 7.8, 5.8 | 3.5, 2.6 |
| t1 | an outside Go project with its tests taken out, two runs | 63 to 75 | 18.8, 10.9 | 44.4, 10.6 |

Numbers a design leans on:

- **Stock's work for a place.** f1: 113 tool steps, 2,472 lines, 9.2 M tokens, 11.4 minutes for 352 places: about a
  third of a tool step and 1.9 s a place. Over the five jobs stock took between about 2 and 40 s a place.
- **The kit's front.** f1: 18 minutes before the first place was written (programs map the code, 187 small scan
  requests, the head's plan, a build of the plan with placeholder bodies). f2: 26 minutes; the head needed two tries.
- **Writes, looks and checks on f1.** 1,440 write requests for 352 places; 1,756 reviews by a second model; 1,377
  build-and-test checks, median 14.3 s, four at once: about 82 minutes of waiting before any rework.
- **Rounds on f1.** Round 1, 63 minutes, thrown away: one test place was never accepted and kept its old text. Round
  2, 86 minutes, thrown away: the head redesigned the plan, 329 of 348 places were written again, one place was left
  unwritten. Round 3, 17 places, 17 minutes, kept. 149 of 199 minutes went into rounds that were thrown away.
- **Why nothing was handed back on e1 and f2.** A place that fails all its tries leaves its placeholder body, which
  only crashes. On e1 a neighbour's placeholder crashed at package start, so every test of the place under check died
  before reaching it, and the kit blamed the place. On f2 the last whole check passed but one placeholder was left in
  code no test reaches, and the kit refuses to hand back a placeholder.
- **Variants.** Three models writing the same place failed together on 33 of 92 places; 6.5 expected if independent.
- **Where the charge went** (points): second-model reviews 1.65; Opus writing places 1.46; the head on Fable 1.25;
  third tries on Fable 0.65; Sonnet writing places 0.60; the Sonnet scan 0.40; Haiku writing 0.14.
- **What held.** 14 of 810 places answered "I need X" (2 %). 5 of 8 runs passed their whole check within three
  rounds. The part that runs alone was above half on 1 of 5 jobs. None of the design's own end lines was crossed; none
  of those lines compares time or cost with stock.
- **The report's own list of what would have to change:** never leave a crashing placeholder (keep the old code, check
  each place against its neighbours' old code); check by package, not by place; keep accepted places between rounds;
  fewer variants; a quiet machine, more check slots, the head on Opus.
- **Limits it names:** f1 and f2 ran once; the first small runs had the head on Fable, the second on Opus; three
  lanes ran at once on a busy Mac (both sides of a pair met the same load); on the Fomi jobs most held-out tests build
  on neither result; the charge uses design weights; judged by programs only.

## Result 2. The positions count [m: `COUNT.md`; programs only, 900 real changes in Black, Hono and Vue core]

Cut the way the final design's section 5 cuts a job. Code only, the typical change is one connected piece: the
largest piece holds 98 % of the writing, and 48 % of the changes are a single piece. With the design's removals as
far as a program can apply them, the bound 1/h is about 1.7 for the typical change, 4 or more for 8 % of changes.
Counting test blocks and settings keys as places: 2.0 typical, 2.6 with the removals. After the removals the largest
piece is held by calls into bodies that changed (53 %) and flows of data (18 %). The longest chain of true dependence
is short (median 2). The count is kinder to splitting than reality: links made at run time are not seen. It was not
run with the positions solution's own rule (a piece depends on its neighbour's outline, not its inside).

## Result 3. The session tree, stage 3a [m: the report's figures; 12 runs, Sonnet, two jobs, two runs an arm]

Handing over to a new window at 133,532 tokens cost 48 % more counted tokens per finished step than compaction at
the same point on the long job (2.18 M against 1.47 M) and finished 9 of 12 steps against 12 of 12. What bears on a
design in which every place is written by a fresh request:

- The packet a program wrote (at most 9,000 characters) carried 25.5 % of what the next window needed; the model's
  own summary (about 20,000 tokens) carried 52.2 %. The new windows repeated earlier mistakes 8.4 times per 100 calls
  against 3.0, mostly command forms the platform had already refused.
- Counted tokens and the meter part ways: compaction against stock was about 19 % fewer counted tokens per step
  reached and within 4 % on the meter. A window's re-reads are cached.
- A stored rule worded for "a session" blocked the new windows (10 of 11 blocks); a note saying a check had passed
  "this session" got the next window's writes refused; a stored fact the job made false stayed marked valid in 5 of 6
  runs; no session asked the store a question, so recall is untested.
- One wrong line in the job's done-check (it ran `mem.py` where the plan names `mem`) would have flipped the verdict.
- The same job on the same side differed by 9.6 % between two runs with no switch; in the kit test stock took 44.4
  and 10.6 minutes on the same job.

## What this overturns in the designs [c: session 0a4f6d29's arithmetic from the figures above; estimates, not tests]

- **The positions solution, section 6.** Assumed: the shipped session spends k = 3 requests of 60 s on a place; the
  front F = 180 s; the kit spends about one request a place, or 1.3 to 1.5 with remakes. Measured in this one build
  and test: about a third of a tool step and 2 to 40 s a place for the session; a front of 18 to 26 minutes; about
  four write requests a place. That section says itself: "If the kit needs three requests a place, this gain is gone".
- **Its own law, F + max(n/p, d) t + C with its own F = 180, t = 60, C = 120, d = 2, set against stock's measured
  time for each job:**

  | job (places) | stock, measured | the law at 4 lanes | the law at 50 lanes |
  |---|---|---|---|
  | f1 (352) | 684 s | 5,580 s: 8 times slower | 722 s: level |
  | f2 (277) | 1,308 s | 4,455 s: 3.4 times slower | 632 s: 2.1 times faster |
  | t1 (about 70) | 636 and 2,664 s | 1,350 s: 2.1 times slower to 2 times faster | 420 s: 1.5 to 6 times faster |
  | e1 (about 16) | 216 and 264 s | 540 s: 2 to 2.5 times slower | 420 s: 1.6 to 1.9 times slower |
  | f3 (5 to 6) | 156 and 210 s | 420 s: 2 to 2.7 times slower | 420 s: 2 to 2.7 times slower |

  Every other input is granted here as assumed: a front of three minutes, every place right at its first request,
  fifty requests in flight, checks that keep up.
- **The final design.** It keeps one place a request, a build or type check and the reaching tests in a slot for
  every place (its section 9, with the law that four slots set the pace), variants on another model, and looks by a
  model. The test measured each of these as a cost: the slots set the pace, the models fail together, the reviews
  were the largest charge.
- **What both designs get right by this test:** a plan written first lets places be written apart (2 % needs), and
  nothing broken is handed back.

## Where the owner stands (10 December, evening)

He has decided nothing. He asked whether the redesign failed, what was gained, whether the designs are being
discarded, and whether the new design solves these issues; this session's answers are in its conversation with him
and, in short, above. This session recommended shelving the pipeline that replaces the session and testing aids to
plain sessions; he has not taken that up and said the reasons do not yet convince him. The sandbox model tests of
`KIT-SANDBOX-PLAN.md` are on hold. Nothing here is his ruling.
