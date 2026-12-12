# fp-N4: hand-back
Cause, confirmed: judgeLayouts sits in fm-more.mjs, not l2-page.mjs as the row says. I changed judgeLayouts only and renewed fm-more.mjs's hash line; l2-page.mjs is untouched. RETIRED's "tree furniture" class takes `node you` out of parity, and no property check stood in for it, so dropping it changed nothing.
Repair (copy C:/rust-work/units/fp-N4, commit 8254d9b7): a new check, Required. A retired class still loses an element's place, but no longer its presence. Any retired element that the approved picture's sets (view 0, 16 layouts) draw in every layout must also be in the Wasm layout. The rule only adds failures (FM-02). The only element it reaches is `node you`; all 34 layouts it fails are Wasm sets that are empty.
Before: FM-01.breakit FAIL (missed: node you); C-021 FAIL, 205 things in 68 states. After: FM-01.breakit PASS; C-021 the same.
Tokens: 2.80 M, 44 calls.
