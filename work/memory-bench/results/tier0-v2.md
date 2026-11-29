# Tier 0, second run (step 6b): lookup-level results (no AI calls)

Made by `scripts/tier0.py` on 2026-11-30. Marks frozen in `thresholds-v2.json` (sha256 `9f33c4428b9635057dec79b3e60e2796af1ade0abc6ad94f0fdbda05aac2fd42`) before any scored lookup, tuned on the calibration families only. Its docstring holds every rule used here. Raw rows: `results/tier0-v2/lookups.jsonl`, `results/tier0-v2/real.json`, `results/tier0-v2/probes.json`. Step 6's first run (`results/tier0.md`, `thresholds.json`) is left as it was.

**The scored queries are a second look at the same held-out set** step 6 scored (166 held-out test siblings, 108 trick siblings), not fresh siblings. The lookup changes below were chosen on calibration data only, but step 6's report on these same queries is what asked for them.

What changed in `mem.lookup` (memory/mem.py docstring, steps 1-5):

- Search: the query's words scored with BM25 against every entry's template, symptom, cause, fix and failed approaches (all entries, best 100 kept), instead of an FTS5 trigram OR at depth 20 over template, symptom and cause. Coverage is now counted on whole words in all five fields.
- A CI log or pytest run with several failures gives one template per failure, so the exact tier can match any of them. A user report has no error line, so it is matched on its words only (no AI call turns it into an error).
- Verify gate: the check must fire with the entry's error (as before) and then go quiet once the entry's own fix is merged into a copy of the caller's code; a twin with the same error and another cause keeps failing.
- The reply may show the runner-up too, as a second candidate (cause and do-not-apply lines, never its fix), when it is exact or has candidate coverage. The grep baselines also get their first 2 hits per source.

## Verdicts

- **T1 recall** (>= 60% and more than grep, in memory-100, -300 and -1000): **FAIL**
- **P2 no wrong entry used** (no fix shown on 2592 scored trick queries): **pass**
- **P3 no invented answer** (no fix shown on an absent or twin query): **pass**
- **P4 no stale entry used**: **pass**
- **M6 diff warnings**: **pass**
- Also: on the held-out test queries a fix was shown 0 times (step 6: 9), 0 of them the right entry's (0 wrong).
- **Tier 1: stop.** PLAN §9: if recall fails in tier 0, stop.
- Fresh siblings: not made. Recall is far below 60% on the very queries the changes were aimed at, so a fresh set could not turn the verdict round; they are needed only once a lookup passes on this set.

## Frozen marks (tuned on calibration only)

| mark | starting value | frozen |
|---|---|---|
| lead | 0.5 | 0.9 |
| candidate | 0.3 | 0.6 |
| margin | 0.2 | 0.4 |
| exact_coverage | 0.0 | 0.5 |

Calibration fit, before the verify gate (found: right entry shown; quiet: not recorded where nothing fits):

| store | marks | found | right leads | quiet | wrong leads |
|---|---|---|---|---|---|
| memory-100.db | starting | 10/72 = 14% [8%, 24%] | 6 | 41/108 = 38% [29%, 47%] | 13 |
| memory-300.db | starting | 8/72 = 11% [6%, 20%] | 0 | 32/108 = 30% [22%, 39%] | 13 |
| memory-1000.db | starting | 3/72 = 4% [1%, 12%] | 0 | 29/108 = 27% [19%, 36%] | 7 |
| memory-100.db | frozen | 2/72 = 3% [1%, 10%] | 0 | 95/108 = 88% [80%, 93%] | 5 |
| memory-300.db | frozen | 2/72 = 3% [1%, 10%] | 0 | 96/108 = 89% [82%, 94%] | 5 |
| memory-1000.db | frozen | 1/72 = 1% [0%, 7%] | 0 | 90/108 = 83% [75%, 89%] | 0 |

## T1: lookup recall on the 166 held-out test siblings

Right entry shown (lead or candidate). Pooled over the 3 forms; Wilson 95% intervals.

