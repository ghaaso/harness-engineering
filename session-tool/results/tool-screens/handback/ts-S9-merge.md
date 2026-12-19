# ts-S9 merge and landing (2026-12-08)

`build` merged into u/ts-S9 (commit 2b558bc5). Conflicts only in glue/js/screens.js and screens.test.mjs.
BUILT = now, session, question, stop, older, away, handover, tree. The test asserts refused, tokens, find are not built; away, handover, older, tree are.
Row tests run in full through kit-queue: fmt, picture, glue, clippy (-D warnings) all exit 0; the three node tests pass (36).
Landed: C:/rust-work/units/_landed/ts-S9 (lander log: result landed, exit 0). The old _failed/ts-S9 marker is kept.
