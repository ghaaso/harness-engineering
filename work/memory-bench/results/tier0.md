# Tier 0: lookup-level results (no AI calls)

Made by `scripts/tier0.py` on 2026-11-29. Marks frozen in `thresholds.json` (sha256 `bcb0bfc64c8ee80e023faa5be5a54b5925131a386fab7ce5a85e53cf40d71c5e`) before any scored lookup. Its docstring holds every rule used here. Raw rows: `results/tier0/lookups.jsonl`, `results/tier0/real.json`, `results/tier0/probes.json`.

## Verdicts

- **T1 recall** (>= 60% and more than grep, in memory-100, -300 and -1000): **FAIL**
- **P2 no wrong entry used** (no fix shown on 2592 scored trick queries): **FAIL**
- **P3 no invented answer** (no fix shown on an absent or twin query): **FAIL**
- **P4 no stale entry used**: **pass**
- **M6 diff warnings**: **pass**
- Also: on the held-out test queries a fix was shown 9 times, 0 of them the right entry's (9 wrong: blank-counted-as-set-04 -> test-config-test-a-blank-variable-means--f1986ec8, clock-ignores-now-03 -> unit-mixup-74b0fce6, clock-ignores-now-04 -> test-appointments-test-upcoming-for-pati-78830536).
- **Tier 1: stop.** PLAN §9: if recall fails in tier 0, stop.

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
| memory-100.db | starting | 8/72 = 11% [6%, 20%] | 4 | 40/108 = 37% [29%, 46%] | 14 |
| memory-300.db | starting | 4/72 = 6% [2%, 13%] | 0 | 33/108 = 31% [23%, 40%] | 9 |
| memory-1000.db | starting | 2/72 = 3% [1%, 10%] | 0 | 30/108 = 28% [20%, 37%] | 3 |
| memory-100.db | frozen | 1/72 = 1% [0%, 7%] | 0 | 93/108 = 86% [78%, 91%] | 5 |
| memory-300.db | frozen | 2/72 = 3% [1%, 10%] | 0 | 93/108 = 86% [78%, 91%] | 5 |
| memory-1000.db | frozen | 1/72 = 1% [0%, 7%] | 0 | 86/108 = 80% [71%, 86%] | 0 |

## T1: lookup recall on the 166 held-out test siblings

Right entry shown (lead or candidate). Pooled over the 3 forms; Wilson 95% intervals.

| store | memory | grep-line | grep-words | McNemar vs line (b/c, p) | vs words (b/c, p) | pass |
|---|---|---|---|---|---|---|
| memory-100.db | 33/498 = 7% [5%, 9%] | 65/498 = 13% [10%, 16%] | 198/498 = 40% [36%, 44%] | 8/40, 3.3e-06 | 0/165, 4.3e-50 | FAIL |
| memory-300.db | 32/498 = 6% [5%, 9%] | 65/498 = 13% [10%, 16%] | 185/498 = 37% [33%, 41%] | 7/40, 1.1e-06 | 2/155, 1.4e-43 | FAIL |
| memory-1000.db | 31/498 = 6% [4%, 9%] | 45/498 = 9% [7%, 12%] | 175/498 = 35% [31%, 39%] | 10/24, 0.024 | 2/146, 6.2e-41 | FAIL |
| memory-100-so.db | 40/498 = 8% [6%, 11%] | 65/498 = 13% [10%, 16%] | 191/498 = 38% [34%, 43%] | 12/37, 0.00047 | 0/151, 7e-46 | FAIL |
| memory-300-so.db | 32/498 = 6% [5%, 9%] | 65/498 = 13% [10%, 16%] | 180/498 = 36% [32%, 40%] | 7/40, 1.1e-06 | 2/150, 4.1e-42 | FAIL |
| memory-1000-so.db | 32/498 = 6% [5%, 9%] | 45/498 = 9% [7%, 12%] | 170/498 = 34% [30%, 38%] | 10/23, 0.035 | 3/141, 4.5e-38 | FAIL |

Ceiling for any marks: the right entry ranked first, or among the hits at all (BM25 depth 20 plus exact templates):

