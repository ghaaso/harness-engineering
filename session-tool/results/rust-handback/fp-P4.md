fp-P4: built and committed in C:/rust-work/units/fp-P4 (e4c663d7), NOT ready: no `_ready/fp-P4` file, because fp-P1, P2, P3 and fp-F1b are not in `_landed/` (their copies had only just started). On landing, merge `build` into the copy, rerun the tests, write the ready file.

Done (mod.rs, wall.rs only): view 0 draws one block "Hooks, read <time>" with refused and failed counts (worked out, dashed underline), age line, stale or unknown drawn dashed; every hook anchor is the block's, so R-004 arrows go to it. Header gains path back (N11), waits as `s:<tag>` paths (I2), source ages (I3); `layout_picture_with(ctx, mem, &Readings)`. The state fallback is gone ("not known").

Tests: picture lib 87 pass; clippy clean. layout_hooks and layout_whole differ from draw.js only in the 16 level-0 layouts (expected until fp-F1b's remade sets); levels 1 to 3 equal.

Needs others: glue passes Readings and `all` act (C3/C1a); `say` is a no-op until P5.

Tokens: 6.97 M of 5.03 M limit (over), 63 calls.

## Finish
Merged build (including fp-B2, fp-B3, fp-P1) at 328516bf in the copy. Clippy -D warnings clean on picture. layout_hooks and layout_whole still fail only on the 16 level-0 layouts (0, 4, ..., 60), where the block, header path, waits and ages differ from the old draw.js; levels 1 to 3 and the 24 later layouts equal. The Rust tests still compare to the old input.json; the remade fp-*.json sets have no Rust test yet (fp-F1b's job), so these two fail until it wires them. Ready file written (empty). Open for others: glue passes Readings and the "all" act (fp-C3). Tokens: 0.43 M, 15 calls.
