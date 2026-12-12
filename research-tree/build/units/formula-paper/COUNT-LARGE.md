# The formula's job-side inputs on large jobs (stage B, part 2)

> **Read with `research-tree/build/KIT-CURRENT-FACTS.md` (note added 11 December 2026).** The figures in this file were worked out before the teammate's raw logs were measured, and were not computed again. Measured since on kit v3: the second model's look takes 5.7 s at the median and 7.6 s at the mean, not the fitted 33 s; a wave's own time is 84 s, not 29 s; each failed round failed on one place left without an accepted change, whose old text no longer built against the plan; accepted places always fitted (0 misfits in 1,005). Where this file and that one differ, that one is the later.

Status: finished 11 December 2026. 57 of the 60 chosen jobs were counted; the tables are below. Machine time only: no model was called, no change was run, nothing here is a speed seen. Applied by `kit-sandbox/scripts/v2/formula/large/apply-stream.mjs`, a copy of `apply.mjs` whose only change is that it reads the 786 MB Hono record file in pieces (the original stops with "string longer than 0x1fffffe8"); the existing programs are unchanged. Output: `kit-sandbox/runs2/formula/large/apply.json`.

## The selection rule (set before counting, the same for Black, Hono and Vue core)

Programs: `kit-sandbox/scripts/v2/formula/large/select.mjs` (the selection), `count.mjs` (the count's own `stateOf`, `recordOf`, `measure`, unchanged, run on each job), `apply.mjs` (apply900's settings; reach.mjs's method copied). Outputs: `kit-sandbox/runs2/formula/large/` (`selection-<codebase>.json` holds every chosen job and every one left out).

Size of a change: lines added plus lines deleted by `git diff --numstat -M` against the first parent, in files the count's own filter classes as TypeScript or Python source, leaving out tests (the count's `isTestPath`), docs, lock files, generated, vendored and fixture files (the count's exclusion list; `.d.ts` out too). Clones are whole (history from the first commit; checked: not shallow).

a. **Whole pull requests.** All commits on the default branch's first-parent history, a merge commit taken against its first parent. The 15 largest by that size, going down the ranking until 15 are kept. Left out: a change the count's own classifier calls pure reformat, pure rename or move (all places rename or adapt, or no place), one with fewer than 3 places, and a merge of a long-lived integration branch (subject such as "Merge pull request #N from <owner>/next", "Merge branch 'main' into minor"): that is a batch of many pull requests, not one. A merge of a feature branch is kept. Left out in Black: none; Vue core: 3 (Merge branch 'v2-compat' 4,868 lines; two "Merge branch 'main' into minor" 987 and 923); Hono: 26 branch merges of next/develop/v4/v5 (the largest 17,080 lines). Each with its sha and size is in `selection-<codebase>.json`, field `left`. No pure reformat or pure rename ranked in the first 120 of any codebase, so none was left out for that reason.
b. **Early history.** From the first commit at which the cumulative net source lines reach 1,000 (Black: the very first commit, 2018-03-14; Vue core: the very first commit, 2018-09-19; Hono: the 94th first-parent commit, 2022-01-07), consecutive windows of first-parent commits, each closing at 3,000 or more changed source lines; the first 5 per codebase; a window is one job, from its first commit's parent (an empty tree for a first commit) to its last commit. Window 1 of Black and of Vue core is the initial import itself (4,797 and 4,110 lines in one commit): kept, by the rule, and flagged as an import.

Limits stated now: the early-history windows are 40 to 220 commits each, so a window is a stretch of development, not one task; a pull request may contain tests and config places (all places count, as in apply900). The reach of tests uses the test runs of 10 December on the newest state, so a place in a file that no longer exists or was renamed has no test data; it then takes its codebase's median seconds from the 900 (flagged per job).

## What is running

Three processes, one per codebase (as the driver ran the 900), started by `node scripts/v2/formula/large/count.mjs <name> <clone> <lang>` in `kit-sandbox`; each job in a child process with a 50-minute limit; logs `kit-sandbox/runs2/formula/large/count-<name>.log`, whose last line is `DONE <name>`. Then `node scripts/v2/formula/large/apply.mjs` writes `apply.json`.


## The count (computed; apply.json)

Settings as the 900's (`APPLY900.md`): all places counted, the design with the build's faults out, 1.3 tries a place, the middle of the two bounds, the plain session at a = 150 s plus b seconds a place with b = 4.2 or 7 s. Tests that reach a place by name (kinder) or by file.

| codebase | jobs counted | places: median | 90th | with 50 places or more | with 100 or more | speed-up at 50 lanes, 16 slots, 4.2 s a place, check time by name: median (10th to 90th) | jobs at 1 or more | median, check time by file | median at 4 lanes, 4 slots |
|---|---|---|---|---|---|---|---|---|---|
| black | 19 | 110 | 493 | 95 % | 63 % | 0.09 (0.07 to 0.19) | 0 | 0.09 | 0.04 |
| hono | 19 | 145 | 1097 | 79 % | 74 % | 0.43 (0.24 to 0.91) | 1 | 0.38 | 0.21 |
| core | 19 | 153 | 491 | 84 % | 79 % | 0.24 (0.10 to 0.33) | 0 | 0.10 | 0.11 |
| all three | 57 | 145 | 626 | 86 % | 72 % | 0.24 (0.09 to 0.50) | 1 | 0.11 | 0.10 |

Hours of plain session by rate (a = 150 s, then b seconds a place; computed from each job's places):

| b, seconds a place | jobs of 60 minutes or more | Black | Hono | Vue core | longest job (minutes) |
|---|---|---|---|---|---|
| 1.5 | 0 of 57 | 0 | 0 | 0 | 37 |
| 4.2 | 2 of 57 | 0 | 2 | 0 | 98 |
| 7 | 9 of 57 | 2 | 6 | 1 | 162 |
| 10 | 15 of 57 | 6 | 6 | 3 | 231 |

The jobs that reach an hour at b = 4.2 or 7 s (computed; speed-up at 50 lanes, 16 slots, check time by name, then by file; the pipeline's time in minutes at 50 lanes, 16 slots):

| job | kind | source lines | places | depth | session at 4.2 s (min) | session at 7 s (min) | pipeline (min) | speed-up at 4.2 s, by name | by file | speed-up at 7 s, by name |
|---|---|---|---|---|---|---|---|---|---|---|
| hono-w5 | window | 3138 | 1371 | 3 | 98 | 162 | 126 | 0.78 | 0.55 | 1.29 |
| hono-pr01 | pr | 3293 | 1097 | 1 | 79 | 130 | 75 | 1.06 | 1.01 | 1.75 |
| hono-w2 | window | 3273 | 766 | 3 | 56 | 92 | 116 | 0.48 | 0.28 | 0.79 |
| hono-w1 | window | 3054 | 675 | 2 | 50 | 81 | 109 | 0.46 | 0.78 | 0.75 |
| hono-w3 | window | 3066 | 668 | 3 | 49 | 80 | 99 | 0.50 | 0.28 | 0.82 |
| hono-pr02 | pr | 1989 | 626 | 1 | 46 | 76 | 51 | 0.91 | 0.87 | 1.49 |
| black-w3 | window | 3040 | 536 | 3 | 40 | 65 | 363 | 0.11 | 0.10 | 0.18 |
| core-w2 | window | 3004 | 510 | 3 | 38 | 62 | 135 | 0.28 | 0.27 | 0.46 |
| black-pr01 | pr | 12728 | 493 | 2 | 37 | 60 | 288 | 0.13 | 0.10 | 0.21 |

## Beside the 900 counted changes (computed)

| | the 900 (median, 90th) | the 57 large jobs |
|---|---|---|
| places | 6, 22 | 145, 626 |
| with 50 places or more | 3.7 % | 86 % |
| with 100 places or more | 2.1 % | 72 % |
| speed-up, 50 lanes, 16 slots, 4.2 s a place, by name: median | 0.22 | 0.24 |
| at 1 or more | 0 % | 1 job of 57 (hono-pr01, 1.06) |

The large jobs are 25 times larger in places, yet the median speed-up is the same: size alone does not lift the kit over 1 on these codebases. What binds is shown in the stress (`STRESS.md`): the check seconds a place are large in Black (about 285 s by name) and Vue core (about 38 s), small in Hono (about 6 s).

## How many jobs reach an hour

By the formula's own session rates (computed from each job's places, 150 s start): at 1.5 s a place none; at 4.2 s two (both Hono); at 7 s nine (2 Black, 6 Hono, 1 Vue core); at 10 s fifteen. The longest is 98 minutes at 4.2 s and 162 at 7 s (hono-w5). So jobs of an hour exist in these three codebases only as the largest pull request or a stretch of early development, and only if the session's rate is 4.2 s a place or more; b for these jobs has not been measured (it is the work of stage C2). Of the nine at 7 s, the kit's computed speed-up at 50 lanes, 16 slots is 1.75 (hono-pr01), 1.49 (hono-pr02), 1.29 (hono-w5) and under 1 on the other six (0.18 to 0.82). That is two of nine at 1.5 or more.

## What could not be counted

- Three of 60 jobs: black-w1, hono-w4 and core-w1 ended with an error inside the counting program (exit 1; the log's last lines are a stack trace at count.mjs lines 37 to 38; the cause was not examined). black-w1 and core-w1 are the initial imports (4,797 and 4,110 lines in one commit); hono-w4 is a window.
- Hono's merges of long-lived branches (26) and 3 in Vue core were left out by the selection rule (see above), so the largest changes in Hono (up to 17,080 lines) are not in the count.
- Check time: 19 jobs took the codebase's median seconds for the file route and 24 for the name route, because no test run of 10 December covers their files (a flag in apply.json). For Black and Vue core early windows that is most jobs.
- The count's places are all places including tests and config; the kind of job (like places, linked, needs thought) was not classified here, so the kind-specific limits of the stress are not applied: every job got the design's middle setting.
- The size of a plain session's b on these jobs is unknown; the hour counts are by assumed rates.

DONE
