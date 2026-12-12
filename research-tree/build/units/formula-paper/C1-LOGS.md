# Stage C1: the speed-up formula's inputs measured from the raw logs of kit v3 (11 December 2026)

> **Correction, 11 December 2026, 13:00 UTC.** Where this file says the failed rounds failed on errors between places that had each passed their own check, the logs read failing check by failing check say otherwise: each failed round failed on one place left without an accepted change, and no two accepted places misfitted (0 of 1,005). Source: `research-tree/build/KIT-ROUNDS-REDO-STATE.md`. Current facts: `research-tree/build/KIT-CURRENT-FACTS.md`.

Session 14a0d777. Kind analyse, Opus; no helper, no model run, no pipeline run: programs that read the logs and compute.
Programs `kit-sandbox/scripts/v2/formula/logs/` (`lib.mjs`, `session.mjs`, `kit.mjs`, `timeline.mjs`, `refit.mjs`);
their full outputs `kit-sandbox/runs2/formula/logs/` (`session.md`, `kit.md`, `timeline.md`, `refit.md`, with `.json`).
The logs (the teammate's, sent 11 December) are read only.

**What these logs are.** Four runs of kit v3 as she built it for the test of 10 December, on one codebase (Fomi, Go),
on her machine: f1 (352 places, three rounds), f2 (277 places, three rounds, not handed back), f3 twice (6 and 5
places, one round). The owner's caution, verbatim: "Also, by the way, before you do anything, the thing is that her
run logs are based on what v2 v3 not the final redesign with the genome postioning etc". Nothing here measures the
final design, the positions design or the graph recheck: none of them has run. The runs on the two outside projects
(e1, t1) are not in the logs.

**How the times are read.** Each request's stream has a millisecond clock on every line. A request's recorded `ms`
runs from the start of its CLI process to its end; its spawn is the stream's last line less `ms` (checked on a write:
spawn + `begun_ms` falls on its first output token to the millisecond). A write's record is written when the
program's check of that place ends (seen on f1's first wave: the records run from the last write's end to the first
look), so a check spans its record time less its length. Marks: [m] measured from the logs, [c] computed from
measured values, [f] fitted, [a] assumed. Counts and spreads are given as count: mean, median, 10th, 90th.

## Table (a): inputs that carry over to any design of the kit

These hold for any design that asks the same model the same size of request on this machine and checks places of
this codebase. Each is a property of the plain session, of one model request, of the codebase's checks or of the
machine, not of how kit v3 arranged its work.

