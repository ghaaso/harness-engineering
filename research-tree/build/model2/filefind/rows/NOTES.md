# mb-ROWS notes (the rows written once; plan rows C64, C19, C60; spec M1, M4, M5, M8, M9, M11, M13)

Kept in this unit's own folder (not the copy's root). Written as the work went; the last line is written last.
Copy `C:/model-build/units/mb-ROWS`, branch `mb/u/mb-ROWS`, cut from `mb/land` at 3f57d33c. Scratch:
`C:/model-build/target-mb-ROWS/`. Tests through the lane, network off, `d2-embed-gpu:4`, one container at a time.

## Progress
- test_time_cut_stored_rows.py: 4 passed in 2.61s (stand-in pass: stored commit facts reachable and before the
  moment, by git and by the history's own times; the planted token in no table or decoded shard; the leak test
  reports a planted later commit and a wrong date; I3/1 moved back to 2025-04-05: r1x and r2x cut, 9 commits kept).
  Left: the other four test files, broken copies, notes.
