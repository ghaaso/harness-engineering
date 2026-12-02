# Review of mb-EVAL with mb-CALIB (the group's one blind review; refute, Opus)

Brief: `research-tree/build/briefs/MODEL-BUILD-REVIEW.md`, within the owner's word of 2 Dec 2026, 10:15 UTC (silent
faults and faults between the two units only; breaking = changes a result he reads or wastes rented card hours).
Reviewed ref: `mb/land` at 3f57d33c (scratch copy `C:/model-build/reviews/mb-EVAL`, clean before every run). Every run:
`docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python
d2-embed-gpu:4 ...`, `MB_COPY` = the scratch copy, one container at a time. Probe scripts in `_probe/` of the scratch
copy (outside both packages, so the lock is untouched); removed with the copy.

Baseline, as printed: `tests/eval`: `75 passed in 100.40s`; `tests/calib`: `31 passed in 17.60s`.

Counts: statements broken 1, caught 0, not caught 1 (the builders' own broken copies, one per invariant of each row,
are not repeated). Probes with no code changed: 5.

## Breaking

**B1. The seam: the 7:30 table prints a different miss share from the one the shift bounds.** mb-CALIB sets alpha and
lambda on the repository loss of M12 point 4: per unit the mean over its questions, then `sum_u w_u L_u / sum_u w_u`
(`filefind/calib/shift.py:110-138`, `158-162`). mb-EVAL's table reads its `miss` column with `reading()`, the M9 "one
number": per (kind, tier) cell a question-weighted ratio, then the mean over tiers and over kinds
(`filefind/eval/table730.py:113-122`, `interval.py:77-88`). M12's "Refuted if" sets the measured miss share on
validation repositories against 2 x alpha. Probe P2 (`_probe/p2_seam.py`): 6 repositories, each 9 change questions all
sent and 1 error question none sent, the same questions and the same decisions read by both units:
```
mb-CALIB on these 60 questions, lambda 0: alpha (repository units) 0.1000, (question units) 0.1000; report miss 0.1000, by kind {'change': 0.0, 'issue': None, 'error': 0.9999999999999999}
mb-EVAL 7:30 table, same questions and decisions, row C 1900 / repository / 2 actions / lambda 0: miss 0.5000, by kind {'change': 0.0, 'error': 1.0}
M12 'Refuted if' reads: measured miss share 0.5000 > 2 x alpha 0.2000: True
```
The calibration met alpha exactly, and the table reports M12 as refuted. With real data the two figures part whenever
miss shares differ by kind or tier, or repositories differ in size; neither the direction nor the size can be seen
from the table. No test joins the two units (`grep` finds no `table730` in `tests/calib`, no `filefind.calib` in
`tests/eval`). Not handed back: mb-EVAL point 9 and mb-CALIB points 5 and 7 are about the pointer and the plain or
weighted mean, not about this. The fix is one reading for both: the table's miss column computed by the shift's
functional, or alpha by the table's.

