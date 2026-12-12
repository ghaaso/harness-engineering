# l2-logic-camera hand-back

Done: camera.rs written (pad, max_width, fit_cam, next_cam, moved, pic_pt from app.js); committed c20da8a8 on u/l2-logic-camera.
Tests: the oracle test failed on the skeleton, then passed (1 passed) with my code. After that, clippy flagged float_cmp on two `!=` in `moved` (and an unused import in jump.rs, not mine); I changed them to `total_cmp(..).is_ne()` and ran rustfmt. That last change is NOT re-tested: not re-run, clippy clean not confirmed.
Not done: re-run of test and clippy; the ready file is NOT written (unverified).
Hook refusal, word for word: "migration gate (FM-06): FM-06: the last cargo runs left 0, 4, 4 errors, two runs in a row without fewer; stop and report, a restart from the brief with the error added beats more repair." (The 4 errors counted: 3 clippy errors in the picture crate, two in my file, one in jump.rs.)
Tokens: 0.71 M, 21 calls.
