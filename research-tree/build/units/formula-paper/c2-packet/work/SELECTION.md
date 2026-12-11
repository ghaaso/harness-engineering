# C2 job selection (stage C2, 11 December 2026)

Written first, before computing anything. The brief's own settled section, copied word for word:

## Settled (copy this section first into P/work/SELECTION.md, before computing anything)

1. Tests are given. A job's working copy is its base commit's tree with the end commit's test files and test fixtures
   laid over it (test files absent at the end removed); the session writes everything else. Tests and fixtures are what
   the count's own classifier calls so. The session's places n_s = the job's places outside test files (the record's
   nodes without the test flag; config places stay in).
2. Candidates: the 57 counted jobs, and the union of two or three consecutive counted early-history windows of one
   codebase (base of the first, end of the last; no uncounted window inside). A union's n_s is the sum of its windows'
   n_s, flagged as an upper bound.
3. Predicted minutes of a plain session = (150 + b n_s)/60. Eligible: 60 minutes or more at b = 7 s (the plan's rule;
   n_s of 493 or more). Give every candidate's minutes at 4.2, 7 and 10 s.
4. Kind (an assumption: the record defines kinds only by example, D179), by a script on the diff base..end over the
   non-test files the count counts: A = added lines whose trimmed text has 8 characters or more; C = those of A whose
   trimmed text occurs in the base tree's files of the job's languages or among the diff's removed lines (moved or
   copied); N = A - C in files absent at base; E = A - C in files present at base. "Many like places" if C >= A/2; else
   "places that need thought" if N >= E; else "linked places". Record A, C, N, E.
5. The eight, from the eligible, no two sharing a commit, "longest" meaning minutes at 7 s: first the longest of each
   codebase; then, for each kind with fewer than two, its longest; then the longest left; at most three of a kind and
   four of a codebase while other eligible ones remain. Fewer than eight eligible: fill with the longest remaining
   candidates, flagged with their minutes. Say which kinds and codebases end with fewer than two, and why. A chosen union
   whose exact count (item 7) puts it under 60 minutes at 7 s is replaced once by the next by this rule.
6. The twelve runs: run 1 the longest chosen job, run 2 the second longest (together they show whether b keeps over an
   hour, last third against first third); run 3 the second run of run 1's job (the plan's stop at a factor 1.8 between
   two runs of one job is then tested third); runs 4 to 9 the other six, longest first; runs 10 to 12 second runs of run
   2's job and of the longest job of each kind, then of each codebase, not yet run twice.
7. The repaired formula on the eight: speed-up at b = 4.2, 7 and 10 s, at 50 lanes 16 slots and at 16 lanes 4 slots,
   with n_s as the places, by a copy of `large/apply.mjs` in `K/scripts/v2/formula/c2/` whose only changes are the
   import of formula-v2.mjs, test nodes dropped before measure, and the folders. A chosen union is counted first by a
   copy of count.mjs changed only in its folders (background, with its log); if not done in 40 minutes, its figures come
   from the sum, flagged. If formula-v2 needs inputs apply.mjs does not give, stop this step, give v1's figures flagged,
   and write what is missing.

## Candidates (the 57 counted jobs and 13 unions of two or three consecutive counted early windows)

n = places of the count (all); n_s = places outside test files (config places stay in); for a union n_s is the sum of its windows (upper bound; the three chosen unions were counted whole, see below). Kind: by the script `kind.mjs`, A/C/N/E as defined in item 4. Minutes of a plain session at b = 4.2 / 7 / 10 s. Sorted by minutes at 7 s; "yes" marks 60 minutes or more at 7 s.

