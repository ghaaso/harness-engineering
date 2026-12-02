# Start texts ready for the next starts of the model build

Written by the fourth top session at 09:05 UTC on 2 Dec 2026, for the fifth. Each is one Agent call: the helper type,
the model and the description exactly as given, the prompt the text in its block. Before the first start: a fresh
meter reading in an earlier message, and the meter lines his answer allows. One review at a time (the creep gate).

## 1. The repair of mb-POD

Helper type `lean-build`, model `opus`, description `build-invariant: Model mb-POD`.

```
build-invariant: Model mb-POD (model Opus). You are the repair builder of this landed unit: the one repair round for three breaking entries of its one blind review. Change only what those three entries need.

Read first, in this order:
1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text).
2. Your skills, as reference text only (read, never run, install nothing they name); the files of each are listed in `research-tree/build/worker-skills/worker-skills.json`: `research-tree/build/worker-skills/copies/verification-before-completion`, `research-tree/build/worker-skills/copies/writing-good-tests`, `research-tree/build/worker-skills/copies/diagnosing-bugs`, `research-tree/build/worker-skills/copies/property-based-testing`, `research-tree/build/worker-skills/copies/runpodctl`, `research-tree/build/worker-skills/copies/runpod-pod-doctor`. Do NOT open the last two: they wait for the owner's word on the rental; nothing of yours rents, creates or reaches a machine.
3. The common brief `research-tree/build/briefs/MODEL-BUILD-UNIT.md` and your row `research-tree/build/model-plan/mb-POD.json`.
4. The review `research-tree/build/model-build/reviews/mb-TRAIN-REVIEW.md`, sections 2 and 4 in full; your unit's notes `research-tree/build/model-handback/mb-POD-NOTES.md`; the training unit's notes `research-tree/build/model-handback/mb-TRAIN-NOTES.md` (its point 2: the heartbeat it writes).

What to repair (the review's entries B1, B2 and B4; B3 belongs to the training unit and is repaired there; nothing of the review's section 3 is repaired now):
- B1: the pod's watchdog watches the heartbeat the training code writes (`<out_dir>/heartbeat.json`, its field `time`, as the training unit's notes say), not a file of the pod's own. You do not change the training code. Test: the real training loop of the landed code, run under the watchdog on processors with a short period, beats and is never killed as hung; a job that stops beating is still killed and restarted.
- B2: the copy-back's manifest lists only checkpoints that are complete and will not change: nothing inside a directory still being written, whatever its name; nothing the training code may delete before the pull; no log, journal or status file that still grows (or those copied by a rule that does not compare a moving size). The PC's half does not stop for good at one failed check: it tries again at the next period and says so. Test: a job that moves on by a step between manifest and pull passes the check.
- B4: the readers' counts by the specification's block M5 include the 150 M reader: its count and measured rate are computed and written like the others. Test.

Where: your copy `C:/model-build/units/mb-POD`, branch `mb/u/mb-POD`. First `git merge mb/land` into it (a new merge commit; no reset, rebase or amend), so the training code you test against is the landed one. Write only your row's paths. Never write the copy's root `NOTES.md` or `BUILD-LOG.txt`. A scratch directory of your own. One test container at a time, each shell call under 240 s, network off, nothing on the card. Then your row's tests and your new ones pass through the lane on the committed state; each repaired entry shown failing once on the unrepaired code, then passing; a section "Repair of 2 Dec" added to your unit's own `NOTES.md` (in the pod directory, not the root), its last line DONE; the unit marked ready as the landing notes say.

The owner's words are verbatim in `research-tree/build/MODEL-BUILD-STATE.md`; they outrank this text, the brief and the row.

Deliverable: C:/model-build/units/mb-POD/
token limit 48.45 M (expected about 7 M, basis r57-0173)

Return under 1.5 K tokens: what changed, the tests' counts as printed, each entry's failing-then-passing run in one line, anything handed back.
```

## 2. The repair of mb-TRAIN

Helper type `lean-build`, model `opus`, description `build-invariant: Model mb-TRAIN`.

```
build-invariant: Model mb-TRAIN (model Opus). You are the repair builder of this landed unit: the one repair round for one breaking entry of its one blind review (B3).

Read first, in this order:
1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text).
2. Your skills, as reference text only (read, never run, install nothing they name); the files of each are listed in `research-tree/build/worker-skills/worker-skills.json`: `research-tree/build/worker-skills/copies/verification-before-completion`, `research-tree/build/worker-skills/copies/writing-good-tests`, `research-tree/build/worker-skills/copies/diagnosing-bugs`, `research-tree/build/worker-skills/copies/property-based-testing`.
3. The common brief `research-tree/build/briefs/MODEL-BUILD-UNIT.md` and your row `research-tree/build/model-plan/mb-TRAIN.json`.
4. The review `research-tree/build/model-build/reviews/mb-TRAIN-REVIEW.md`: section 2, entry B3, and the line of section 1 that broke the 30-minute rule.

What to repair: B3. The 30-minute checkpoint rule (by time; the one the pod's jobs use) has no test: turning it off passes every test of the unit. Add a test that fails when the rule is off and passes when it is on, with a clock the test controls (no waiting in real time). Change no behaviour of the training code; if the test shows the rule itself wrong, hand that back with what you saw instead of choosing. Nothing else of the review is repaired now.

Where: your copy `C:/model-build/units/mb-TRAIN`, branch `mb/u/mb-TRAIN`. First `git merge mb/land` into it (a new merge commit; no reset, rebase or amend). Write only your row's paths. Never write the copy's root `NOTES.md` or `BUILD-LOG.txt`. A scratch directory of your own. One test container at a time, each shell call under 240 s, network off, nothing on the card (the row's card test stays skipped). Then your row's tests and the new one pass through the lane on the committed state; the new test shown failing once with the rule off, then passing; a section "Repair of 2 Dec" added to your unit's own `NOTES.md` (in the train directory, not the root), its last line DONE; the unit marked ready as the landing notes say.

The owner's words are verbatim in `research-tree/build/MODEL-BUILD-STATE.md`; they outrank this text, the brief and the row.

Deliverable: C:/model-build/units/mb-TRAIN/
token limit 48.45 M (expected about 3 M, basis r57-0173)

Return under 1 K tokens: the test added, the counts as printed, the failing-then-passing run, anything handed back.
```

