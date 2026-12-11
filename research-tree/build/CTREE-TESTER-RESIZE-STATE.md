# Session tree tester: resized jobs, runner repair, one donor to its first compaction

Session b724b70d
Cap 100 M tokens (the owner, 2026-12-11 about 14:40, to "cap: ... Run it with a cap of 100 M?": "Yes, 100 M")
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