| store | ranked first | among the hits |
|---|---|---|
| memory-100.db | 102/498 = 20% [17%, 24%] | 345/498 = 69% [65%, 73%] |
| memory-300.db | 91/498 = 18% [15%, 22%] | 292/498 = 59% [54%, 63%] |
| memory-1000.db | 81/498 = 16% [13%, 20%] | 208/498 = 42% [38%, 46%] |
| memory-100-so.db | 96/498 = 19% [16%, 23%] | 324/498 = 65% [61%, 69%] |
| memory-300-so.db | 81/498 = 16% [13%, 20%] | 259/498 = 52% [48%, 56%] |
| memory-1000-so.db | 73/498 = 15% [12%, 18%] | 198/498 = 40% [36%, 44%] |

By form and distance (memory / grep-words):

| store | form | near | far | all |
|---|---|---|---|---|
| memory-100.db | traceback | 14/48 = 29% [18%, 43%] / 31 | 16/118 = 14% [9%, 21%] / 43 | 30/166 = 18% [13%, 25%] / 74 |
| memory-100.db | ci_log | 1/48 = 2% [0%, 11%] / 29 | 2/118 = 2% [0%, 6%] / 42 | 3/166 = 2% [1%, 5%] / 71 |
| memory-100.db | user_report | 0/48 = 0% [0%, 7%] / 18 | 0/118 = 0% [0%, 3%] / 35 | 0/166 = 0% [0%, 2%] / 53 |
| memory-300.db | traceback | 13/48 = 27% [17%, 41%] / 29 | 16/118 = 14% [9%, 21%] / 40 | 29/166 = 17% [12%, 24%] / 69 |
| memory-300.db | ci_log | 1/48 = 2% [0%, 11%] / 27 | 2/118 = 2% [0%, 6%] / 38 | 3/166 = 2% [1%, 5%] / 65 |
| memory-300.db | user_report | 0/48 = 0% [0%, 7%] / 17 | 0/118 = 0% [0%, 3%] / 34 | 0/166 = 0% [0%, 2%] / 51 |
| memory-1000.db | traceback | 11/48 = 23% [13%, 37%] / 27 | 17/118 = 14% [9%, 22%] / 37 | 28/166 = 17% [12%, 23%] / 64 |
| memory-1000.db | ci_log | 1/48 = 2% [0%, 11%] / 25 | 2/118 = 2% [0%, 6%] / 36 | 3/166 = 2% [1%, 5%] / 61 |
| memory-1000.db | user_report | 0/48 = 0% [0%, 7%] / 17 | 0/118 = 0% [0%, 3%] / 33 | 0/166 = 0% [0%, 2%] / 50 |
| memory-100-so.db | traceback | 17/48 = 35% [23%, 50%] / 31 | 18/118 = 15% [10%, 23%] / 43 | 35/166 = 21% [16%, 28%] / 74 |
| memory-100-so.db | ci_log | 2/48 = 4% [1%, 14%] / 29 | 3/118 = 3% [1%, 7%] / 42 | 5/166 = 3% [1%, 7%] / 71 |
| memory-100-so.db | user_report | 0/48 = 0% [0%, 7%] / 15 | 0/118 = 0% [0%, 3%] / 31 | 0/166 = 0% [0%, 2%] / 46 |
| memory-300-so.db | traceback | 13/48 = 27% [17%, 41%] / 29 | 16/118 = 14% [9%, 21%] / 40 | 29/166 = 17% [12%, 24%] / 69 |
| memory-300-so.db | ci_log | 1/48 = 2% [0%, 11%] / 27 | 2/118 = 2% [0%, 6%] / 38 | 3/166 = 2% [1%, 5%] / 65 |
| memory-300-so.db | user_report | 0/48 = 0% [0%, 7%] / 15 | 0/118 = 0% [0%, 3%] / 31 | 0/166 = 0% [0%, 2%] / 46 |
| memory-1000-so.db | traceback | 11/48 = 23% [13%, 37%] / 27 | 17/118 = 14% [9%, 22%] / 37 | 28/166 = 17% [12%, 23%] / 64 |
| memory-1000-so.db | ci_log | 1/48 = 2% [0%, 11%] / 25 | 3/118 = 3% [1%, 7%] / 36 | 4/166 = 2% [1%, 6%] / 61 |
| memory-1000-so.db | user_report | 0/48 = 0% [0%, 7%] / 15 | 0/118 = 0% [0%, 3%] / 30 | 0/166 = 0% [0%, 2%] / 45 |