## 3. The continuation of mb-EVAL (refused at 08:56 UTC by the meter gate; unchanged)

Helper type `lean-build`, model `opus`, description `build-invariant: Model mb-EVAL`.

```
build-invariant: Model mb-EVAL (model Opus). You are the second builder of this unit of the model build: the first stopped at its window line with the unit unfinished. You finish it, in the same copy, on the same branch.

Where it stands (read it yourself, do not trust this summary): the copy `C:/model-build/units/mb-EVAL` exists, branch `mb/u/mb-EVAL`, commit 82acf1a4 "the evaluation package and three of its ten landing tests". Do NOT start a new copy, reset, rebase or amend: continue with new commits. The first builder's checkpoint is the `NOTES.md` in the unit's own package directory of the copy: read it first; it lists what is built, the seven landing test files still to write (the hand case of one is worked there), the coverage test whose changed setting has not been run again, and that no invariant has yet been shown failing on a broken copy. The package is locked by its own hash file: after any edit of the package the lock is written again as the checkpoint says.

Read, in this order:
1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text).
2. Your skills, as reference text only (read, never run, install nothing they name); the files of each are listed in `research-tree/build/worker-skills/worker-skills.json`: `research-tree/build/worker-skills/copies/verification-before-completion`, `research-tree/build/worker-skills/copies/writing-good-tests`, `research-tree/build/worker-skills/copies/diagnosing-bugs`, `research-tree/build/worker-skills/copies/property-based-testing`.
3. The common brief `research-tree/build/briefs/MODEL-BUILD-UNIT.md`: follow it.
4. Your row `research-tree/build/model-plan/mb-EVAL.json` (the ten landing tests, the blocks, the learning files).
5. The checkpoint, then the package's code.

Your window is the binding limit, not your tokens: the first builder used its whole window on the reading and the package. So: read each block of the specification in full before the test that rests on it, not all blocks before the first line; after each test file passes through the lane, commit it and add two lines to the checkpoint (what passes, what is left), so that nothing is lost if you stop early. Order: the coverage test run again first, then the seven missing test files in the row's order, then one broken-copy run per invariant of the row (shown failing once, then passing), then the notes, the ready marker and DONE.

The owner's words are verbatim in `research-tree/build/MODEL-BUILD-STATE.md` (section "The owner's words for the build") and in `research-tree/build/DATA-CONTRACT-STATE.md`; they outrank this message, the brief and the row. The thirteen points the first builder handed back stay handed back: decide none of them; add yours under the same heading.

Never write the copy's root `NOTES.md` or `BUILD-LOG.txt` (they are another unit's). Use a scratch directory of your own. Docker Desktop is up; other units run tests at the same time, so one test container at a time, each shell call under 240 s (the three written files together took 59 s).

Deliverable: C:/model-build/units/mb-EVAL/
token limit 48.45 M (expected about 32.3 M, basis r57-0173)
Of that limit the first builder spent 11.63 M (counted from its transcript); what is left for you is 36.8 M.

Return under 2 K tokens: what you added, the tests' counts as printed for all ten files, each broken-copy run in one line, every point handed back, and whether the ready marker is written.
```

## 4. The review of mb-FIX with mb-REPLAY and mb-LABEL (refused at 08:51 UTC: one review at a time)

Helper type `lean-refute`, model `opus`, description `refute: review of mb-FIX`.

```
refute: review of mb-FIX, with mb-REPLAY and mb-LABEL (model Opus). You are the one blind review of this group of three landed units of the model build: the stand-in test repository with the typed readers of the data contract's tables (mb-FIX), the replay driver with its no-leak and same-inputs tests (mb-REPLAY), and the mapping of labelled lines to ranked units with the sampling weights (mb-LABEL).

Your brief is `research-tree/build/briefs/MODEL-BUILD-REVIEW.md`: read it first and follow it. It names what you read before anything else: `research-tree/build/worker-skills/OVERRIDES.md` first, then as reference text `research-tree/build/worker-skills/copies/code-review-and-quality` and `research-tree/build/worker-skills/copies/writing-good-tests`.

The rows: `research-tree/build/model-plan/mb-FIX.json`, `research-tree/build/model-plan/mb-REPLAY.json`, `research-tree/build/model-plan/mb-LABEL.json`. What matters most here, in this order: (1) the leak: nothing dated at or after a question's moment, and nothing reachable only from later history, may enter an input; the planted token of the stand-in is how the tests see it, so check that the tests would see a real leak and not only the planted one; (2) the stand-in itself: every later unit is tested against it, so a case it lacks is a case nobody tests; say which cases of the contract it lacks; (3) the labels: a label carried to the wrong lines or the wrong unit trains and scores both designs on wrong answers without any error. The builders' notes, to be read last, are `research-tree/build/model-handback/mb-FIX-NOTES.md`, `research-tree/build/model-handback/mb-REPLAY-NOTES.md` and `research-tree/build/model-handback/mb-LABEL-NOTES.md`; points they handed back as open are not yours to decide: list any that another unit of the group silently depends on.

This is a large reading for one window: write each entry into your deliverable as you reach it, the leak first, so that nothing is lost if you stop early; say at the end what you did not reach.

Other units run tests at the same time: one test container at a time. Nothing on the card.

Deliverable: `research-tree/build/model-build/reviews/mb-FIX-REVIEW.md`
token limit 15.9 M (expected about 10.6 M, basis r57-0173)

Its last line, written last, is DONE. Return under 2 K tokens as the brief says.
```