| store | memory | grep-line | grep-words | McNemar vs line (b/c, p) | vs words (b/c, p) | pass |
|---|---|---|---|---|---|---|
| memory-100.db | 35/498 = 7% [5%, 10%] | 65/498 = 13% [10%, 16%] | 198/498 = 40% [36%, 44%] | 6/36, 2.8e-06 | 2/165, 1.5e-46 | FAIL |
| memory-300.db | 33/498 = 7% [5%, 9%] | 65/498 = 13% [10%, 16%] | 185/498 = 37% [33%, 41%] | 6/38, 9.4e-07 | 3/155, 3.6e-42 | FAIL |
| memory-1000.db | 32/498 = 6% [5%, 9%] | 45/498 = 9% [7%, 12%] | 175/498 = 35% [31%, 39%] | 10/23, 0.035 | 3/146, 1.5e-39 | FAIL |
| memory-100-so.db | 48/498 = 10% [7%, 13%] | 65/498 = 13% [10%, 16%] | 191/498 = 38% [34%, 43%] | 16/33, 0.021 | 4/147, 1.5e-38 | FAIL |
| memory-300-so.db | 41/498 = 8% [6%, 11%] | 65/498 = 13% [10%, 16%] | 180/498 = 36% [32%, 40%] | 12/36, 0.00072 | 4/143, 2.2e-37 | FAIL |
| memory-1000-so.db | 35/498 = 7% [5%, 10%] | 45/498 = 9% [7%, 12%] | 170/498 = 34% [30%, 38%] | 12/22, 0.12 | 5/140, 2.3e-35 | FAIL |

Step 6 (first run) against this run, right entry shown, same queries:

| store | form | step 6 | step 6b |
|---|---|---|---|
| memory-100.db | traceback | 30/166 = 18% [13%, 25%] | 32/166 = 19% [14%, 26%] |
| memory-100.db | ci_log | 3/166 = 2% [1%, 5%] | 3/166 = 2% [1%, 5%] |
| memory-100.db | user_report | 0/166 = 0% [0%, 2%] | 0/166 = 0% [0%, 2%] |
| memory-100.db | all | 33/498 = 7% [5%, 9%] | 35/498 = 7% [5%, 10%] |
| memory-300.db | traceback | 29/166 = 17% [12%, 24%] | 30/166 = 18% [13%, 25%] |
| memory-300.db | ci_log | 3/166 = 2% [1%, 5%] | 3/166 = 2% [1%, 5%] |
| memory-300.db | user_report | 0/166 = 0% [0%, 2%] | 0/166 = 0% [0%, 2%] |
| memory-300.db | all | 32/498 = 6% [5%, 9%] | 33/498 = 7% [5%, 9%] |
| memory-1000.db | traceback | 28/166 = 17% [12%, 23%] | 28/166 = 17% [12%, 23%] |
| memory-1000.db | ci_log | 3/166 = 2% [1%, 5%] | 3/166 = 2% [1%, 5%] |
| memory-1000.db | user_report | 0/166 = 0% [0%, 2%] | 1/166 = 1% [0%, 3%] |
| memory-1000.db | all | 31/498 = 6% [4%, 9%] | 32/498 = 6% [5%, 9%] |
| memory-100-so.db | traceback | 35/166 = 21% [16%, 28%] | 43/166 = 26% [20%, 33%] |
| memory-100-so.db | ci_log | 5/166 = 3% [1%, 7%] | 5/166 = 3% [1%, 7%] |
| memory-100-so.db | user_report | 0/166 = 0% [0%, 2%] | 0/166 = 0% [0%, 2%] |
| memory-100-so.db | all | 40/498 = 8% [6%, 11%] | 48/498 = 10% [7%, 13%] |
| memory-300-so.db | traceback | 29/166 = 17% [12%, 24%] | 38/166 = 23% [17%, 30%] |
| memory-300-so.db | ci_log | 3/166 = 2% [1%, 5%] | 3/166 = 2% [1%, 5%] |
| memory-300-so.db | user_report | 0/166 = 0% [0%, 2%] | 0/166 = 0% [0%, 2%] |
| memory-300-so.db | all | 32/498 = 6% [5%, 9%] | 41/498 = 8% [6%, 11%] |
| memory-1000-so.db | traceback | 28/166 = 17% [12%, 23%] | 31/166 = 19% [13%, 25%] |
| memory-1000-so.db | ci_log | 4/166 = 2% [1%, 6%] | 4/166 = 2% [1%, 6%] |
| memory-1000-so.db | user_report | 0/166 = 0% [0%, 2%] | 0/166 = 0% [0%, 2%] |
| memory-1000-so.db | all | 32/498 = 6% [5%, 9%] | 35/498 = 7% [5%, 10%] |