| id | codebase | kind | A / C / N / E | n | n_s | min 4.2 | min 7 | min 10 | 60+ | chosen |
|---|---|---|---|---|---|---|---|---|---|---|
| hono-w1-3 | hono | places that need thought | 2152 / 226 / 1565 / 361 | 2109 | 1309 (sum) | 94 | 155 | 221 | yes | chosen |
| hono-w1-2 | hono | places that need thought | 1571 / 102 / 1081 / 388 | 1441 | 1013 (sum) | 73 | 121 | 171 | yes |  |
| core-w2-4 | core | places that need thought | 3086 / 565 / 1719 / 802 | 1174 | 936 (sum) | 68 | 112 | 159 | yes | chosen |
| black-w2-4 | black | linked places | 3051 / 320 / 414 / 2317 | 1413 | 837 (sum) | 61 | 100 | 142 | yes | chosen |
| hono-w2-3 | hono | places that need thought | 1669 / 234 / 1010 / 425 | 1434 | 814 (sum) | 59 | 97 | 138 | yes |  |
| core-w3-5 | core | places that need thought | 3557 / 1134 / 1914 / 509 | 861 | 754 (sum) | 55 | 90 | 128 | yes |  |
| core-w3-4 | core | places that need thought | 2402 / 577 / 1243 / 582 | 664 | 596 (sum) | 44 | 72 | 102 | yes |  |
| black-w3-5 | black | linked places | 2298 / 326 / 190 / 1782 | 1071 | 593 (sum) | 44 | 72 | 101 | yes |  |
| core-w2-3 | core | linked places | 2230 / 339 / 624 / 1267 | 755 | 561 (sum) | 42 | 68 | 96 | yes |  |
| black-w2-3 | black | linked places | 2334 / 281 / 226 / 1827 | 980 | 548 (sum) | 41 | 66 | 94 | yes |  |
| core-w4-5 | core | places that need thought | 2385 / 756 / 907 / 722 | 616 | 533 (sum) | 40 | 65 | 91 | yes |  |
| black-w3-4 | black | linked places | 2122 / 306 / 187 / 1629 | 969 | 525 (sum) | 39 | 64 | 90 | yes |  |
| hono-w2 | hono | places that need thought | 1057 / 150 / 608 / 299 | 766 | 518 | 39 | 63 | 89 | yes |  |
| hono-w1 | hono | places that need thought | 1257 / 112 / 861 / 284 | 675 | 495 | 37 | 60 | 85 | yes |  |
| core-pr09 | core | linked places | 711 / 160 / 0 / 551 | 491 | 491 | 37 | 60 | 84 |  | chosen |
| black-pr11 | black | places that need thought | 607 / 18 / 520 / 69 | 485 | 485 | 36 | 59 | 83 |  | chosen |
| hono-w5 | hono | linked places | 1172 / 282 / 284 / 606 | 1371 | 474 | 36 | 58 | 82 |  | chosen |
| black-pr05 | black | linked places | 661 / 182 / 0 / 479 | 456 | 455 | 34 | 56 | 78 |  |  |
| black-pr01 | black | many like places | 4682 / 4470 / 190 / 22 | 493 | 454 | 34 | 55 | 78 |  | chosen |
| hono-pr02 | hono | many like places | 1534 / 1195 / 273 / 66 | 626 | 419 | 32 | 51 | 72 |  | chosen |
| hono-pr01 | hono | many like places | 2134 / 1980 / 151 / 3 | 1097 | 403 | 31 | 50 | 70 |  |  |
| core-w4 | core | places that need thought | 1493 / 487 / 582 / 424 | 419 | 375 | 29 | 46 | 65 |  |  |
| black-w4-5 | black | linked places | 1436 / 231 / 170 / 1035 | 535 | 357 (sum) | 27 | 44 | 62 |  |  |
| core-w2 | core | linked places | 1292 / 256 / 341 / 695 | 510 | 340 | 26 | 42 | 59 |  |  |
| black-w2 | black | linked places | 1458 / 170 / 216 / 1072 | 444 | 312 | 24 | 39 | 55 |  |  |
| hono-w3 | hono | linked places | 1004 / 158 / 122 / 724 | 668 | 296 | 23 | 37 | 52 |  |  |
| black-w4 | black | linked places | 1242 / 206 / 167 / 869 | 433 | 289 | 23 | 36 | 51 |  |  |
| core-pr02 | core | linked places | 270 / 18 / 6 / 246 | 267 | 267 | 21 | 34 | 47 |  |  |
| black-w3 | black | linked places | 1185 / 207 / 8 / 970 | 536 | 236 | 19 | 30 | 42 |  |  |
| hono-pr03 | hono | linked places | 675 / 124 / 46 / 505 | 336 | 232 | 19 | 30 | 41 |  |  |
| hono-pr12 | hono | many like places | 0 / 0 / 0 / 0 | 233 | 227 | 18 | 29 | 40 |  |  |
| core-w3 | core | linked places | 1214 / 151 / 263 / 800 | 245 | 221 | 18 | 28 | 39 |  |  |
| black-pr10 | black | linked places | 298 / 0 / 0 / 298 | 217 | 217 | 18 | 28 | 39 |  |  |
| black-pr15 | black | linked places | 1 / 0 / 0 / 1 | 196 | 165 | 14 | 22 | 30 |  |  |
| core-w5 | core | linked places | 946 / 210 / 107 / 629 | 197 | 158 | 14 | 21 | 29 |  |  |
| core-pr01 | core | linked places | 3854 / 1163 / 0 / 2691 | 174 | 144 | 13 | 19 | 27 |  |  |
| black-pr06 | black | linked places | 151 / 12 / 0 / 139 | 147 | 143 | 13 | 19 | 26 |  |  |
| hono-pr09 | hono | places that need thought | 280 / 88 / 144 / 48 | 223 | 139 | 12 | 19 | 26 |  |  |
| core-pr03 | core | places that need thought | 3109 / 60 / 3046 / 3 | 217 | 123 | 11 | 17 | 23 |  |  |
| core-pr04 | core | places that need thought | 2237 / 0 / 2231 / 6 | 112 | 112 | 10 | 16 | 21 |  |  |
| core-pr06 | core | linked places | 789 / 266 / 83 / 440 | 165 | 110 | 10 | 15 | 21 |  |  |
| hono-pr07 | hono | linked places | 358 / 116 / 10 / 232 | 133 | 108 | 10 | 15 | 21 |  |  |
| core-pr08 | core | places that need thought | 1008 / 56 / 951 / 1 | 106 | 106 | 10 | 15 | 20 |  |  |
| core-pr07 | core | linked places | 154 / 54 / 0 / 100 | 104 | 93 | 9 | 13 | 18 |  |  |
| black-pr04 | black | linked places | 1459 / 39 / 0 / 1420 | 102 | 92 | 9 | 13 | 18 |  |  |
| hono-pr10 | hono | linked places | 325 / 87 / 0 / 238 | 145 | 92 | 9 | 13 | 18 |  |  |
| core-pr12 | core | linked places | 16 / 0 / 0 / 16 | 127 | 79 | 8 | 12 | 16 |  |  |
| black-pr14 | black | linked places | 351 / 104 / 0 / 247 | 77 | 77 | 8 | 11 | 15 |  |  |
| core-pr15 | core | linked places | 307 / 132 / 18 / 157 | 108 | 77 | 8 | 11 | 15 |  |  |
| hono-pr04 | hono | linked places | 227 / 51 / 0 / 176 | 103 | 74 | 8 | 11 | 15 |  |  |
| core-pr05 | core | linked places | 941 / 219 / 92 / 630 | 153 | 74 | 8 | 11 | 15 |  |  |
| black-pr02 | black | places that need thought | 1886 / 42 / 1827 / 17 | 70 | 70 | 7 | 11 | 14 |  |  |
| black-pr03 | black | linked places | 7 / 0 / 0 / 7 | 69 | 69 | 7 | 11 | 14 |  |  |
| black-pr07 | black | linked places | 18 / 3 / 0 / 15 | 68 | 68 | 7 | 10 | 14 |  |  |
| black-w5 | black | linked places | 244 / 36 / 0 / 208 | 102 | 68 | 7 | 10 | 14 |  |  |
| hono-pr06 | hono | places that need thought | 553 / 54 / 428 / 71 | 119 | 67 | 7 | 10 | 14 |  |  |
| black-pr13 | black | linked places | 444 / 47 / 0 / 397 | 66 | 65 | 7 | 10 | 13 |  |  |
| hono-pr11 | hono | linked places | 393 / 57 / 34 / 302 | 111 | 63 | 7 | 10 | 13 |  |  |
| black-pr09 | black | places that need thought | 484 / 60 / 279 / 145 | 110 | 61 | 7 | 10 | 13 |  |  |
| core-pr10 | core | linked places | 652 / 13 / 0 / 639 | 53 | 53 | 6 | 9 | 11 |  |  |
| hono-pr08 | hono | many like places | 320 / 209 / 0 / 111 | 53 | 49 | 6 | 8 | 11 |  |  |
| black-pr12 | black | places that need thought | 486 / 77 / 333 / 76 | 67 | 42 | 5 | 7 | 10 |  |  |
| core-pr11 | core | linked places | 429 / 177 / 0 / 252 | 45 | 41 | 5 | 7 | 9 |  |  |
| core-pr13 | core | many like places | 427 / 325 / 8 / 94 | 29 | 29 | 5 | 6 | 7 |  |  |
| hono-pr13 | hono | many like places | 200 / 104 / 40 / 56 | 34 | 25 | 4 | 5 | 7 |  |  |
| core-pr14 | core | many like places | 362 / 233 / 0 / 129 | 22 | 22 | 4 | 5 | 6 |  |  |
| hono-pr05 | hono | many like places | 438 / 410 / 0 / 28 | 16 | 16 | 4 | 4 | 5 |  |  |
| black-pr08 | black | linked places | 304 / 23 / 0 / 281 | 22 | 5 | 3 | 3 | 3 |  |  |
| hono-pr15 | hono | many like places | 244 / 244 / 0 / 0 | 16 | 4 | 3 | 3 | 3 |  |  |
| hono-pr14 | hono | many like places | 330 / 312 / 0 / 18 | 11 | 1 | 3 | 3 | 3 |  |  |

