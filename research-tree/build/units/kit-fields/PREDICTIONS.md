# The units test: the design's prediction, written before stage 2 (11 December 2026)

Job: hono-pr02 (the seven adapters become workspace packages), the one job of the packet that cut into four units.
Black-pr01 cut into 3, black-pr11 into 0, core-pr09 into 3: not run further (the brief's stop rule).

## The cut put into the design's program

The design's figure program (`kit-sandbox/scripts/v2/formula/fields/ARCH/arch.mjs`, its units `draw`, the kind
"many like places" as the packet names this job), with the head's cut forced in: k = 4 units, the cut's imbalance
1.37 (largest unit 112 places over the mean 82), 4 check slots, n = 419 (the job's places, `JOB.md`); run by
`research-runs/kit-units-test-2026-12-11/tools/predict.mjs 0 419 4 1.366 4`. A computation, not a test.

| | 10th | median | 90th |
|---|---|---|---|
| plain session, minutes (the program's own band for this kind) | 10.0 | 12.7 | 16.8 |
| units design, minutes | 11.7 | 16.3 | 22.9 |
| speed-up (plain over units) | 0.55 | 0.80 | 1.13 |

Medians of the units' parts: seams 373 s, the units (start + largest unit) 332 s, whole check and mending 127 s.
The program's own gate, left to itself, keeps this job as one plain session (k = n / (3 x 150 / b) < 2 at this
kind's b); the head's 4 units are below the design's unit size, so the program predicts the units design slower.
The packet's own prediction of the plain session (its formula, `JOB.md`): 31.8 / 51.4 / 72.3 minutes at 4.2 / 7 /
10 s a place.

## What would refute the design here (its own "Refuted if" lines, read for one job)

- D241: the units design is not faster than the plain session by more than the spread between two plain runs.
- D242: units take more than 1.5 times the plain session's seconds a place on their own pieces; or more than one
  unit in five (here: any one of four) ends without its piece.
- D243: seams change after work began in more than one unit in three.
- D244: the result handed back by the units carries more faults, by tests the writers did not see (the seam checks,
  the second judge), than the plain session's.
- D245: mending the joined result takes as long as the units' own writing.
- D247: a measured term outside its band: a unit's start over 198 s, an imbalance over 2.1, seams longer than the
  units' writing.

## Measured before this file was written

Head 223 s (0.94 M tokens), seam check and look 214 s; the look found no seam wrong and two gaps left to the units.
