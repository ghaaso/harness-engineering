# The kit emulator: validation, the configurations, and what it cannot show (11 December 2026)

Session e39cdd82 (kind orchestrate, Opus), with two helpers (Sonnet: the input extractor; Opus: the engine, policies,
tests, validation and runs). Brief `research-tree/build/briefs/KIT-EMULATOR-2026-12-11.md`; spec `SPEC.md` beside
this file (written before any code, its bar in section 10); prediction `PREDICTION.md` beside it (sealed before the
test by hand's timed result was read, SHA-256 bfc59333c41d06159751719eda57428c204b6f5943f4223dd7cd15d4211d12bc);
method `docs/program/learning/MECHANISMS-SIMULATION.md`. Code `kit-sandbox/scripts/v2/emulator/` (`inputs.mjs`,
`des.mjs`, `shape.mjs`, `policies.mjs`, `facts2.mjs`, `validate.mjs`, `emulate.mjs`, 15 tests passing); outputs
`kit-sandbox/runs2/emulator/` (`inputs.json`, `validation.md`, `results.md`, `prediction.json`).
**Every figure of the emulator is an estimate, not a measurement.** Its whole ground is four logged runs of one
build (kit v3) on one codebase (Fomi, Go) on one machine.

## 1. The answer in short

1. **Fed each run's own counts, the emulator reproduces the four real runs** (0.85 to 0.89 of their time, bar 1.3)
   and their phases (bar 1.5), except one 31 s tail on the smallest run.
2. **With a job left out it misses its bar**: error 2.36 against 1.8 (version 2; version 1: 2.46). Absolute times at
   sizes that never ran can be off by about that factor. It gets right, without being told, the three things the
   formula got wrong: waves a round, requests in flight, and rounds failing at the whole check on a left place.
3. **The kit as built is 3 to 12 times slower than a plain session** at every size (speed-up 0.08 to 0.30).
4. **Alone, no repair brings the kit level with a plain session.** At 3,000 places, against the kit as built: the
   checks repair moves it most (about 2.3 to 3.1 times); one writer a place 1.7; repair 4 (no waves) 1.2 to 1.4;
   repair 3 (rounds) 1.1 to 1.7; repair 5 (requests) 1.1; repair 2 (the look) nothing, because checks, not looks,
   hold the path.
5. **Joined, they beat it on large jobs**: at 16 lanes 1.3 to 3.4 times faster than the plain session at 3,000
   places; at 50 lanes 2.5 to 6.6; below 1 at 350 places on f1-like jobs.
6. **Architecture**: the joined kit at 50 lanes comes out ahead of the units design from 1,000 places up (2.5 and 6.6
   against 1.9 and 2.4 at 3,000). The units design's figure depends most on how the job cuts (1.2 to 5.1 at 3,000).
   The joined kit's lead rests on 50 requests really served at once and on a fast check of 0.3 to 3 s: neither is
   measured. How sure: low; both lean on the left-out miss.
7. **The test by hand** (Hono job, timed after the prediction was sealed): the units arm took about 13.5 minutes
   against 16.5 predicted (inside its band); the plain session took 4.5 minutes against 17.6 predicted (outside:
   **refuted**). The plain session on that job moved files with shell commands (about 0.3 s a place), far below the
   1.5 to 4 s a place measured on Fomi. The emulator carries a session's pace as an input; a job's kind changes it
   by more than any repair does.

## 2. Validation, against the bar fixed in SPEC.md section 10

The spec's row 4.6 was corrected before any comparison: the three failed whole checks failed on one place the
round left without an accepted change, whose old text no longer built against the plan; 5 of 5 rounds without
such a place passed; 0 of 1,005 accepted place-rounds misfitted (`research-tree/build/KIT-ROUNDS-REDO-STATE.md`).

| bar line | version 1 | version 2 | verdict (version 2) |
|---|---|---|---|
| own counts, time within 1.3 | 0.84, 0.86, 0.89, 0.89 | 0.85 to 0.89 | pass, all four runs |
| own counts, phases within 1.5 (phases of 30 s or more) | miss: f1 writing 0.65; f3-1 "rounds" | miss: f3-1 "rounds" only (a 30.8 s tail of time in no phase, which the emulator does not add) | miss on one small phase |
| left out, rms factor below 1.8 | 2.46 | 2.36 | **miss** |
| waves a large round in 4 to 11 | 3 | 4, 4, 9 | pass |
| requests in flight 1 to 4 of 16 | 1.84 to 3.92 | 1.89 to 3.84 | pass |
| large jobs with a failed whole check above one half | f1 0.63, f2 0.22 | f1 0.64, f2 0.53 | pass |
| small jobs mostly pass | 0.01 | 0.01 | pass |
| no failure without a left place | yes | yes | pass |
| internal validity (f3: 464 and 349 s) | both above the band by about their time in no phase | same | as said |

Version 2 is one revision after version 1's comparison, as the method's procedure allows (SAR: several versions of a
model before a valid one); **its left-out score is therefore not a clean held-out test.** Its three repairs, each from
a mechanism in the logs and none tuned to a score: (1) left places counted as places of a round without an accepted
change, whether or not a check ran (version 1's extractor counted only places with a check record); (2) a write that
ends without a check is redone in the next wave, and a write's time is drawn by its try (retries are slower); (3) in
the left-out mode, the plan requests, the whole check, the program time and the snapshot grow with the round's
places (least squares on the other jobs' rounds), where version 1 drew them regardless of size.

**Why the left-out bar is missed** (version 2): f3's rounds of 5 and 6 places lie below the smallest round the size
laws were trained on (13 places), so its front and whole check get the laws' held value and come out 2 to 3 times
long; f1's one full rewrite of a failed round (0.95 of its places) is the only such event in the logs and is left out
with f1, so it cannot be drawn for f1. With three jobs, one leaves out a third of the data and the only example of
some events. **What leans on the miss:** every absolute time at a size or job that never ran (all of section 3), and
the prediction. Ratios between configurations run on the same draws are probably less affected; that is not measured.
The waves line passed only for rounds up to 348 places, so the wave configurations at 1,000 and 3,000 lean on an
extrapolation of it.

## 3. The configurations (median speed-up against the plain session, 10th to 90th in `results.md`)

Speed-up = plain minutes / the configuration's minutes; above 1 is faster than the plain session. Kinds: f1-like
(draws from f1; plain session 1.47 s a place, start 166 s) and f2-like (f2; 3.98 s, 198 s). 400 draws on common seeds;
assumed bands at their mid, the range over their ends in brackets where a band applies. Plain minutes: 11.3, 27.3,
76.3 (f1-like) and 26.5, 69.6, 202.3 (f2-like) at 350, 1,000, 3,000 places; above 22 minutes an extrapolation.

| configuration | f1 350 | f1 1,000 | f1 3,000 | f2 350 | f2 1,000 | f2 3,000 |
|---|---|---|---|---|---|---|
| the kit as it ran (16/4) | 0.11 | 0.11 | 0.08 | 0.25 | 0.28 | 0.30 |
| as designed, 16/4 (one writer, 1.3 looks) | 0.16 | 0.17 | 0.14 | 0.37 | 0.46 | 0.52 |
| as designed, 50/16 | 0.23 | 0.28 | 0.28 | 0.52 | 0.80 | 1.09 [0.99 to 1.22] |
| repair 1, checks | 0.20 | 0.22 | 0.19 [0.15 to 0.20] | 0.51 | 0.74 | 0.92 [0.79 to 1.11] |
| repair 2, look | 0.11 | 0.11 | 0.08 | 0.25 | 0.28 | 0.30 |
| repair 3, rounds (as designed; from-cause design not yet written) | 0.13 | 0.13 | 0.14 | 0.27 | 0.31 | 0.33 |
| repair 4, lanes and plan | 0.15 | 0.15 | 0.11 | 0.32 | 0.34 | 0.36 |
| repair 5, requests | 0.13 | 0.13 | 0.09 | 0.29 | 0.32 | 0.34 |
| all joined, 16/4 | 0.50 | 0.87 | 1.30 [1.00 to 1.38] | 1.14 | 2.21 | 3.44 [2.63 to 3.83] |
| all joined, 50/16 | 0.58 | 1.22 | 2.48 [2.11 to 2.58] | 1.30 | 3.05 | 6.56 [5.54 to 6.98] |
| units design (cut: mid of trusting and cautious) | 0.52 | 1.19 | 1.92 [1.21 to 3.41] | 1.18 | 1.88 | 2.36 [1.36 to 5.09] |

Repairs 1 to 5 alone are each applied to the kit as it ran (16/4, two writers on the first try); the joined rows
apply all five to the kit as designed (one writer, 1.3 looks) at 16/4 and 50/16. So a joined row holds the five
repairs plus the design's own counts; the single rows do not. The repair of failed rounds from its measured cause had no design when this
ran: the measured failure is left in (spec section 8).

## 4. Which inputs carry each result

| result | carried by | measured or assumed |
|---|---|---|
| the kit as built is slow | the four check slots doing every place's build and tests in series after a barrier; the full rewrite after f1's first failed round | measured |
| repair 1 is the largest single move | the fast check's 0.3 to 3 s; each package's build and tests run once | assumed (fast check) on measured package times |
| the joined kit at 50 lanes | 50 requests served at once with no slowdown; checks not slowing above 4 at once; the fast check | assumed |
| the units design | the cut (largest piece 12 % trusting to 64 % cautious); a unit's session start 46 to 198 s; mending chance 0.2 to 0.8 | the cut counted, not measured on most jobs; starts measured |
| every comparison with the plain session | its seconds a place (1.47 and 3.98 on Fomi) | measured on two runs; on the test by hand's job it was 0.3 |

Each assumed band, and what would measure it, is in SPEC.md section 7.

## 5. The prediction beside the test by hand

| job | arm | predicted, minutes (10th to 90th; band ends) | measured | verdict |
|---|---|---|---|---|
| Hono | units | 16.5 (14.7 to 23.1; 13.9 to 22.0) | about 13.5: head 223 s, seam check 214 s, units 207 s, landings and whole check 165 s (`research-tree/build/KIT-UNITS-TEST-STATE.md`) | inside the refutation range (13 to 25), below the band ends' low |
| Hono | plain | 17.6 (10.7 to 24.4) | 4.5 (268 s) | **refuted**: about 4 times too long |
| Black | both | units 17.6, plain 12.6 | not run (the job did not qualify by the test's rule) | open |

The plain arm's miss is an input, not the event structure: the emulator draws a session's seconds a place from Fomi
(1.5 to 4 s); that job was a port done largely by shell commands (about 0.3 s a place). The units arm was inside its
range, but most of its time was fixed overhead (head and seam check 437 s) that the plain session did not pay; on that
job the plain session was about three times faster than the units design. One job, one try each.

## 6. What an emulation cannot show

- **Nothing here is a test.** The kit was not run; the repairs and the units design were not built. Figures are
  estimates from four logged runs of one build on one codebase on one machine ("one trace = one point").
- **The left-out bar was missed**: absolute times at sizes and jobs that never ran can be off by a factor of about
  2.4. Version 2's score comes after a revision and is not a clean held-out test.
- **Designs far from kit v3 inherit little of its validation** (Law: confidence in a proposed system rises with what
  it shares with the one validated). The units design shares the least: its sessions, cut and mending are bands, not
  measurements.
- **The plain session's pace is the largest single input and it varies by job kind** by more than ten times
  (0.3 to 4 s a place measured); nothing above 22 minutes, 200 K of window or a compaction is measured.
- **The machine**: 50 requests at once and more than four checks at once were never measured; the joined kit at 50
  lanes rests on both.
- **Not modelled**: tokens and cost, quality, provider limits, the program's own idle time (4.8 to 13.7 % of the real
  runs), the three runs not handed back (a build fault).
- **Repair 3 from its measured cause** has no design yet; repair 3 here is the earlier design's rule on the measured
  mechanism.

DONE
