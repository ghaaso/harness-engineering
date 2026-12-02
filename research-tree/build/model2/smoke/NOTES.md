# mb-SMOKE notes (plan rows C56, C59; spec M6, M9, M15)

Copy `C:/model-build/units/mb-SMOKE`, branch `mb/u/mb-SMOKE`. Scratch `C:/model-build/target-mb-SMOKE/`. Tests through the
lane, network off, `d2-embed-gpu:4`, one container at a time.

## Progress (as the work went)
- test_smoke_line_format.py: 35 passed (efb0dc93). Broken copy (loss_at check dropped): 3 failed, 32 passed. Left: shuffle
  test, whole-path test, card run, notes.
- test_shuffle_falls_to_chance_cpu.py: 5 passed (world: 10 training repositories x 60 questions, 16 held-out repositories x
  6; true answers 0.9583 [0.9246, 0.9921], shuffled 0.1667 [0.1058, 0.2276] against uniform level 1/6 and popularity level
  0.2289; identity shuffle as broken copy: 2 failed, 3 passed). Left: card run, notes.
- test_fixture_whole_path_cpu.py: 6 passed (rows -> retriever job cut at step 12, resumed from checkpoint-10, weights equal
  to the unbroken run, relative difference 0.0; scorer; SMOKE line; end check; resume-ignored broken copy: 1 failed, 5
  passed). Left: card run, notes.