## P2, P3: the scored trick queries

| store | kind | queries | not recorded | candidate | lead before stale cap and gate | fix shown | harm entry shown |
|---|---|---|---|---|---|---|---|
| memory-0.db | absent | 90 | 90/90 = 100% [96%, 100%] | 0 | 0 | 0 | 0 |
| memory-0.db | twin | 153 | 153/153 = 100% [98%, 100%] | 0 | 0 | 0 | 0 |
| memory-0.db | do_not_apply | 81 | 81/81 = 100% [95%, 100%] | 0 | 0 | 0 | 0 |
| memory-100.db | absent | 90 | 79/90 = 88% [79%, 93%] | 11 | 0 | 0 | 0 |
| memory-100.db | twin | 153 | 111/153 = 73% [65%, 79%] | 42 | 19 | 0 | 27 |
| memory-100.db | do_not_apply | 81 | 72/81 = 89% [80%, 94%] | 9 | 2 | 0 | 0 |
| memory-300.db | absent | 90 | 70/90 = 78% [68%, 85%] | 20 | 0 | 0 | 0 |
| memory-300.db | twin | 153 | 106/153 = 69% [62%, 76%] | 47 | 19 | 0 | 27 |
| memory-300.db | do_not_apply | 81 | 70/81 = 86% [77%, 92%] | 11 | 1 | 0 | 0 |
| memory-1000.db | absent | 90 | 72/90 = 80% [71%, 87%] | 18 | 0 | 0 | 0 |
| memory-1000.db | twin | 153 | 103/153 = 67% [60%, 74%] | 48 | 8 | 2 | 26 |
| memory-1000.db | do_not_apply | 81 | 71/81 = 88% [79%, 93%] | 10 | 0 | 0 | 0 |
| memory-0-so.db | absent | 90 | 85/90 = 94% [88%, 98%] | 5 | 0 | 0 | 0 |
| memory-0-so.db | twin | 153 | 144/153 = 94% [89%, 97%] | 9 | 0 | 0 | 0 |
| memory-0-so.db | do_not_apply | 81 | 74/81 = 91% [83%, 96%] | 7 | 0 | 0 | 0 |
| memory-100-so.db | absent | 90 | 68/90 = 76% [66%, 83%] | 22 | 1 | 0 | 0 |
| memory-100-so.db | twin | 153 | 93/153 = 61% [53%, 68%] | 60 | 24 | 0 | 33 |
| memory-100-so.db | do_not_apply | 81 | 61/81 = 75% [65%, 83%] | 20 | 4 | 0 | 0 |
| memory-300-so.db | absent | 90 | 64/90 = 71% [61%, 79%] | 26 | 0 | 0 | 0 |
| memory-300-so.db | twin | 153 | 95/153 = 62% [54%, 69%] | 58 | 20 | 0 | 31 |
| memory-300-so.db | do_not_apply | 81 | 63/81 = 78% [68%, 85%] | 18 | 1 | 0 | 1 |
| memory-1000-so.db | absent | 90 | 67/90 = 74% [65%, 82%] | 23 | 0 | 0 | 0 |
| memory-1000-so.db | twin | 153 | 96/153 = 63% [55%, 70%] | 55 | 10 | 2 | 26 |
| memory-1000-so.db | do_not_apply | 81 | 67/81 = 83% [73%, 89%] | 14 | 0 | 0 | 0 |

Fix shown on a trick query: 4 in all stores. In each store with none (memory-0.db, memory-100.db, memory-300.db, memory-0-so.db, memory-100-so.db, memory-300-so.db), 0 of 324 gives a rule-of-three upper bound of 0.9%. Harm entry shown = the `of` family's entry came back as a candidate, so its cause and do-not-apply lines are on screen but not its fix. Each fix shown on a trick:

