# l2-fix-wasm-pair hand-back
Done, commit 68ea89b6, ready file written.
Cause fixed: the pair predated the plan-view fix and kept the name section. Rebuilt (wasm32 release, wasm-bindgen 0.2.130, --target web --no-typescript --remove-name-section). Two regenerations are byte-identical. `skip_jsdoc` does not drop the doc text, so I reworded the doc comment at glue/src/lib.rs ("measured links" to "links between them"); picture.js holds no "measure".
Oracle: run.mjs --only C-047 cannot run here (targets.json installedDir C:/rust-work/install-test-l2 absent). I ran the C-047 body on a scratch folder holding the pair: part e passes. Still failing, not in this row: b (picture.js counts as a source file) and c (a "C:\Users\User" path inside picture_bg.wasm, likely a build path).
Tests: glue planview 5 pass. Clippy not run.
No hook refused anything.
