# Session tree tester: resized jobs, runner repair, one donor to its first compaction

Session b724b70d
Cap 100 M tokens (the owner, 2026-12-11 about 14:40, to "cap: ... Run it with a cap of 100 M?": "Yes, 100 M")
Cap raised: 41 M more for the donor run D1 alone (the owner, 2026-12-11, to "cap: ... Allow 41 M more for that run alone, with job two's proof left for stage 1?": "Yes, 41 M more"). D1 counted from its start; stopped at 41 M.
His go: "go" (11 December, typed in session ccfa6728, relayed); the cap question and his answer in session b724b70d.
His words for the tester: `research-tree/build/briefs/CTREE-TESTER-STAGE-0-2026-12-11.md`, "His words"; they outrank
this file and the plan. Plan (passed, never edited): `docs/program/hypotheses/CONTEXT-TREE-TESTER-HYPOTHESIS-2026-12-11.md`.
Stage 0's state and result: `CTREE-TESTER-BUILD-STATE.md`, `ctree-tester/STAGE-0-RESULT.md`.
Deliverable: `research-tree/build/ctree-tester/RESIZE-RESULT.md` (last line DONE).

## Units (priced from stage 0's counted units)

| unit | kind, model | output | expected M | limit M |
|---|---|---|---|---|
| RJ1 job one resized, proved | build, Sonnet | `ctree-tester/jobs/job1r/` (BUILT.md, PROVING.md) | 13.8 (J1 5.6 + V1 8.2) | 18 |
| RJ2 job two resized, proved | build, Sonnet | `ctree-tester/jobs/job2r/` (BUILT.md, PROVING.md) | 23.3 (J2 13.4 + V2 9.9) | 30 |
| RR runner: entries with no place on the map; stop after the first compaction; window guard | build-invariant, Opus | `ctree-tester/runner/` (REPAIR-2.md) | 4 | 8 |
| D1 one donor, job1r, ABC, to its first compaction, copies at the last point before it | the runner, Opus | `C:/ctt-runs/stage1-pre/` | 33 (25 to 41) | 41 |
| this session | orchestrate, Opus | state, result, page | 6 | |

Stage 0's jobs stay as they are: they are the shake-down's record. Waves: RJ1, RJ2, RR at once; D1 after RJ1 and RR.

## Log

- 14:44 meter: weekly all models 42 %, Fable 50 % (no 5-hour line shown). Window of b724b70d 197 K.
- 14:45 wave 1 started: RJ1 (Sonnet, limit 18 M), RJ2 (Sonnet, limit 30 M), RR (Opus, limit 8 M). D1 waits on RJ1 and RR.
- 15:06 RR done (runner/REPAIR-2.md; tests 49 of 49; compaction found by the platform's marker, guard at a second call past 400 K, auto copy point picks A6 at 35 K a step; Haiku 1.17 M). DEPARTURES 41 to 43 added. Waiting on RJ1 for D1.
- RJ1 done (job1r: 21 steps, 82 checks proved in three orders, judge self-test passed); committed 356f03e9.
- Meter after RJ1: weekly all models 51 %, Fable 61 %. Count since the cap (09:43:14Z), once per message id, cache reads in full:
  RJ2 87.4 M (230 calls, peak window 616 K), RJ1 50.7 M (158 calls, peak 454 K), RR 12.5 M (76 calls, peak 261 K), this session 3.9 M: 154.4 M of the 100 M cap.
  Cause: the limits were set in tokens from expected work, not in tool calls; the helpers' windows grew to 450 to 620 K and every call re-read them (97 % cache reads). The same mistake as the memory note on helper step limits.
- RJ2 stopped at once (cap passed). job2r: built (BUILT.md, 1,091 files), not proved (no PROVING.md); left on disk, not committed.
- D1 not started. Asked the owner "cap:" for a new cap covering the donor run alone (about 33 M, limit 41 M); job two's proving waits for stage 1.
- D1 done 13:13 (exit 0, 98 min, 39.7 M): the donor summarised in C5 at 374 K (window 364 K -> 38 K); growth 18.3 K a step; copies at C3 (fill 317 K). Rules check void (one F3 slip fails every later step); leak hits all the fresh hook's own path. Whole piece since the cap: 198 M.
- RESIZE-RESULT.md written (DONE); records r58-0124, r58-0607, r58-0608. Piece finished; stage 1 needs the two judge repairs, job two's proof and its own yes and cap.
- Owner's page: https://claude.ai/artifact/3SiU1yVMgGakZFrmUGNwN8