| input | value | count and spread | how measured | where the line runs |
|---|---|---|---|---|
| **Plain session, seconds a place (the baseline)** | f1 1.94 s a place over the whole run, 1.47 beyond its start; f2 4.69 and 3.98 [m, c] | one run each; f3 33.9 and 29.7 (6 and 5 places), 13.0 and 20.5 beyond the start | the session's own stream, start to result; places are the kit's places of the job (the run table's n) | the places are the kit's count, not the session's own: the session changed other files (on f1 it wrote a new `pkg/prices` file the kit never touched) and wrote 33 functions and types of its own on f1, 39 on f2 |
| Plain session, its start (reading before its first change) | f1 166 s (24 % of the run), f2 198 s (15 %), f3 125 and 46 s [m] | four runs | time of the first Edit, Write or writing shell command | |
| **Plain session along its run: does it slow down?** | No. A turn of the model takes the same time as its window fills: median turn 4.1, 3.3, 4.0 s in the first, middle and last third of f1 while its context grows 75, 128, 164 K; f2 4.6, 4.1, 4.6 s at 92, 164, 203 K. Turn seconds against context: slope 0.013 s a K on f1, -0.011 on f2, R2 0.01 on both [m, c] | f1 80 turns, f2 100 turns; one run each | each turn's time from the event before it to its last line; its context from its usage record | no compaction happened (largest context 173 K and 212 K), so nothing here says what happens past a compaction, nor on runs of an hour or more |
| Plain session, how its work falls along the run | changes by third of the run: f1 11, 23, 12; f2 21, 47, 4. Lines written by Edit and Write: f1 206, 333, 140; f2 376, 542, 102. The last third is mostly its own tests (f2: 4 changes, tool time 823 s in all against 719 s of model time) [m] | one run each | modifying calls by time | the first third against the last third "a place" cannot be read cleanly: the session's changes reach only 120 of the kit's 352 (f1) and 277 (f2) places by file, so a per-place pace by thirds (f1 0.61 against 5.44 s, f2 3.24 against 7.61 s) measures where the files fall, not a slowing |
| **One write request, its seconds for what it is given and writes** | the model's own part: 1.32 s + 0.02 s a K of input + 0.56 s a 100 output tokens (R2 0.94) [m, c]; whole request (with the CLI start) median 10.5 s, mean 11.3 | 2,200 writes: 11.3, 10.5, 4.9, 18.1 (2.0 to 121); the API part 4.4, 3.1, 1.8, 7.3; Sonnet and Opus the same (median 10.4 and 10.7 s) | stream clock; usage from the facts; least squares over all writes | the model law carries over; the CLI start does not (next row) |
| A request's CLI start (spawn to first line), against requests in flight | median 4.1 s at 1 to 4 in flight, 4.5 at 9 to 16, 12.9 at 17 to 24, 12.6 at 25 to 41 [m] | 5,581 requests of every role | the stream's first line less the spawn; in flight counted at the spawn | carries over only to a design that starts one CLI process a request on this machine; one that calls the model directly has none of it. Above 16 at once each start triples: this machine does not give 32 in flight as 32 |
| **The check of a place on this codebase** | median 15.2 s, mean 17.3 [m]; its steps: parse 0.2, format 0.2, imports about 4, build 5 to 8.4, tests 6.5 to 9.2 where run (medians); the copy and set-up of the place's tree about 1.8 s (the check less its steps) | 2,108 checks: 17.3, 15.2, 8.2, 27.5 (0.6 to 139); sigma of the log about 0.46 | the write record's check field | which steps run is the build's choice (tests ran on 30 % of f1's checks, only where the place had reaching tests); a design sums the steps it runs |
| **The scan** | 112, 249, 214 and 137 s (mean 178) [m]; 153 to 252 requests in 2 or 3 passes, 32 in flight; 2.0 to 3.0 M tokens on every job | four runs | the scan record; its requests' streams | the request count (one a candidate symbol) and the width 32 are the build's: at 32 in flight a scan request took 13.6 to 28.3 s (median) against about 8 s at 9 to 16 in flight (the CLI start, row above). f3 twice on one job: 214 and 137 s |
| **The whole check** | passing: f1 99 s (clone 18, build 42.5, tests 33); f2 370 and 206 s (9 modules); f3 33 and 29 s. Failing ones stop at the first failed step: 9, 23, 40 s [m] | 8 whole checks | the whole-check records (t0 to t1) | the formula's Fomi C of 43.4 s fits f3 only; the whole check grows with the modules changed |

## Table (b): inputs that belong to kit v3 as built

These describe how kit v3 arranged its work: they change with any redesign and say nothing about the final design.