## 5. The repair of mb-REPLAY (entry 1.1 of the review of mb-FIX; added by the fifth top session, 09:45 UTC; not in his answer of 09:09 UTC, asked with "cap:")

Helper type `lean-build`, model `opus`, description `build-invariant: Model mb-REPLAY`.

```
build-invariant: Model mb-REPLAY (model Opus). You are the repair builder of this landed unit: the one repair round for one breaking entry of its group's one blind review (entry 1.1). Change only what that entry needs.

Read first, in this order:
1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text).
2. Your skills, as reference text only (read, never run, install nothing they name); the files of each are listed in `research-tree/build/worker-skills/worker-skills.json`: `research-tree/build/worker-skills/copies/verification-before-completion`, `research-tree/build/worker-skills/copies/writing-good-tests`, `research-tree/build/worker-skills/copies/diagnosing-bugs`, `research-tree/build/worker-skills/copies/property-based-testing`.
3. The common brief `research-tree/build/briefs/MODEL-BUILD-UNIT.md` and your row `research-tree/build/model-plan/mb-REPLAY.json`.
4. The review `research-tree/build/model-build/reviews/mb-FIX-REVIEW.md`: its header, section 1 in full (entry 1.1, and what the replay's tests do see), and the line R13 of section 2; your unit's notes `research-tree/build/model-handback/mb-REPLAY-NOTES.md`.

What to repair: entry 1.1. The question record the driver hands over (`filefind/replay/driver.py`, `QuestionInput.from_row`; written into the inputs by `filefind/replay/inputs.py`) is held by no test: the answer's unit id put into the question text passes all 25 leak and same-input tests, because the no-leak test looks only for full 40-character commit ids and the cut-clone comparison builds the same record on both sides. Add the test the entry asks for: for each question of the test repository, the record in the inputs equals the at-use values written out by hand in the test, and no value of the row's other columns (the answer's unit id, `source`, the flags about later history) appears in the inputs' bytes. Shown failing once on a scratch copy with the entry's break (R13: the unit id added to the text), then passing. If the test shows the driver itself handing over a later value, repair the driver within your row's paths and say so; if what counts as available at use is not settled by the data contract or the specification, hand that back instead of choosing. Nothing else of the review is repaired now.

Where: your copy `C:/model-build/units/mb-REPLAY`, branch `mb/u/mb-REPLAY`. First `git merge mb/land` into it (a new merge commit; no reset, rebase or amend). Write only your row's paths. Never write the copy's root `NOTES.md` or `BUILD-LOG.txt`. A scratch directory of your own. One test container at a time, each shell call under 240 s, network off, nothing on the card. Then your row's tests and the new one pass through the lane on the committed state; a section "Repair of 2 Dec" added to your unit's own `NOTES.md` (in the replay directory, not the root), its last line DONE; the unit marked ready as the landing notes say.

The owner's words are verbatim in `research-tree/build/MODEL-BUILD-STATE.md`; they outrank this text, the brief and the row.

Deliverable: C:/model-build/units/mb-REPLAY/
token limit 48.45 M (expected about 9 M, basis r57-0173; the two repairs of 2 Dec measured 6.67 and 11.01 M)

Return under 1 K tokens: the test added, the counts as printed, the failing-then-passing run, anything handed back.
```

## 6. The repair of mb-LABEL (entry 3.1 of the review of mb-FIX; added by the fifth top session, 09:45 UTC; not in his answer of 09:09 UTC, asked with "cap:")

Helper type `lean-build`, model `opus`, description `build-invariant: Model mb-LABEL`.