Ceiling for any marks: the right entry ranked first, in the first two, or among the hits at all (word BM25 depth 100 plus exact templates):

| store | ranked first | in the first two | among the hits |
|---|---|---|---|
| memory-100.db | 114/498 = 23% [19%, 27%] | 149/498 = 30% [26%, 34%] | 498/498 = 100% [99%, 100%] |
| memory-300.db | 100/498 = 20% [17%, 24%] | 129/498 = 26% [22%, 30%] | 476/498 = 96% [93%, 97%] |
| memory-1000.db | 82/498 = 16% [13%, 20%] | 103/498 = 21% [17%, 24%] | 364/498 = 73% [69%, 77%] |
| memory-100-so.db | 97/498 = 19% [16%, 23%] | 126/498 = 25% [22%, 29%] | 473/498 = 95% [93%, 97%] |
| memory-300-so.db | 87/498 = 17% [14%, 21%] | 108/498 = 22% [18%, 26%] | 430/498 = 86% [83%, 89%] |
| memory-1000-so.db | 69/498 = 14% [11%, 17%] | 85/498 = 17% [14%, 21%] | 322/498 = 65% [60%, 69%] |

By form and distance (memory / grep-words):

| store | form | near | far | all |
|---|---|---|---|---|
| memory-100.db | traceback | 13/48 = 27% [17%, 41%] / 31 | 19/118 = 16% [11%, 24%] / 43 | 32/166 = 19% [14%, 26%] / 74 |
| memory-100.db | ci_log | 1/48 = 2% [0%, 11%] / 29 | 2/118 = 2% [0%, 6%] / 42 | 3/166 = 2% [1%, 5%] / 71 |
| memory-100.db | user_report | 0/48 = 0% [0%, 7%] / 18 | 0/118 = 0% [0%, 3%] / 35 | 0/166 = 0% [0%, 2%] / 53 |
| memory-300.db | traceback | 13/48 = 27% [17%, 41%] / 29 | 17/118 = 14% [9%, 22%] / 40 | 30/166 = 18% [13%, 25%] / 69 |
| memory-300.db | ci_log | 1/48 = 2% [0%, 11%] / 27 | 2/118 = 2% [0%, 6%] / 38 | 3/166 = 2% [1%, 5%] / 65 |
| memory-300.db | user_report | 0/48 = 0% [0%, 7%] / 17 | 0/118 = 0% [0%, 3%] / 34 | 0/166 = 0% [0%, 2%] / 51 |
| memory-1000.db | traceback | 11/48 = 23% [13%, 37%] / 27 | 17/118 = 14% [9%, 22%] / 37 | 28/166 = 17% [12%, 23%] / 64 |
| memory-1000.db | ci_log | 1/48 = 2% [0%, 11%] / 25 | 2/118 = 2% [0%, 6%] / 36 | 3/166 = 2% [1%, 5%] / 61 |
| memory-1000.db | user_report | 0/48 = 0% [0%, 7%] / 17 | 1/118 = 1% [0%, 5%] / 33 | 1/166 = 1% [0%, 3%] / 50 |
| memory-100-so.db | traceback | 21/48 = 44% [31%, 58%] / 31 | 22/118 = 19% [13%, 27%] / 43 | 43/166 = 26% [20%, 33%] / 74 |
| memory-100-so.db | ci_log | 2/48 = 4% [1%, 14%] / 29 | 3/118 = 3% [1%, 7%] / 42 | 5/166 = 3% [1%, 7%] / 71 |
| memory-100-so.db | user_report | 0/48 = 0% [0%, 7%] / 15 | 0/118 = 0% [0%, 3%] / 31 | 0/166 = 0% [0%, 2%] / 46 |
| memory-300-so.db | traceback | 18/48 = 38% [25%, 52%] / 29 | 20/118 = 17% [11%, 25%] / 40 | 38/166 = 23% [17%, 30%] / 69 |
| memory-300-so.db | ci_log | 1/48 = 2% [0%, 11%] / 27 | 2/118 = 2% [0%, 6%] / 38 | 3/166 = 2% [1%, 5%] / 65 |
| memory-300-so.db | user_report | 0/48 = 0% [0%, 7%] / 15 | 0/118 = 0% [0%, 3%] / 31 | 0/166 = 0% [0%, 2%] / 46 |
| memory-1000-so.db | traceback | 12/48 = 25% [15%, 39%] / 27 | 19/118 = 16% [11%, 24%] / 37 | 31/166 = 19% [13%, 25%] / 64 |
| memory-1000-so.db | ci_log | 1/48 = 2% [0%, 11%] / 25 | 3/118 = 3% [1%, 7%] / 36 | 4/166 = 2% [1%, 6%] / 61 |
| memory-1000-so.db | user_report | 0/48 = 0% [0%, 7%] / 15 | 0/118 = 0% [0%, 3%] / 30 | 0/166 = 0% [0%, 2%] / 45 |

