# fp-P1 hand-back (step 5.9)

**Done:** `box_level` in `layout/boxes.rs`, committed 65440468 in C:/rust-work/units/fp-P1. Boxes come from recorded starters only. A starter that is worked out, not known or not on show is its own root, with no line from him. Loops are cut, so no session is lost. Finished boxes fold past 4 (I4), and `waits_inside` covers every wait (I2).

**Tests:** `fp_boxes` 15 of 15 pass. The expected boxes come from JS on facts.json, top level plus 2 levels down; the planted cases are included. Clippy `-D warnings` passes for the host and for wasm32; the format check passes.

**Type change needed (FM-06):** the page input has no take-overs. Until then `box_level` puts every holder at the root. `box_level_with(.., &[TookOver], ..)` takes them now. Needed: a take-over field in `SessionState`.

**Not done:** no ready file. fp-B2 and fp-B3 have not landed yet. I stopped waiting: calls 51 of 45, tokens 5.18 M of 3.77 M.

## Finish

Merged `build` (with fp-B2 and fp-B3 landed) into u/fp-P1 at 113d8cea. The merge was clean, with no conflicts. `fp_boxes` passes 15 of 15. Its expected boxes are pasted from JS on facts.json, which the merge did not touch. Clippy `-D warnings` on `picture` passes for the host (all targets) and for wasm32. I took no screenshot: the row's tests do not drive the page. The empty ready file is written.

Open, for other units: the take-over field in the page input. Until then `box_level` keeps holders at the root. Wiring `box_level_with` (input.rs, glue) is fp-C3's.

Tokens: 0.47 M, 13 calls.
