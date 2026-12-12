# The formulas and the mathematics (11 and 12 December 2026)

The mathematics built to predict whether splitting a job can beat a plain session, written out as the sources state
it, with each term marked by how it is known. The equations are copied from the documents named; where a later
measurement overturned a value, both are given. **Everything here is an estimate, not a test**: checked against runs
left out of its fit, the first formula misses by a factor of about 1.8 and the emulator by 2.4, and the final
pipeline the second formula describes was never built.

Marks used by the sources: [identity] true by definition; [theorem] follows from a stated law under its assumption;
[m] measured; [fit] fitted to runs; [c] counted or computed by a program; [assumed] a band, not measured; [q] quoted
from published work.

Programs: `records/kit/8-formula-programs/scripts/` (the model is `final/measured/model.mjs`, the pass line
`final/measured/passline.mjs`); their written tables in `records/kit/8-formula-programs/tables/`; the emulator in
`records/kit/8-formula-programs/emulator/`. These came from a sandbox folder outside the repository.

---

## 1. A plain session's time and pace

```
session time  T = a + b x n          a: its start (time before the first edit), b: seconds a place, n: counted places
pace          b = (T - 150) / n_s    150 s is the formula's assumed start; n_s the job's counted places
```

[fit, then m] a was fitted at 150 s; measured starts are 98 to 488 s (two runs gave 357 s on average, now an input).
b measured: 1.94 and 4.69 s on your kit v3 logs (Go), 1.34 and 2.23 s on two open-source stretches, 1.50 s on unseen
code, 21 s at the middle on the owner's own long tasks (from transcripts, an upper bound). The first formula's fitted
band for "places that need thought" was 4.4 to 10 s; no measurement reached it.

## 2. The first speed-up formula (11 December)

Source: `records/kit/3-designs/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`, section 3 and decisions D174 to D183.

The job: n places; d levels of places that must wait for one another; s seconds of the checks that reach one place;
C seconds of the whole check. The pipeline: p lanes (requests in flight); c check slots; t_w, t_r seconds of one
write and one look; v_w, v_c, v_r writes, checks and looks a place gets in a round; phi the share of places left
unaccepted in a round; r(n) the places a failed round writes again; h plan requests before the first place; w the
share of time in no phase.

```
kit time      = (1 + w) x [ front + sum over rounds g of ( writing(n_g) + whole check_g + plan request if g > 1 ) ]
front         = scan + h x plan(n)                         plan(n) = 17.1 x n^0.55 s
writing(n)    lies between  max(A, B, L)  and  A + B + L
   A = n x (v_w t_w + v_r t_r) / p          the requests over the lanes
   B = n x v_c x s / c                      the checks over the slots
   L = d x passes x (slow write + s + t_r)  the longest chain
round g fails with chance 1 - (1 - phi)^(n_g);  n_(g+1) = r(n_g)
session time  = a + b x n
speed-up      = session time / kit time

large jobs:      speed-up tends to b / u,  u between max(u_lane, u_slot) and u_lane + u_slot,
                 u_lane = (v_w t_w + v_r t_r) / p,   u_slot = v_c s / c
break-even size: where a + b n = kit time; none if b is not above u
lanes the slots can feed:  p* = c x (v_w t_w + v_r t_r) / (v_c s)
```

