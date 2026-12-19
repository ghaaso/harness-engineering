# l2-checks-1 hand-back

**Done:** `checks/l2-sets.mjs` is built: layoutInputs, opsOfJsLayout, opsOfDrawList (decoder of the draw.rs format, errors carry their place), elementsOfOps, missingElements, cleanOf, wasmLayouts, timeLayouts, and the command line. Added a hand-encoded draw-list test to `l2-sets.test.mjs`. Committed d7f2e97c on `u/l2-checks-1`.

**Tests:** `node --test .../l2-sets.test.mjs`: 7 of 7 pass. All 7 failed on the skeleton first. `--time` gives 88 configurations × 5 runs; JS median 23.6 ms over all 88.

**Not done:** wasmLayouts has not been run, because no Wasm build exists yet. The contract it expects is in the file header: update once, then input("set") and frame per configuration; frame returns three [place, length] pairs; state() gives strings and width. l2-glue must match it, or l2-checks-3 must change it. The real proof is FM-01.picture at G2.

**Hook refusals:** "migration gate (floors and done): this command may write checks/l2-sets.test.mjs; change the floor check with Write or Edit, so the hook can see that no check id is dropped." I redid the edit with Edit.

**Tokens:** 1.63 M, 30 calls.