| input | value | count and spread | how measured |
|---|---|---|---|
| Writes, tries and writers a place | 2.05 to 2.62 writes a place a round; two writers a place on the first try (2.0 to 2.12); tries a place 1.0 to 1.12, once 1.62 (f2, round 2, 13 places); checks 1.96 to 2.62 a place; f1 a place-run: 2.07 writes, 1.98 checks, 2.53 looks (as her report); f2 2.18, 2.09, 2.45 [m] | 8 rounds, 1,027 place-runs | write names (place, try, variant) |
| Place-runs | f1 694 (348 + 329 + 17), f2 339 (275 + 13 + 51; the report gave only 308 to 450), f3 6 and 5 [m] | | generation records |
| **The waves behind their barrier** | a wave writes, then checks, then looks; no check ever ran while a request was in flight (0 s of overlap). The writing beyond lanes/16 + slots/4: 99.9 s a wave on f1, 64.7 on f2, 39.7 and 31.0 on f3 [m, c]; over 37 waves: 83.4, 41.2, 17.0, 141.9 (every wave at least 15 s). The slowest write over the wave's median write: 14.5, 3.4, 0, 37.5 | 37 waves | stream spans, check spans |
| Requests in flight while writing | mean 1.1 to 3.9 of 16; no request in flight for 46 to 80 % of each round's writing stretch (the checks run then); 16 at once in 0 to 7 % of it [m] | 8 rounds | sweep over the request spans |
| Checks in flight | at most 4; slot use 0.29 to 0.92 of the check stretch (f1 0.77, 0.61, 0.29 by round) [m] | 8 rounds | sweep over the check spans |
| Rounds and what they wrote again | 3 of 8 rounds failed their whole check (f1 rounds 1 and 2, f2 round 1), all on build and type errors between places that each passed their own check. f1's second round wrote 329 of 348 places again (0.95), its third 17 (0.05); f2's second 13 of 275, its third 51 [m] | 8 rounds | generation and whole-check records |
| Share of places left unaccepted | places with no passing check after their tries: 38 of 1,027 place-runs (3.7 %: f1 6, 11, 1; f2 13, 4, 3; f3 0); left at the end: f1 1, f2 3 (not handed back) [m]. The rounds did not fail on these: they failed on the whole check | | the checks; the row's places left |
| **The look as this build asked for it** | an Opus verdict on a passing change, about 19 output tokens on 8 to 14 K of input: median 5.5 s, mean 7.4 (real); planted 6.1 and 8.0; all looks median 5.7, mean 7.6; the model's own part 1.9 s [m]. 2.5 looks a place-run (one a passing check plus planted ones). Real looks found a fault in 3 of 1,346 on f1 and 1 of 637 on f2; planted caught 409 of 410 (f1), every one elsewhere | 2,614 looks: 7.6, 5.7, 4.1, 13.8 | stream clock |
| The front as built | plan requests by Fable of 152 to 371 s each, 19 to 28 K output tokens (f1 3 requests, f2 5); then program time before the template is recorded (f1 round 1 370 s; f2 261 and 699 s); a snapshot of 348 s (f1) and 338 s (f2) in round 1, 29 to 61 s later; front of round 1 930 s (f1), 2,053 s (f2), 48 and 67 s (f3) [m] | 8 rounds | timeline of records and request spans |
| Second starts | f1 9 requests (33 to 74 s), f2 1 [m] | | facts |
| Time in no phase | 540 s (4.8 % of the phases, f1), 688 s (7.7 %, f2), 39 and 42 s (9.3 and 13.7 %, f3) [m] | four runs | the row's total less its phases |
| Tokens a request by role | write 20 to 26 K (f1, f2), 5 K (f3); look 8 to 14 K; scan 12 to 13 K a request, 2.0 to 3.0 M a scan; plan request 85 to 183 K (f1, f2) [m] | every request | usage records |

Where an input sits on the line:
- **The look.** Its seconds for its size follow the model law of table (a); how many looks a place gets, what each is
  given and that it waits behind a barrier are this build's. A design that asks for a longer answer (F2's witness
  check) pays by the law: about 0.9 s a 100 output tokens.
- **The write.** The model's seconds for its size carry over; two writers a place, the CLI process a request and the
  wave they wait in are this build's.
- **The scan.** Its requests' seconds carry over at the width they ran at; how many requests and how wide is this
  build's.
- **The check.** Its steps' seconds on this codebase carry over; which steps run, how many checks a place and the four
  slots are this build's.

## The refit of the build as it ran