**B2. A segment's interval drops the group's clusters that hold none of its questions, and is too narrow.**
`segments.read_segment` (`segments.py:158-176`) reads only the segment's questions; `build_table` keeps only clusters
with an observation (`design.py:190`); the jackknife then takes n_h, the n/(n - 1) factor and the strata joining from
those clusters (`interval.py:124-142`). M9 point 4's n is the stratum's clusters in the group. A cluster with no
question in the segment carries zero totals and still moves the replicates. Probe P3 (`_probe/p3_domain.py`, the
coverage test's own population, draw, weights and jackknife; a segment of whole repositories, as M15's "created after
the bound"), 1,000 runs each, as printed:
```
domain share 0.5:  as built covered 0.891, lower end at or below 0.937, mean half width 0.0701 | zeros kept covered 0.940, half width 0.0800
domain share 0.25: as built covered 0.888, lower end at or below 0.925, mean half width 0.1092 | zeros kept covered 0.920, half width 0.1202
domain share 0.8:  as built covered 0.920, lower end at or below 0.950, mean half width 0.0540 | zeros kept covered 0.933, half width 0.0580
```
Probe P3b (`_probe/p3b_domain_gain.py`), a paired gain that differs between strata (0 in three, about 0.13 in three):
```
paired gain on a segment of whole repositories, share 0.5: true gain 0.0672; runs 1000
  as built: covered 0.865, mean half width 0.0249
  zeros kept: covered 0.923, mean half width 0.0310
```
The same shows in the landed segment test's fixture (probe P4): `kind:change` is read on 2 clusters, its two strata
joined into one (df 1), while the group holds 2 clusters in each stratum. The coverage test reads only the whole
sample, so it passes. Every M7 prediction and M15's split are read on segments: an arm "loses on its segment" beyond
an interval that holds the truth about 87 to 92 % of the time, not 95 %. Not handed back (mb-EVAL point 15 is about
cells and G, not this).

**B3. The flat hand-over before 7:30 is not in the rule; called at checkpoints it misfires.** M9 point 5 and CP's
card table: a card passes when its job is "flat at two checkpoints in a row ... no card waits for 7:30". `rule.py:10`
and `106-108` count "two looks in a row", and every `look` also proposes extensions and sets the jobs an extension was
bought for, which raise the bar at the next call (`rule.py:111-121`). Called only at the looks (7:30 and each block's
end, as `simulate.whole_rule` does, checkpoints 15 + 4k), no card passes before 7:30 and a flat job holds its card;
called at every checkpoint, a job rising at one checkpoint makes the next call raise the bar with no extension bought.
No pod code calls the rule: `grep -rln "MoreHoursRule|filefind.eval|flat_streak" --include=*.py` over `model2` lists
only `filefind/eval`, `filefind/floor`, `filefind/graph/first_stage` and tests (the last two import `tie_key`). Read
from the code, not run. Rented card hours.

## For the end

- Weights from one group's repositories: `Design.for_group` (`design.py:103-115`, shares at `79-92`) and
  `score_test_once` (`testonce.py:196`) take one group's repositories and set every share to 1.0 with no error. P1:
  `valid reading, whole draw: ... estimate 0.6154`; `valid group only: shares S1 1.0000 S2 1.0000 ... estimate 0.5000`;
  `score_test_once, test group only: estimate 0.5000; ledger written: True`. The test group's one scoring would keep
  the wrong figure for good. mb-CALIB's cluster weights use mb-LABEL's `stratum_group_shares`, the same trap (mb-FIX
  review 5.2).
- `sample.draw`'s probability (M9 point 2, "probabilities kept") is held by no test: `sample.py:75` changed to the
  repository's total and the package locked again: `75 passed in 116.70s`; restored.
- A misspelled segment name reads as an empty segment (`segments.py:170-171`). P4: `'kind:changes' -> 0 0 None 'no
  question falls in it'`, as `'kind:issue'` (truly empty). M7 drops the arm of a segment with too few questions.
- Host tiers: mb-EVAL fixes them (`design.py:30`) and multiplies `p_depth` whatever `depth` is (`130-131`); mb-CALIB
  takes `host_tiers` as an argument and mb-LABEL raises for depth `git` (`labels/weights.py:56-62`). The two units can
  weight one question differently.
- `calibrate` takes any `CalibSet` labelled A and B (`run.py:115-125`); the split check is only in
  `CalibSet.from_questions` (`data.py:219-223`); `CalibSet.build` has none.
- `Shift.text` prints "at lambda: miss" measured on half B, the questions that chose lambda (`shift.py:222-224`),
  without saying it is in-sample.
- The coverage test gives every stratum the same valid share (`simulate.py:99`; even counts at 0.5), so a wrong share
  passes it; only the hand cases hold the share.
- Which reading's logits the graph family's calibration takes (as trained, the linear 16; or as used, the hybrid's 16,
  M10) is not pinned; `QuestionRead` takes whatever logits are handed.

## Not checked

The builders' broken copies (not repeated). The handed-back points (not decided). The content of
`test_two_readings.py`, `test_leave_one_out_report.py` and mb-CALIB's recovery, nested, cheapest-action and cost-rule
tests beyond their names and the builders' broken copies; the M5 and M10 readings against mb-MERGE or mb-READ output
(not built); the chance level's popularity order for held-out repositories (handed back); the whole-rule simulation's
figures; the two-phase term (not built, said on every reading); w' for a repository of another group (handed back);
the lock under a line-ending conversion. B3 was read, not run.

DONE
