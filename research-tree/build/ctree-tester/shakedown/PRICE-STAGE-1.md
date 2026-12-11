# Stage 1 priced again from the shake-down (D13 point 2)

Printed by `shakedown/price-stage1.mjs` from `C:/ctt-runs/stage0/runs/sd1/calls.jsonl` and `steps.jsonl` (73 model calls, once per message id). Counted tokens; one donor, six steps, one order: every figure below the "measured" list is an estimate.

## Measured on donor sd1 (job one, order ABC, Opus)

- Whole shake-down, every call including the entries copies: 3.4 M tokens (entries copies 0.7 M, 6 of them, 2 calls each). Wall time 17 minutes.
- Window at the first call 25 K. F1 (a foundation step): 8 calls, the window grew to 35 K. Features A1 to A3: 3.0 calls a step, 6.6 K growth a step. Window after A3: 73 K.
- Output per call 1654 tokens; a summary (compaction) call wrote 6 K and left a window of 31 K.
- Calls beyond *stay*'s on the same step: summary 3 (besides its compaction call), fresh 3, empty 7. Seconds per call (donor, wall, tools included): 14.

## The job as built does not reach the limit

At 6.6 K a feature, the 15 features after A3 bring the donor to about 171 K at the end of the job: below Opus's compaction near 368 K, so no compaction in the job. The plan asks for about two (D4 point 4; D6 point 1). D6's refutation clause is met ("reaches no compaction in the job ... the job is resized") and D4's ("the donor's window stays far below the target"). The plan's basis was the first round's growth of about 30 K a step; job one grows 6.6 K a feature, about 4.6 times less. This is a projection from three features of one order; job two's growth was not measured.

## Stage 1 priced for the job resized to the plan's target

Assumed: growth 35 K a step (between the plan's 30 K basis and the 32 K that puts two compactions inside 21 steps), giving 2 compactions; the window after a compaction 31 K (measured); a call costs its window plus 1654 output; an entries copy 2 calls at the fill after every step (measured); a copy's calls = the donor's c plus the measured extra; a copy's step starts at 31 K (summary, fresh) or 24 K (empty) and grows by g. The calls a step c are not measured at this size: F1 (35 K growth) took 8; the features' rate gives 16; the plan took 12. All three are priced.

| calls a step c | donor M | entries copies M | copies at 6 points M | per donor M | six donors B | against the plan (96 M a donor, 0.6 B) |
| --- | --- | --- | --- | --- | --- | --- |
| 8 | 34.6 | 9.2 | 19.4 | 63.2 | 0.38 | 66 % |
| 12 | 51.6 | 9.2 | 25.2 | 86.0 | 0.52 | 90 % |
| 16 | 68.5 | 9.2 | 31.1 | 108.8 | 0.65 | 113 % |

Time a donor, at 14 s a call, copies run one after another (design point 1): c = 8, about 2.1 h; c = 12, 2.9 h; c = 16, 3.8 h (the judge and entries copies not included).

Reading: no row is more than half above the plan's figure, so D13 point 2 does not send the design back on cost. It goes back on size: the job must be resized before stage 1 is asked for (D4, D6 refutation clauses). At the meter's weights the counted figure is roughly a sixth (the plan's ratio, 0.17 to 0.21); the shake-down's own calls were 94 % cache reads.
