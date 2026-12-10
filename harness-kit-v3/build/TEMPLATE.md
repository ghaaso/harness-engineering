# Kit v3, stage 3-T: the template on real jobs (section 11, no. 9)

Made by `kit3 pair report` from each v3 run's kept facts. The head (Fable) writes the template from the request and the places the scan found; a program checks it (every name resolves; new and changed signatures build as stubs against their users) and sends errors back, three tries at most (`3-head-tries`). A generation is one closed round of every place against one snapshot; a template need or a failing whole check makes the next one, three at most. s is the share of the run's time spent in parts that run alone (the scan, the head, the whole checks, the hand-back).

| job | run | scan: candidates, yes | head tries | entries | places | dropped | stub-check problems | generations | template needs | whole checks | passed | s (time) | minutes |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| e1 | 1 | 150, 27 | 4 | 8 | 5 | 0 | 5 | 3 | 0 | 3 | no | 0.41 | 27.3 |
| e1 | 2 | 150, 27 | 4 | 14 | 1 | 0 | 5 | 3 | 1 | 3 | no | 0.40 | 24.2 |
| f1 | 1 | 150, 27 | 3 | 14 | 14 | 9 | 0 | 3 | 10 | 3 | yes | 0.14 | 198.6 |
| f2 | 1 | 150, 90 | 5 | 65 | 55 | 31 | 2 | 3 | 1 | 3 | no | 0.40 | 161.1 |
| f3 | 1 | 150, 3 | 1 | 2 | 2 | 0 | 0 | 1 | 0 | 1 | yes | 0.66 | 7.7 |
| f3 | 2 | 150, 2 | 1 | 2 | 1 | 0 | 0 | 1 | 0 | 1 | yes | 0.62 | 5.8 |
| t1 | 1 | 150, 27 | 1 | 15 | 17 | 3 | 0 | 1 | 0 | 1 | yes | 0.31 | 18.7 |
| t1 | 2 | 150, 27 | 1 | 15 | 12 | 9 | 0 | 1 | 0 | 1 | yes | 0.37 | 10.9 |

## The design's lines for no. 9

- "Generations do not settle within three" (`3-verdict-rule`: most v3 runs end without a passing whole check): 5 of 8 runs passed. The line is not crossed.
- "s above a half on most jobs" (median of each job's runs): 1 of 5 jobs. The line is not crossed.
