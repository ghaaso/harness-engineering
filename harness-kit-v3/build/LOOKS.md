# Kit v3, stage 3-M: what each look misses (section 11, no. 8)

Made by `kit3 unit looks-report` from `looks/rows.jsonl`. Each place's reference text (the real commit's, known right) had faults planted in it by a program (`plant3`: a flipped comparison, a changed number, a flipped boolean, a dropped error check, a flipped sign); each fault went through D116's row as the pipeline runs it: the program looks (parse, format and imports, build), then the tests of its package in the session's base (the commit's own test files at the parent's text, as a worker meets them), then the model look (Opus) that sees the request, the template and the place before and after. The reference text itself is the control. A planted fault can leave the behaviour unchanged (an equivalent change); such a fault counts as missed by every look, so every miss share below is an upper bound.

Places measured: 28 (their control passes the program looks). Controls the model look called a fault (false alarms): 1 of 49.

| look | sees | caught | missed (share) |
|---|---|---|---|
| programs (parse, format, build) | all 38 faults | 2 | 95 % |
| tests of the package | the 36 the programs passed | 5 | 86 % |
| model look (Opus) | all 38 faults | 29 | 24 % |
| model look, on what programs and tests do not catch | 31 faults | 22 | 29 % |

## The joint table of the looks (each planted fault once)

| programs | tests | model | faults |
|---|---|---|---|
| missed | missed | missed | 9 |
| missed | missed | caught | 22 |
| missed | caught | caught | 5 |
| caught | missed | caught | 2 |

## Per kind of planted fault

| kind | faults | programs caught | tests caught | model caught |
|---|---|---|---|---|
| boolean | 5 | 0 | 0 | 4 |
| comparison | 19 | 0 | 4 | 15 |
| error check | 2 | 2 | 0 | 2 |
| number | 11 | 0 | 1 | 7 |
| sign | 1 | 0 | 0 | 1 |

## The joint table of several attempts (D117)

First tries of one request on each of the three models at the same told place (the unit test, stage 3-U). If the attempts' failures were independent, "all fail" would be rare compared with the product of the single-model fail shares; many "all fail" places mean that variants by model buy little there.

| models' first tries | places |
|---|---|
| haiku fail, opus fail, sonnet fail | 33 |
| haiku fail, opus fail, sonnet pass | 2 |
| haiku fail, opus pass, sonnet pass | 10 |
| haiku pass, opus fail, sonnet fail | 1 |
| haiku pass, opus pass, sonnet pass | 46 |

Places with all three: 92. All three fail: 33; if independent: 6.5. Single-model fails: {"haiku": 45, "opus": 36, "sonnet": 34}.

## The design's line for no. 8

"After 8, model looks miss nearly everything programs do not test: only codebases with strong tests qualify." Counted by `3-verdict-rule` (90 % or more of the planted faults missed by the model look). Here the model look missed 24 % of all planted faults and 29 % of those the programs and tests did not catch; its false-alarm share on the controls was 2 %. The line is not crossed.