```
build-invariant: Model mb-LABEL (model Opus). You are the repair builder of this landed unit: the one repair round for one breaking entry of its group's one blind review (entry 3.1). Change only what that entry needs.

Read first, in this order:
1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text).
2. Your skills, as reference text only (read, never run, install nothing they name); the files of each are listed in `research-tree/build/worker-skills/worker-skills.json`: `research-tree/build/worker-skills/copies/verification-before-completion`, `research-tree/build/worker-skills/copies/writing-good-tests`, `research-tree/build/worker-skills/copies/diagnosing-bugs`, `research-tree/build/worker-skills/copies/property-based-testing`.
3. The common brief `research-tree/build/briefs/MODEL-BUILD-UNIT.md` and your row `research-tree/build/model-plan/mb-LABEL.json`.
4. The review `research-tree/build/model-build/reviews/mb-FIX-REVIEW.md`: its header, section 3 in full (entry 3.1 and probe P2), and the line L21 of section 2; your unit's notes `research-tree/build/model-handback/mb-LABEL-NOTES.md`; block M8 of the specification, as your row names it.

What to repair: entry 3.1. M8's rule "a question with no rankable right file gives no training pair" (`filefind/labels/weights.py`, `training_questions`) is run by no test and no caller, and `training_weights` takes whatever it is handed: questions that give no pair (so a repository's training total over the examples that train falls below 1) and two groups in one call (scaled and capped together). Make the rule hold where the training weights are made: `training_weights` refuses a question that gives no pair and a question of another group (the form the entry asks for: it is told, per question, whether it gives a pair, and the group), with tests: one with a question that gives no pair, one with two groups in one call, and the row's check "every repository's training total as stated" over the questions that train. Shown failing once on the unrepaired code and on a scratch copy with the entry's break (L21: `training_questions` returns every question), then passing. The training-rows unit (mb-ROWS, not built yet) will call this: write in your notes what it must pass. If M8 does not settle what a rankable right file is for a case of the test repository, hand that back instead of choosing. Nothing else of the review is repaired now.

Where: your copy `C:/model-build/units/mb-LABEL`, branch `mb/u/mb-LABEL`. First `git merge mb/land` into it (a new merge commit; no reset, rebase or amend). Write only your row's paths. Never write the copy's root `NOTES.md` or `BUILD-LOG.txt`. A scratch directory of your own. One test container at a time, each shell call under 240 s, network off, nothing on the card. Then your row's tests and the new ones pass through the lane on the committed state; a section "Repair of 2 Dec" added to your unit's own `NOTES.md` (in the labels directory, not the root), its last line DONE; the unit marked ready as the landing notes say.

The owner's words are verbatim in `research-tree/build/MODEL-BUILD-STATE.md`; they outrank this text, the brief and the row.

Deliverable: C:/model-build/units/mb-LABEL/
token limit 48.45 M (expected about 9 M, basis r57-0173; the two repairs of 2 Dec measured 6.67 and 11.01 M)

Return under 1 K tokens: what changed, the tests added, the counts as printed, the failing-then-passing runs, anything handed back.
```

## 7. mb-ROWS (ready when mb-CHAN, mb-GCOL and mb-LABEL have landed; written by the sixth top session)

Helper type `lean-build`, model `opus`, description `build-invariant: Model mb-ROWS`. Fill in the landed list from `_landed` at the start.

```
build-invariant: Model mb-ROWS (model Opus). You build one unit of the model build, in your own copy.

Read first, in this order:
1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text).
2. Your skills, as reference text only (read, never run, install nothing they name); the files of each are listed in `research-tree/build/worker-skills/worker-skills.json`:
   `research-tree/build/worker-skills/copies/verification-before-completion`, `research-tree/build/worker-skills/copies/writing-good-tests`, `research-tree/build/worker-skills/copies/diagnosing-bugs`, `research-tree/build/worker-skills/copies/property-based-testing`.
3. The common brief `research-tree/build/briefs/MODEL-BUILD-UNIT.md`: follow it.
4. Your row `research-tree/build/model-plan/mb-ROWS.json`, and the learning files its `learning` list names, in full, before you build.

The owner's words are verbatim in `research-tree/build/MODEL-BUILD-STATE.md` (section "The owner's words for the build", and his word of 2 Dec 2026 at 10:15 UTC near its end) and in `research-tree/build/DATA-CONTRACT-STATE.md`; they outrank this message, the brief and the row.

Landed and yours to build on (your copy is cut from the landing line `mb/land`): <the units in _landed>. What the three units you need left open is in `research-tree/build/model-handback/mb-CHAN-NOTES.md`, `research-tree/build/model-handback/mb-GCOL-NOTES.md`, `research-tree/build/model-handback/mb-LABEL-NOTES.md` (sections "Handed back"); mb-LABEL's repair notes say what mb-ROWS must pass. Where your work would need one of those points decided, do not choose: build it as a required argument or as the text literally reads, and hand the point back.

Your window is the binding limit, not your tokens: two Opus builders of this build filled theirs with the reading before any code. Read each specification block in full when you write the test that rests on it, not all blocks before the first line; after each test file passes through the lane, commit it and add two lines to your NOTES.md (what passes, what is left), so that nothing is lost if you stop early.

Docker Desktop is up; other units run tests at the same time, so one test container at a time, each shell call under 240 s. Use a scratch directory of your own; never write the copy's root NOTES.md or BUILD-LOG.txt.

Deliverable: C:/model-build/units/mb-ROWS/
token limit 48.45 M (expected about 32.3 M, basis r57-0173)

Write NOTES.md in your copy's unit directory as the common brief says; its last line, written last, is DONE. A point the designs and the specification leave open is not yours to decide: write it with its facts under a heading "Handed back". Return under 2 K tokens: what was built, the tests' counts as printed, every point handed back.
```

## 8. The review of mb-EVAL with mb-CALIB (when mb-CALIB has landed; under his word of 10:15 UTC, r58-0080)

Helper type `lean-refute`, model `opus`, description `refute: review of mb-EVAL`.

