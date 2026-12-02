# mb-RETR notes (the retriever; plan rows C21, C22; spec M6, M13, M14)

Kept in this unit's own folder (not the copy's root). Written as the work went; the last line is written last.
Copy `C:/model-build/units/mb-RETR`, branch `mb/u/mb-RETR`, cut from `mb/land` at a1dcbc82. Scratch:
`C:/model-build/target-mb-RETR/`. Tests through the lane, network off, `d2-embed-gpu:4`, one container at a time.

## Read before code (2 Dec 2026)

OVERRIDES.md; the five skills (reference text; property-based-testing with references/generating.md;
train-sentence-transformers SKILL.md, its scripts not run); MODEL-BUILD-UNIT.md; the row; the owner's words
(MODEL-BUILD-STATE.md head, 10:15, 15:15 and 15:27 UTC; DATA-CONTRACT-STATE.md); LANDING-NOTES.md; MECHANISMS-NEURAL.md
in full; spec "Names used here", M6, M13, M14, "What stays to be measured", the unit list's line for mb-RETR;
MECHANISMS-RANKING.md 3.1-3.8 and "What the material does not cover" (cited by M13); INVENTORY C21, C22, C52;
CP 180-194, 205-210, 271-274, 388-393; U2's trainlib.py, final.py, swerank.frozen.json; the handed-back sections of
mb-ROWS (points 3, 4, 8) and mb-TRAIN; the landed rows/draw.py, rows/store.py, train/shards.py, train/status.py,
stores/vectors.py; sentence-transformers 6.3.0's cached loss, GradCache mixin, trainer and sampler (read from the image).

## Progress (as the work went)
- test_no_false_negative_in_batch.py: 4 passed in 8.05s. Left: the loss-falls test, the corrected-loss test, broken
  copies, the row's three commands, notes.
- test_corrected_loss_vs_softmax.py: 4 passed in 44.53s (the first universe, random vectors at scale 20, put the
  softmax's mass on one or two spans and the correction barely mattered: a fault of the test's set-up, replaced by a
  universe whose mass is spread over dozens of spans). Left: the loss-falls test, broken copies, the three commands.
- test_loss_falls.py: 1 passed in 6.28s (16 examples of the stand-in, 12 passes, 24 steps: loss 3.20 at step 1 to
  0.001 at step 24; the re-encoding writes unit vectors from the trained weights). On the way: sentence-transformers'
  trainer needs `datasets`, which the image lacks; the job runs on the transformers Trainer directly (M14's
  parenthesis, ORCH section 11), handed back. Left: broken copies, the row's three commands, notes.
