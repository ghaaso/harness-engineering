# The machine during the final runs (10 Dec 2026, PKT = UTC+5)

Apple M5, 10 cores, 24 GB, macOS 26.5.1. Nothing sampled the machine on a schedule: these are the readings the
coordinating session took whenever it looked.

## Lanes and priority

| time | event |
|---|---|
| 17:28 | j13 starts (all ten pairs in order; only f1 run 1 counts), at normal priority |
| 17:52 | j13 reniced to 20 |
| 19:22 | jf2 (f2 run 1) and jsm (e1, f3, t1, twice each) start at nice 20 |
| 20:47 | the user asks to stop using Fable |
| 20:48:59 | a watcher stops j13 once f1's rows have landed (it had begun its f2 pair) |
| 20:49:38 | config changed: head and strong model on Opus 5.5 |
| 20:50 | jsm stopped during t1 run 2; jsm2 (e1, f3, t1 once each) starts at nice 20 on the new config |
| 21:32 | jsm2 ends |
| 22:03 | jf2 ends |

So one lane ran from 17:28 to 19:22, three from 19:22 to 20:48, two from 20:50 to 21:32, and one until 22:03.

## Other work on the machine

- Another Claude Code session of the user's (the data-corpus build) ran a Python process at nice 5 throughout. At about
  19:25 it asked for a pause; the kit did not pause, because of a 23:00 deadline.
- `fseventsd` (macOS file-change events) used 78.2 % of a core at 17:51, 82.0 % at 17:52 and 82.4 % at 19:19.

## Readings

| time | load average (1, 5, 15 min) | other |
|---|---|---|
| 17:51 | 242.09, 231.09, 191.45 | |
| 17:53 | 204.81, 221.50, 193.12 | |
| 18:01 | 118.98, 152.51, 170.75 | |
| 18:29 | 167.17, 140.33, 128.55 | |
| 18:59 | 82.06, 52.81, 74.64 | weekly plan meter 61 % |
| 19:09 | 188.85, 175.48, 132.37 | |
| 19:21 | 78.29, 111.61, 121.73 | CPU 51.96 % user, 41.92 % system, 6.10 % idle |
| 19:54 | | weekly plan meter 65 % |
| about 21:50 | | weekly plan meter 73 % |

Every kit request also records the meter it saw (`request.request.meter` in the facts).

## Kit settings that bear on load

- Program checks (Go build and package tests) ran 4 at a time per run (`check_slots`).
- Each run had one shared Go build cache, made again from the job's own every 24 checks (`3-shared-cache`).
- Scratch was under `~/kit3-work/runs.noindex`, which Spotlight skips.