```
refute: review of mb-EVAL, with mb-CALIB (model Opus). You are the one review of this group of two landed units of the model build: the evaluation package with its intervals, shuffle verdict and decision rule (mb-EVAL), and the calibration built on it (mb-CALIB).

Your brief is `research-tree/build/briefs/MODEL-BUILD-REVIEW.md`: read it first and follow it, within these limits from the owner's word of 2 Dec 2026 at 10:15 UTC (verbatim in `research-tree/build/MODEL-BUILD-STATE.md`, near its end; it outranks the brief): look only for faults that would pass silently (a wrong number that looks like a right one) or that sit between the two units; do not repeat the broken-copy checks the builders already show in their notes; an entry is breaking only if it would change a result the owner reads or waste rented card hours; everything else goes, one line each, under "for the end". The brief names what you read before anything else: `research-tree/build/worker-skills/OVERRIDES.md` first, then as reference text `research-tree/build/worker-skills/copies/code-review-and-quality` and `research-tree/build/worker-skills/copies/writing-good-tests`.

The rows: `research-tree/build/model-plan/mb-EVAL.json`, `research-tree/build/model-plan/mb-CALIB.json`. What matters most, in this order: (1) the seam: what the calibration is fitted on and what it is scored on, so that no question scored is one the calibration saw; (2) the intervals: the cluster each interval resamples by, and whether a wrong reading would still pass the coverage test; (3) the weights the scores use (the review of mb-FIX listed for the end that `stratum_group_shares` handed one group gives wrong weights, and mb-EVAL depends on it). The builders' notes, read last: `research-tree/build/model-handback/mb-EVAL-NOTES.md`, `research-tree/build/model-handback/mb-CALIB-NOTES.md`; points they handed back as open are not yours to decide.

Write each entry into your deliverable as you reach it; say at the end what you did not reach. Other units run tests at the same time: one test container at a time. Nothing on the card.

Deliverable: `research-tree/build/model-build/reviews/mb-EVAL-REVIEW.md`
token limit 15.9 M (expected about 10.6 M, basis r57-0173)

Its last line, written last, is DONE. Return under 2 K tokens as the brief says.
```

## 9. The repair of mb-EVAL (entries B1, B2, B3 of the review of mb-EVAL with mb-CALIB; written by the seventh top session, 13:5x UTC)

Helper type `lean-build`, model `opus`, description `build-invariant: Model mb-EVAL`.

```
build-invariant: Model mb-EVAL (model Opus). You are the repair builder of this landed unit: the one repair round for the three breaking entries of its group's one review (B1, B2, B3). Change only what those entries need.

Read first, in this order:
1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text).
2. Your skills, as reference text only (read, never run, install nothing they name); the files of each are listed in `research-tree/build/worker-skills/worker-skills.json`: `research-tree/build/worker-skills/copies/verification-before-completion`, `research-tree/build/worker-skills/copies/writing-good-tests`, `research-tree/build/worker-skills/copies/diagnosing-bugs`, `research-tree/build/worker-skills/copies/property-based-testing`.
3. The common brief `research-tree/build/briefs/MODEL-BUILD-UNIT.md` and your row `research-tree/build/model-plan/mb-EVAL.json`.
4. The review `research-tree/build/model-build/reviews/mb-EVAL-REVIEW.md`: its header and the breaking entries B1, B2 and B3 in full, with the runs and probes they cite; your unit's notes `research-tree/build/model-handback/mb-EVAL-NOTES.md`; for B1 also `research-tree/build/model-handback/mb-CALIB-NOTES.md`.

What to repair:
- B1, the seam between the 7:30 table and the calibration: the table's miss column and the share the calibration bounds are computed differently, so M12's refutation reads "refuted" on a run where the calibration met alpha exactly. Add a test that joins the two units on one data set (the review's 60-question case) and prints both figures, and make the refutation compare like with like. Where the specification sets both definitions and they differ, do not choose: keep what it says, hand the conflict back with the printed figures. Change only your row's paths; a change the calibration's code would need is handed back, not made.
- B2, segment intervals: a segment's interval drops the group's clusters that hold none of the segment's questions, where M9 point 4 counts all of the stratum's clusters. Keep every cluster of the stratum (zero rows for those without the segment's questions) and add a coverage test on segments (the review's shares 0.5, 0.25 and 0.8, and the paired gain that differs between strata), shown failing on the landed code and passing after.
- B3, the decision rule's hand-on condition: the specification hands a card on when its job is flat at two checkpoints in a row; the rule counts two looks in a row, and each look also proposes extensions and can raise the bar. Count flatness per checkpoint apart from a look's proposals, so that calling the rule at every checkpoint neither holds a flat card nor raises the bar with no extension bought; add the test that shows both, failing then passing. If the specification does not settle which call does what, hand that back.
Nothing else of the review is repaired now; its entries for the end stay listed.

Where: your copy `C:/model-build/units/mb-EVAL`, branch `mb/u/mb-EVAL`. First bring the landing line into it: `git merge mb/land` (a new merge commit; no reset, rebase or amend). The package is locked by its own hash file: after any edit, write the lock again as the unit's notes say. Write only your row's paths. Never write the copy's root `NOTES.md` or `BUILD-LOG.txt`. A scratch directory of your own. One test container at a time, each shell call under 240 s, network off, nothing on the card. Then your row's tests and the new ones pass through the lane on the committed state; a section "Repair of 2 Dec" added to your unit's own `NOTES.md` (in the package directory, not the root), its last line DONE; the unit marked ready as the landing notes say.

Your window is the binding limit: after each entry's test passes, commit and add two lines to those notes (what passes, what is left).

The owner's words are verbatim in `research-tree/build/MODEL-BUILD-STATE.md`; they outrank this text, the brief and the row.

Deliverable: C:/model-build/units/mb-EVAL/
token limit 48.45 M (expected about 20 M, basis r57-0173; the four one-entry repairs of 2 Dec measured 6.67, 11.01, 8.53 and 7.14 M)

Return under 1 K tokens: the tests added, the counts as printed, each failing-then-passing run, anything handed back.
```

## 10. mb-MERGE, mb-GMODEL, mb-RETR, mb-READ (section 7's text with three parts replaced; written by the seventh top session)

