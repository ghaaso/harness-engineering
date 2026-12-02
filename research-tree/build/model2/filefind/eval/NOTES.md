# mb-EVAL: the locked evaluation package (notes, written as the work went)

Row: `research-tree/build/model-plan/mb-EVAL.json` (plan rows C48, C49, C50, C63, C59; spec blocks M5, M7, M8, M9, M10,
M12, M15). Copy: `C:/model-build/units/mb-EVAL`, branch `mb/u/mb-EVAL`, cut from `mb/land` at 31373e7f.

## Read before code (2 Dec 2026)

- `research-tree/build/worker-skills/OVERRIDES.md`; the four skills of build-invariant (verification-before-completion,
  writing-good-tests, diagnosing-bugs, property-based-testing with `references/generating.md`), as reference text.
- `research-tree/build/briefs/MODEL-BUILD-UNIT.md`; the row; `research-tree/build/model-build/LANDING-NOTES.md`.
- The owner's words: `research-tree/build/MODEL-BUILD-STATE.md` (section "The owner's words for the build" and his
  later answers), `research-tree/build/DATA-CONTRACT-STATE.md`.
- The specification `docs/program/hypotheses/one-model/BUILD-SPEC-HYPOTHESIS-2026-12-02.md`: "Names used here", the
  answer in short, the shortfalls, M1 (for the segments' columns), M5, M7, M8, M9, M10, M12, M15, consistency, changes
  to the unit list, "What stays to be measured".
- `research-tree/build/model-build/facts/INVENTORY.md` part A (C48, C49, C50, C58, C59, C63 and the rows they cite).
- The card design CP lines 340-437 (M7 the measures, M8 the more-hours rule); the data contract v0.3 in full.
- Learning: `docs/program/learning/MECHANISMS-INTERVALS.md` and `MECHANISMS-DATA.md`, each to its last section.
- The landed code this builds on: `filefind/contract/schema.py` (mb-FIX), `pod/hashes.py` (mb-POD).

## What is built
(filled in below as each part lands)

### Built so far (checkpoint, 2 Dec 2026; this builder's window reached its line here)

Package `filefind/eval/` (every file locked by `PACKAGE.sha256`; `python research-tree/build/model2/filefind/eval/lock.py
write` after any edit, run in the image; importing the package checks the lock):
- `design.py`: repos from the contract's rows; group shares; repository weight 1/(p_incl x share x p_depth for host
  tiers); question weight 1/(n_in_unit x p_draw); `Design.for_group` refuses `test`; `build_table` (cluster x
  (kind, tier) totals, series paired by construction).
- `interval.py`: strata joining in the draw's order (the order is a required input), delete-one-cluster jackknife with
  n/(n-1) rescaling, t with clusters - strata df, the one number (mean over kinds of mean over cells), per-cell
  readings, `paired_gain`, `leave_one_out` (G, sizes, pull, effective clusters, sign-flipping clusters). Every
  interval carries the note that the between-stratum term is missing.
- `measure.py`: share of right files in the top R; segment form; expected measure under ties; `tie_key`; reader-first
  orders; top-k files; token prefix.
- `sample.py`: the checkpoint sample (up to 500 per repository, equal per tier by water-filling, seeded, stored).
- `rule.py`: the corrected more-hours rule (joint level 1 - 0.05/6, floor required, flat twice in a row, passes done,
  growth from width only, raised bar from the next block, statement with the flat-curve rate and the bias warning).
