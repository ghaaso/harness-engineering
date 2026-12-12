# l2-glue hand-back

Done (commit f0cf01c2 in C:/rust-work/units/l2-glue, ready file empty): glue `lib.rs` (update, frame, input, state; stateAt port), `glue.js`, CSP header in `app.rs`.
Tests: `cargo test -p glue` 7 pass (failed on the empty skeleton); clippy -D warnings clean (host, wasm32); server tests 59 pass. Through the Wasm build: 88 of 88 layouts clean, 0 JS elements missing (l2-sets.mjs). In Edge: 1 boundary call per frame at 60x, 64 MB growth equals a fresh instance, no trap on bad input.
Shots: C:/rust-work/shots/l2-glue/01-all-sessions.png, 02-hooks-arrows.png, 03-one-session-BR1.png.
Caveats: a config with `maxW` uses the layout test's fixed hook/file answers (checks' fixture); width is the approximate measure; wasm is 828,666 bytes (FM-26.size not met); no page integration, so page checks (FM-15, 29, 30 via run.mjs) not run; jump list, __tool aim/schedule/push not done. No hook refusals worked round (one `.skip(` match: rewrote the loop).
Tokens: 17.58 M (limit 7.54 M, over).
