# Rust move: is it on track? (review, 2026-12-01 ~02:30 local, session 12a7542f)

Asked by the owner: "I need a proper review of whether we're even on the right track or not, or we're just wasting
around here and there." The page shown to him is built from this file.

## Verdict
The building is nearly done and went fast; proving it is stuck; the coordination and our own rules around the building
cost about as much as the building. Keep the work; run the rest as one short chain under one coordinator.

## Where it stands (2026-11-30 21:24 UTC)
- 45 pieces landed on `build` between 18:39 and 21:08 UTC (all of level 3, all of level 1, level 2 but glue, pv-view-2,
  l2-checks-3). 15,684 lines of Rust against 131,647 bytes of today's JavaScript.
- No level has passed its gate. Level 1's gate failed (C-006/C-011 frame 20.8 vs 16.8 ms, C-008 file pane, C-004/C-013
  page-run timeout, C-024, C-027/C-029) and its driver crashed; it ran on an exe of 25 Nov. Level 3's gate crashed on the
  same driver fault. l1-repair fixed the crash; l1-gate-2 (fresh build, then level 1 in full) and l2-glue are running.

## Tokens (count-session.mjs: input + cache creation + cache read + output, once per message id)
| Phase | Sessions | Coordinators M | Helpers M | Total M |
|---|---|---|---|---|
| Level 1, 24-30 Nov | c448ee79, cf4dea8a | 61.3 | 68.7 | 130.0 |
| Planning the parallel run | 5fad4d6f | 14.2 | 0 | 14.2 |
| Preparation and base | d6598278, dfb5b020 | 35.2 | 51.1 | 86.3 |
| Building, 45 pieces | 12a7542f | 18.7 | 92.6 | 111.3 |
| Gates, repairs, five hand-overs | 7ae00e7b, b4e7d1cc, 7419dcf6, c067b694, ee9c7688 | 70.2 | 60.7 | 130.9 |
| **All** | 11 coordinators | **199.6 (42 %)** | **273.1** | **472.7** |

Planned: 264 M expected for the three levels (95 + 83 + 86, PLAN.md), caps 397 M. Weekly meter: 13 % all models since
the reset of 2026-11-30 (includes his other work). Not counted: the preparation before 2026-11-24 and session 5ecfacc6.

## Why it costs this much (measured or seen in the hand-backs)
1. Coordinator re-reads: 11 coordinators, 1,100 coordinator calls at 123-238 K tokens each. In the gate and repair phase
   five coordinators in about two hours spent 70 M against 61 M of work. The record already named the long coordinator
   window as the main sink (TOKEN-BOTTLENECK-2026-11.md; t1-0403: fewer parent wakes first); the run cut helper costs and
   not coordinator wakes.
2. Our own rules stopping correct work: the FM-06 loop rule stopped six builders (fixed on r58-0044); r57-only owner ids
   (r58-0040); "step X.Y" and the basis format refused all 20 starts once; harmless text refused three times (`.skip(`,
   a `$` redirect, interpreter plus write); an empty "no change" unit could not be recorded and blocked l2-glue; l1-repair
   refused under row 1.6 (r58-0043). Each cost a coordinator round or a repair helper, most a question to him. No
   hand-back relayed by this session shows a hook catching a fault the tests would have missed (not checked beyond them).
3. The gate is not yet trustworthy: it crashed midway, it ran on a six-day-old build, its baseline lacks 3 of 13
   measures, and the lander lands a gate unit whatever its verdict.
4. Builders ran 2 to 4 times their row limits (level 3 rows ~1.3-2.6 M, actual 3.1-10.2 M; l1-repair 7.65 M on 2.6 M).

## Time
Plan: about 2 hours from the top's first message (RUST-RUN.md section 2). Seen: about 4 h 40 min of planning and
preparation (14:00 to 18:39 UTC) before the base landed; building 18:39 to 20:20 (as designed); gates and repairs since,
no level passed.

## What changes for the rest (derived, not tested)
- The rest is a chain (fresh build, gate, fix, gate), not parallel work: one coordinator, one helper at a time, no
  hand-over chain. Estimate: running work ~20 M, three gates ~23 M (6.5 + 6.5 + 10.6, PLAN.md), repairs of the known
  level 1 gaps 15-25 M, one coordinator ~15 M: about 75-85 M, about 3 points of the week at the 26 M a point seen since
  the reset.
- The gate first: fresh build (running), the lander refuses to count a failed gate as landed, then the three gates back
  to back.
- No new rules during the run; the three that refuse harmless text fixed or set to warn, on his approve:.
