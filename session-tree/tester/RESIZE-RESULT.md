# Session tree tester: the jobs resized and one long donor run (2026-12-11)

Session b724b70d. State file: `research-tree/build/CTREE-TESTER-RESIZE-STATE.md`. Counts printed by
`analysis/analyse.mjs` into `resize/COUNTS-D1.md` from `C:/ctt-runs/stage1-pre/runs/d1` and `judge/d1`.

## The answer

- Opus now reaches its first summary inside the job. The `--autocompact 400000` flag works: the donor
  summarised in step C5 (step 20 of 21) at 374 K by the platform's own count (its last call showed a window
  of 364 K), and its window then fell to 38 K. Measured, one donor.
- The job grows about half as fast as built for: 18.3 K a step (mean over 20 steps, 6.7 calls a step),
  against the 35 K the builder estimated. So one donor on job one reaches one summary, at its end, and
  gives one point (C3, fill 317 K) and not two.
- One check is broken: the rules check fails every step from F3 on, in every future, on one test file the
  donor wrote at F3 (`test/format.test.js` imports `./json.js`, rule P1). The check judges the whole tree,
  not the step's own changes, so after one slip it can no longer see lost context. A build fault; the
  repair is to count only violations not present at the step's base.
- The judge's leak scan gave 60 hits, all in the two fresh copies, all the fresh future's own hook path in
  its transcript, none a hidden check. A false positive of the scan; the repair is to leave out the fresh
  hook's own command lines.
- The piece passed its cap. The two job builders' windows grew to 450 K and 620 K, every call re-reading
  them; their limits were set in tokens from expected work and not in tool calls. Job two was stopped
  built and not proved.

## What was done

| part | result | tokens (counted once per message id) |
| --- | --- | --- |
| RR, runner repair | done, 49 of 49 tests; summary found by the platform's marker | 12.5 M |
| RJ1, job one to 21 steps | done: 82 checks pass on the reference and fail alone on their changed version in three orders, network off; judge self-test passed | 50.7 M (limit 18 M) |
| RJ2, job two | stopped at the cap: built (1,091 files), not proved, not committed | 87.4 M (limit 30 M) |
| D1, one donor on job one, ABC, to its first summary | done, exit 0, 98 minutes, 0 set-up faults | 39.7 M (cap 40 M) |
| this session | orchestration | about 8 M |
| **in all, since the cap** | | **198 M against 100 M, then 141 M** |

## What the run measured (one donor, Opus, job one, order ABC)

- Window growth by step: F1 46 K, then 12 to 29 K; mean 18.3 K. Calls a step: 4 to 11 (C5 17, the summary
  step). Window at the last call before the summary 364 K; the platform's count before it 374 K, after it
  11 K of summary; the window at the next call 38 K. The summary took 50 s.
- Copies at C3 (fill 317 K):
  - The summary copies' first call was 99 % cache reads, and their window matched the donor's (1.006).
  - Fresh and empty copies started at 34 K and 26 K.
- Tokens a copy at that fill, counted:

  | copy | tokens | calls |
  | --- | --- | --- |
  | stay step | 1.65 M | 5 |
  | summary | 0.94 to 0.99 M | 12 to 13 |
  | fresh | 0.65 to 0.87 M | 10 to 13 |
  | empty | 0.80 M | 14 |

  A donor step near 350 K costs 1.5 to 2.1 M, almost all cache reads.
- What the checks saw at C3 (counts, decide nothing; T-1):
  - All passed works except empty.
  - Fresh failed the current check 1 of 2 (stage 0: 2 of 2).
  - Empty failed every kind.
  - Stay failed nobreak in 8 of 190 earlier-step checks over the run.
  - The rules kind is void, as above.

## Stage 1 priced again from this run

- One donor to its first summary with copies at one point: 40.7 M, of which the stay steps are 36 M and the
  five copies 4.3 M.
- Six donors at one point each: about 0.25 B tokens, about 10 hours of running if one at a time.
- The plan's two points a donor need about twice the steps. On this job's measured growth, the second
  summary comes near step 40. The steps past 350 K are the dearest (1.5 to 2 M each), so a donor to two
  summaries costs about 80 to 90 M; for six donors about 0.5 B, close to the plan's 0.6 B.
- Reasoned from one donor's counts, not measured on a second.

## Before stage 1

1. Repair the rules check to judge the step's own changes (both jobs).
2. Repair the leak scan for the fresh hook's own lines.
3. Prove job two (built, not proved).
4. Decide the job length from the measured 18.3 K a step: either stage 1 runs at one point a donor, or the
   job is lengthened for two summaries. The plan decides; the price is above.

Every helper brief for these sets a limit in tool calls as well as tokens.

## Not tested

- A second donor, or orders BCA and CAB.
- Job two in any live run.
- The rules kind's power to see lost context (void here).
- Whether 18.3 K a step holds for other donors.
- Any comparison of the futures: one point, one donor, no test.

DONE
