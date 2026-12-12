# pv-view-2: hand-back

Done (commit becba46a): `planview/draw.rs` draws a screen into the flat list and gives the state the checks read. `glue/src/planview.rs` has plan_update, plan_open and plan_state. `glue/js/planview.js` has the overlay, the breadcrumb, Up, the two zoom buttons and `__tool.plan`; P opens the picked sessions. C-081 to C-086 are in run.mjs (its 11 tests pass). Clippy -D warnings is clean.

Tests: picture `planview::draw` 7 of 7 (not re-run after the last change). Glue: 4 of 5. Checked by pv-plan.mjs, C-081, 082, 083 and 086 pass. C-084 fails (17 differences in step status and name). C-085 fails (143: the reader keeps command descriptions, not command lines). No skeleton existed.

Not done: no `pub mod planview;` in glue lib.rs (that edit was refused), so the Wasm has no plan view. No /plan.json route. l2-glue-2 has not landed, so no screenshots and no ready file.

Refusal: "FM-06: the last cargo test runs left 1, 1, 1 errors, two runs in a row without fewer; stop and report".

Tokens: 11.02 M (limit 7.2 M), 71 calls.
