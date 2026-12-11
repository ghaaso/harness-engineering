# The kit: current facts

Rewritten 11 December 2026, 12:20 UTC, by the positions session (098f62e2) on the owner's word ("remove stale facts
from state file and docs"). This is the one place a session takes a fact about the kit from. Where a design, a brief
or a state file says something else, this file is the later one. Every fact carries how it is known: [m] measured,
[c] counted or computed by a program, [fit] fitted, [assumed]. A count or a formula's figure is an estimate, not a
test. When a fact changes, change it here and add a line to section 7.

## 1. What has run and what has not

- **One real test** [m]: kit v3 as the owner's teammate built it, eight pairs on five Go jobs, one Mac. It lost to a
  plain Claude Code session: 454.8 minutes against 102.3; 5 of 8 jobs handed back against 8 of 8; nothing faulty
  handed back by either (`research-tree/build/KIT-RESULTS-2026-12-10.md`; the audit
  `research-tree/build/units/kit-v3-audit/AUDIT.md`).
- **Raw logs exist for four of those eight runs** (f1, f2, f3 twice; not the two outside projects), read only at
  `C:/Users/User/Documents/projects/research-runs/teammate-raw-2026-12-11/kit3-final-fomi-raw/`, measured in
  `research-tree/build/units/formula-paper/C1-LOGS.md`. They are logs of kit v3, not of any later design.
- **Nothing else has run.** The final design, the positions design, the graph recheck, the five field designs and
  the architecture (units) design are on paper. A first test of the units design, by hand on two real jobs against
  a plain session, was started on 11 December at 12:07 UTC (`research-tree/build/KIT-UNITS-TEST-STATE.md`): no result yet.
- **The teammate's machine is not available** (the owner, 11 December 2026: "we dont have her machine"). Nothing is
  planned on it. The two packets prepared for her (`units/formula-paper/c2-packet/`, `units/kit-fields/packet-2/`)
  are not sent: every measurement runs on this PC or not at all. The old kit's own request code exists only in her
  build, so measurements of single requests in that kit need it rebuilt here first.

## 2. Measured on kit v3 (four logged runs, one codebase, one machine) [m]

| what | value | source |
|---|---|---|
| a plain session, seconds a place | 1.94 on f1 (1.47 beyond its start), 4.69 on f2 (3.98); its start 166 and 198 s | C1-LOGS table (a) |
| a plain session along its run | a turn does not slow as the window fills to about 200 K (median turn 4.1, 3.3, 4.0 s by thirds on f1); nothing longer than 22 minutes is measured | C1-LOGS table (a) |
| one write request | 11.3 s at the mean in the build (10.5 median): the model 4.4 s, the start of its CLI process 6.5 s; the model's part is 1.32 s + 0.02 s a K of input + 0.56 s a 100 output tokens | C1-LOGS |
| the start of a CLI process a request | 4.1 s with up to 4 in flight, about 12.9 s above 16: that machine did not give 32 in flight as 32 | C1-LOGS |
| the check of one place | 15.2 s median, 17.3 s mean | C1-LOGS |
| the whole check | 99 s (f1), 370 and 206 s (f2), about 30 s (f3) | C1-LOGS |
| the scan | 112 to 249 s | C1-LOGS |
| the second model's look | 5.7 s median, 7.6 s mean (the model's part 1.9 s) | C1-LOGS table (b) |
| what the looks found | a fault in 3 of 1,346 real looks (f1) and 1 of 637 (f2); planted faults caught 409 of 410 | C1-LOGS |
| planted faults by kind of check | programs caught 2 of 38, tests 5, the model's look 29 | her `LOOKS.md`, by the audit |
| a wave as built | writes, then checks, then looks, never overlapping; its own time 84 s a wave | C1-LOGS table (b) |
| requests in flight while writing | 1.1 to 3.9 on average, of 16 allowed | C1-LOGS |
| why rounds failed | 3 of 8 rounds failed, all at the whole check, on build and type errors between places that had each passed their own check; none failed on a place left | C1-LOGS |
| what a failed round wrote again | 0.95 of the places once (f1), 0.05 otherwise | C1-LOGS |
| places with no passing check after their tries | 3.7 % of place-runs | C1-LOGS |
| places that asked for something not given | 14 of 810 | her report |
| writers on other models | failed together on 33 of 92 places; 6.5 expected if independent | her report |
| time lost in rounds on f1 | about 63 to 90 minutes (the audit); her report's "149 of 199" counts a round whose work was kept | the audit |
| the three runs not handed back | a fault of the build: stand-in bodies that crash, and a check that charges a neighbour's stand-in to the place | the audit |

## 3. Counted by programs on recorded changes (estimates, no model wrote anything) [c]

- **900 ordinary changes** of Black, Hono and Vue core, most favourable reading: code places only, the median bound
  is 1.29 by lines and 1.67 by places; a quarter cannot be split; a change has a median of 3 code places
  (`kit-sandbox/runs2/ceiling-tables.md`). The cautious reading of the counting programs is not ready (known faults).
- **57 large jobs** (whole large pull requests and early history): median 145 places, 90th 626; nine take a plain
  session an hour at 7 s a place (`research-tree/build/units/formula-paper/COUNT-LARGE.md`).
- **How the large jobs cut** (`research-tree/build/units/kit-fields/PIECES-COUNT.md`): trusting outlines fixed first,
  the largest independent piece holds a median 12 % of the lines (the nine hour-long jobs: 6 %, hundreds of
  single-place pieces); on the cautious reading 64 % (the nine: 63 %). Four or more units are possible on 36 of the
  57 trusting and 8 of 57 cautious. Which reading a planner's seams make true is not known: it is stage 1 of the
  test by hand.