Counting the unions as one change instead of summing: the three unions chosen were counted whole by `c2/count.mjs` (a copy of count.mjs with only its folders changed): hono-w1-3 1347 places, n_s 646 (sum 1309); black-w2-4 795 places, n_s 573 (sum 837); core-w2-4 865 places, n_s 637 (sum 936). All three stay at 60 minutes or more at 7 s (78, 69 and 77), so no union was replaced. The other ten unions keep their sum as an upper bound and were not counted whole; they overlap the chosen ones in commits, so none could be chosen beside them.

## The eight, and why each

- hono-w1-3: longest eligible of hono
- black-w2-4: longest eligible of black
- core-w2-4: longest eligible of core
- black-pr01: longest of kind "many like places" (fewer than two) (no eligible one left that shares no commit; the longest remaining) [FLAG: only 55 minutes at 7 s, under the hour]
- hono-pr02: longest of kind "many like places" (fewer than two) (no eligible one left that shares no commit; the longest remaining) [FLAG: only 51 minutes at 7 s, under the hour]
- core-pr09: longest of kind "linked places" (fewer than two) (no eligible one left that shares no commit; the longest remaining) [FLAG: only 60 minutes at 7 s, under the hour]
- black-pr11: longest left [FLAG: only 59 minutes at 7 s, under the hour]
- hono-w5: longest left [FLAG: only 58 minutes at 7 s, under the hour]

