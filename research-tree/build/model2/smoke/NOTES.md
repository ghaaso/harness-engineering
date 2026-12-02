# mb-SMOKE notes (plan rows C56, C59; spec M6, M9, M15)

Copy `C:/model-build/units/mb-SMOKE`, branch `mb/u/mb-SMOKE`. Scratch `C:/model-build/target-mb-SMOKE/`. Tests through the
lane, network off, `d2-embed-gpu:4`, one container at a time.

## Progress (as the work went)
- test_smoke_line_format.py: 35 passed (efb0dc93). Broken copy (loss_at check dropped): 3 failed, 32 passed. Left: shuffle
  test, whole-path test, card run, notes.