- **First real cuts by a planner** [m; the test by hand, stage 1, 11 December 12:19 to 12:26 UTC, one try each;
  `research-tree/build/KIT-UNITS-TEST-STATE.md`]: the Hono job (328 places) cut into 4 units of 112, 50, 74 and 92
  places with 3 seams, the planner taking 223 s; the Black job (219 places) into 3 units of 70, 88 and 61 with 7
  seams, 356 s; a second Black job turned out to be one connected change of about 10 places. A unit is at least 45
  places by the design, so jobs of this size cannot give many units. Nothing is timed yet.

## 4. Computed by the formula (estimates) [c]

The formula (`docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`, repaired in
`units/formula-paper/REPAIR.md`) misses a left-out run by a factor of about 1.8, and the true inputs do not improve
it: its structure is off on how many waves a round has and on why a round fails (C1-LOGS). Its figures for designs,
with the measured inputs that hold for any design (`research-tree/build/KIT-ARCHITECTURE-FLAWS-STATE.md`, the part
"Redone with the measured logs and the count"), speed-up against a plain session at 3,000 places, kinds in the order
like places, linked, need thought with quick checks, need thought with slow checks:

| design | figure |
|---|---|
| the kit as designed, 50 requests and 16 check slots | 0.45, 1.10, 2.36, 1.71 |
| the kit as designed, 16 and 4 | 0.21, 0.47, 1.23, 0.70 |
| the kit with the five field designs joined (look at 7.6 s) | 1.73, 3.89, 7.65, 6.28 |
| the units design, 16 units and 4 slots, trusting reading of the cut | 1.83, 2.60, 3.03, 2.87 |
| the units design, cautious reading | 0.97, 1.10, 1.12, 1.10 |

The units design on whole jobs: a one-hour job in 30 to 35 minutes and a six-hour job in 113 to 131 trusting; 54 to
61 and 279 to 301 cautious. **The choice between the joined kit and the units design is open for the owner** (D241
of `docs/program/hypotheses/KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md`): on these figures the joined kit is
ahead on three kinds of job and level on like places, the units design pays only under the trusting reading, and
the joined kit needs 50 requests really served at once, which is not measured.

## 5. Superseded: do not use these

| what was written | what is true now |
|---|---|
| the second model's look takes 33 s (or 30 s) | 5.7 s median, 7.6 s mean [m]; the fit had put the waves' own time into the look |
| one pass of the kit for a place is 54 s (40 to 60 s) | about 29 to 36 s of serial work [m] |
| a round fails when one place is left; a second round is 69 % likely at 350 places and 96 % at 1,000 | the failed rounds failed at the whole check on errors between places that each passed alone [m]; the formula's model of it is wrong |
| the share of places left is 0.33 % | 3.7 % of place-runs had no passing check [m]; the fitted share belongs to the wrong model |
| a wave waits about 29 s | a wave's own time was 84 s as built [m] |
| the build ran 16 requests at once | 1.1 to 3.9 in flight on average [m] |
| 149 of 199 minutes went into rounds thrown away | about 63 to 90 minutes were lost (the audit) |
| a write takes 7.2 s | that is the unit stage alone; in the build 11.3 s with its CLI start [m] |
| the whole check takes 43.4 s | 99 to 370 s on the large jobs [m] |
| her per-request logs are lost for good | the logs of four of the eight runs arrived on 11 December |
| a plain session spends about 180 s on a place (the positions design, section 6) | 1.5 to 4.7 s measured |
| the formula's cells 0.54, 1.35, 2.49, 2.00 (50 and 16) and 0.24, 0.58, 1.33, 0.81 (16 and 4) | 0.45, 1.10, 2.36, 1.71 and 0.21, 0.47, 1.23, 0.70 with the measured inputs |
| the units design does a one-hour job in 30 to 34 minutes and a six-hour job in 74 to 87, and is chosen | see section 4: it depends on the reading of the cut, and the choice is open |
| a job is one tangle and cannot be split | true of ordinary small changes; large jobs may cut into many small pieces (section 3) |

## 6. Documents whose figures rest on superseded inputs and were not computed again

Each carries a note at its top that points here. They stay as the record of what was computed when.
- `docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`; `research-tree/build/units/formula-paper/STRESS.md`,
  `REPAIR.md`, `COUNT-LARGE.md` (the formula applied to the large jobs).
- The five field designs: `docs/program/hypotheses/KIT-FIELD-1-CHECKS-…`, `KIT-FIELD-2-LOOK-…` (its gain most of all:
  it rests on the look at 33 s), `KIT-FIELD-3-ROUNDS-…` (its premise is a round failing on a place left),
  `KIT-FIELD-4-LANES-AND-PLAN-…`, `KIT-FIELD-5-REQUESTS-…`, each `-HYPOTHESIS-2026-12-11.md`.
- `research-tree/build/KIT-RESULTS-2026-12-10.md` (her report's figures as relayed on 10 December).
- Older designs with the premise of a slow session: `KIT-REDESIGN-HYPOTHESIS-2026-12-08.md`,
  `KIT-FINAL-HYPOTHESIS-2026-12-10.md`, `KIT-POSITIONS-HYPOTHESIS-2026-12-10.md` (its section 6 only; its rule for
  which place depends on which is in use, D243). These carry no note: they are dated designs.
- Not corrected: the owner's pages of the formula and of the positions design, which still show the fitted figures.

## 7. Changes to this file

- 11 December 2026, 12:20 UTC: written.
- 11 December 2026, later: the teammate's machine is not available (section 1).
- 11 December 2026, 12:30 UTC: the first real cuts by a planner (section 3).