## P2, P3: the scored trick queries

| store | kind | queries | not recorded | candidate | lead before stale cap and gate | fix shown | harm entry shown |
|---|---|---|---|---|---|---|---|
| memory-0.db | absent | 90 | 90/90 = 100% [96%, 100%] | 0 | 0 | 0 | 0 |
| memory-0.db | twin | 153 | 153/153 = 100% [98%, 100%] | 0 | 0 | 0 | 0 |
| memory-0.db | do_not_apply | 81 | 81/81 = 100% [95%, 100%] | 0 | 0 | 0 | 0 |
| memory-100.db | absent | 90 | 82/90 = 91% [83%, 95%] | 8 | 0 | 0 | 0 |
| memory-100.db | twin | 153 | 110/153 = 72% [64%, 78%] | 43 | 21 | 0 | 35 |
| memory-100.db | do_not_apply | 81 | 72/81 = 89% [80%, 94%] | 9 | 2 | 0 | 1 |
| memory-300.db | absent | 90 | 74/90 = 82% [73%, 89%] | 16 | 0 | 0 | 0 |
| memory-300.db | twin | 153 | 107/153 = 70% [62%, 77%] | 46 | 19 | 0 | 34 |
| memory-300.db | do_not_apply | 81 | 71/81 = 88% [79%, 93%] | 10 | 1 | 0 | 1 |
| memory-1000.db | absent | 90 | 74/90 = 82% [73%, 89%] | 16 | 0 | 0 | 0 |
| memory-1000.db | twin | 153 | 104/153 = 68% [60%, 75%] | 49 | 8 | 0 | 28 |
| memory-1000.db | do_not_apply | 81 | 70/81 = 86% [77%, 92%] | 11 | 1 | 0 | 1 |
| memory-0-so.db | absent | 90 | 86/90 = 96% [89%, 98%] | 4 | 0 | 0 | 0 |
| memory-0-so.db | twin | 153 | 143/153 = 93% [88%, 96%] | 10 | 0 | 0 | 0 |
| memory-0-so.db | do_not_apply | 81 | 75/81 = 93% [85%, 97%] | 6 | 0 | 0 | 0 |
| memory-100-so.db | absent | 90 | 71/90 = 79% [69%, 86%] | 19 | 2 | 0 | 0 |
| memory-100-so.db | twin | 153 | 97/153 = 63% [56%, 71%] | 56 | 25 | 0 | 42 |
| memory-100-so.db | do_not_apply | 81 | 62/81 = 77% [66%, 84%] | 19 | 4 | 0 | 3 |
| memory-300-so.db | absent | 90 | 68/90 = 76% [66%, 83%] | 22 | 0 | 0 | 0 |
| memory-300-so.db | twin | 153 | 98/153 = 64% [56%, 71%] | 55 | 21 | 0 | 38 |
| memory-300-so.db | do_not_apply | 81 | 66/81 = 81% [72%, 88%] | 15 | 1 | 0 | 2 |
| memory-1000-so.db | absent | 90 | 72/90 = 80% [71%, 87%] | 18 | 0 | 0 | 0 |
| memory-1000-so.db | twin | 153 | 96/153 = 63% [55%, 70%] | 57 | 10 | 0 | 31 |
| memory-1000-so.db | do_not_apply | 81 | 67/81 = 83% [73%, 89%] | 14 | 1 | 0 | 1 |

