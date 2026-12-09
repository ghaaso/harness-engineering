# Session tool repair: the wrap-up (state)

Written 2026-12-09 22:2x UTC (clock read 22:19) by the top session of the wrap-up (Fable).

Session 16aaf28f

**His words, unedited, which outrank this file:** "rap up the session tool repair from the last section of that brief."
(2026-12-09, typed to this session.) The brief is `research-tree/build/briefs/TOOL-REVIEW-2026-12-07.md`; its last
section, "STATE AT THE CLEARING OF THE OLD TOP SESSION", holds his earlier words and the list of what is left.

Deliverable: C:/rust-work/ts-P4-program/session-tool.exe

That is the program he opens on port 7463, built from the joined head with the units below landed. Done when it runs
for him and the one closing run has been made on it. He judges it by opening it (r58-1007): code tests only, no
reviewing session of any kind; nothing is bent to pass a check (r58-1014); nothing rests on his set-up alone (r58-1011).

## The cap, computed (nothing new is asked of him for it)

Cap 35 M tokens (until his word below)

**His word on the cap, unedited (2026-12-09, typed to the top session, answering "cap: add 7 M tokens so the three
small missing fields are built in this round too?"): "Yes, add 7 M".** So ts-W4 is in this round, and the sums below
read 38 M for the coordinator and its helpers where they say 31 M, and 42 M for the whole where they say 35 M.

Cap 42 M tokens

- 31 M (now 38 M) for the coordinator and its helpers: what the two lines already running leave. Screens: line 425 M, counted
  about 414 M (the state file's 408.7 M before the closing run, the closing run's 5.6 M) = 11 M. Under the screen: cap
  45 M, counted about 25 M = 20 M. Both figures are the sessions' own counts, not counted again here.
- 4 M for this top session, which the fan-out gate counts and the old lines did not (about 25 messages at about
  160 K a message; a top session measured 200 to 280 K a message, r58-0102).
- Before every start: counted + the unused part of running limits + the new limit stays under the cap. A unit that
  cannot start under that rule is not started: the coordinator stops with this file current and returns the figures.

Meter (get_usage, 22:16 UTC): five-hour 10 % (resets 02:30 UTC), week 8 % (resets 10 December 06:00 UTC), Fable week 5 %.
Disk C: 23 GB free at 22:19 UTC, against the standing rule of 20 GB free before a cargo start: units build only in
build folders that are already warm (target-ts-S0, target-ts-F1, target-ts-F2, target-ts-F3); no new build folder.

## The units (rows `research-tree/build/rust-plan/<unit>.json`, written by the coordinator)

| Unit | What | Kind, model | Expected / limit M | Basis |
|---|---|---|---|---|
| ts-W1 | A screen opened by its link (typed in the browser's bar, or reloaded, with or without a session in it) draws its data as it does when opened by the page's own controls; "not known" only for what the data does not hold. Fail-first test on the page side | build, Sonnet | 1.5 / 4 | ts-R4 measured 1.22 M |
| ts-W2 | The tree screen (picture 02) is not cut by a sideways scroll at 1870 px: every child on show, laid out as the picture | build, Sonnet | 2 / 4 | ts-R4 1.22 M, ts-R5 4.32 M |
| ts-W3 | The four failing cargo tests (fp_starter, fp_oracle, fp_convert, all on the one test-data entry whose id begins 1e12e9ae; fp_waits_counts line 101): the cause first, written down before anything is changed; then the code repaired where the code is wrong, the frozen test data made again by its script where the data is stale. No test is skipped, loosened or deleted to pass (r58-1014) | build-invariant, Opus | 5 / 6.5 | ts-R3 measured 5.78 M and 0.45 M |
| ts-P4 | A plain release build of the landed head into `C:/rust-work/ts-P4-program/` (four exes), stamp test | build, Sonnet | 0.5 / 3 | ts-P2 0.50 M, ts-P3 0.41 M |
| ts-L2 | Level 2 once, from the landed copy's own check set, lane 1 free (no copy of the program running for him). The migration gate lets only a build-invariant helper start it (its words are in `tool-screens/ts-S23/RESULTS.md`); it changes no floor and no check file | build-invariant, Opus | 1.5 / 3 | the run took 1,185 s; a waiting Opus helper, r57-0173 |
| ts-S24 | The closing run, once: the suite on the joined head, the migration check tests run to their end, the screens at 1870 and 1000 px opened by link and by control, set beside the approved pictures, its own program in lane 2 on port 7464 and closed after, one look at his copy on 7463 | build (a gate refuses run), Sonnet | 6 / 11 | ts-S23 measured 5.6 M |
| ts-W4, only if the cap carries it | Picture 02's last-record time and side-chat line, picture 06's group titles: the fields in the data, each with how it is known, and the lines on the two screens | build-invariant, Opus | 5 / 6.5 | ts-F1 sized 5 / 6.5 |
| Coordinator D9 | this table, the lander, the records | orchestrate, Opus | 5 / 7 | D8's limit 7 M |

Limits without ts-W4: 38.5 M; expected 21.5 M. They do not all run at once, so the rule above holds if the units
come in near their expected figures. ts-W4 starts only if, after ts-W1 to ts-W3 have landed, counted + running limits
+ 6.5 + ts-P4's 3 + ts-S24's 11 stays under 31 M; otherwise it is listed as owed with its price.

## The order

1. ts-W1, ts-W2, ts-W3 side by side (W1 and W2 both write the page's screen scripts: each row names the other's
   functions; a landing that meets a conflict is merged in the unit's own copy by its builder).
2. ts-W4 if the rule above lets it start.
3. ts-P4.
4. ts-L2 while no copy of the program runs for him (port 7463 is closed now; lane 1 is free).
5. One line to the top session: it starts `C:/rust-work/ts-P4-program/session-tool.exe --port 7463` and tells him.
6. ts-S24, last.

Not in this wrap-up, each waiting for his word (the brief's last section, points 5 to 7): the picture for the Hooks
place (tt2-0006), the swap of the installed program, opening a session in the app and a live trial of answer and stop,
the assistant study's two small model parts. Also not here: the 20 % of a core in the first window after a first read
(measured by the closing run only if its measures are retaken). The local line `build` is not joined into
`bilal/build` by the coordinator; the top session reports where it stands.

## Progress

(The coordinator writes here: each start with the meter and the sum, each landing with its commit and tokens.)

### Coordinator D9 (a helper of the top session), from 22:2x UTC on 9 December

Description "orchestrate: tool screens build D9"; counting `"tool screens build D9"`; limit 7 M.

**Nothing started: the disk and the memory will not carry a unit (read 22:21 to 22:24 UTC, clock read).**
- Disk C: **13.7 GB free at 22:21, 12.76 GB at 22:22, 12.69 GB at 22:23, 13 GB (df) at 22:24**: under the 20 GB the
  rule asks before a cargo start, not the 23 GB read at 22:19. Every unit here ends in cargo (W3's tests, the lander's
  check of W1 and W2, P4's release build, L2 and S24's suite), so none was started.
- Memory: **0.86 GB free at 22:21, 0.55 GB at 22:22**, under the 4 GB of the screens' standing brief. Largest holders:
  vmmemWSL 11.2 GB (WSL and Docker), an Android emulator `qemu-system-x86_64-headless` (avd p56-mid, process 14192)
  5.4 GB, OneDrive 1.9 GB. None of them is this build's; none was stopped.
- Docker's data disk `%LOCALAPPDATA%\Docker\wsl\disk\docker_data.vhdx` is 138.6 GB (last written 3 December); it
  shrinks only by compaction, which is not this coordinator's to do.
- No lander runs (no `lander.mjs` process); `C:/rust-work/units/_ready` empty; no session-tool process.
- Meter not read: no start followed.

Counted: D9 0.91 M. Sum against 31 M: 0.91 M (no helper started).

**Next for whoever resumes:** read disk (20 GB free) and memory (4 GB free) first; when both hold, the order above
from step 1 (W1, W2, W3 side by side), rows `rust-plan/ts-W1.json` to `ts-W3.json` still to be written in the form of
`ts-R4.json`, copies from `build` at 075c35a4 by `kit-unit start`, one lander process (`LAND_ROW_ONLY=1 node
research-tree/build/tools/lander.mjs run --copies C:/rust-work/units --log C:/rust-work/units/_lander-run.log --poll 15`).

### The top session, 22:25 to 22:31 UTC (clock read): the stall, measured, and what the start rule rests on

Coordinator D9 handed back with nothing started (above). Read again by the top session, nothing stopped or deleted:
- Memory free 1.0 GB at 22:25, 5.3 GB at 22:29, 2.1 GB at 22:31; committed 62.1 of 64.1 GB at 22:25, 55.4 of 63.1 GB
  at 22:31. Holders: the WSL machine (vmmemWSL, 10 GB; distro `mydriver-test` running, `docker-desktop` stopped), an
  Android emulator started from PowerShell at 22:20:26 and started again at 22:27:54 (3 to 5 GB), two Java processes
  (1.3 and 1.4 GB), OneDrive 2 GB. None is this build's.
- Disk C free: 23 GB at 22:19 (df), 12.5 GB at 22:25, 10.1 GB at 22:29, 9.9 GB at 22:31. The page file is managed by
  Windows and stood at 33.8 GB allocated at 22:25 (32.0 GB at 22:29, 4.4 GB of it in use): it grew when memory ran
  out. What took the other 2.6 GB between 22:25 and 22:31 is not known (not the temp folder: 0.1 GB).
- Docker's data disk is 138.6 GB, last written 3 December; 50.5 GiB was free inside it on 24 November (not measured
  today: Docker is stopped). It returns space only by compaction: Docker quit, WSL shut down, an elevated step.
- The start rule, with its basis: 20 GB free before a cargo start = about 10 GB for the job (estimated from the last
  wave, where three units in three build folders and a release build took the disk from 81 to 65 GB; with one shared
  build folder less, not measured) + the 10.5 GB the page file took in two minutes today. Memory: 4 GB free.
- So every unit of this wrap-up builds in ONE shared build folder (`C:/rust-work/target-ts-S0`, warm at 075c35a4 from
  the last closing run), one cargo run at a time through the cargo lane; page-side units run their node tests side by
  side. This replaces "target-ts-F1, F2, F3" in the line on warm folders above.

**Waiting on the owner** (put to him at 22:3x UTC): the other job on the PC and the disk. Nothing of the wrap-up has
run. Counted: D9 0.91 M; the top session not counted (the creep gate read 2.3 M for the whole session at 22:21).

**Next, when 20 GB of disk and 4 GB of memory are free:** send coordinator D9 one message (it resumes with what it has
read): the cap is 38 M for it and its helpers, ts-W4 is in the round beside ts-W1 to ts-W3 where its files allow, one
shared build folder, then the order above.
