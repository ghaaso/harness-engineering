Session 1d048803
Cap 55 M tokens

# State: the seven measurements that run on this PC (11 December 2026)

Task: rows M2, M13, M17, M24 (no model calls), then M25, M26, M27 (requests on the owner's account) of
`research-tree/build/units/kit-fields/MEASUREMENTS.md`. Deliverable: `research-tree/build/units/kit-fields/MEASURED-HERE.md`.
Programs: `kit-sandbox/scripts/v2/formula/fields/HERE/`. Outputs: `kit-sandbox/runs2/formula/fields/HERE/`.

## Where it stands (updated as work goes on)

- M2: done (`m2-reach-per-test.json`).
- M17: run (`m17-copy-seconds.json` when finished).
- M24: documentation fetched 2026-12-11 into `runs2/formula/fields/HERE/m24-docs/`.
- M13: driver written (`m13-driver.mjs`), run in containers with the network off; stops starting new changes at 7.5 h.
- Part 2: not started. Needs his yes to a question starting "approve:". Way of sending: `claude -p` one process a request
  with the CLI of this app (its binary is logged in to the owner's plan); `req-lab.mjs`.
- Usage meter before anything: weekly all models 52 %, weekly Fable 64 %, no five-hour reading shown (read 11 Dec).

## M13 pause (11 Dec, asked by the coordinating session 098f62e2)

- Asked to hold M13 and start nothing heavy until `KIT-UNITS-TEST-STATE.md` holds a line beginning `Timed stages done`.
- Hono finished (20 changes) before the request. Core had 8 of 20 changes written and Black 3 of 20 (second attempt, window of the newest 70 candidates, `SPAN=70`) when the request came.
- `stop-after-current.mjs` ends each driver once its running change has been written; a change just begun is discarded
  (never written). Resume: `node m13-driver.mjs core 20 7.5` and `SPAN=70 node m13-driver.mjs black 20 7.5` (finished changes are skipped).
- First attempt of Black (evenly spread over 600 commits) is invalid: older commits' test setup fails on the image's
  pytest (`config.inicfg` removed), so P and S both error; kept in `m13-black-first-attempt-invalid/`.
- Part 2: the coordinating session relayed the owner's yes ("i approve go for the test things ..."); a relayed yes is not his word to me, so I still put the "approve:" question to him before the first request, and message the coordinating session and wait for its word.
- Resumed 11 Dec ~13:07 UTC after the line 'Timed stages done 2026-12-11T13:06:37Z'. Cut short: one Black change (begun, discarded, redone); the Core change running at the stop ended and was written.
- 11 Dec ~14:20 UTC: owner's yes (cap raised to 80 M) and the coordinator's word received; part 2 starts with one calibration request. Meter before: weekly all models 60 %, Fable 74 %.
- 11 Dec 14:40 UTC: part 2 done (M25 2,866 requests, M26 498+176, 32.4 M counted tokens, none refused). Deliverable written. PART 2 DONE.
