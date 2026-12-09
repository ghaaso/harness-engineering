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

Cap 35 M tokens

- 31 M for the coordinator and its helpers: what the two lines already running leave. Screens: line 425 M, counted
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
