# ts-W1 hand-back
Done. Cause: a screen opened by its address was drawn at start, before the live data arrived; on arrival only the head was refreshed, so the screen stayed "not known". Fix: `router.start(text, ready)` and a new `router.arrived()` (screens.js) redraw the screen once at its place and arguments; index.html calls it after the first data (loadLive) and passes ready = data already there.
Tests: two new fail-first tests in screens.test.mjs (failed: `arrived` missing; pass now). screens + page-parses: 35 pass. Cargo glue suite (the row's skips): all pass; fmt ok.
Commit 420990f5 on u/ts-W1; ready file written, landing awaited (see below).
Not done: no browser run by address on a real page; the deliverable exe is built by the closing run, not by me.
Refusals: none. Nothing rests on his set-up.
Tokens: about 0.6 M.
