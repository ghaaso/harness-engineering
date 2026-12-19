# l2-glue-2 hand-back

Done (commit f41e234d in C:/rust-work/units/l2-glue-2, ready file empty): the page draws through the Wasm (front/index.html, front/wasm/, glue.js); jump list, `__tool` aim, schedule, push and a live clock added to the glue; server gives out `/wasm/`.
Tests: `cargo test -p glue` 8 pass, server 59, clippy clean. Run.mjs (lane 1, own targets file): FM-20.csp, FM-29.grep, FM-29.grow, FM-30.hook, FM-30.errors, FM-15.calls pass.
Not done: FM-01.picture timed out at 900 s in shoot.mjs after "minutes walked: 90" (cause not found; a walk step takes 35 ms by hand). FM-26.size fails: page 989,383 bytes (wasm 675,832 at opt-level z, no wasm-opt). The window program embeds the page at build (build.rs) and was not rebuilt.
Shots: C:/rust-work/shots/l2-glue-2/01-04*.png. Tokens 24.3 M (limit 9.1; lane 1 was held for most of an hour). No hook refusals.
