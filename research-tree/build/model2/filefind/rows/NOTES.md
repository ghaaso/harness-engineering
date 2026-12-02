# mb-ROWS notes (the rows written once; plan rows C64, C19, C60; spec M1, M4, M5, M8, M9, M11, M13)

Kept in this unit's own folder (not the copy's root). Written as the work went; the last line is written last.
Copy `C:/model-build/units/mb-ROWS`, branch `mb/u/mb-ROWS`, cut from `mb/land` at 3f57d33c. Scratch:
`C:/model-build/target-mb-ROWS/`. Tests through the lane, network off, `d2-embed-gpu:4`, one container at a time.

## Progress
- test_time_cut_stored_rows.py: 4 passed in 2.61s (stand-in pass: stored commit facts reachable and before the
  moment, by git and by the history's own times; the planted token in no table or decoded shard; the leak test
  reports a planted later commit and a wrong date; I3/1 moved back to 2025-04-05: r1x and r2x cut, 9 commits kept).
  Left: the other four test files, broken copies, notes.
- test_no_negative_from_named_files.py: 8 passed in 4.72s (the four guard sets of I1/1, I2/1, C2/1, C2/2 by hand;
  no stored retriever, reader or linear wrong row of a guarded file; valid group reads no later history; property
  test over 200 random pools; linear rows keep their files). Left: probabilities, shards, orders, broken copies.
- test_sampled_rows_probability.py: 6 passed in 2.95s (stored retriever p = 7 / pool or 1, reader p = 12 / wrong
  spans of the list by the definitions, linear pi; shard log p equals the table's; hand-worked 0.7, 0.6, 200/420;
  inclusion rates at p over 4,000 draws for every item). Left: shards, orders, broken copies.
- test_shard_roundtrip.py: 6 passed in 3.23s (tables read back equal the rows written; retriever shard ids equal the
  tokens of the texts, padded; linear shard codes equal a plain count of edges at or below each value; codes by hand;
  a validation pass coded with the training edges; two writes equal; a second write refused). The edge rule was
  changed once on the way to the empirical quantile (interpolated edges gave 87 codes to a flag column).
  Left: orders, broken copies, notes.
- test_example_orders_weights.py: 4 passed in 1.41s (both orders written and read back, every training question once
  in each, the hand-worked weights 1/4, 1/4, 1/2, 1/3 x3, 1/2 x2 and kind totals 1; reproduced from the seed;
  precedence shares 2/3, 0.6, 1/2 and first place 1/6 over 3,000 seeds; zero, missing or repeated weights refused).
  Left: broken copies, the row's five commands as written, notes, ready marker.
