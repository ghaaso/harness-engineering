# Kit v3, stage 3-N: needs (section 11, no. 7)

Made by `kit3 pair report` from the unit test's rows (`unit/rows.jsonl`) and the v3 runs' kept facts (`runs/*/*/facts.jsonl`). A need is a worker's answer "I need X" (text it was not shown); one widening adds the exact text of the names it asked for and asks again (sentence 10). A template need is "the template is silent here", from the worker or from the program's check of its change (`3-silent`).

## The unit test (one request per place; the template made from the real commit)

| model | places | need at first | still need after one widening | name the template |
|---|---|---|---|---|
| claude-haiku-5-5 | 105 | 16 (15 %) | 3 (3 %) | 12 (11 %) |
| claude-opus-5-5 | 105 | 17 (16 %) | 4 (4 %) | 0 (0 %) |
| claude-sonnet-5-5 | 105 | 16 (15 %) | 4 (4 %) | 0 (0 %) |

## The v3 runs (the template written by the head)

| job | run | places written | need at first | still need after one widening | name the template | left |
|---|---|---|---|---|---|---|
| e1 | 1 | 15 | 1 | 1 | 1 | 5 |
| e1 | 2 | 17 | 0 | 0 | 1 | 4 |
| f1 | 1 | 352 | 4 | 4 | 11 | 1 |
| f2 | 1 | 277 | 5 | 6 | 1 | 3 |
| f3 | 1 | 6 | 0 | 0 | 0 | 0 |
| f3 | 2 | 5 | 0 | 0 | 0 | 0 |
| t1 | 1 | 75 | 1 | 1 | 0 | 0 |
| t1 | 2 | 63 | 0 | 0 | 0 | 0 |

## The design's line for no. 7

"After 7 and 9, most places send the template back" (`3-verdict-rule`: more than half the places written in the v3 runs). v3 runs: 14 of 810 places (2 %); the unit test: 12 of 315 places by model (4 %). The line is not crossed.
