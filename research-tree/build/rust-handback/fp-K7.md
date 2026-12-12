# fp-K7 hand-back (stopped, FM-06)

Cause confirmed: lines.rs drew bare paths (glue tagEnds guessed ends); draw_waiting drew the dashed line to him through RMTA/FPCA; the hook stem was a grey line down through the box below (ISFT).
Changed, uncommitted in C:/rust-work/units/fp-K7: draw.rs Attr DataFrom 26, DataTo 27; lines.rs: each line one path box to box with data-from/data-to (you, s:TAG, h:ID), routed round boxes it does not join; no waiting line (draw_waiting empty; its call in mod.rs is K4's file); hook stem inside the coloured hook line.
Tests: lib 150/150 (six new B5 tests), fp_say 14/14; layout_lines 1/3: fp-input.json layout 4, box 75389c8e gets no line: the router's two-leg shape finds no clear route. Three runs, same count: stopped. Not run: clippy, break-it, screenshots. No commit, no ready file.
Open: a grid router (orthogonal visibility graph, Dijkstra with bend cost). Until K6 lands, build's glue.js rejects codes 26 and 27.
Tokens: 7.59 M (limit 6 M).

## Second helper (stopped at the 5.5 M line; 6.0 M used)

Second cause: obstacles() took the hooks as boxes whenever the wall was on; on the first page they have no place (0, 0, no width) and the drawn block was never a box. That boxed in DSCW.
Changed, uncommitted (lines.rs): orthogonal visibility grid, Dijkstra with bend cost, channel centring; designed shapes first; no route: straight line, class "unrouted"; first page: the block is the box.
Tests: lib 155/155 (5 new), layout_lines 3/3, fp_say 14/14, clippy -D warnings and fmt clean; no fixture line unrouted.
Left: merge build, break-it, commit, ready file.

## Finish

Router committed (d333abf8); build merged clean at c658f77e. Lib 165/165, layout_lines 3/3, fp_say 14/14; clippy -D warnings, fmt clean. Break-it: build's lines.rs with the new tests (plus its UNROUTED name): 12 of 16 fail, all three B5 among them; restored, status clean. Ready file written. Open: none here. Tokens 1.45 M.