Each as section 7: helper type `lean-build`, model `opus`, description `build-invariant: Model <unit>`. In the text put
the unit for mb-ROWS (title, row, deliverable), the landed list from `_landed` at the start, and in place of the
hand-back sentence the needed units' notes; drop the sentence on mb-LABEL's repair notes.
- mb-MERGE (needs mb-ROWS, mb-GCOL): `research-tree/build/model-handback/mb-ROWS-NOTES.md` and
  `research-tree/build/model-handback/mb-GCOL-NOTES.md` (mb-GCOL left the merge arm to it). Section 7's four skills.
  Started 13:52 UTC by the seventh top session.
- mb-GMODEL (needs mb-GCOL, mb-ROWS, mb-TRAIN): their three notes; mb-ROWS point 9 (the hybrid's 19 relations and
  pair features, not built) concerns it. Skills: section 7's four and `research-tree/build/worker-skills/copies/torch-geometric`.
- mb-RETR (needs mb-ROWS, mb-TRAIN): their two notes; mb-ROWS points 3, 4 and 8 concern it. Skills: section 7's four
  and `research-tree/build/worker-skills/copies/train-sentence-transformers`.
- mb-READ (needs mb-MERGE, mb-TRAIN): their two notes; mb-ROWS point 5 concerns it. Skills: its row's `worker_skills`.

## 11. The review of mb-ROWS with mb-MERGE (both landed; under his word of 10:15 UTC, r58-0080; written by the seventh top session)

Helper type `lean-refute`, model `opus`, description `refute: review of mb-ROWS`.

```
refute: review of mb-ROWS, with mb-MERGE (model Opus). You are the one review of this group of two landed units of the model build: the training rows with their draws, weights, time cut and shards (mb-ROWS), and the merge built on the channels and the first stage, with its folds, cross-fitting, cut and frozen lists (mb-MERGE).

Your brief is `research-tree/build/briefs/MODEL-BUILD-REVIEW.md`: read it first and follow it, within these limits from the owner's word of 2 Dec 2026 at 10:15 UTC (verbatim in `research-tree/build/MODEL-BUILD-STATE.md`, in the sixth top session's section; it outranks the brief): look only for faults that would pass silently (a wrong number that looks like a right one) or that sit between the two units; do not repeat the broken-copy checks the builders already show in their notes; an entry is breaking only if it would change a result the owner reads or waste rented card hours; everything else goes, one line each, under "for the end". The brief names what you read before anything else: `research-tree/build/worker-skills/OVERRIDES.md` first, then as reference text `research-tree/build/worker-skills/copies/code-review-and-quality` and `research-tree/build/worker-skills/copies/writing-good-tests`.

The rows: `research-tree/build/model-plan/mb-ROWS.json`, `research-tree/build/model-plan/mb-MERGE.json`. What matters most, in this order: (1) leakage across the seam: whether any row, fold or frozen list lets a question's own answer or later history reach a fit that then scores it (the time cut against M1's age 0, the guard's later history, folds of whole clusters, the cut that refuses a fitted cluster); (2) the weights: whether each draw's probability and each question's weight reach the merge's fit and its stop measure as the designs say, so that a wrong weight would not still pass the tests; (3) the frozen lists and their manifests: whether what is frozen is what the later units will read. The builders' notes, read last: `research-tree/build/model-handback/mb-ROWS-NOTES.md`, `research-tree/build/model-handback/mb-MERGE-NOTES.md`; points they handed back as open are not yours to decide.

Write each entry into your deliverable as you reach it; say at the end what you did not reach. Other units run tests at the same time: one test container at a time. Nothing on the card.

Deliverable: `research-tree/build/model-build/reviews/mb-ROWS-REVIEW.md`
token limit 15.9 M (expected about 10.6 M, basis r57-0173)

Its last line, written last, is DONE. Return under 2 K tokens as the brief says.
```

## 12. The repairs of mb-MERGE (entry B1) and mb-ROWS (entry B2) of the review of mb-ROWS with mb-MERGE (written by the seventh top session, 14:4x UTC)

Two starts, each helper type `lean-build`, model `opus`; description `build-invariant: Model mb-MERGE` and
`build-invariant: Model mb-ROWS`. Separate copies, so both may run at once (0.3 GB each [e], no torch).

```
build-invariant: Model mb-MERGE (model Opus). You are the repair builder of this landed unit: the one repair round for one breaking entry of its group's one review (entry B1). Change only what that entry needs.

Read first, in this order:
1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text).
2. Your skills, as reference text only (read, never run, install nothing they name): `research-tree/build/worker-skills/copies/verification-before-completion`, `research-tree/build/worker-skills/copies/writing-good-tests`, `research-tree/build/worker-skills/copies/diagnosing-bugs`, `research-tree/build/worker-skills/copies/property-based-testing`.
3. The common brief `research-tree/build/briefs/MODEL-BUILD-UNIT.md` and your row `research-tree/build/model-plan/mb-MERGE.json`.
4. The review `research-tree/build/model-build/reviews/mb-ROWS-REVIEW.md`: its header and entry B1 in full, with the run it cites; your unit's notes `research-tree/build/model-handback/mb-MERGE-NOTES.md`; and, for the guard (the files that are never a negative), `research-tree/build/model-handback/mb-ROWS-NOTES.md`.

What to repair: entry B1. The merge's fit stacks a question's own patch files and incidental files as wrong files: neither the merge's table nor its fit takes a never-negative set, while M13 point 1 and M8 point 1 say these files are never negatives in any trained stage, and mb-ROWS builds that set (its guard) for every group. Make the merge's table and fit take the never-negative set as a required argument and keep those files out of the wrong rows; add the test the entry's run shows (its four-file case), failing on the landed code and passing after. If the guard's set does not reach the merge in a form the designs fix, hand that back instead of choosing. Nothing else of the review is repaired now.

Where: your copy `C:/model-build/units/mb-MERGE`, branch `mb/u/mb-MERGE`. First bring the landing line into it: `git merge mb/land` (no reset, rebase or amend). Write only your row's paths. Never write the copy's root `NOTES.md` or `BUILD-LOG.txt`. A scratch directory of your own. One test container at a time, each shell call under 240 s, network off, nothing on the card. Your window is the binding limit: read only what the entry rests on. Then your row's tests and the new one pass through the lane on the committed state; a section "Repair of 2 Dec" added to your unit's own `NOTES.md` (in the unit's directory, not the root), its last line DONE; the unit marked ready as the landing notes say.

The owner's words are verbatim in `research-tree/build/MODEL-BUILD-STATE.md`; they outrank this text, the brief and the row.

Deliverable: C:/model-build/units/mb-MERGE/
token limit 48.45 M (expected about 9 M, basis r57-0173; the one-entry repairs of 2 Dec measured 6.67, 11.01, 8.53 and 7.14 M)

Return under 1 K tokens: the test added, the counts as printed, the failing-then-passing run, anything handed back.
```