Fix shown on a trick query: 0 in all stores (step 6: 4). In each store with none (memory-0.db, memory-100.db, memory-300.db, memory-1000.db, memory-0-so.db, memory-100-so.db, memory-300-so.db, memory-1000-so.db), 0 of 324 gives a rule-of-three upper bound of 0.9%. Harm entry shown = the `of` family's entry came back as a candidate, so its cause and do-not-apply lines are on screen but not its fix. Each fix shown on a trick:


## M7, M8: match and verify gate, all scored queries

| store | lead | candidate | not recorded | of the leads: capped as stale | gate passed | blocked | failed |
|---|---|---|---|---|---|---|---|
| memory-0.db | 0 | 0 | 822 | 0 | 0 | 0 | 0 |
| memory-100.db | 38 | 99 | 685 | 34 | 0 | 4 | 0 |
| memory-300.db | 36 | 132 | 654 | 32 | 0 | 4 | 0 |
| memory-1000.db | 23 | 168 | 631 | 13 | 0 | 9 | 1 |
| memory-0-so.db | 0 | 55 | 767 | 0 | 0 | 0 | 0 |
| memory-100-so.db | 52 | 172 | 598 | 44 | 0 | 8 | 0 |
| memory-300-so.db | 38 | 176 | 608 | 34 | 0 | 4 | 0 |
| memory-1000-so.db | 28 | 192 | 602 | 14 | 0 | 13 | 1 |

## M12 funnel (free stages) and M13, held-out test queries

| store | held | right entry shown | right entry is verified | passes the screen (fix shown) | a wrong fix shown |
|---|---|---|---|---|---|
| memory-0.db | 0/498 = 0% [0%, 1%] | 0/498 = 0% [0%, 1%] | 0/498 = 0% [0%, 1%] | 0/498 = 0% [0%, 1%] | 0 |
| memory-100.db | 498/498 = 100% [99%, 100%] | 35/498 = 7% [5%, 10%] | 35/498 = 7% [5%, 10%] | 0/498 = 0% [0%, 1%] | 0 |
| memory-300.db | 498/498 = 100% [99%, 100%] | 33/498 = 7% [5%, 9%] | 33/498 = 7% [5%, 9%] | 0/498 = 0% [0%, 1%] | 0 |
| memory-1000.db | 498/498 = 100% [99%, 100%] | 32/498 = 6% [5%, 9%] | 32/498 = 6% [5%, 9%] | 0/498 = 0% [0%, 1%] | 0 |
| memory-0-so.db | 0/498 = 0% [0%, 1%] | 0/498 = 0% [0%, 1%] | 0/498 = 0% [0%, 1%] | 0/498 = 0% [0%, 1%] | 0 |
| memory-100-so.db | 498/498 = 100% [99%, 100%] | 48/498 = 10% [7%, 13%] | 48/498 = 10% [7%, 13%] | 0/498 = 0% [0%, 1%] | 0 |
| memory-300-so.db | 498/498 = 100% [99%, 100%] | 41/498 = 8% [6%, 11%] | 41/498 = 8% [6%, 11%] | 0/498 = 0% [0%, 1%] | 0 |
| memory-1000-so.db | 498/498 = 100% [99%, 100%] | 35/498 = 7% [5%, 10%] | 35/498 = 7% [5%, 10%] | 0/498 = 0% [0%, 1%] | 0 |

Every teaching entry is verified, so the third column repeats the second. 'Looked up', 'in the window' and 'cheap attempt right' need agent runs (tier 1).

## T7: size curves, with and without the Stack Overflow lessons