formula-v2's kit time as built (upper end, from places alone), as FIT.md 6b and rivals-v2. The old fold fit was
reproduced exactly (in sample 1.75; left out median 1.48, largest 2.81, rms 1.80). Each measured value is taken only
from the log runs of the jobs being fitted; e1 and t1 have no logs, so for them all four log runs are used.

**Which fitted values were right.**

| input | fitted (old) | measured | verdict |
|---|---|---|---|
| **the look** | 33.0 s (medians), 30.1 s (means) [f, implied] | mean 7.6 s, median 5.7 [m] | **wrong, about 4 times too long** (5.8 times on medians). The writing fit split 13.24 s a place-run into 7.1 s of checks and 6.2 s of requests (98 lane-seconds); the logs give 45 lane-seconds on f1. The rest was the waves' own time, which the fit had put into the look |
| the wave's own time (lambda) | 28.7 to 30.3 s a wave [f] | 84.0 s a wave (f1 99.9, f2 64.7, f3 39.7 and 31.0) [m, c] | wrong, 2.8 times too short; the look and lambda cancelled each other |
| u, seconds a place-run on lanes and slots | 13.24 (12.9 at means) [f] | 11.4 (f1 10.8, f2 12.6, f3 13.0 and 11.7) [m, c] | right within about 15 % |
| a write | 8.2 s mean (unit stage, no CLI process) [m elsewhere] | 11.3 s in the build (of which the CLI start 6.5 s, the model 4.4) [m] | 1.4 times longer in the build |
| a place's check on Fomi | 15.0 s mean (14.3 median) [report] | 17.3 mean, 15.2 median (f1 alone 14.3) [m] | right on f1, 16 % low over the four runs |
| writes, checks, looks a place-run | 2.07, 1.98, 2.53 [report, f1] | 2.11, 2.02, 2.50 over 1,044 place-runs [m] | right |
| f2's place-runs | 308 to 450 (358 fits) [guessed] | 339 [m] | inside the guess |
| phi, places failing a round | 0.33 % [counted] | 0.5 % (best fit to 3 failed of 10 rounds) [m, c] | 1.5 times too low, and its mechanism is wrong: all three failed rounds failed the whole check on errors between places that each passed their own check, not on a place left |
| q, places through on the first try | 0.92 [estimate] | 0.97 [m] | slightly low |
| r(m), share a failed round writes again | 0.5 [estimate] | 0.95, 0.05, 0.05 (mean 0.35) [m] | not one share: all or almost nothing |
| plan requests before the first place | f1 2 [read from the report] | f1 1, f2 2, f3 1 [m] | f1 wrong |
| Fomi's whole check C | 43.4 s [report] | 139 s, the mean of each job's passing whole checks (99; 370, 206; 33, 29) [m] | 3.2 times too short for large jobs; it grows with the modules changed |
| kf, a failed round's whole check over C | 5.15 [report] | 0.61 [m, c] | a failed whole check stops at its first failed step (9 to 40 s); the program's time after it (5 to 172 s) is the larger part |

**The errors, beside the old ones** (factors; rms = exp of the root mean square of the log ratio).

| inputs | in sample, all eight | without e1 | left out: median | largest | rms | e1 out of both: median | largest | rms |
|---|---|---|---|---|---|---|---|---|
| old: fitted values | 1.75 | 1.44 | 1.48 | 2.81 (e1-1) | 1.80 | 1.42 | 2.13 (t1-2) | 1.53 |
| the look measured, the rest fitted | 1.82 | 1.45 | 1.68 | 3.10 (e1-1) | 1.89 | 1.59 | 1.95 (f2-1) | 1.58 |
| the writing measured (write, look, check, visits, lambda) | 1.73 | 1.51 | 1.65 | 2.53 (e1-1) | 1.78 | 1.45 | 2.06 (t1-2) | 1.54 |
| everything measured (also phi, q, r, plan requests, C, kf) | 1.80 | 1.54 | 1.85 | 2.78 (e1-1) | 1.92 | 1.61 | 1.93 (t1-2) | 1.65 |