```
build-invariant: Model mb-ROWS (model Opus). You are the repair builder of this landed unit: the one repair round for one breaking entry of its group's one review (entry B2). Change only what that entry needs.

Read first, in this order:
1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text).
2. Your skills, as reference text only (read, never run, install nothing they name): `research-tree/build/worker-skills/copies/verification-before-completion`, `research-tree/build/worker-skills/copies/writing-good-tests`, `research-tree/build/worker-skills/copies/diagnosing-bugs`, `research-tree/build/worker-skills/copies/property-based-testing`.
3. The common brief `research-tree/build/briefs/MODEL-BUILD-UNIT.md` and your row `research-tree/build/model-plan/mb-ROWS.json`.
4. The review `research-tree/build/model-build/reviews/mb-ROWS-REVIEW.md`: its header and entry B2 in full, with the run it cites; your unit's notes `research-tree/build/model-handback/mb-ROWS-NOTES.md` (its point 5).

What to repair: entry B2. For the graph family's reader one list serves both the positives and the wrong spans (the reader draw in `draw.py`, lines 109 to 123), so a question whose right span is a right file's third span gets no positive. M4 says the positives are all right spans of the 16 files and the wrong spans are drawn from the spans read. Take the positives from all right spans of the 16 files and the wrong spans from the spans read, each draw keeping its probability; add the test the entry's run shows (the right span as a right file's third span), failing on the landed code and passing after. Your notes' point 5 took "the 16 files' two best spans" as settled: say in the repair section what changed. If M4 does not settle which spans count, hand that back instead of choosing. Nothing else of the review is repaired now.

Where: your copy `C:/model-build/units/mb-ROWS`, branch `mb/u/mb-ROWS`. First bring the landing line into it: `git merge mb/land` (no reset, rebase or amend). Write only your row's paths. Never write the copy's root `NOTES.md` or `BUILD-LOG.txt`. A scratch directory of your own. One test container at a time, each shell call under 240 s, network off, nothing on the card. Your window is the binding limit: read only what the entry rests on. Then your row's tests and the new one pass through the lane on the committed state; a section "Repair of 2 Dec" added to your unit's own `NOTES.md` (in the unit's directory, not the root), its last line DONE; the unit marked ready as the landing notes say.

The owner's words are verbatim in `research-tree/build/MODEL-BUILD-STATE.md`; they outrank this text, the brief and the row.

Deliverable: C:/model-build/units/mb-ROWS/
token limit 48.45 M (expected about 9 M, basis r57-0173; the one-entry repairs of 2 Dec measured 6.67, 11.01, 8.53 and 7.14 M)

Return under 1 K tokens: the test added, the counts as printed, the failing-then-passing run, anything handed back.
```

## 13. mb-SMOKE (last; when the repair of mb-ROWS for entry B2 of the review of mb-RETR has landed; written by the tenth top session, 18:5x UTC)

Helper type `lean-build`, model `sonnet`, description `build: Model mb-SMOKE`. Fill in the landed list from `_landed` at
the start. Memory: 4 GB plus 2.1 GB for a torch test container [m] (the card jobs go through the card gate, which
admits them by its own rule). The fan-out gate wants a meter reading in an earlier message.