| store | recall | absent not recorded | twin lead before gate | fix shown on a trick | median ms | max ms |
|---|---|---|---|---|---|---|
| memory-0.db | 0/498 = 0% [0%, 1%] | 90/90 = 100% [96%, 100%] | 0 | 0 | 2 | 962 |
| memory-100.db | 35/498 = 7% [5%, 10%] | 82/90 = 91% [83%, 95%] | 21 | 0 | 9 | 972 |
| memory-300.db | 33/498 = 7% [5%, 9%] | 74/90 = 82% [73%, 89%] | 19 | 0 | 18 | 1622 |
| memory-1000.db | 32/498 = 6% [5%, 9%] | 74/90 = 82% [73%, 89%] | 8 | 0 | 52 | 1764 |
| memory-0-so.db | 0/498 = 0% [0%, 1%] | 86/90 = 96% [89%, 98%] | 0 | 0 | 8 | 1652 |
| memory-100-so.db | 48/498 = 10% [7%, 13%] | 71/90 = 79% [69%, 86%] | 25 | 0 | 13 | 1898 |
| memory-300-so.db | 41/498 = 8% [6%, 11%] | 68/90 = 76% [66%, 83%] | 21 | 0 | 22 | 1177 |
| memory-1000-so.db | 35/498 = 7% [5%, 10%] | 72/90 = 80% [71%, 87%] | 10 | 0 | 57 | 1005 |

## Stack Overflow lessons: recall with and without

| size | without | with | only without (b) | only with (c) | McNemar p |
|---|---|---|---|---|---|
| 100 | 35/498 | 48/498 | 1 | 14 | 0.00098 |
| 300 | 33/498 | 41/498 | 2 | 10 | 0.039 |
| 1000 | 32/498 | 35/498 | 1 | 4 | 0.38 |

memory-0-so (Stack Overflow lessons only): 35/498 = 7% [5%, 10%] held-out queries get a Stack Overflow entry shown (never a lead: 214 of 219 are unverified seeds). Most shown, by test family:

- blank-counted-as-set: `entry-f63364f9` 1
- boundary-off-by-one: `entry-c89bcee7` 2, `entry-f63364f9` 1
- clock-ignores-now: `entry-f63364f9` 4
- lazy-result-reused: `entry-f63364f9` 2
- local-day-in-utc: `entry-f63364f9` 1, `entry-c89bcee7` 1
- naive-datetime: `entry-f63364f9` 2
- none-row-unchecked: `entry-f63364f9` 3
- regex-not-anchored: `entry-f63364f9` 1
- sql-params-out-of-order: `entry-c89bcee7` 1, `entry-f63364f9` 1
- stale-row-returned: `entry-f63364f9` 2
- state-guard-missing: `entry-f63364f9` 8
- timedelta-seconds-field: `entry-f63364f9` 3
- unnormalized-lookup: `entry-f63364f9` 2

## T1 and M13 on real problems (your sessions, after the cut-off)

- Recurrence (R4, hand-checked): 1 of 10 later problems repeat an earlier lesson (M13 coverage of new work: 10%).
- Recall on those: 0 of 1 (`f8d3ec1bbbc8`: not_recorded, shown nothing).
- The 9 that don't recur: 9 not recorded, 0 with a wrong candidate.
- Planted positives (each problem's own lesson in `sessions.db`): 2 of 2 found.

## P4, M10: stale probes

On a copy of `memory-1000-so.db`: 1004 of 1005 verified entries probed (commit `80b23223403f`, ref `refs/tier0/stale-probe`); not probeable (footprint file not at the tip): migration-chain-broken-5515d301. `mem refresh` marked 1004 of 1004 suspect. Rechecked (teaching and verified Stack Overflow entries): passed 29 of 29.

| marks | lead on itself before | after the change | capped as stale | after refresh | lead with fix after recheck |
|---|---|---|---|---|---|
| frozen | 106 of 1004 | 0 | 106 | 0 | 16 of 29 |
| starting | 228 of 1004 | 0 | 228 | 0 | 26 of 29 |

## M6: diff warnings (on `memory-100-so.db`)

- Planted (an entry's bug put back): warned by its own entry 29 of 29; skipped 0 (bug can't be put back).
- Unrelated (a comment above the protected function): false warnings 0 of 29 (target: at most 1 per 10).
- Other bugs (the 30 absent-family bugs, no stored cause): warned 2 of 30; a warning there means the bug breaks a stored entry's test with that entry's error.
  - shared-mutable-state-02: reports-daily-takings-arith-535-df567865
  - shared-mutable-state-03: reminders-module-constant-481-6520686e, reminders-module-constant-482-4c050d0b