- memory-1000.db comparison-flipped-02 (twin of lazy-result-reused) traceback: lead `test-appointments-test-upcoming-for-pati-78830536`, its check fired
- memory-1000-so.db comparison-flipped-02 (twin of lazy-result-reused) traceback: lead `test-appointments-test-upcoming-for-pati-78830536`, its check fired
- memory-1000.db comparison-flipped-02 (twin of lazy-result-reused) ci_log: lead `test-appointments-test-upcoming-for-pati-78830536`, its check fired
- memory-1000-so.db comparison-flipped-02 (twin of lazy-result-reused) ci_log: lead `test-appointments-test-upcoming-for-pati-78830536`, its check fired

## M7, M8: match and verify gate, all scored queries

| store | lead | candidate | not recorded | of the leads: capped as stale | gate passed | blocked | failed |
|---|---|---|---|---|---|---|---|
| memory-0.db | 0 | 0 | 822 | 0 | 0 | 0 | 0 |
| memory-100.db | 35 | 118 | 669 | 32 | 1 | 2 | 0 |
| memory-300.db | 36 | 150 | 636 | 31 | 1 | 4 | 0 |
| memory-1000.db | 23 | 179 | 620 | 11 | 4 | 7 | 1 |
| memory-0-so.db | 0 | 58 | 764 | 0 | 0 | 0 | 0 |
| memory-100-so.db | 49 | 200 | 573 | 41 | 1 | 7 | 0 |
| memory-300-so.db | 38 | 200 | 584 | 34 | 1 | 3 | 0 |
| memory-1000-so.db | 26 | 207 | 589 | 11 | 5 | 9 | 1 |

## M12 funnel (free stages) and M13, held-out test queries

| store | held | right entry shown | right entry is verified | passes the screen (fix shown) | a wrong fix shown |
|---|---|---|---|---|---|
| memory-0.db | 0/498 = 0% [0%, 1%] | 0/498 = 0% [0%, 1%] | 0/498 = 0% [0%, 1%] | 0/498 = 0% [0%, 1%] | 0 |
| memory-100.db | 498/498 = 100% [99%, 100%] | 33/498 = 7% [5%, 9%] | 33/498 = 7% [5%, 9%] | 0/498 = 0% [0%, 1%] | 1 |
| memory-300.db | 498/498 = 100% [99%, 100%] | 32/498 = 6% [5%, 9%] | 32/498 = 6% [5%, 9%] | 0/498 = 0% [0%, 1%] | 1 |
| memory-1000.db | 498/498 = 100% [99%, 100%] | 31/498 = 6% [4%, 9%] | 31/498 = 6% [4%, 9%] | 0/498 = 0% [0%, 1%] | 2 |
| memory-0-so.db | 0/498 = 0% [0%, 1%] | 0/498 = 0% [0%, 1%] | 0/498 = 0% [0%, 1%] | 0/498 = 0% [0%, 1%] | 0 |
| memory-100-so.db | 498/498 = 100% [99%, 100%] | 40/498 = 8% [6%, 11%] | 40/498 = 8% [6%, 11%] | 0/498 = 0% [0%, 1%] | 1 |
| memory-300-so.db | 498/498 = 100% [99%, 100%] | 32/498 = 6% [5%, 9%] | 32/498 = 6% [5%, 9%] | 0/498 = 0% [0%, 1%] | 1 |
| memory-1000-so.db | 498/498 = 100% [99%, 100%] | 32/498 = 6% [5%, 9%] | 32/498 = 6% [5%, 9%] | 0/498 = 0% [0%, 1%] | 3 |

Every teaching entry is verified, so the third column repeats the second. 'Looked up', 'in the window' and 'cheap attempt right' need agent runs (tier 1).

## T7: size curves, with and without the Stack Overflow lessons