```
build: Model mb-SMOKE (model Sonnet). You build one unit of the model build, in your own copy: the last unit, the smoke test.

Read first, in this order:
1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text).
2. Your skills, as reference text only (read, never run, install nothing they name); the files of each are listed in `research-tree/build/worker-skills/worker-skills.json`: `research-tree/build/worker-skills/copies/verification-before-completion`, `research-tree/build/worker-skills/copies/writing-good-tests`, `research-tree/build/worker-skills/copies/diagnosing-bugs`.
3. The common brief `research-tree/build/briefs/MODEL-BUILD-UNIT.md`: follow it.
4. Your row `research-tree/build/model-plan/mb-SMOKE.json`: its plan rows (C56, C59) and the specification blocks it names (M6, M9, M15), each in full when you write the test that rests on it.

The owner's words are verbatim in `research-tree/build/MODEL-BUILD-STATE.md` (section "The owner's words for the build", and his words of 2 Dec 2026 near its end) and in `research-tree/build/DATA-CONTRACT-STATE.md`; they outrank this message, the brief and the row. His word for this unit's card run is given (2 Dec 2026, 16:46 UTC, and 16:48 UTC: the smoke test may use his card in full; the end goal stays the rented cards, which need his word again).

Landed and yours to build on (your copy is cut from the landing line `mb/land`): <the units in _landed>. What the units you need left open is in `research-tree/build/model-handback/` (each unit's notes, sections "Handed back", and the repairs' sections); the reviews in `research-tree/build/model-build/reviews/` list what is open for the end. Where your work would need one of those points decided, do not choose: build it as a required argument or as the text literally reads; where the smoke run needs a value to run at all, take the plainest reading, write it as an assumption in your notes, and hand the point back. Two are known: the retriever's question encoder carries the recipe's query prompt (the prompt joined before the question text, then the model's tokenizer) and the spans' encoder none, as U2 did (mb-ROWS' repair for entry B2 of the review of mb-RETR made the two encoders separate arguments); and the pipeline's two-pass reading has a label leak in its anchor-form facts line (entry B1 of that review, open for a design decision), so run it as machinery only and report no reading from it.

The card run: every card job only through the card gate (`research-tree/build/improve/code/cardgate.sh`: `gate_admit <unit> <job> <card MiB> <VM MiB>` before and `gate_release` after; `research-tree/build/improve/code/U5/run_gpu.sh` shows its use), declaring its measured need; network off; the card is the PC's RTX 5070 with 12 GB. The card run is a record the unit writes (the SMOKE lines), not a landing test; the landing tests are the row's three, which need no card.

Your window is the binding limit: read each specification block in full when you write the test that rests on it; after each test file passes through the lane, commit it and add two lines to your NOTES.md (what passes, what is left), so that nothing is lost if you stop early.

Docker Desktop is up; other jobs run on this PC, so one test container at a time, each shell call under 240 s (a longer card run in the background, with a flushed log read in short calls). Use a scratch directory of your own; never write the copy's root NOTES.md or BUILD-LOG.txt.

Deliverable: C:/model-build/units/mb-SMOKE/
token limit 8.25 M (expected about 5.5 M, basis r57-0173 and the row's: Sonnet units 4.3 to 6.6 M)

Write NOTES.md in your copy's unit directory as the common brief says; its last line, written last, is DONE. A point the designs and the specification leave open is not yours to decide: write it with its facts under a heading "Handed back". Return under 2 K tokens: what was built, the tests' counts as printed, the SMOKE lines as printed, every point handed back.
```

## 14. The follow-through in mb-READ's test setup (before mb-SMOKE; written by the tenth top session, 19:0x UTC)

The repair of mb-ROWS for entry B2 of the review of mb-RETR (landed 19:00 UTC, b98e03eb) made `write_rows` take
`encode_question` as a required argument; the reader's test setup calls it without one, so on `mb/land` 8 of the
reader's tests stop with a TypeError (the repair builder's run: 17 passed, 8 errors; with the one line added in a
scratch copy: 25 passed). Not a review round: it completes that repair's change of interface in the other unit's file.
Helper type `lean-build`, model `sonnet`, description `build: Model mb-READ` (one line of ordinary test code; if the tier
hook or the unit gate refuses a build start for this row, the same text as build-invariant, Opus). Memory 4 + 1.5 GB
[e: sentence-transformers]. The fan-out gate wants a meter reading in an earlier message.

```
build: Model mb-READ (model Sonnet). You make one change in this landed unit's copy, to follow through a repair of another unit: the repair of mb-ROWS for entry B2 of the review of mb-RETR made `write_rows` take the question's encoder as a required argument of its own (`encode_question`), and the reader's test setup still calls it without one, so 8 of the reader's tests now stop with a TypeError on the landing line.

Read first, in this order:
1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text).
2. Your skills, as reference text only (read, never run, install nothing they name): `research-tree/build/worker-skills/copies/verification-before-completion`, `research-tree/build/worker-skills/copies/writing-good-tests`, `research-tree/build/worker-skills/copies/diagnosing-bugs`, `research-tree/build/worker-skills/copies/property-based-testing`, `research-tree/build/worker-skills/copies/train-sentence-transformers`.
3. The common brief `research-tree/build/briefs/MODEL-BUILD-UNIT.md` and your row `research-tree/build/model-plan/mb-READ.json` (its test commands).
4. In `research-tree/build/model-handback/mb-ROWS-NOTES.md`, the section "Second repair of 2 Dec (entry B2 of the review of mb-RETR)" and its point 1 handed back.

The change: in the reader's test setup (`tests/reader/conftest.py`, the `write_rows` call at about lines 96 to 98) add `encode_question=tok.encode,` before `encode_tokens=tok.encode`. The same callable for both keeps the reader's rows byte for byte as they were. Nothing else.

Where: the copy `C:/model-build/units/mb-READ`, branch `mb/u/mb-READ`. First bring the landing line into it: `git merge mb/land` (no reset, rebase or amend). Never write the copy's root `NOTES.md` or `BUILD-LOG.txt`. A scratch directory of your own. One test container at a time, each shell call under 240 s, network off, nothing on the card. Then the row's six commands and the C26 test (`tests/reader/test_two_pass.py`, in the row's command form) through the lane on the committed state; two lines added to the unit's own `NOTES.md` (in the unit's directory, not the root) under a heading "Follow-through of 2 Dec (mb-ROWS' second repair)", its last line DONE; the unit marked ready as the landing notes say.

The owner's words are verbatim in `research-tree/build/MODEL-BUILD-STATE.md`; they outrank this text, the brief and the row.

Deliverable: C:/model-build/units/mb-READ/
token limit 8.25 M (expected about 3 M, basis r57-0173: a Sonnet unit 4.3 to 6.6 M; this is one line and seven test runs)

Return under 1 K tokens: the line changed, the counts as printed for the seven commands, and whether the ready marker is written.
```
