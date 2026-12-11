# C2 predictions, to be sealed (11 December 2026)

Written before any run, to be committed on the owner's line before run 1. The teammate need not read it. Each
prediction: the number, its band, what refutes it, its source. Sources: the formula hypothesis D175 to D183
(`docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`), `research-tree/build/FORMULA-PAPER-PLAN.md`
section 5, `work/SELECTION.md`. All values below are predictions or computations, not measurements.

## The measures, fixed now

- T = from the request to the session's last answer at the finish, less the waits (run sheet, transcript).
- a = 150 s (the formula's start, assumed; the measured time to the first edit is reported beside it).
- n_s = the job's places outside test files (`JOB.md`; a union's is counted by the count's programs before b is
  computed; the figures used are in `work/SELECTION.md`).
- b = (T - a) / n_s.
- Thirds: the run's own places, counted by the count's programs on its last snapshot against "tests given"; a
  place's time is the first snapshot from which its text stays as at the end. With the times sorted t_1 to t_m and
  k = floor(m/3): b_first = (t_k - t_1)/(k - 1) and b_last = (t_m - t_(m-k+1))/(k - 1).

## Predictions

**P1. b inside 1.5 to 10 s a place on every finished run** (D179's range). By kind (assumed: the record defines kinds
only by example):

| kind | b predicted | band | jobs |
|---|---|---|---|
| many like places | 1.5 s | 0.83 to 2.7 (a factor 1.8 either side, D179's own measure of spread) | black-pr01, hono-pr02 |
| linked places | 4.2 s | 2.3 to 7.6 | black-w2-4, core-pr09, hono-w5 |
| places that need thought | 4.4 to 10 s | 4.4 to 10 | hono-w1-3, core-w2-4, black-pr11 |

Refuted for a kind if a finished run of it falls outside its band. The like-places band (0.83 to 2.7) reaches below the range's 1.5 s;
a like-places run between 0.83 and 1.5 s is inside its kind band and outside the range, and is reported as both.

Each run's minutes, from the bands (T = 150 + b n_s) and its tokens at 18 to 48 M an hour of session (her plain runs of
10 December; expected, not a test):

| job | n_s | minutes in the band | tokens in millions (0.3 to 0.8 a minute) |
|---|---|---|---|
| hono-w1-3 | 646 | 50 to 110 | 15 to 88 |
| core-w2-4 | 637 | 49 to 109 | 15 to 87 |
| black-w2-4 | 573 | 24 to 75 | 7 to 60 |
| core-pr09 | 491 | 21 to 65 | 6 to 52 |
| black-pr11 | 485 | 38 to 83 | 11 to 66 |
| hono-w5 | 474 | 21 to 63 | 6 to 50 |
| black-pr01 | 454 | 9 to 23 | 3 to 18 |
| hono-pr02 | 419 | 8 to 21 | 2 to 17 |

The point values at b = 7 s (78, 77, 69, 60, 59, 58, 55, 51 minutes) in `JOBS.md` are the selection's, not
predictions of the run: the kind bands above are the predictions. If the kind bands hold, the five shorter jobs run
well under an hour, which is itself a result about the selection.

**P2. Two runs of one job: b within a factor 1.8** (D179). Pairs: hono-w1-3 (runs 1, 3), core-w2-4 (2, 10),
black-w2-4 (4, 11), black-pr01 (8, 12). Refuted by any pair beyond it; it also stops C2.