**What this says.** Putting the true values in does not make the formula better: its error stays at about 1.8 (rms,
left out). The fitted values were wrong in ways that cancelled (the look too long, the waves too short). The miss is
in the formula's structure, not in its inputs: (1) it counts about 6 waves in a large Fomi round from the share of
second tries, where the build ran 4 to 11 waves a round (22 on f1, 13 on f2), so f1 and f2 stay 0.69 to 0.75 of
their measured time at every level; (2) it makes a round fail on a place left, where the rounds failed on the whole
check; (3) one wave's own time does not fit both large jobs (84 s) and one-wave jobs (31 to 40 s), so f3 goes high
once lambda is measured; (4) e1's three rounds came from the crashing placeholders, as before. The next step for the
as-built formula is a form with waves a round as a count and the whole-check failure as its own term; it was not
done here (not asked).

**The design's figures, only kind (a) changed** (median speed-up at 3,000 places, 10th to 90th, formula-v2's band).
Changed [m]: a write 11.3 s (with one CLI process a request), Fomi's check mean 17.3 s and whole check 139 s for the
kinds on Fomi's checks, the plain session's start and seconds a place for the kinds read from f1 (166 s, 1.47 s) and
f2 (198 s, 3.98 s). Kept as they were, marked assumed: the look 30.1 s, one writer, 1.3 looks a place, phi, 17
places written again a place left, 5 % in no phase, the scan, the plan law, the sessions of the two kinds that need
thought.

| kind | 16 lanes, 4 slots: old, (a) changed | 50 lanes, 4 slots | 50 lanes, 16 slots | limit at 50/16: old, (a) changed |
|---|---|---|---|---|
| many like places, slow checks | 0.24, 0.21 | 0.25, 0.21 | 0.54 (0.37 to 0.80), 0.45 (0.31 to 0.68) | 1.37, 1.16 |
| linked places, slow checks | 0.58, 0.47 | 0.58, 0.48 | 1.35 (0.93 to 2.03), 1.10 (0.76 to 1.65) | 3.11, 2.54 |
| need thought, quick checks | 1.33, 1.23 | 2.47, 2.36 | 2.49 (1.64 to 3.84), 2.36 (1.57 to 3.64) | 6.12, 5.60 |
| need thought, slow checks | 0.81, 0.70 | 0.82, 0.71 | 2.00 (1.38 to 2.99), 1.71 (1.19 to 2.56) | 4.49, 3.87 |

The measured inputs of kind (a) lower every speed-up by 5 to 20 %: the write is longer, Fomi's checks and whole check
are longer, and the plain session takes a little less a place after a longer start (166 and 198 s, not 150). With the look at its
measured 7.6 s as well (a kind (b) input, shown and not adopted) only the kind with quick checks moves (2.36 to 2.95
at 50/16); the others are held by the check slots. **These logs cannot confirm or refute the final design**: they are
runs of kit v3 as built, and every figure of the design above rests on its assumed inputs of kind (b).

## What these logs cannot give

- Anything about the final design, the positions design or the graph recheck: none has run.
- e1 and t1 (the two outside codebases): no logs; their inputs stay the report's.
- The plain session past about 200 K of context, past a compaction, or on a run of an hour or more: its longest run
  here is 22 minutes. Its pace a place by thirds cannot be read cleanly (its changes reach only 120 of the kit's 352
  and 277 places by file), and each of f1 and f2 ran once.
- Requests at 50 in flight (at most 41, in the scans; 16 in the writing), and any machine but hers.
- Tries without a second writer (every place had two), a look of any other form, or the share of accepted changes
  that carry a real fault (real looks flagged 4 in about 2,000; nothing says how many were missed).
- Checks on other codebases, more than 4 slots, or whether checks slow one another (never more than 4 ran).
- Check start times: inferred (the write record's time less the check's length, which fits f1's first wave), not
  logged.
- Spread between two runs of one job: only f3 (kit 464 and 349 s, scan 214 and 137 s).

DONE
