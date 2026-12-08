# ts-F7 hand-back
Done: with screens.js loaded the page sets `body.scr`, and `#pages` (Now/History), `#levels` (All sessions/Hooks, Narrower, where), `#jumpb` and `#clock` are not drawn; one Now remains (the screens head, which carries Now, Hand over and the other screens). The failure chip names sessions by title (`failFacts`; "a session" if none), not tag; it still opens by tag.
Tests: new `glue/js/head.test.mjs` (3 tests; static page read plus `failFacts` run in vm, no browser): 3 fail on 4afd394a, pass after; with screens.test.mjs and page-parses.test.mjs 31 pass.
Commit 82bca75a on u/ts-F7; landed (`_landed/ts-F7`).
Not carried by the screens head (hidden, not replaced): History page switch, All sessions/Hooks switch, Narrower, Jump (`/`), the clock, the "One session: x" place text. Their code and keys still run; only the buttons are gone. Wiring any back needs the owner's call.
Not looked at in a browser (static check only). Refusal met: one FM-05 on a stray stash-list command of mine (stopped, not worked round). Nothing rests on his set-up.
Tokens: about 1.0 M.