**P3. b_last within a factor 1.5 of b_first** (the plan's new prediction: b level along a long run). Refuted if
outside on half or more of the finished runs; runs 1 and 2 give the first reading. If refuted, the formula's session
term becomes a curve in n.

**P4. Jobs of one kind: b within a factor 1.8 of one another** (D179's clause). Refuted for a kind if two of its jobs
differ more.

**P5. The gate after C.** The repaired formula (formula-v2, mid position) fixes the speed-up per job now, so that it
cannot be refitted after b is seen. Computed, not measured: speed-up = plain session / the kit's time per job done;
below 1 the kit is slower. Source: `work/SELECTION.md`, "The repaired formula on the eight".

| job | n_s | 50 lanes, 16 slots, by name: 4.2 / 7 / 10 s | by file | 16 lanes, 4 slots, by name | by file |
|---|---|---|---|---|---|
| hono-w1-3 | 646 | 0.50 / 0.82 / 1.16 | 0.73 / 1.19 / 1.68 | 0.18 / 0.30 / 0.42 | 0.32 / 0.53 / 0.75 |
| core-w2-4 | 637 | 0.19 / 0.30 / 0.43 | 0.08 / 0.13 / 0.18 | 0.06 / 0.10 / 0.14 | 0.02 / 0.04 / 0.05 |
| black-w2-4 | 573 | 0.11 / 0.17 / 0.25 | 0.09 / 0.15 / 0.21 | 0.04 / 0.06 / 0.08 | 0.03 / 0.05 / 0.07 |
| core-pr09 | 491 | 0.27 / 0.43 / 0.61 | 0.07 / 0.12 / 0.16 | 0.10 / 0.17 / 0.24 | 0.02 / 0.03 / 0.05 |
| black-pr11 | 485 | 0.18 / 0.29 / 0.42 | 0.11 / 0.17 / 0.24 | 0.06 / 0.10 / 0.14 | 0.03 / 0.05 / 0.07 |
| hono-w5 | 474 | 0.63 / 1.03 / 1.45 | 0.47 / 0.75 / 1.06 | 0.31 / 0.50 / 0.71 | 0.19 / 0.31 / 0.44 |
| black-pr01 | 454 | 0.13 / 0.21 / 0.30 | 0.11 / 0.17 / 0.24 | 0.04 / 0.07 / 0.10 | 0.03 / 0.05 / 0.07 |
| hono-pr02 | 419 | 0.84 / 1.36 / 1.91 | 0.80 / 1.29 / 1.81 | 0.54 / 0.87 / 1.23 | 0.45 / 0.72 / 1.01 |

Check seconds a place use the codebase's median where no test run covers the files (black-w2-4, hono-pr02: marked in
SELECTION). The gate's median speed-up at the measured b is expected under 1.5 if b is 4.2 s or less, and about 1.5
at 7 s (plan section 5 (iv)); a median above 1.5 at 4.2 s would show the count's design settings too hard. Refuted if
the median at the measured b falls on the other side of 1.5 from this. The table is the one thing the formula is held
to: it is not refitted after b is seen.

## Limits: what the eight cannot show

- Kinds and codebases with fewer than two jobs: none ends with fewer than two (3 of places that need thought, 3
  linked, 2 many like places; 3 Hono, 3 Black, 2 Vue core), but two or three jobs a kind is a small sample and the
  three long jobs are unions of 40 to 220 commits, "a stretch of development" rather than one task.
- Only three of the eight reach 60 minutes at 7 s a place (hono-w1-3, black-w2-4, core-w2-4). The other five lie
  between 51 and 59.8 minutes at 7 s (core-pr09 59.8, black-pr11 59, hono-w5 58, black-pr01 55, hono-pr02 51); all
  eight are over an hour at 10 s. If b is under 7 s, fewer than three reach an hour, and the "hour-long" claim is
  carried by the unions alone.
- Tests are given, so b is per place written apart from tests (a place in a test file is not in n_s). core-pr09
  changes no test file, so the repository's existing tests alone judge it; "finished" is weaker there.
- The model may have seen these public codebases in training.
- One machine, one account, one model id; times are of her machine.
- The kind rule is an assumption (a script on the diff, D179 gives kinds only by example).
- Her to settle, so not predicted: the Node version for core-w2-4 (its end commit names none) and the Python version
  for Black's 2018 to 2019 code.
- Computed values of P5 are not measurements; check seconds a place for two jobs are a codebase median.

DONE
