# mb-GMODEL notes (plan rows C35 to C43; spec M3, M6, M7, M11, M14; learning N, RK section 7)

Kept in this unit's own folder, not the copy's root. Copy `C:/model-build/units/mb-GMODEL`, branch `mb/u/mb-GMODEL`,
cut from `mb/land` at 8a938f8a (`kit-unit start`, exit 0). Paths owned: `research-tree/build/model2/filefind/graph/model/`,
`research-tree/build/model2/tests/graph_model/`. Scratch: `C:/model-build/target-mb-GMODEL/`.

## Read before code (2 Dec 2026)

OVERRIDES.md; the five skills (reference only); MODEL-BUILD-UNIT.md; the row; MECHANISMS-NEURAL.md and
MECHANISMS-RANKING.md in full; LANDING-NOTES.md; the owner's words (MODEL-BUILD-STATE.md, his word of 10:15 UTC;
DATA-CONTRACT-STATE.md); spec M3, M6, M7, M11, M14, and the lines of M1 (link kinds, forms, offset) and M9 (weights)
that M11 points at; INVENTORY C33 to C43; GTH 8-47; MH M7; A7.c.1 (the loss); the "Handed back" sections of mb-GCOL,
mb-ROWS (point 9) and mb-TRAIN. Image d2-embed-gpu:4: torch 2.15.0+cu132, torch_geometric 2.8.1, hypothesis 6.170.27,
pytest 9.2.0, numpy 2.4.6.

## Progress (as the work went)

- Built `config.py`, `batch.py`, `layers.py`, `hybrid.py`, `loss.py`, `jobs.py`; `test_correction_zero_baseline.py`
  passes through the lane (23 passed). Left: the other six row tests, the loss test, broken copies, notes.
- `test_gate_rest_exact_count.py` passes (5 passed); its fixture is integer-valued because a matrix product gives rows
  of identical real inputs that differ in the last bit. Left: five row tests, the loss test, broken copies.
- `test_permutation_padding_invariance.py` passes (10 passed; Hypothesis permutations and paddings, three forms).
  Left: arms, masked hybrid = model B, sum not mean, quarter jobs, the loss test, broken copies.
- `test_masked_hybrid_equals_model_b.py` passes (3 passed: both masks against literal matrices; forced hybrid equals
  model B; model B's weights zero exactly on candidate pairs). Left: arms, sum not mean, quarter jobs, loss, broken copies.
- `test_sum_not_mean.py` passes (4 passed). Left: arms, quarter jobs, the loss test, broken copies, final notes.
- `test_arms_switch_off.py` passes (15 passed: four removal arms three ways each, kinds merged three ways, the big
  form). Left: the quarter jobs test, the loss test, broken copies, final notes.
- `test_quarter_reference_job.py` passes (14 passed). All seven row tests now exist. Left: the loss test (RK 7 points
  1 and 3), broken copies, the final run of the row's seven commands, notes.
- `test_loss_right_files_and_weights.py` (not a row test; RK 7 points 1 and 3) passes (5 passed). Left: broken copies,
  the final run of the row's seven commands, notes.