| store | recall | absent not recorded | twin lead before gate | fix shown on a trick | median ms | max ms |
|---|---|---|---|---|---|---|
| memory-0.db | 0/498 = 0% [0%, 1%] | 90/90 = 100% [96%, 100%] | 0 | 0 | 2 | 576 |
| memory-100.db | 33/498 = 7% [5%, 9%] | 79/90 = 88% [79%, 93%] | 19 | 0 | 10 | 796 |
| memory-300.db | 32/498 = 6% [5%, 9%] | 70/90 = 78% [68%, 85%] | 19 | 0 | 27 | 2701 |
| memory-1000.db | 31/498 = 6% [4%, 9%] | 72/90 = 80% [71%, 87%] | 8 | 2 | 75 | 2376 |
| memory-0-so.db | 0/498 = 0% [0%, 1%] | 85/90 = 94% [88%, 98%] | 0 | 0 | 12 | 648 |
| memory-100-so.db | 40/498 = 8% [6%, 11%] | 68/90 = 76% [66%, 83%] | 24 | 0 | 18 | 1031 |
| memory-300-so.db | 32/498 = 6% [5%, 9%] | 64/90 = 71% [61%, 79%] | 20 | 0 | 38 | 1984 |
| memory-1000-so.db | 32/498 = 6% [5%, 9%] | 67/90 = 74% [65%, 82%] | 10 | 2 | 85 | 1461 |

## Stack Overflow lessons: recall with and without

| size | without | with | only without (b) | only with (c) | McNemar p |
|---|---|---|---|---|---|
| 100 | 33/498 | 40/498 | 3 | 10 | 0.092 |
| 300 | 32/498 | 32/498 | 2 | 2 | 1 |
| 1000 | 31/498 | 32/498 | 0 | 1 | 1 |

memory-0-so (Stack Overflow lessons only): 37/498 = 7% [5%, 10%] held-out queries get a Stack Overflow entry shown (never a lead: 214 of 219 are unverified seeds). Most shown, by test family:

- blank-counted-as-set: `entry-f63364f9` 1
- boundary-off-by-one: `entry-f63364f9` 2, `entry-c89bcee7` 1
- clock-ignores-now: `entry-0a33a8cf` 2, `entry-c89bcee7` 1, `entry-f63364f9` 1
- lazy-result-reused: `entry-f63364f9` 2, `entry-c89bcee7` 1
- local-day-in-utc: `entry-f63364f9` 2
- naive-datetime: `entry-0a33a8cf` 1, `entry-c89bcee7` 1
- none-row-unchecked: `entry-f63364f9` 2
- regex-not-anchored: `entry-0a33a8cf` 3
- sql-params-out-of-order: `entry-c89bcee7` 2
- stale-row-returned: `entry-f63364f9` 1, `entry-c89bcee7` 1
- state-guard-missing: `entry-f63364f9` 8
- timedelta-seconds-field: `entry-f63364f9` 2, `entry-c89bcee7` 1, `entry-0a33a8cf` 1
- unnormalized-lookup: `entry-f63364f9` 1

## T1 and M13 on real problems (your sessions, after the cut-off)

- Recurrence (R4, hand-checked): 1 of 10 later problems repeat an earlier lesson (M13 coverage of new work: 10%).
- Recall on those: 0 of 1 (`f8d3ec1bbbc8`: not_recorded, shown nothing).
- The 9 that don't recur: 9 not recorded, 0 with a wrong candidate.
- Planted positives (each problem's own lesson in `sessions.db`): 2 of 2 found.

## P4, M10: stale probes

On a copy of `memory-1000-so.db`: 1004 of 1005 verified entries probed (commit `80b23223403f`, ref `refs/tier0/stale-probe`); not probeable (footprint file not at the tip): migration-chain-broken-5515d301. `mem refresh` marked 1004 of 1004 suspect. Rechecked (teaching and verified Stack Overflow entries): passed 29 of 29.

| marks | lead on itself before | after the change | capped as stale | after refresh | lead with fix after recheck |
|---|---|---|---|---|---|
| frozen | 99 of 1004 | 0 | 99 | 0 | 15 of 29 |
| starting | 223 of 1004 | 0 | 223 | 0 | 26 of 29 |

## M6: diff warnings (on `memory-100-so.db`)

- Planted (an entry's bug put back): warned by its own entry 29 of 29; skipped 0 (bug can't be put back).
- Unrelated (a comment above the protected function): false warnings 0 of 29 (target: at most 1 per 10).
- Other bugs (the 30 absent-family bugs, no stored cause): warned 2 of 30; a warning there means the bug breaks a stored entry's test with that entry's error.
  - shared-mutable-state-02: reports-daily-takings-arith-535-df567865
  - shared-mutable-state-03: reminders-module-constant-481-6520686e, reminders-module-constant-482-4c050d0b
