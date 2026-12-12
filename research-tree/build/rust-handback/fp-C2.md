# fp-C2 hand-back
Done, committed in C:/rust-work/units/fp-C2 (43afc241): camera.rs gains pick_anchor, anchored_scroll, kept_scroll, screen_pt, scrolls_sideways; glue.js no longer sets scrollTop = 0, anchors on the box he acted on (else first in view), puts view/open/place in the address (#v,o,p,y,x, restored on load), gives every box tabindex, role=button, aria-label, opens detail on keyboard focus and Enter/Space.
Tests: cargo test -p picture logic::camera 5 passed (4 new, old oracle case passes); clippy clean; rustfmt clean; node --check glue.js ok.
Not done: C-091 and C-094 do not exist yet (fp-B4; run.mjs: "no such check"); camera.json remade by fp-F1b is not landed, so no merge and NO ready file written (waits on fp-F1b in _landed). N5/N13 start-state use of G.set keys level/open/history is untested in a browser. No refusals except a scratchpad write by the unit gate (U3), not worked round.
Tokens: calls 20, 1.11 M.

## Finish
Merged build at 6ed7e938 with no conflict. cargo test -p picture logic::camera: 5 passed. clippy -D warnings on picture (all targets): clean. C-091 and C-094 still FAIL, but only because they drive today's page or the old prebuilt build exe (target-l2-fix-layout), neither of which holds this glue.js. They need the app and its front rebuilt from the landed units. That is for the assembly step, and I did not run it. The N5/N13 start-state keys are still untested in a browser. Ready file written, empty. Tokens: calls 10, 0.27 M this finish.
