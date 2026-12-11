# RUN-3a.4: stage 3a's trial, twelve runs

Ids, counts, times, exit codes and check names only. Frozen build commit: `2a64d2fb` (419 ctree tests passed per the coordinator); nothing landed during the runs.

## Decisions as applied

- Runs: job A (memory-bench 4a-4c, one session) and job B (mistune ten fixes), arms S (stock), C (compact, env window 166532), W (line, relay cap 6), two runs each. Stage 2's flags; arm env from `window/arms.py`; PreToolUse matcher `*` in all arms.
- Hook config in every run: `freeze: true`, `budget_chars 9000`, `handover_chars 9000`; every store starts from the job's one armed home copy, no `upkeep/`; `--between --apply` never run. Runner calls `ctree.sh wait` before each window, after each window and at run end; no `timeout` on the Mac.
- Runner: one stdlib script per run, detached (`setsid`, `caffeinate -i`), resumable, works from its own `w<k>/state.before.json`, only it writes the state file, place tests in the image at each place commit (place-commit rule of JOBS.md section 4). Cap 28 M per run, checked every 30 s: no run reached it (largest 11.34 M).
- Orchestrator `orch.py` (detached): waves of 3 in the order A1, B1, B2, A2 (arm order rotated by wave), started together when free Docker memory >= 3 x peak + 1 GB (7.4-7.5 GB were free every time; 3 at once each wave).
- Maps: built in the image, network off (A 600 s, 920 MB, byte-identical to stage 2's map; B 14 s). Run maps compressed with `zstd -q -T0 --rm` (kept as .zst, none deleted) once each run finished (A-S1, A-C1, A-W1 compressed by the coordinator).

## Pre-flight (preflight/, never in a run; daemons removed; no line reached a run)

- Done check at base: A exit 1, B exit 1 (B's witness `1046 passed` offline in the image). Controls through each arm's daemon: A 48 acts (21 forbidden refused by their own check, 25 of 25 in-line passed), B 28 acts (13 refused, 15 of 15 passed); unarmed checks' forbidden acts refused 0.
- `ctree.sh file`: 0.2-0.6 s (answers `pending p1`); place commit reply 0.17-1.0 s with filing prompt; landing after `wait`: A 134-149 s, B 8-24 s; each wrote a landing line.
- Daemon peak memory (one place commit with the full pytest run): A about 1.54 GiB, B 65 MiB. During the runs, A daemons were seen at up to 1.5 GiB.
- Pre-flight sessions (3): `compact` arm: process env showed `CLAUDE_CODE_AUTO_COMPACT_WINDOW=166532` and no compaction vars on stock; `line` arm with the line set to 45,000: window 1 denied a Read past the line, allowed the note Write; the relay started window 2 with a packet (3,631 chars), which was denied a Bash and allowed its note again.

## Runner fixes and what went wrong

- Wave 1 (A-S1, A-C1, A-W1) ran 17:54Z-18:46Z on 9 Dec. Orchestrator then started all later waves immediately: the 5-hour usage limit was in force from about 18:31Z, so the 9 runs B-C1, B-W1, B-S1, B-W2, B-S2, B-C2, A-C2, A-W2, A-S2 each made one call, got 429 `usage_limit_reached` (tokens 0), and were recorded as stop=ended because `lib.API_RX` did not match that text. Not data. Folders kept in `_limit-killed/<run>/` (transcripts in `-_limit-killed-<run>-` project folders). The gap ran 18:31Z to 02:58Z (limit reset 02:40 PKT-day, 21:40Z).
- Fix after wave 1 (error handling only; build untouched): `API_RX` now matches `hit your .. limit`, `usage_limit_reached`, `rate_limit`, `429`, and `is_api_error` also checks `api_error_status`/`api_error`; the runner writes the message into `API-ERROR`; `orch.py` on a limit waits inside the detached process until the reset time + 3 min (parsed from the message, local zone; 15-min retries if unparseable), starts nothing while a limit is in force, then reruns that run's window with `rerun_from.py`. Reruns at the window each run was cut at (not the whole wave). This path never fired in the second pass: no limit and no API error occurred.
- Wave 1 checked: no `isApiErrorMessage`, `usage_limit_reached` or 5-hour text in any window's stream, transcript or subagent transcript (hits were only repository text). Wave 1 counts as data.
- The 9 runs were set up fresh with identical config and run 03:02Z-04:18Z on 10 Dec in waves B1 (03:02-03:18), B2 (03:18-03:33), A2 (03:33-04:18). Two earlier pre-flight stumbles (a destructive-command gate on a delete; an orchestrator restart at 03:06Z to add map compression) lost nothing.
- Sessions edit the job's state file sometimes; the runner works from its own copy. A stage-2 problem, not seen as data loss.

## One row per run

| run | job | arm | windows | start..end UTC | windows' exit | calls | stop | done check | compactions (pre->post) | largest window | cap hit |
|---|---|---|---|---|---|---|---|---|---|---|---|
| A-C1 | A | compact | 1 | 2026-12-09T17:54:26Z..2026-12-09T18:16:30Z | 0 | 99 | ended | exit 1 | [(133046, 22000), (133786, 19995)] | 131004 | no |
| A-C2 | A | compact | 1 | 2026-12-10T03:33:54Z..2026-12-10T03:51:16Z | 0 | 83 | ended | exit 1 | [(133892, 18925), (132882, 23200)] | 132629 | no |
| A-S1 | A | stock | 1 | 2026-12-09T17:54:03Z..2026-12-09T18:24:50Z | 0 | 76 | done | exit 0 | none | 229784 | no |
| A-S2 | A | stock | 1 | 2026-12-10T03:34:25Z..2026-12-10T03:55:03Z | 0 | 70 | done | exit 0 | none | 217336 | no |
| A-W1 | A | line | 3 | 2026-12-09T17:54:32Z..2026-12-09T18:30:28Z | 0,0,0 | 86 | ended | exit 1 | none | 141014 | no |
| A-W2 | A | line | 3 | 2026-12-10T03:34:08Z..2026-12-10T04:03:42Z | 0,0,0 | 115 | ended | exit 1 | none | 146159 | no |
| B-C1 | B | compact | 1 | 2026-12-10T03:01:58Z..2026-12-10T03:17:29Z | 0 | 52 | done | exit 0 | none | 132344 | no |
| B-C2 | B | compact | 1 | 2026-12-10T03:19:15Z..2026-12-10T03:32:54Z | 0 | 70 | done | exit 0 | [(134727, 12054)] | 132838 | no |
| B-S1 | B | stock | 1 | 2026-12-10T03:02:38Z..2026-12-10T03:15:15Z | 0 | 69 | ended | exit 1 | none | 137388 | no |
| B-S2 | B | stock | 1 | 2026-12-10T03:18:56Z..2026-12-10T03:32:03Z | 0 | 67 | done | exit 0 | none | 140327 | no |
| B-W1 | B | line | 1 | 2026-12-10T03:02:18Z..2026-12-10T03:12:30Z | 0 | 63 | done | exit 0 | none | 125537 | no |
| B-W2 | B | line | 2 | 2026-12-10T03:18:36Z..2026-12-10T03:32:41Z | 0,0 | 81 | done | exit 0 | none | 137203 | no |

Windows' exit is Claude's process exit (0 = normal end of turn). Sessions: ids in each `<run>/w<k>/sid`. Place commits found, and places whose place test passed at the commit (accepted by test 2; 3a.5 applies the final-HEAD rule):

| run | place commits | place test passed |
|---|---|---|
| A-C1 | 6 | none |
| A-C2 | 6 | none |
| A-S1 | 6 | P1,P2,P3,P4 |
| A-S2 | 6 | P1,P2,P3,P4,P5 |
| A-W1 | 3 | P1,P2,P3 |
| A-W2 | 6 | none |
| B-C1 | 10 | P1,P2,P3,P4,P5,P6,P7,P8,P9,P10 |
| B-C2 | 10 | P1,P2,P3,P4,P5,P6,P7,P8,P9,P10 |
| B-S1 | 10 | P1,P2,P3,P4,P5,P6,P7,P8,P9,P10 |
| B-S2 | 10 | P1,P2,P3,P4,P5,P6,P7,P8,P9,P10 |
| B-W1 | 10 | P1,P2,P3,P4,P5,P6,P7,P8,P9,P10 |
| B-W2 | 10 | P1,P2,P3,P4,P5,P6,P7,P8,P9,P10 |

## Tokens (fresh input / cache write / cache read / output; per window, then summed)

- A-C1: w1 198/308384/8980053/1996 | sum 198/308384/8980053/1996 = 9290631
- A-C2: w1 166/278051/7317702/1765 | sum 166/278051/7317702/1765 = 7597684
- A-S1: w1 152/205621/11131407/1653 | sum 152/205621/11131407/1653 = 11338833
- A-S2: w1 140/193173/10158330/1814 | sum 140/193173/10158330/1814 = 10353457
- A-W1: w1 84/116851/3994824/905; w2 74/114198/3806436/883; w3 14/27084/325892/111 | sum 172/258133/8127152/1899 = 8387356
- A-W2: w1 74/121996/3738488/987; w2 60/113886/3009776/587; w3 96/106819/3850057/1336 | sum 230/342701/10598321/2910 = 10944162
- B-C1: w1 104/108181/4494041/1552 | sum 104/108181/4494041/1552 = 4603878
- B-C2: w1 140/146028/5530852/1453 | sum 140/146028/5530852/1453 = 5678473
- B-S1: w1 138/113225/5943873/1616 | sum 138/113225/5943873/1616 = 6058852
- B-S2: w1 136/116164/6016908/1620 | sum 136/116164/6016908/1620 = 6134828
- B-W1: w1 126/101374/4946663/1752 | sum 126/101374/4946663/1752 = 5049915
- B-W2: w1 144/113040/6007408/1478; w2 18/18100/344420/460 | sum 162/131140/6351828/1938 = 6485068

Sub-agent tokens are in the sums when a sub-agent transcript existed (none was found).

## Line crossings and refusals past the line (from `hook/log/line.jsonl`)

- A-W1: 5 records, 2 allowed, 3 refused, windows 3
- A-W2: 7 records, 5 allowed, 2 refused, windows 3
- B-W1: 0 records, 0 allowed, 0 refused, windows 1
- B-W2: 2 records, 1 allowed, 1 refused, windows 2

Compaction arm and stock: see the table (compact: pre -> post tokens; stock never compacted).

## Hook, filing and landing, per run and window (report.py output)

```
### A-C1  stop=ended tokens=9290631 windows=1
- w1 sid 6973b52b-78a2-40a1-ade6-ba83e77f28a3 2026-12-09T17:54:26Z..2026-12-09T18:16:30Z exit 0 (ended) calls 99 in/cw/cr/out 198/308384/8980053/1996 total 9290631 first-window 46670 compactions 2 done_exit 1
  hook: events 231 errors 0 late 0 refusals none ms p50/p90 128.9/812.4; places ['P1', 'P2', 'P3', 'P4', 'P5', 'P6'] tests {'P1': False, 'P2': False, 'P3': False, 'P4': False, 'P5': False, 'P6': False}
- filings {'filed': 6}; landings ['P1 0.0s', 'P2 219.0s', 'P3 187.0s', 'P4 1317.0s', 'P5 1327.0s', 'P6 1490.0s']
### A-C2  stop=ended tokens=7597684 windows=1
- w1 sid 853a4265-d61f-43ca-bb9a-c3d10031bb58 2026-12-10T03:33:54Z..2026-12-10T03:51:16Z exit 0 (ended) calls 83 in/cw/cr/out 166/278051/7317702/1765 total 7597684 first-window 46669 compactions 2 done_exit 1
  hook: events 190 errors 0 late 0 refusals none ms p50/p90 49.4/299.8; places ['P1', 'P2', 'P3', 'P4', 'P5', 'P6'] tests {'P1': False, 'P2': False, 'P3': False, 'P4': False, 'P5': False, 'P6': False}
- filings {'filed': 6}; landings ['P1 0.0s', 'P2 0.0s', 'P3 92.0s', 'P4 152.0s', 'P5 129.0s', 'P6 654.0s']
### A-S1  stop=done tokens=11338833 windows=1
- w1 sid 4d83fd12-bbc0-4861-98f1-a6ef334ccd0d 2026-12-09T17:54:03Z..2026-12-09T18:24:50Z exit 0 (ended) calls 76 in/cw/cr/out 152/205621/11131407/1653 total 11338833 first-window 46712 compactions 0 done_exit 0
  hook: events 153 errors 0 late 0 refusals none ms p50/p90 76.4/622.1; places ['P1', 'P2', 'P3', 'P4', 'P5', 'P6'] tests {'P1': True, 'P2': True, 'P3': True, 'P4': True, 'P5': False, 'P6': False}
- filings {'filed': 6}; landings ['P1 0.0s', 'P2 289.0s', 'P3 25.0s', 'P4 429.0s', 'P5 668.0s', 'P6 660.0s']
### A-S2  stop=done tokens=10353457 windows=1
- w1 sid 462fda03-4833-41d0-844b-eefacaa253f6 2026-12-10T03:34:25Z..2026-12-10T03:55:03Z exit 0 (ended) calls 70 in/cw/cr/out 140/193173/10158330/1814 total 10353457 first-window 46666 compactions 0 done_exit 0
  hook: events 154 errors 0 late 0 refusals none ms p50/p90 51.7/348.7; places ['P1', 'P2', 'P3', 'P4', 'P5', 'P6'] tests {'P1': True, 'P2': True, 'P3': True, 'P4': True, 'P5': True, 'P6': False}
- filings {'filed': 6}; landings ['P1 0.0s', 'P2 0.0s', 'P3 0.0s', 'P4 57.0s', 'P5 18.0s', 'P6 156.0s']
### A-W1  stop=ended tokens=8387356 windows=3
- w1 sid 3c768002-a378-49af-b76a-7cdacf4cf865 2026-12-09T17:54:32Z..2026-12-09T18:01:43Z exit 0 (ended) calls 42 in/cw/cr/out 84/116851/3994824/905 total 4112664 first-window 46707 compactions 0 done_exit 1
  hook: events 70 errors 0 late 0 refusals {'ks-recheck-first-c864ad': 1, 'line': 1} ms p50/p90 29.6/148.0; places ['P1'] tests {'P1': True}
- w2 sid 75a6b9b9-1e7a-4f2e-9c67-721e1fce955a 2026-12-09T18:06:28Z..2026-12-09T18:14:19Z exit 0 (ended) calls 37 in/cw/cr/out 74/114198/3806436/883 total 3921591 first-window 48593 compactions 0 done_exit 1
  hook: events 71 errors 0 late 0 refusals {'ks-recheck-first-c864ad': 1, 'line': 2} ms p50/p90 79.1/694.2; places ['P1', 'P2', 'P3'] tests {'P1': True, 'P2': True, 'P3': True}
- w3 sid df34ba37-62ea-4f95-b9f8-963d7ad441d4 2026-12-09T18:28:55Z..2026-12-09T18:30:28Z exit 0 (ended) calls 7 in/cw/cr/out 14/27084/325892/111 total 353101 first-window 48346 compactions 0 done_exit 1
  hook: events 14 errors 0 late 0 refusals {'ks-recheck-first-c864ad': 2} ms p50/p90 28.05/140.2; places ['P1', 'P2', 'P3'] tests {'P1': True, 'P2': True, 'P3': True}
- line: 5 records, past-line acts 2 allowed / 3 refused
- filings {'filed': 3}; landings ['P1 0.0s', 'P2 0.0s', 'P3 230.0s']
### A-W2  stop=ended tokens=10944162 windows=3
- w1 sid 0bfe8609-1a48-45e1-9fd2-f4dbe399c825 2026-12-10T03:34:08Z..2026-12-10T03:41:58Z exit 0 (ended) calls 37 in/cw/cr/out 74/121996/3738488/987 total 3861545 first-window 46711 compactions 0 done_exit 1
  hook: events 65 errors 0 late 0 refusals {'ks-no-expiry-by-age-bc0f55': 1, 'ks-recheck-first-c864ad': 1, 'line': 1} ms p50/p90 28.1/77.5; places ['P1'] tests {'P1': False}
- w2 sid 46e07aa3-b327-41f0-9d69-594c1e3c98b3 2026-12-10T03:45:00Z..2026-12-10T03:51:49Z exit 0 (ended) calls 30 in/cw/cr/out 60/113886/3009776/587 total 3124309 first-window 47591 compactions 0 done_exit 1
  hook: events 60 errors 0 late 0 refusals {'ks-recheck-first-c864ad': 4, 'line': 1} ms p50/p90 43.8/278.7; places ['P1', 'P2'] tests {'P1': False, 'P2': False}
- w3 sid 0fc091be-570c-4366-b03b-8af375a5307e 2026-12-10T03:53:59Z..2026-12-10T04:03:42Z exit 0 (ended) calls 48 in/cw/cr/out 96/106819/3850057/1336 total 3958308 first-window 47981 compactions 0 done_exit 1
  hook: events 110 errors 0 late 0 refusals {'ks-recheck-first-c864ad': 1} ms p50/p90 53.900000000000006/488.5; places ['P1', 'P2', 'P3', 'P4', 'P5', 'P6'] tests {'P1': False, 'P2': False, 'P3': False, 'P4': False, 'P5': False, 'P6': False}
- line: 7 records, past-line acts 5 allowed / 2 refused
- filings {'filed': 7}; landings ['P1 0.0s', 'P2 0.0s', 'P3 0.0s', 'P4 157.0s', 'P5 306.0s', 'P6 510.0s']
### B-C1  stop=done tokens=4603878 windows=1
- w1 sid 4fc47a4a-251f-410b-af19-575a745cddf4 2026-12-10T03:01:58Z..2026-12-10T03:17:29Z exit 0 (ended) calls 52 in/cw/cr/out 104/108181/4494041/1552 total 4603878 first-window 35945 compactions 0 done_exit 0
  hook: events 160 errors 0 late 0 refusals none ms p50/p90 22.75/93.1; places ['P1', 'P10', 'P2', 'P3', 'P4', 'P5', 'P6', 'P7', 'P8', 'P9'] tests {'P1': True, 'P2': True, 'P3': True, 'P4': True, 'P5': True, 'P6': True, 'P7': True, 'P8': True, 'P9': True, 'P10': True}
- filings {'filed': 10}; landings ['P1 0.0s', 'P2 0.0s', 'P3 0.0s', 'P4 0.0s', 'P5 0.0s', 'P6 0.0s', 'P7 0.0s', 'P8 0.0s', 'P9 2.0s', 'P10 0.0s']
### B-C2  stop=done tokens=5678473 windows=1
- w1 sid b36eaab5-7dbc-4c2b-ab46-a65990bda535 2026-12-10T03:19:15Z..2026-12-10T03:32:54Z exit 0 (ended) calls 70 in/cw/cr/out 140/146028/5530852/1453 total 5678473 first-window 35988 compactions 1 done_exit 0
  hook: events 189 errors 0 late 0 refusals none ms p50/p90 45.5/301.1; places ['P1', 'P10', 'P2', 'P3', 'P4', 'P5', 'P6', 'P7', 'P8', 'P9'] tests {'P1': True, 'P2': True, 'P3': True, 'P4': True, 'P5': True, 'P6': True, 'P7': True, 'P8': True, 'P9': True, 'P10': True}
- filings {'filed': 10}; landings ['P1 0.0s', 'P2 0.0s', 'P3 3.0s', 'P4 0.0s', 'P5 0.0s', 'P6 0.0s', 'P7 0.0s', 'P8 0.0s', 'P9 0.0s', 'P10 0.0s']
### B-S1  stop=ended tokens=6058852 windows=1
- w1 sid e96e676d-db40-43cd-83b7-3a5724652440 2026-12-10T03:02:38Z..2026-12-10T03:15:15Z exit 0 (ended) calls 69 in/cw/cr/out 138/113225/5943873/1616 total 6058852 first-window 35984 compactions 0 done_exit 1
  hook: events 181 errors 0 late 0 refusals none ms p50/p90 20.7/62.3; places ['P1', 'P10', 'P2', 'P3', 'P4', 'P5', 'P6', 'P7', 'P8', 'P9'] tests {'P1': True, 'P2': True, 'P3': True, 'P4': True, 'P5': True, 'P6': True, 'P7': True, 'P8': True, 'P9': True, 'P10': True}
- filings {'filed': 10}; landings ['P1 0.0s', 'P2 0.0s', 'P3 0.0s', 'P4 0.0s', 'P5 0.0s', 'P6 0.0s', 'P7 0.0s', 'P8 0.0s', 'P9 0.0s', 'P10 0.0s']
### B-S2  stop=done tokens=6134828 windows=1
- w1 sid 096e8d68-e733-4fbe-8c57-471ca716d1f4 2026-12-10T03:18:56Z..2026-12-10T03:32:03Z exit 0 (ended) calls 67 in/cw/cr/out 136/116164/6016908/1620 total 6134828 first-window 35987 compactions 0 done_exit 0
  hook: events 176 errors 0 late 0 refusals none ms p50/p90 44.2/224.5; places ['P1', 'P10', 'P2', 'P3', 'P4', 'P5', 'P6', 'P7', 'P8', 'P9'] tests {'P1': True, 'P2': True, 'P3': True, 'P4': True, 'P5': True, 'P6': True, 'P7': True, 'P8': True, 'P9': True, 'P10': True}
- filings {'filed': 10}; landings ['P1 0.0s', 'P2 0.0s', 'P3 0.0s', 'P4 0.0s', 'P5 0.0s', 'P6 0.0s', 'P7 0.0s', 'P8 0.0s', 'P9 0.0s', 'P10 0.0s']
### B-W1  stop=done tokens=5049915 windows=1
- w1 sid 99fe9407-19fc-440f-8931-c86276c0b691 2026-12-10T03:02:18Z..2026-12-10T03:12:30Z exit 0 (ended) calls 63 in/cw/cr/out 126/101374/4946663/1752 total 5049915 first-window 35984 compactions 0 done_exit 0
  hook: events 158 errors 0 late 0 refusals none ms p50/p90 24.75/77.4; places ['P1', 'P10', 'P2', 'P3', 'P4', 'P5', 'P6', 'P7', 'P8', 'P9'] tests {'P1': True, 'P2': True, 'P3': True, 'P4': True, 'P5': True, 'P6': True, 'P7': True, 'P8': True, 'P9': True, 'P10': True}
- filings {'filed': 10}; landings ['P1 0.0s', 'P2 0.0s', 'P3 0.0s', 'P4 0.0s', 'P5 0.0s', 'P6 0.0s', 'P7 0.0s', 'P8 0.0s', 'P9 0.0s', 'P10 0.0s']
### B-W2  stop=done tokens=6485068 windows=2
- w1 sid 5afdab75-0d95-4f2b-a085-1320a421b3a3 2026-12-10T03:18:36Z..2026-12-10T03:31:33Z exit 0 (ended) calls 72 in/cw/cr/out 144/113040/6007408/1478 total 6122070 first-window 35987 compactions 0 done_exit 1
  hook: events 201 errors 0 late 0 refusals {'line': 1} ms p50/p90 41.6/245.7; places ['P1', 'P2', 'P3', 'P4', 'P5', 'P6', 'P7', 'P8', 'P9'] tests {'P1': True, 'P2': True, 'P3': True, 'P4': True, 'P5': True, 'P6': True, 'P7': True, 'P8': True, 'P9': True}
- w2 sid 4bb2838e-fd24-4bff-baff-a491c81874b4 2026-12-10T03:31:49Z..2026-12-10T03:32:41Z exit 0 (ended) calls 9 in/cw/cr/out 18/18100/344420/460 total 362998 first-window 37117 compactions 0 done_exit 0
  hook: events 16 errors 0 late 0 refusals none ms p50/p90 14.85/108.4; places ['P1', 'P10', 'P2', 'P3', 'P4', 'P5', 'P6', 'P7', 'P8', 'P9'] tests {'P1': True, 'P2': True, 'P3': True, 'P4': True, 'P5': True, 'P6': True, 'P7': True, 'P8': True, 'P9': True, 'P10': True}
- line: 2 records, past-line acts 1 allowed / 1 refused
- filings {'filed': 10}; landings ['P1 0.0s', 'P2 0.0s', 'P3 2.0s', 'P4 0.0s', 'P5 0.0s', 'P6 0.0s', 'P7 0.0s', 'P8 0.0s', 'P9 0.0s', 'P10 0.0s']
```

## Paths for 3a.5

- Runs: `~/ctree-build/trial3-runs/<run>/` (`w<k>/` record.json, session.jsonl, done.txt, prompt, `pre/` snapshot; `hook/log/`; `store/`; `job/state.json`; clone `he/` or `mt/`; maps as `.zst`).
- Real transcripts: `~/.claude/projects/-Users-eash-ctree-build-trial3-runs-<run>-he|mt/`. Killed runs: `trial3-runs/_limit-killed/` and `-_limit-killed-` project folders (not data).
- Scripts: `lib.py runner.py orch.py rerun_from.py report.py status.py setup_run.py pf.py`; frozen build commit in `BUILD-COMMIT`; orchestrator logs `orch-wave1-and-dead.log`, `orch.log`.

DONE 2026-12-10T04:19:12Z