What the rule gave, plainly: with tests given, the places the session writes (n_s) are far fewer than the places counted before (the Hono pull request 01: 1097 places, 403 outside tests). Only 14 of the 70 candidates reach 60 minutes at b = 7 s, and 11 of those share commits with a longer one in the same codebase (windows overlap their unions), so only three eligible jobs are left without a shared commit: hono-w1-3, black-w2-4, core-w2-4. The other five are the longest remaining candidates, flagged, at 55 to 60 minutes at 7 s (core-pr09: 59.8; black-pr11: 59; hono-w5: 58; black-pr01: 55; hono-pr02: 51). At b = 10 s all eight are over an hour (hono-pr02 at 72 minutes the smallest). Kinds end with 3 of places that need thought (hono-w1-3, core-w2-4, black-pr11), 3 linked (black-w2-4, core-pr09, hono-w5), 2 many like places (black-pr01, hono-pr02); codebases with 3 Hono, 3 Black, 2 Vue core. No kind and no codebase ends with fewer than two. The kind of the three long unions is dominated by their window size: a union of 500 commits is "a stretch of development", not one task (stated as a limit).

Flags: core-pr09 changes no test file, so its given-tests list is empty and only the repository's existing unit tests judge it. The kind is an assumption (the record defines kinds only by example, D179); the rule's A counts config files (json, yml, toml) too.

## The twelve runs

The kind "places that need thought": its longest job (hono-w1-3) is already run twice by run 3, so it takes no run in 10 to 12. Codebases: each is already run twice (Hono by run 3, Vue core by run 10, Black by run 11), so none takes a further run.

| run | job | why |
|---|---|---|
| 1 | hono-w1-3 | longest chosen job |
| 2 | core-w2-4 | second longest (with run 1: b over an hour, last third against first third) |
| 3 | hono-w1-3 | second run of run 1's job (the plan's stop at a factor 1.8 between two runs of one job) |
| 4 | black-w2-4 | one run, longest first |
| 5 | core-pr09 | one run, longest first |
| 6 | black-pr11 | one run, longest first |
| 7 | hono-w5 | one run, longest first |
| 8 | black-pr01 | one run, longest first |
| 9 | hono-pr02 | one run, longest first |
| 10 | core-w2-4 | second run of run 2's job |
| 11 | black-w2-4 | second run of the longest job of its kind (linked places) |
| 12 | black-pr01 | second run of the longest job of its kind (many like places) |

## The repaired formula (formula-v2, mid position) on the eight

