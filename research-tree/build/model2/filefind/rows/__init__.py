"""The rows written once (unit mb-ROWS; plan rows C64, C19, C60; spec M1, M4, M5, M8, M9, M11, M13).

guard:    M13 point 1, what is never a negative (the training group's guard reads later history; M13 point 6)
draw:     the sampled rows with their probabilities: retriever (7 of a pool), readers (12 of the list), linear stage
timecut:  the time cut where rows are written, the hybrid's commit tokens, the leak test on stored rows
content:  one reader content per item, cut once on the 150 M tokenizer's measure; the anchor and facts-dropped draws
order:    the two example orders, drawn with the training weights, the weights written into them
codes:    8-bit codes per column, edges fitted on the training group only
store:    the tables and the pre-tokenized shards, written once and read back
prepare:  one pass in time per repository: replay, cut, store, labels, guard; then the question's rows
"""
from .guard import GROUPS, Guard, LaterEvent, RowsError, guard, later_history, patch_paths  # noqa: F401
