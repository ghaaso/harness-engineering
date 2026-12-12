# fp-M4 hand-back (commit 209db059 in C:/rust-work/units/fp-M4)

Cause: not the camera. At 800 x 600 and 600 x 800 the camera is fine (scale 0.95, 0 sideways, You and the count reached). C-094 fails because the replay has no known waiting box: status "not known" on every box, "0 sessions wait for you" (S1, fp-M2). It stays red until fp-M2 lands.
Changed (what the row names): camera.rs first_scroll (first view starts lower only if the first waiting box would lie below the stage, keeps You when both fit, never sideways), mirrored in glue.js's first camera (waits from the counts read, once). Not seen on a page: no wait exists in the replay.
Tests: fp_first_view 4/4; picture lib 165; clippy -D warnings, fmt clean. Break-it: first_scroll returning the top fails the main test.
C-094 run twice: red as above before and after, same page (shots in finish-shots/fp-M4/). Open: rerun C-094 after fp-M2; waits inside a holder box are not found (only s:<tag> boxes). Wasm pair unchanged. Tokens tokens 7.45 M.