- `simulate.py`: finite populations, stratified and two-phase draws, `coverage` (single or paired, with a transform for
  deliberately wrong readings), `whole_rule` (six jobs, looks at 7:30 and every two hours, CP's rule beside it, true
  gain in the measure's units).
- `chance.py` (shuffle within repository, uniform and popularity levels, verdict against each), `segments.py` (M7's
  segments from raw M1 values and labels, stored as JSON with sha256), `readings.py` (M5 equal examples and equal
  seconds; M10 as trained and as used, hybrid and model B), `table730.py` (the 16 rows of M12), `testonce.py` (ledger
  created exclusively, package hash and weights hash recorded), `lock.py`, `__init__.py`.

Tests written and run (image d2-embed-gpu:4, network off, through the lane):
- `test_hand_computed_cases.py` 13 passed; `test_whole_rule_simulation.py` all passed;
  `test_interval_coverage_sim.py` 3 of 4 passed, one failed on my own test setting (10 questions per repository gave
  0.895 for the wrong reading); changed to 30 per repository and 100 runs, NOT re-run yet.
  Printed in that run: `1 failed, 29 passed in 59.34s`.
- NOT written yet: `test_leave_one_out_report.py`, `test_chance_level_shuffle_scorer.py`, `test_segments.py`,
  `test_two_readings.py`, `test_table_730.py`, `test_test_scored_once.py`, `test_package_hash.py`. The hand cases for
  the leave-one-out test are worked in my notes below.
- NOT done: the red-then-green runs on a broken copy per invariant; the commit; the ready marker.

Hand case for the leave-one-out test (equal weights, one question per cluster, S1 = {a, b}, S2 = {c, d}): then
a 0.5, b 0.5, c 0, d 0.5; now a 0.4, b 0.4, c 1.0, d 0.4. Gain 0.55 - 0.375 = 0.175. Drop a (b x 2): 0.175; drop b:
0.175; drop c (d x 2): then 0.5, now 0.4, gain -0.1 (flips); drop d (c x 2): then 0.25, now 0.7, gain 0.45. Deciding: c.
Pulls 1/4 each; effective clusters 4.

Figures the simulations printed (fixed seeds; stated cases, not our data):
- Stratified draw, 70 valid clusters in 6 strata: covered 0.946, lower end at or below the truth 0.965 (nominal 0.975).
- Paired gain: covered 0.937; half width 0.0167 against 0.0686 read unpaired.
- Questions read as clusters (30 per repository): covered 0.757.
- Two-phase draw: 32 valid clusters 0.917-0.927; 80 clusters 0.931-0.940; 160 clusters 0.946. The one-phase draw with
  the same small counts 0.919 (80: 0.936): the shortfall comes mainly from few clusters per stratum, not the two-phase
  term. The lower end alone covers 0.946-0.970 against 0.975 throughout.
- Whole rule, six jobs, 60 clusters: flat curves, cluster noise only, floor 0: 0.033 at 7:30 against 0.143 for CP's rule
  as written; flat with run noise common to all repositories (sd 0.01, floor 1.96 x sqrt 2 x sd): 0.133 against 0.653;
  rising by the floor: proposals 0.963, jobs stopped while rising 0.012, the bar raised in 0.957 of runs.

## Handed back (each with its facts; none decided here)

1. **The lower end under-covers in simulation.** Two-sided coverage meets 95 % at about 70 or more clusters. The lower
   end, which the rule reads, covers 0.946 to 0.970 against a nominal 0.975, and at 32 clusters in 6 strata two-sided
   coverage is 0.92. Spec M9's refutation clause triggers the rescaled bootstrap within strata "drawn by the real
   two-phase design with the group's real counts"; those counts do not exist yet. `simulate.coverage` is ready to run
   with them.
2. **The joint level's reading.** "each job's lower end is taken at 1 - 0.05/6": built as a two-sided interval at level
   1 - 0.05/6, both ends from it. The one-sided reading (lower end at the 0.05/6 quantile) is less conservative.
3. **"Chance" is two levels.** M15 point 5 names a uniform order and the order by training answers, then "that level".
   Both verdicts are given. For a held-out repository no training answer exists, so the popularity order equals the
   uniform one unless some other answers are counted. Which answers count is an input.
4. **Tiers that need host records** for p_depth: read from DC 150-161 and 306-307 as I1, I2, E1, E2, E3. Also open:
   whether a `rerun` repository's p_depth is that of the rerun sub-sample or of the host sub-sample it sits in.
5. **Equal number per tier in the 500.** Read as water-filling: every tier gives min(its questions, k), with k the
   largest that keeps the total at or under 500. The remainder is not redistributed.
6. **The stratum order for joining.** "the draw's order" is not in any table; `meta.json` has no named key for it.
   The order is a required input, so nothing runs without it.
7. **The between-stratum term.** It is not built. Every interval says so. Its form (KIM 11.5-11.7) needs the draw's
   first-phase figures, which `meta.json` does not name yet.
8. **Segments with no definition from the columns:** "a text match" (BM25 above zero, a name hit, or a named weight?)
   and "the extreme size strata". The first is a required fact per file; the second is read as one segment per
   stratum.
9. **Pointer in the 7:30 table.** Whether a pointer counts as sent for the miss share is not stated. Both columns are
   reported.
10. **Private repositories at the test scoring** have no p_incl. They are read per repository with question weights
    only, never pooled.
11. **Growth factor and the number of looks** of the whole-rule simulation are not written in CP 373-374 or M8. They
    are required inputs.
12. **The tie key** (`measure.tie_key`, sha256 of question id and path) should be the one the floor and the models use
    (M1). Coordination with mb-FLOOR and mb-GCOL.
13. **The shuffle test on the PC fixture** (one repository) can give no interval. The jackknife needs at least two
    clusters in a stratum.

## Second builder (2 Dec 2026; continues in the same copy and branch from 82acf1a4)

- `test_interval_coverage_sim.py` run again with the changed setting (30 per repository, 100 runs): `4 passed in 75.37s`
  (wrong reading 0.750, right 0.940). Left: the seven test files, the broken-copy runs, the ready marker.
- `test_leave_one_out_report.py` written: 7 passed (with the hand cases and the rule tests: `33 passed in 10.18s`). The
  package changed for it (lock rewritten, package e40344f0...): `Interval.cluster_names`, `interval.deciding_clusters`,
  and the rule's statement and `LookResult.deciding` name, at every look, the clusters whose removal changes a job's
  gain sign (M9 "Refuted if": "the proposal names that cluster"). The rule test's hand-built intervals now carry 60
  leave-one-out values and names. Left: six test files, the broken-copy runs, the ready marker.
- `test_chance_level_shuffle_scorer.py` written: 8 passed (with the leave-one-out and hand cases: `28 passed in 3.36s`).
  Package changed (lock 864d9cec...): `Reading.question_ids`; `chance.shuffle_verdict` now refuses a shuffled model
  read on other questions with the same counts (it compared counts only). Left: five test files, broken copies, marker.
- `test_segments.py` written: `7 passed in 1.82s` (package unchanged). Met on the way: a segment read per (kind, tier)
  cell gives no interval when each cell rests on one cluster (by design, DC 139). Left: four test files, broken copies.
- `test_two_readings.py` written: `6 passed in 1.51s` (package unchanged). Left: three test files, broken copies, marker.
- `test_table_730.py` written: `5 passed in 1.62s` (package unchanged; one fault of my own test helper fixed first).
  Left: `test_test_scored_once.py`, `test_package_hash.py`, the broken-copy runs, the marker.
- `test_test_scored_once.py` written: `5 passed in 2.15s` (package unchanged; 8 callers at once: 1 scored, 7 refused).
  Left: `test_package_hash.py`, the broken-copy runs, the marker.
- `test_package_hash.py` written: `7 passed in 3.37s` (package unchanged). All ten files exist. Left: the broken-copy
  runs, the full run of the ten row commands, the notes' last part, the marker.
