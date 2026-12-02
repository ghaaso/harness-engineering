# mb-READ notes (the readers; plan rows C23, C24, C25, C26, C44; spec M4, M5, M6, M8, M10, M13, M14)

Kept in this unit's own folder (not the copy's root). Written as the work went; the last line is written last.
Copy `C:/model-build/units/mb-READ`, branch `mb/u/mb-READ`, cut from `mb/land` at 5a7d4f9d. Scratch:
`C:/model-build/target-mb-READ/`. Tests through the lane, network off, `d2-embed-gpu:4`, one container at a time.

## Read before code (2 Dec 2026)

OVERRIDES.md; the five skills (reference text; property-based-testing with references/generating.md;
train-sentence-transformers SKILL.md, its scripts not run); MODEL-BUILD-UNIT.md; the row; the owner's words
(MODEL-BUILD-STATE.md head, 10:15, 15:15, about 15:27 UTC and the words after it to 16:48 UTC; DATA-CONTRACT-STATE.md);
LANDING-NOTES.md; MECHANISMS-NEURAL.md in full; spec "Names used here", M4, M5, M6, M8, M10, M13, M14, "What stays to be
measured", M9 point 3, M12 point 4; INVENTORY C23 to C26, C44; PD 24-27, 88, 118-119, 144, 255-256, 270-310, 407,
425-452, 545-577; facts/reader-cards.md; counts/count5.py; ORCH sections 4 and 11; the handed-back sections of mb-MERGE,
mb-TRAIN, mb-RETR and mb-ROWS (point 5 and its repair); the landed rows (content, draw, prepare, store, order),
retriever (train), train (shards), channels (common, e, g), stores (changes, links, build); from the image:
transformers 5.24.0's Trainer.training_step and get_batch_samples, sentence-transformers 6.3.0's CrossEncoder (its
causal-LM branch and LogitScore) and Transformer.forward.

## Progress (as the work went)
- test_facts_line_both_forms.py: 4 passed in 4.34s (the ties, the channel facts and both forms worked by hand; the
  pass stores each form cut). Left: the anchors, loss, decode, weights and loss-falls tests, broken copies, notes.
- test_anchors_exclude_judged_span.py: 4 passed in 8.25s (the pass's every item, a Hypothesis property over 300 drawn
  questions, the draw's wrong share over 2,000 draws, the disjoint pools). Left: loss, decode, weights, loss falls.
- test_loss_item_independence.py: 3 passed in 8.97s (the hand case; a Hypothesis property over 300 cases; both
  readers' items scored in a mixed-length batch equal to alone). On the way: the shards' meta sits under mb-TRAIN's
  "extra" key (fixed in shards.py); the property's total is float32 (tolerance made relative). Left: decode, weights,
  loss falls, broken copies.
- test_inputs_decode_same_content.py: 1 passed in 5.08s (every item of both list sources, both readers, decoded with
  each reader's own tokenizer and parsed back against frames written from the card and count5). Left: weights, loss
  falls, broken copies, notes.
- test_weights_used.py: 3 passed in 8.07s (a stand-in question's drawn rows at p 1/2 equal to them written twice, in
  loss and every gradient, both readers, all three divisors, and not the rows once; a question of weight 2 equal to it
  written twice under the two weight divisors). Left: loss falls with one recipe and two list sources, broken copies.
- test_loss_falls.py: 1 passed in 76.17s (one recipe and code; pipeline and graph lists x 150 M and 0.6 B toys; 160
  steps each: loss 34.8/38.0/12.9/13.1 -> 0.024/0.012/0.008/0.015; right-wrong score gap 0 -> 15.2/16.8/15.4/14.5).
  First run at 24 steps: the loss fell 34.8 -> 8.5 by a constant shift only (gap 0.02): too few steps for a random
  toy, so the passes went from 6 to 40 and the gap check kept. Left: broken copies, two-pass reading, notes.