| term | standing | value then | what the logs showed later |
|---|---|---|---|
| phases add | [identity] | her report's phases: scan, head, writing, whole checks, hand-back | holds |
| writing between the largest demand and the sum | [theorem], if times do not depend on how many run at once | as built it is the sum (a barrier in each wave): f1 163.7 min by the terms, 161.8 measured | holds; the build ran waves one after another |
| B on f1 | [identity] | 1,377 checks x 14.3 s / 4 slots = 82 of 162 minutes of writing | holds |
| scan | [fit] | 145 s (92 to 249), the same at 5 and at 352 places | 112 to 249 s measured |
| plan request | [fit] | 17.1 x n^0.55 s a try; 1.4 tries before the first place | 1.1 to 1.6 times the measured requests on large jobs |
| t_w | [m] | 7.2 s median (one request, no tools) | 11.3 s mean in the build: the model 4.4 s, the start of its process 6.5 s |
| t_r | [fit] | 33 s (what was left of f1's writing) | **5.7 s median measured**: the fit had put the waves' own time into the look |
| v_w, v_c, v_r as built | [m] f1 | 2.07, 1.98, 2.53 a place-run | holds |
| phi | [fit] | 0.33 % (4 of 1,205 place-runs) | **3.7 % of place-rounds left** (39 of 1,044), 23 of them through a build fault |
| a round fails with 1 - (1 - phi)^n | [theorem] if places fail independently | 350 places: 69 % | **wrong cause**: rounds failed on one place left without an accepted change, never on misfits (0 of 1,005) |
| r(n) | [fit], two runs | 0.95 n on f1, about 0.2 n on f2 | holds as a description |
| a, b | [fit], one job a kind | a = 150 s; b = 1.5 (f1), 4.2 (f2), 4.4 to 10 (others) | see section 1 |
| w | [fit] | 8.6 % as built | holds |

**Tokens** (D181): kit tokens = a fixed part + requests x the tokens of one request; session tokens = its steps a
place x the window it re-reads. Measured on f1: fixed part 2.1 M; a write or look request 13.6 K tokens (63 K a
place-run); the session 25 to 82 K a place. With one writer and one look a place the kit would use about 32 to 38 K a
place, about the session's, and its fixed 2.1 M exceeds a session's whole use on any job under about 25 to 85 places.
So by this formula the kit does not save tokens on any measured kind of job [c].

**Its test** (D182): each number from the place it is measured, whole jobs left out. Left out, it misses a run by a
factor of about 1.8, and correcting the inputs does not help: its structure is off on how many waves a round has and
on why a round fails (`records/kit/4-results-and-tools/formula-paper/C1-LOGS.md`, `REPAIR.md`, `STRESS.md`).

## 3. Queueing for the checks (the checks field, 11 December)

- **How many workers one check slot can feed** [q, operational analysis, from the record book c1-0300]: one slot
  feeds N* = (S + Z) / S workers, where S is the service time at the slot and Z the time a worker spends elsewhere;
  waiting starts below that. For c slots, c (S + Z) / S [c, a hypothesis]. The formula's p* above is the same law in
  its own terms.
- **The build-system mechanism carried over** [c; the fast check's 0.3 to 3 s is assumed]: run each test once, when
  all the changed places it reaches are in, instead of once for each place and try. At 3,000 places the slot work
  falls from 47,000 to 67,000 slot-seconds to 3,400 to 4,800 on three of four kinds of job; four slots then feed 127 to
  167 lanes where they fed 9 to 12 (`records/kit/3-designs/KIT-FIELD-1-CHECKS-HYPOTHESIS-2026-12-11.md`, section 2).
- **Batching changes at the check** [q, Dorfman, record book c1-0311 and after]: the best pool is 11 when 1 % fail, 3
  when 30 % fail; it pays only where changes wait. Batches of places at the tests were later left out on a
  measurement: 96 to 100 % of the tests that reach a large job reach several of its places.

## 4. The final pipeline's formula (11 December)

Source: `records/kit/3-designs/KIT-FINAL-PIPELINE-AND-FORMULA-HYPOTHESIS-2026-12-11.md`, section 7 and D267 to
D269; every table in `records/kit/8-formula-programs/tables/final/FINAL.md`. Not passed by the owner; nothing built.

What the logs corrected is built in: no waves; no rounds (a failure is a visit at the place, added to the lane work,
with a tail for the last of them); the look at its measured seconds; the whole check an input of the codebase; the
lanes really served an input; the plain session a term of its own whose pace is an input by kind of job. **It has no
input of time** (the owner's ruling: a job's length is never a cause of a speed-up; hours are a result).

```
plain session   = a + b n                              a, b by kind of job [m]; hours are this result
fine grain      = (1 + w) [ F0 + R1 + tails + tests + whole ]
  l    = v_w t_w + v_r t_r                             lane seconds a place
  A    = [ n_r l + plan parts + e n t_w + psi n_r (r l + plan(r)) + phi n_r S_alt ] / (p served - 1)
  B    = [ n_r v_w s_f + (1 - rho) U + t b x g n ] / c
  L    = max(d, delta n) (1.7 t_w + s_f)               the longest chain of orders
  W    between max(A, B, L) and A + B + L              taken at the balanced point
  R1   = max( t_first + W , plan stream + one place , start + b x g n )   lanes or slots; the plan; the connected piece
  tails  = the last writer with tools to end + places still open (a writer again; then one session)
  tests  = rho U / c + (G - 1)(t_w + s_f + rho_g U / c)
  whole  = C (1 + pi) + pi (a start + 2 b m n)
coarse grain    = (1 + w) [ F0 + R1 + reruns + faults at joins + landings + whole ]
  k    groups, 2 to min(sessions at once, n / (3 start / (b x))), the k of the shortest time
  R1   = max( rel H + max(start + b x n s, t b x n / c) , H + start + b x n / 2k )
  s    = max(i / k, g, delta);   H = H350 (n / 350)^beta_h
final           = the gate's route: plain, fine or coarse
limits for very large jobs:
  fine    b / ( (1 + w) [ max( (1 - g)(l + ...)/p , (1 - g) v_w s_f / c , delta (1.7 t_w + s_f) , g b x ) + g_a^2 phi t_hard + 2 pi b m ] )
  coarse  1 / ( (1 + w) x [ max(i / k, g, delta, t / c) + reruns ] + ... )
```

n places; g the largest connected piece's share of the work; delta the longest chain as a share of the places; p
lanes, c slots; n_r = (1 - g) n. The other symbols are the inputs of `model.mjs`, each with its mark there (`INPUTS`).

- **Inputs**: 40. By the design's count 15 measured, 3 counted, 2 fitted, 20 assumed; by the program's own marks 23
  assumed. Each has a centre, two ends and a source; 600 draws are made over the bands for each kind of job, and the
  two readings of how a job cuts are kept apart.
- **The gate**: a job stays one plain session unless a grain is faster in nine of its own draws in ten. Later (D275)
  the gate's start: the job starts as one plain session and keeps working while the cut is made beside it; a grain is
  committed only when, with the session's measured seconds a place on this job and every term at its upper value, its
  finish beats the plain path (on paper, not in the formula).
- **Checks of the formula** [c]: 30,000 points over every input's range gave no time that is not positive and the
  writing always inside its bounds; on the four logged runs the lane and slot demands are 0.57 to 0.80 of the measured
  writing (0.91 to 1.03 with the old waves added); on the test by hand the coarse grain gives 656 s against 721 s
  measured, and the gate keeps that job as one plain session, which was the faster.
- **What moves it most** (one input at a time, swing over its two ends): lanes set 4 to 64, 1.75; the whole check 100
  to 1,300 s, 1.65; the largest connected piece 6 to 31 %, 1.54; the plain session's pace within its kind, 1.49; how
  the head's seams grow, 1.45; lanes really served, 1.22. Across kinds of job the plain pace (0.3 to 14 s a place)
  moves the fine grain from 0.35 to 3.1 at one hour: more than any fix.
- **The carry-over's three changed terms** (`KIT-FINAL-PIPELINE-CARRIED-HYPOTHESIS-2026-12-11.md`): a session on a
  group that ends early costs one more start (it cost half its group); the whole check is divided by 3.67 at four
  slots where a suite runs one file after another (measured on one suite on this PC: 596 s one at a time, 120.4 s in
  parts); the cautious share through one hand 0.64 becomes 0.58 (the heaviest chain, not the largest piece).
- **Figures with three measured inputs** (planner 453 s at 620 counted places; 357 s before the first edit; 0.60 M
  tokens a minute for a plain session), 16 lanes, 4 slots, trusting cut, medians of 600 draws, by kind (places moved by
  commands, many like places, linked places, places that need thought): **1.41, 1.83, 2.21, 2.32 times at one plain
  hour; 2.87, 3.45, 3.91, 4.09 at eight** (309 to 359 minutes gained). Under the cautious cut the gate leaves the plain
  session only from two hours on two kinds (1.17 to 1.28 times). By structure, at four hours: 2.7 to 4.3 times with 6 %
  through one hand, 1.8 to 2.3 at 31 %, none from 64 %; a job that is one chain gains nothing at any length.
- **Tokens** [c, wide]: the coarse grain 1.1 to 1.2 times the plain session's tokens on three kinds, 1.4 to 1.9 on
  places moved by commands; the fine grain 1.0 to 1.5 times (15 times on places moved by commands, where the gate never
  takes it). Since then measured: a plain session with its own helpers uses 1.4 to 1.9 M tokens a minute, so the
  baseline of 0.60 M a minute understates the plain session's tokens on such jobs.

## 5. The pass line (12 December)

Source: `records/kit/8-formula-programs/scripts/final/measured/passline.mjs`; tables and reasoning in
`records/kit/4-results-and-tools/kit-formula-measured/MEASURED-INPUTS.md`.

The pass line of a job is **the least plain-session pace (seconds a counted place) at which the job pays**, with the
job's own counted places, share through one hand and whole check fixed and every other input drawn. "Pays": the gate
leaves the plain session and the median speed-up over 600 draws is at least the target, 1.5. The program steps through
paces 0.3, 0.5, 1, 2, 3, 5, 8, 13, 21, 34, 60 s, then halves the interval geometrically six times.

```
passLine({ places, share, check [, lanes=16, slots=4, kind='thought', target=1.5] })  ->  { pace, plainMinutes, route, median, tenth }
speedup({ places, share, check }, pace)                                                ->  { route, median, q10, q90 }
```

Results [c]: for places that need thought, 3 to 12 % through one hand and a 300 s whole check, the plain session must
need more than about 2.8 s a place at 600 counted places, 1.9 at 1,000, 0.9 at 3,000; from about 45 to 58 % through
one hand nothing pays at any pace tried up to 14 s a place. For the five jobs in unseen code (counted places, whole
check; pace needed at 3 to 12 % and at 31 % through one hand): B-W3 2,032, 436 s, 1.3 and 2.0 s; B-W2 1,039, 144 s,
1.6 and 2.2 s; A-W8 758, 170 s, 2.1 and 2.8 s; A-T1 146, 208 s, 5.6 to 6.0 and 6.8 s; B-F1 27, 290 s, 16 to 20 and 37 s.

## 6. When places are only part of a task's time (Amdahl, 12 December)

Source: `MEASURED-INPUTS.md`, section 3. If a share w of a task's time is place work that splits with speed-up k, and
the rest does not change, the whole gains

```
whole speed-up = 1 / ( (1 - w) + w / k )          for 1.5 overall:  k >= w / (w - 1/3)
```

| w | 1 | 0.9 | 0.8 | 0.75 | 2/3 | 0.6 | 0.5 | 0.4 | 1/3 or less |
|---|---|---|---|---|---|---|---|---|---|
| k needed | 1.50 | 1.59 | 1.71 | 1.80 | 2.00 | 2.25 | 3.00 | 6.00 | none |

The formula's own ceiling on k is 6.1 at 12 % through one hand, 2.66 at 31 %, 1.87 at 45 %: so at 31 % w must be at
least 0.53 even at an endless pace, and at 12 % a w below 0.40 never pays. On the owner's own long tasks writing edits
are 9 % of the active time and the model's own work 38 % [c]: if only the model's work splits, the ceiling is about
1.6 times (stretches over 30 minutes) and 1.4 (over 120).

## 7. How a change cuts: pieces, chains and bounds (10 and 11 December)

Sources: `records/kit/4-results-and-tools/kit-positions/COUNT.md`, `formula-paper/COUNT-LARGE.md`,
`kit-fields/PIECES-COUNT.md`, `kit-cut/CUT.md`.

- **Pieces** are the connected places of a change; the **largest piece** is the one with the most writing; h is its
  share of the writing; the **bound** on speed-up by splitting is 1/h [c]. On 900 ordinary changes (code places only,
  most favourable reading): median bound 1.29 by lines and 1.67 by places; a quarter of changes cannot be split
  (h = 1); a median of 3 code places a change.
- **The heaviest chain** (places that wait for one another in order) bounds the time through one hand; only a **ring**
  (places that depend on each other both ways) must go to one hand. With outlines trusted the two are the same on the
  57 counted large jobs: the largest connected piece is one single large function in 46 of 57 and rings exist in 8.
- **Two readings** [c]: trusting declared outlines, the largest piece holds a median 12 % of a large job's lines (6 %
  on the nine longest jobs); cautious (reads of shared state count as links), 64 %, mostly one ring (52 %), with the
  heaviest chain at 58 %. Under nine real plans: 0.8 to 0.9 % by the plans' own ties, 28 to 43 % with the authors'
  links added. Which reading a real run meets was not measured.
- **Units**: a plan's places are whole definitions; a plan's count times about 2.7 (2.0 to 3.6) gives counted places.

## 8. The emulator (11 December)

Source: `records/kit/4-results-and-tools/kit-emulator/` (`SPEC.md`, `EMULATION.md`, `PREDICTION.md`); code in
`records/kit/8-formula-programs/emulator/`; method from teaching material on simulation
(`records/method/learning-notes/MECHANISMS-SIMULATION.md`).

An event simulation of the kit's stages (requests, checks, looks, waves, rounds) and of the units design, drawing each
input from its band. **Validation**: fed a run's own counts it gives 0.85 to 0.89 of that run's time (bar 1.3: pass on
all four logged runs); with a job left out the error is 2.36 against a bar of 1.8 (a miss, after one revision), so its
times at sizes that never ran can be off by about that factor. **Its sealed prediction for the test by hand** (written
before any timed result was read): Hono, units 16.5 minutes (14.7 to 23.1), plain 17.6 (10.7 to 24.4); measured 13.5
and 4.5. The units arm fell inside its band; the plain arm was refuted, because a job's kind moves a plain session's
pace more than its band allowed.

## 9. What the mathematics can and cannot say

- It says what structure and cost must be for a split to pay: little through one hand, a slow plain session, enough
  lanes really served, a fast whole check. Length only sets what a gain is worth.
- It cannot say what a real run does: every figure for one to eight hours is computed; no job a plain session needs an
  hour for was ever timed; the one test by hand and two timed runs on unseen code are its only contact with sessions.
- Its weakest inputs are the ones that move it most: the plain session's pace for the job (measured four times, far
  faster than its first band), the share through one hand (two readings never reconciled), and widths served for
  sessions with tools side by side (never measured).

DONE