Speed-up = plain session time / the kit's time per job done, at b = 4.2, 7 and 10 s a place; session = 150 s + b n_s. n_s as the places; check seconds a place by name (and by file); whole check C and depth d as the count's. A value below 1 means the kit is slower than a plain session. Produced by `c2/apply.mjs` (copy of large/apply-stream.mjs; changes: formula-v2 imported, test nodes dropped before measure, folders). No input was missing and none was refused.

| job | n_s | d | s by name (s) / by file (s) | 50 lanes, 16 slots: 4.2 / 7 / 10 s (by name) | same by file | 16 lanes, 4 slots: 4.2 / 7 / 10 s (by name) | same by file |
|---|---|---|---|---|---|---|---|
| hono-w1-3 | 646 | 1 | 50 / 23 | 0.50 / 0.82 / 1.16 | 0.73 / 1.19 / 1.68 | 0.18 / 0.30 / 0.42 | 0.32 / 0.53 / 0.75 |
| core-w2-4 | 637 | 2 | 167 / 487 | 0.19 / 0.30 / 0.43 | 0.08 / 0.13 / 0.18 | 0.06 / 0.10 / 0.14 | 0.02 / 0.04 / 0.05 |
| black-w2-4 | 573 | 5 | 285* / 338* | 0.11 / 0.17 / 0.25 | 0.09 / 0.15 / 0.21 | 0.04 / 0.06 / 0.08 | 0.03 / 0.05 / 0.07 |
| core-pr09 | 491 | 2 | 90 / 525 | 0.27 / 0.43 / 0.61 | 0.07 / 0.12 / 0.16 | 0.10 / 0.17 / 0.24 | 0.02 / 0.03 / 0.05 |
| black-pr11 | 485 | 1 | 160 / 338 | 0.18 / 0.29 / 0.42 | 0.11 / 0.17 / 0.24 | 0.06 / 0.10 / 0.14 | 0.03 / 0.05 / 0.07 |
| hono-w5 | 474 | 3 | 23 / 46 | 0.63 / 1.03 / 1.45 | 0.47 / 0.75 / 1.06 | 0.31 / 0.50 / 0.71 | 0.19 / 0.31 / 0.44 |
| black-pr01 | 454 | 1 | 250 / 338 | 0.13 / 0.21 / 0.30 | 0.11 / 0.17 / 0.24 | 0.04 / 0.07 / 0.10 | 0.03 / 0.05 / 0.07 |
| hono-pr02 | 419 | 1 | 6* / 13* | 0.84 / 1.36 / 1.91 | 0.80 / 1.29 / 1.81 | 0.54 / 0.87 / 1.23 | 0.45 / 0.72 / 1.01 |

* = the codebase's median (no test run of 10 December covers the files). Computed, not measured: no run was made here. Values of 1 or more occur only on the three Hono jobs, at 7 or 10 s a place (hono-pr02 1.36 at 7 s; hono-w1-3 1.19 by file at 7 s; hono-w5 1.03 at 7 s by name); every Black and Vue core job stays under 1 at all three rates.

## The prepare check

On black-pr11: `C2_REPO_URL=<local clone> C2_SKIP_INSTALL=1 sh prepare.sh <work folder> run1`. Result: the run folder has 2 commits ("base", "tests given"); the given file `tests/data/preview/long_strings__east_asian_width.py` is there and identical to the end commit's; `git cat-file -e <end sha>` in the run folder fails (no end-commit object); `<run>.request-final.md` written (the request plus the heading for known-failing tests, empty until reference.sh has run). All 24 scripts pass `sh -n`. The install, reference and judge scripts were not run (no install, download or test run was allowed).

## What could not be done

- No script was run beyond the syntax check and the prepare check: no install, no test run. The reference runs (known-failing.txt) are the teammate's first step; until then each `known-failing.txt` is absent and prepare.sh then adds none.
- Runtimes: core-w2-4's end commit names no Node version (no file); Black 2018 to 2019 code may not run on current Python versions: a container of the named version is the plain way (hers to settle). The machine-readable flag for the Black jobs needs pytest, which the end commit's own commands do not use (they use unittest or pytest without the result file).
- Install commands that use the base's lock file may fail on old dependencies that were yanked; hers to settle.
- Kinds and n_s of the ten non-chosen unions are not counted whole.
- The request text carries every commit message of the range (up to 40 KB for black-w2-4), as the template says.
- The hono-w5 and hono-w1-3 judge commands run `npm test` (jest); the Deno and Bun tests are not run. hono-pr02 uses tools of 2026 (pnpm 12, Vite+ `vp`).

DONE
