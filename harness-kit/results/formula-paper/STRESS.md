# The kit speed-up formula stressed by programs only (stage B, part 1; 11 December 2026)

> **Read with `research-tree/build/KIT-CURRENT-FACTS.md` (note added 11 December 2026).** The figures in this file were worked out before the teammate's raw logs were measured, and were not computed again. Measured since on kit v3: the second model's look takes 5.7 s at the median and 7.6 s at the mean, not the fitted 33 s; a wave's own time is 84 s, not 29 s; each failed round failed on one place left without an accepted change, whose old text no longer built against the plan; accepted places always fitted (0 misfits in 1,005). Where this file and that one differ, that one is the later.

Kind analyse, Opus. Brief: `research-tree/build/units/formula-paper/briefs/B1-STRESS.md`. The owner's words, which
outrank it: `research-tree/build/units/formula-paper/OWNER-WORDS.md`. The formula under test:
`docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md` (not passed by the owner). No model was called,
nothing was installed or downloaded, and nothing was committed. The only fetch was `git fetch origin`, which the brief asks for.

**Standing: done.** Points 1 to 6 are done. Point 5 (the rival formulas) was run by a continuation, by the method
section 5 had decided plus one way round it needed (the wave time held at zero or above when f3 is left out): no rival
predicts the left-out jobs better than the formula.

Programs (new, in `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/stress/`): `lib.mjs` (imports
formula.mjs unchanged; its copy of kitTime matches formula.mjs to 4e-16, and its copy of the band matches to the last digit),
`sweep.mjs` (point 1), `limits.mjs` (point 2), `setup.mjs` (points 3 and 4), `rivals.mjs` (point 5). Outputs in
`kit-sandbox/runs2/formula/stress/`: `sweep.md/.json`, `limits.md/.json`, `setup.md/.json`, `rivals.md/.json`. Marks: [theorem], [identity],
[fit], [computed], [m] measured, [assumed].

## The answer

1. **Does any value give nonsense?** Within the range the formula covers, no. Every time is finite and positive; no
   lower bound lies above its upper bound; no band has its 10th above its 90th; the time moves the right way in every one of
   26 variables on 36 bases; nothing jumps (two steep spots, both continuous) [computed]. Nonsense comes only from values
   the formula does not cover, and in five cases the program fails to refuse them: p = 0 or c = 0 (infinite time); tries
   a place v < 1 (NaN, negative time, lower bound above upper; `design()` has no guard); w = -1; depth d = 0 (quietly
   read as 1); and n = 0 in the design's band (all draws NaN). There are **six real faults inside the range**:
   (a) the speed-up is reported for jobs that are never handed back (three rounds, then a stop). As built, 42 % of
   1,000-place runs are not handed back, and in the design 4 to 10 % of 3,000- to 10,000-place runs and 61 % at 100,000;
   (b) the design's r(n) uses the fitted phi whatever phi is in use; (c) the stated limit b/u leaves out (1 + w) and the
   extra rounds; (d) the formula places the writing at the geometric middle of its bound, but simulated greedy schedules
   sit near the lower end; (e) the chain term overstates chains of depth 3; (f) the check time (and the write's) enters
   as a median where the law of demands needs a mean, so the "identity" for f1's slots is an estimate.
2. **Do the limits agree with the theorems?** Mostly yes; three do not. With one resource the bound is exactly
   W/P <= T <= W/P + D, and 108 of 108 simulated greedy schedules fall inside it. The two-resource bound holds on 144 of
   144 simulated schedules. p* is exactly where A = B, and beyond it the lower end stops falling. Rounds tend to 1 as phi
   goes to 0. The positions law, the part 2 law and Amdahl's form come out exactly [identity]. Three disagreements:
   (i) for large n the speed-up tends to b/(u (1 + w)(1 + rho + rho^2)), not b/u: 4.45 against 5.00 for places that need
   thought with quick checks at 50 lanes, and 0.52 against 0.98 to 1.14 as built; (ii) beyond p* the formula's middle
   still credits more lanes with up to 25 %, while the simulation is flat; (iii) the part 9 law comes out only if a chain
   is one request long, and with the formula's own chain the slots take over at 30 to 196 places, not 2 to 10. As phi
   grows, the expected rounds stay finite for every phi < 1 with r(n) as programmed. With r(n) tied to phi they explode
   once phi >= 1/17: 1.6 x 10^9 rounds at 350 places.
3. **Which rival predicts the left-out jobs best? None beats the formula.** Each job left out in turn, the formula
   misses a run by a median factor 1.48, at most 2.81 (root mean square 1.81; FIT.md's 1.75 had nothing left out); with
   e1 out of fitting and scoring, 1.43 and 2.15 (1.54). The best rival on each measure: 2.19, 3.73 (2.32); with e1 out
   2.63, 3.76 (2.88). D174's two-number curves are no better, so its refutation clause is not met [computed]. Five jobs can show
   only a lead this large and consistent, and the f3 fold rests on a way round (section 5) [identity].
4. **The speed-up with the set-up taken out** (median, 10th to 90th, design; at 3,000 places, front and extra rounds
   out) [computed]:

   | kind | 4 lanes, 4 slots | 16 lanes, 4 slots | 50 lanes, 4 slots | 50 lanes, 16 slots |
   |---|---|---|---|---|
   | many like places | 0.11 | 0.28 | 0.33 | 1.00 (0.68 to 1.50) |
   | linked places | 0.29 | 0.65 | 0.75 | 2.31 (1.58 to 3.53) |
   | need thought, quick checks | 0.51 | 1.83 | 4.61 (3.01 to 7.38) | 5.80 (3.77 to 8.67) |
   | need thought, slow checks | 0.44 | 0.91 | 1.05 | 3.35 (2.32 to 5.02) |

   On jobs of an hour or more for the session, at 50 lanes and 16 slots, with the set-up out, the kit saves (median):
   46 min of a 60-min job that needs thought; 274 min of a 353-min one; 119 min of a 213-min linked job; 0 of a 78-min
   job of like places. At 16 lanes and 4 slots, three of the four kinds still lose time. **As built (16 lanes, 4 slots)**
   with the set-up out: 0.11, 0.31, 0.95 and 0.49 at 3,000 places. The set-up is not what loses the kit's time: the lanes
   and the check slots per place are.
5. **Where the bottleneck sits.** The front sets the time up to about 85 to 200 places (always for like places at 4
   slots). From there the check slots bind at 4 slots and the lanes bind at 4 lanes or with quick checks. At 50 lanes
   and 16 slots the **extra rounds** bind from about 600 to 800 places, and with the front out from about 100. At 1,000
   places the extra rounds take 11 to 37 % of the kit's time. Break-even, full formula, median (10th to 90th): need
   thought, quick checks, 121 places (49 to 549) at 50/16; slow checks, 206 (68 to 1,051); linked, 1,637 (396 to
   10,538); like places, none up to 100,000 at any width tried.
6. **What the logs changed: nothing.** None are on her branches: the build's `.gitignore` keeps `runs/`, `pair/`, `unit/`,
   `looks/` and `probe/` on the Mac that ran it. The 33 s look and the 29 s wave stay implied.

## 1. Every value (sweep.mjs; sweep.md)

Each of the 26 variables (n, d, s, C, a, b, p, c, t_w with and without its 90th, t_r, v, v_w, v_c, v_r, phi, phi with
r(n) tied, r(n), h, w, scan, plan factor, plan exponent, K, kf, most rounds) was swept alone over its measured range and
to 0, 1 and very large. That ran on 36 bases (4 kinds x 16, 350 and 3,000 places x built, design 4/4, design 50/16). A
fine grid of 2 % steps over nine continuous variables looked for jumps. Then the pairs, then the band at the edges.

| flag | where | whose fault |
|---|---|---|
| time infinite | p = 0, c = 0 | outside (p, c >= 1); no guard [computed] |
| NaN time, negative upper end, lower above upper, middle outside its ends, speed-up above the bound | v = 0.5, 0.9 (q = 1/v > 1 makes the tries law negative) | outside (v >= 1); `design()` has no guard; the band clamps v at 1 |
| time zero, speed-up infinite | w = -1 | outside (w >= 0) |
| time falls as d rises from 0 to 0.5 (0.82) | `(job.d \|\| 1)` reads d = 0 as 1 | outside (d >= 1); program changes the input quietly |
| band all NaN | n = 0, design | outside (n >= 1); program: `pick` gives 0 x (0/0)^u when the bound is 0 |
| job not handed back in more than 10 % of runs, speed-up still reported | as built at 350 places and up (42.5 % at 1,000, 84 % at 3,000, 100 % at 100,000); design 3.5 % at 3,000, 8 to 10 % at 10,000, 61 % at 100,000 (band); any phi >= 1/17 | **formula**: the speed-up of a job not handed back is undefined; the cap of three rounds hides it. The result should carry the share handed back |
| r(n) uses the fitted 0.33 % whatever phi is in use | phi = 0.76 %, 3,000 places: 8.8 % not handed back as programmed, 30.1 % tied; band medians move 2 % or less | **program** (formula.mjs line 188) |
| "jumps" | plan exponent from 0.58 at large n (elasticity ln n x share); v within 6 % of 1 for depth 3 (expected largest tries rise at slope n) | none: continuous and steep, as order statistics are (notes 3.4) |

Plan exponent: 0.549, standard error 0.070, 90 % interval 0.41 to 0.68 on eight runs. On the five jobs' means it is
0.56, 90 % interval 0.35 to 0.77 [fit]. Both exclude 1, so the front grows slower than the work, as the large-n limit
requires.

**Pairs.** n with phi (need thought, quick checks, 50/16): with phi = 0 the speed-up is 1.98 at 350 places and 4.27 at
10,000. At the fitted 0.33 % it is 1.36 and 3.05, with 0.2 % and 8.4 % not handed back. At phi = 5.9 % and 3,000 places
the formula still reports 2.15 with 64 % of runs not handed back (1.25 and 100 % with r tied) [computed].
p with c and s: the time never rises as p rises (0 of 20 cells). Beyond p* the lower end is flat (ratio 1.000) while the
middle falls a further 2 to 25 % [computed]. b with u: "no break-even if b is not above u" disagrees with the formula
twice. For like places, b = 4.2 against u 3.75 / 4.23 / 4.76 gives a speed-up of 0.87 at 10^6. For thought with quick
checks, b = 1.5 against u 1.07 / 1.40 / 1.82 gives 0.89. The rule needs u (1 + w)(1 + rho + rho^2) [computed].

## 2. The limits against the theorems (limits.mjs; limits.md)

- **One resource** [identity, computed]: slots unlimited give B = 0, lower = max(W/P, D) and upper = W/P + D on all eight
  cases. 108 of 108 simulated greedy schedules lie inside.
- **Large n** (design, 50 lanes, 4 slots) [computed]. The table gives the speed-up at 10^3 / 10^5 / 10^8, the
  hypothesis's b/u (middle), and b/(u (1 + w)(1 + rho + rho^2)) with rho = 17 phi = 0.056:

  | kind | at 10^3 / 10^5 / 10^8 | hypothesis b/u (sum to largest; middle) | corrected limit | not handed back at 10^5 |
  |---|---|---|---|---|
  | like places | 0.225 / 0.297 / 0.318 | 0.315 to 0.40; 0.355 | 0.319 | 65 % |
  | linked | 0.487 / 0.691 / 0.732 | 0.738 to 0.904; 0.817 | 0.734 | 65 % |
  | thought, quick checks | 1.70 / 3.67 / 4.45 | 3.84 to 6.52; 5.00 | 4.50 | 65 % |
  | thought, slow checks | 0.778 / 1.017 / 1.068 | 1.088 to 1.305; 1.19 | 1.07 | 65 % |

  As built (rho = 0.5, at the upper end) the limit is 0.06, 0.17, 0.52 and 0.28. That is 1.75 times below b/(u (1 + w)),
  and 100 % are not handed back from 10^4. With phi = 0 the speed-up tends to b/(u (1 + w)) (4.75 against 4.77). So the
  limit of 4 to 6 times exists only for jobs whose share handed back tends to zero.
- **p*** [identity]: A = B exactly at p* = 13.4, 11.2, 71.5 and 10.0 lanes. Going from p* to 4p* the lower end stays at
  1.000, the formula's middle falls to 0.87 to 0.96, and the upper end to 0.73 to 0.90. In the simulation (like places,
  350, 4 slots) the time at 13, 16, 32, 50 and 100 lanes is 1,440, 1,467, 1,477, 1,481 and 1,444 s: flat, as the
  bottleneck law says (notes 2.3). The formula's middle goes 1,959, 1,839, 1,630, 1,548, 1,471 [computed].
- **Rounds as phi goes to 0**: 1.000 at phi = 10^-6 for 16 to 3,000 places [computed].
- **As phi grows** [computed]. With no cap and r(n) as programmed, the round sizes fall to a fixed point of 17 places,
  so the expected rounds stay finite for phi < 1: 2.45 at 0.33 % and 3,000 places, 8.0 at 10 %, 1.3 x 10^5 at 50 %.
  With r(n) tied to phi (the design's "17 per place left"), r(n) = n once phi >= 1/17, and the expected rounds become
  (1 - phi)^-n: 1.6 x 10^9 at 350 places and phi = 5.9 %, beyond floating point at 3,000. As built (r = n/2, fixed
  point 1) they stay at 13 or fewer. With the cap of three, the share not handed back goes to 1 instead.
- **Special cases.** The positions law comes out with no difference on five cases [identity]. The part 2 law comes out
  exactly, as the break-even against one line of the same work, with a front of 3f + t and a chain of d(f + t)
  (5 / 8 / 7 / 5.667 / 14 against the law's same five) [identity]. Amdahl's form, as the kit against itself with the
  front as the serial part (sigma 0.040), gives 3.569, 9.975 and 16.817 at 4, 16 and 50 lanes, equal to p/(1 + sigma
  (p - 1)) [identity]. **The part 9 law does not come out** of the formula's own chain. It needs lanes unlimited and a
  chain of one request at depth one, and then the slots take over at 2, 5, 10 and 2 places against the law's 1.9, 1.5,
  9.6 and 1.3 (the 5 is depth 3). With the chain the formula uses (slow write + check + look), they take over at 30,
  119, 196 and 35 places [computed].
- **The bound against simulated schedules** [computed; the spreads of the check (0.3) and the look (0.5) are assumed,
  the write's 0.51 is measured]. 144 of 144 schedules fall inside [max(A, B, L), A + B + L]. Measured in logarithms, a
  schedule sits a share 0.08 of the way from the lower to the upper end at the median, and 0.35 at the 90th. The
  formula takes 0.5, and the band draws 0 to 1. At 100 to 1,000 places the simulated time is 0.64 to 0.97 of the
  formula's middle, and 0.99 to 1.2 of its lower end. In three cells (depth 3, or 10 places) it is below the formula's
  lower end (0.62 to 0.76). The cause is that L = d x expected largest tries x (90th write + check + look) overstates the
  chain.
- **Medians where means belong** [computed on assumed spreads]: if check times spread with sigma 0.3, 0.5 or 0.7 (in
  logs), f1's slot demand is 86, 93 or 105 min, not 82. The implied look falls from 33 s to 30, 26 or 20 s (with the
  write at its mean), and the limit for thought with quick checks at 50 lanes goes from 3.82-6.47 to as much as 4.08-7.31.

## 3. The kit already set up (setup.mjs; setup.md)

Design of D180, inputs drawn as formula.mjs draws them, 1,500 draws a cell; medians (10th to 90th) [computed]. "Front
out" means scan = 0 and no plan request before the first place. "Both out" also sets phi = 0 (one round). "Lower end"
puts the writing at its bound's lower end, where the simulated schedules fall. "Like for like" also takes out the
session's own 150 s start.

| kind | lanes/slots | full at 100 / 1,000 / 3,000 | front out | front and rounds out | same, lower end | like for like |
|---|---|---|---|---|---|---|
| like places | 16/4 | 0.24 / 0.20 / 0.21 | 0.41 / 0.24 / 0.24 | 0.48 / 0.30 / 0.28 | 0.66 / 0.39 / 0.37 | 0.23 / 0.27 / 0.28 |
| like places | 50/16 | 0.36 / 0.40 / 0.48 | 1.01 / 0.57 / 0.62 | 1.17 / 1.05 / 1.00 | 1.64 / 1.46 / 1.37 | 0.58 / 0.94 / 0.98 |
| linked | 16/4 | 0.36 / 0.44 / 0.50 | 0.52 / 0.51 / 0.55 | 0.64 / 0.67 / 0.65 | 0.97 / 0.85 / 0.85 | 0.47 / 0.63 / 0.66 |
| linked | 50/16 | 0.45 / 0.88 / 1.16 | 0.78 / 1.19 / 1.45 | 0.86 / 2.24 / 2.31 | 1.02 / 3.32 / 3.22 | 0.63 / 2.17 / 2.33 |
| thought, quick | 16/4 | 0.75 / 1.07 / 1.25 | 1.49 / 1.35 / 1.46 | 1.79 / 1.88 / 1.83 | 2.28 / 2.11 / 2.11 | 1.47 / 1.83 / 1.86 |
| thought, quick | 50/4 | 0.98 / 1.68 / 2.18 | 2.75 / 2.45 / 2.89 | 3.30 / 4.53 / 4.61 | 4.59 / 6.33 / 6.38 | 2.62 / 4.61 / 4.70 |
| thought, quick | 50/16 | 1.02 / 1.81 / 2.36 | 3.10 / 2.73 / 3.22 | 3.56 / 5.57 / 5.80 | 4.58 / 6.51 / 6.46 | 2.89 / 5.46 / 5.74 |
| thought, slow | 16/4 | 0.54 / 0.66 / 0.72 | 0.83 / 0.75 / 0.79 | 0.97 / 0.94 / 0.91 | 1.31 / 1.15 / 1.15 | 0.79 / 0.90 / 0.92 |
| thought, slow | 50/16 | 0.89 / 1.45 / 1.80 | 2.19 / 2.00 / 2.26 | 2.56 / 3.36 / 3.35 | 3.67 / 4.56 / 4.42 | 2.07 / 3.28 / 3.37 |

At 4 lanes every kind stays at 0.11 to 0.51 with both out. As built (16/4, its faults kept) with both out, at 100 /
1,000 / 3,000 places: like places 0.21 / 0.12 / 0.11; linked 0.35 / 0.31 / 0.31; quick 1.00 / 0.95 / 0.95; slow 0.55 /
0.49 / 0.49. Bands for every lanes/slots pair are in setup.md. Removing the kit's set-up but not the session's start
flatters small jobs: compare the like-for-like column at 100 places.

**Jobs of an hour or more for the session** (his measure: minutes back). Median minutes saved, both out, with 10th to
90th; negative means lost [computed]:

| kind | places (session) | 16/4 | 50/4 | 50/16 |
|---|---|---|---|---|
| like places | 3,000 (78 min) | -195 (-277 to -133) | -154 | 0 (-30 to +32) |
| linked | 822 (60 min) | -31 | -21 | +33 (+14 to +56) |
| linked | 3,000 (213 min) | -112 | -70 | +119 (+61 to +201) |
| thought, quick | 493 (60 min) | +25 | +44 | +46 (+31 to +67) |
| thought, quick | 3,000 (353 min) | +152 | +257 | +274 (+182 to +405) |
| thought, slow | 493 (60 min) | -6 | +3 | +39 (+24 to +60) |
| thought, slow | 3,000 (353 min) | -34 (-158 to +108) | +14 | +231 (+142 to +362) |

With the full formula (front and rounds in), the same cells give +18, +190, +27 and +147 min at 50/16 for the 60-min
quick job, the 353-min quick job, the 213-min linked job and the 353-min slow job [computed].

## 4. Where the bottleneck is (setup.mjs; setup.md, 4a and 4b)

Regions by the largest term (central inputs, middle of the bound) [computed]:

| kind | 4 lanes | 16/4 | 50/4 | 50/16 |
|---|---|---|---|---|
| like places | front, lanes from 24 | front, slots from 150 | front, slots from 150 | front, rounds from 803, lanes from 2,133 |
| linked | chain, lanes from 43 | chain, slots from 130 | chain, slots from 130 | chain, front from 173, rounds from 263, slots from 2,821 |
| thought, quick | front, lanes from 21 | front, lanes from 173 | front, rounds from 698, lanes from 1,855 | front, rounds from 803, lanes from 1,855 |
| thought, slow | front, lanes from 21 | front, slots from 85 | front, slots from 85 | front, rounds from 607, slots from 1,220 |

With the front out, the chain holds up to 14 to 56 places (130 to 173 for linked jobs); from there the same demands
follow, and at 50/16 the extra rounds bind from about 85 to 230 places. At 1,000 places the shares of the time are
front 6 to 32 %, extra rounds 11 to 37 %, and the binding resource 40 to 80 %. So at the widths that win, the next
term to cut is the extra rounds (phi and r(n)), then the plan request. The lanes come only after those.

Break-even size, median (10th to 90th), and the share of draws level by 3,000 places [computed]:

| kind | 16/4 | 16/16 | 50/4 | 50/16 |
|---|---|---|---|---|
| like places, full | none | none | none | none (10th 37,557) |
| linked, full | none | none (1,843 to none); 16 % | none | 1,637 (396 to 10,538); 69 % |
| linked, both out | none (433 to none); 11 % | 163 (90 to none); 66 % | none (87 to none); 28 % | 129 (78 to 246); 100 % |
| thought, quick, full | 675 (87 to 36,463); 74 % | 517 (78 to 8,318); 81 % | 125 (49 to 599); 100 % | 121 (49 to 549); 100 % |
| thought, slow, full | none (1,898 to none); 13 % | 933 (114 to 69,866); 69 % | none (459 to none); 31 % | 206 (68 to 1,051); 99 % |

With the front out, every kind but linked shows a "break-even" at 1 place. That is an artefact of keeping the
session's start while removing the kit's. Read those curves by their level at large sizes (section 3), not by their
first crossing.

## 5. Rival formulas, each job left out in turn (rivals.mjs; rivals.md, rivals.json)

Run by a continuation from the method this section had decided; what it added is said where it comes.

**Method as run.** One job out at a time: five folds, and four with e1 out of both fitting and scoring. Every model is
fitted on the other jobs' runs by the root mean square of the log of predicted over measured kit time, and predicts the
kit's whole time of each run of the job left out [fit, computed]. The rivals' numbers are held at zero or above (no
time is negative), fitted on their logarithms from three or four starts. Every model takes n; the codebase's s, C and d
are formula.mjs's cbJob, and the job left out gets its own codebase's values in every model that uses them (toml's
from t1, expr's C from e1, and, added here, Fomi's C of 43.4 s, which is f3's whole check): they are inputs measured at
their own stage, not fitted numbers [m]. F, the front of Amdahl's form, the positions law and the waves, is the mean
measured scan and plan phases of the runs fitted (named for Amdahl before; used alike in all three).
The formula is FIT.md's "from places alone" (as built, the upper end of the bound, rounds by their chance), with scan,
plan factor and exponent, h, w, phi, u and lambda refitted on each fold; the look's time follows from u [identity].
Kept: kf, f1's visits, q and r(n) = n/2 (all from f1, so f1's fold is flattered, and the waves rival gets the same
visits), the unit stage's write times and the build's constants. h is D178's "1, 2, 2, 2, 1, 1, 1, 1 over the eight
runs", read in the run table's order [assumed]; holding it at 1.4 moves the formula's errors by 0.03 or less
[computed]. Check: with FIT.md's choices on all eight the program gives FIT.md 6(b)'s predictions exactly, error 1.75
(1.45 without e1) [computed].

**f3 cannot be left out without a way round** [identity]. With f3 out the writing's u and lambda rest on f1 and f2, and
f2's place-runs are known only as 308 to 450. The two runs have nearly the same waves a place-run (0.032, and 0.035 at
f2's geometric 372), so they cannot tell the time of a place-run from the time of a wave; f3's 0.17 and 0.20 can. At
372, the middle the method chose, they fix u = 16.5 s and lambda = -79 s a wave, which no schedule has; the program
holds lambda at 0 (u 13.9 s, look 36.9 s) [fit, bounded]. At either end of f2's range the formula gives f3 no
prediction: at 308 the look comes out at -12 s; at 450 u is held at 0 and the look is -51 s [computed]. So its error
on f3 rests on f2's guessed place-runs and the bound. No other fold needs a bound: u 12.8 to 13.2 s, lambda 28.7 to
30.9 s, look 30 to 33 s [fit].

| model | form | numbers fitted on the other jobs |
|---|---|---|
| the formula | FIT.md 6(b), refitted on each fold | 8 (kf, f1's visits, q, r(n) kept) |
| Amdahl | F + C + w n/16 | 2: F, w |
| scalability law in the load | alpha + beta (n - 1) + kappa n (n - 1) | 3 |
| positions law | F + max(n/16, d) t + C | 2: F, t |
| two numbers, power | alpha n^beta | 2 |
| two numbers, line | alpha + beta n | 2 |
| waves on slots | F + ceil(n (v_w + v_r)/16) t + ceil(n v_c/4) s + C | 2: F, t (f1's visits kept) |

The universal scalability law in the lanes is not identified (16 lanes in all eight runs, notes 8.3), so it is fitted
in the load n, the strongest form the runs identify.

Each run's error with its job left out, as a factor (predicted over measured or its inverse, the larger; "low" means
predicted below measured) [computed]. All eight runs:

| run | kit measured, s [m] | formula | Amdahl | scalability law | positions law | alpha n^beta | alpha + beta n | waves on slots |
|---|---|---|---|---|---|---|---|---|
| e1-1 | 1,644 | 2.81 low | 1.47 low | 3.95 low | 1.53 low | 2.61 low | 3.00 low | 1.44 low |
| e1-2 | 1,452 | 2.32 low | 1.27 low | 3.44 low | 1.34 low | 2.09 low | 2.47 low | 1.26 low |
| f1-1 | 11,924 | 1.26 low | 2.18 low | 1.05 high | 2.91 low | 2.29 low | 1.79 low | 2.14 low |
| f2-1 | 9,672 | 1.52 low | 1.83 low | 1.42 low | 2.44 low | 2.00 low | 1.80 low | 1.79 low |
| f3-1 | 468 | 1.24 low | 2.35 high | 2.24 high | 3.29 high | 1.02 high | 1.87 high | 2.37 high |
| f3-2 | 350 | 1.01 high | 3.09 high | 2.99 high | 4.39 high | 1.21 high | 2.45 high | 3.16 high |
| t1-1 | 1,128 | 1.44 high | 2.70 high | 3.07 high | 2.04 high | 3.40 high | 3.07 high | 2.37 high |
| t1-2 | 654 | 2.17 high | 4.15 high | 4.52 high | 3.20 high | 5.12 high | 4.52 high | 3.73 high |

With e1 out of fitting and scoring:

| run | kit measured, s [m] | formula | Amdahl | scalability law | positions law | alpha n^beta | alpha + beta n | waves on slots |
|---|---|---|---|---|---|---|---|---|
| f1-1 | 11,924 | 1.28 low | 2.48 low | 1.21 high | 3.26 low | 2.45 low | 2.03 low | 2.42 low |
| f2-1 | 9,672 | 1.55 low | 2.26 low | 1.26 low | 2.89 low | 2.18 low | 2.07 low | 2.14 low |
| f3-1 | 468 | 1.43 low | 2.78 high | 13.42 low | 3.65 high | 31.87 low | 3.76 low | 2.80 high |
| f3-2 | 350 | 1.15 low | 3.67 high | 12.73 low | 4.87 high | 32.35 low | 3.38 low | 3.74 high |
| t1-1 | 1,128 | 1.43 high | 2.79 high | 2.44 high | 2.14 high | 3.00 high | 2.44 high | 2.47 high |
| t1-2 | 654 | 2.15 high | 4.34 high | 3.59 high | 3.40 high | 4.49 high | 3.59 high | 3.92 high |

| model | numbers | in sample, all eight (rms) | left out, all eight: median / largest / rms | e1 out of both: median / largest / rms | jobs on which the formula does better (all; e1 out) |
|---|---|---|---|---|---|
| the formula | 8 | 1.75 | 1.48 / 2.81 (e1-1) / 1.81 | 1.43 / 2.15 (t1-2) / 1.54 | - |
| Amdahl | 2 | 1.98 | 2.26 / 4.15 (t1-2) / 2.41 | 2.79 / 4.34 (t1-2) / 3.04 | 4 of 5; 4 of 4 |
| scalability law | 3 | 1.67 | 3.03 / 4.52 (t1-2) / 2.87 | 3.02 / 13.42 (f3-1) / 5.05 | 3 of 5; 2 of 4 |
| positions law | 2 | 2.23 | 2.68 / 4.39 (f3-2) / 2.66 | 3.33 / 4.87 (f3-2) / 3.35 | 4 of 5; 4 of 4 |
| alpha n^beta | 2 | 1.90 | 2.19 / 5.12 (t1-2) / 2.52 | 3.74 / 32.35 (f3-2) / 8.99 | 3 of 5; 4 of 4 |
| alpha + beta n | 2 | 1.82 | 2.46 / 4.52 (t1-2) / 2.62 | 2.91 / 3.76 (f3-1) / 2.88 | 5 of 5; 4 of 4 |
| waves on slots | 2 | 1.91 | 2.25 / 3.73 (t1-2) / 2.32 | 2.63 / 3.92 (t1-2) / 2.91 | 4 of 5; 4 of 4 |

rms is exp of the root mean square of the log ratio, FIT.md's measure; a job's error is the mean of its runs' logs
[computed]. The numbers each model fitted on each fold are in rivals.md.

**Verdict.** No rival predicts the left-out jobs better than the formula, on any of the three measures, in either set
[computed]. Over all eight the nearest are the waves (rms 2.32, largest 3.73) and the power curve (median 2.19): the
formula's 1.81, 2.81 and 1.48 are 0.68 to 0.78 of theirs. With e1 out, the formula's 1.54, 1.43 and 2.15 are 0.53 to
0.57 of the best rival's (the line's 2.88 and 3.76; the waves' 2.63). D174's clause, "a two-number fitted curve
predicts jobs left out better than the formula does", is not met: the better curve misses by rms 2.52 (power, all
eight) and 2.88 (line, e1 out) against 1.81 and 1.54. The formula's own error left out, beside FIT.md's: 1.81 against
1.75 over all eight; 1.51 against 1.45 with e1 kept in the fit but not scored; 1.54 with e1 out of both. Leaving the
job out costs it a factor 1.03 to 1.06, because its numbers are fitted on the phases, not on the totals [computed].

Rivals do better on some jobs. On e1, four of them (1.35 to 2.34 against 2.55): e1's three rounds came from the build's
crashing placeholders, which phi leaves out as a fault, while the rivals' numbers, fitted mostly on f1 and f2's
three-round runs, carry such rounds in them. On f1 and f2 the scalability law (1.05 and 1.42 against 1.26 and 1.52):
its n^2 term takes up the third round both ran, where the formula expects about two; once e1 is out it misses f3 by 13,
with no small job left to fix its constant. The formula's misses lean one way: low on every run of more than one round
(e1, f1, f2), high on both t1 runs, where it carries Fomi's look and wave times (about 31 s and 30 s) to toml, whose
writing took 9.1 and 5.7 s a place-run against f1's 13.1 (FIT.md section 3) [computed]. That is a structural miss, not
noise.

**What this can and cannot show.**
- It can show that no rival here, each in the strongest form decided before the run, predicts these five jobs better.
  The formula does better than the line on all five jobs, and than five of the six rivals on all four with e1 out. If
  two models were equally good, one would do better on all five jobs by chance with 1/32, on all four with 1/16
  [computed]: the clearest lead here is at the edge of what five jobs can show, and against the scalability law,
  better on the two big jobs, nothing can be said job by job.
- In sample the scalability law fits the eight runs best (1.67 against the formula's 1.75), and left out it is second
  worst (2.87): only the left-out test tells them apart [computed].
- It cannot rank the rivals: over all eight their rms lie within a factor 1.24 of one another, under the 1.29 between
  two runs of one job (FIT.md) [computed]. With e1 out, the power curve and the scalability law fail on f3 alone.
- It says nothing of lanes, slots or a pipeline without the build's faults: all eight runs are one build at 16 lanes
  and 4 slots on three codebases, so only the terms in the size were tested.
- The information is not equal. The formula is fitted on the runs' phase times, place-runs, waves and failures; the
  rivals on their totals and, three of them, the measured front. A rival given the phase data (Amdahl's form with a
  front that grows with n, say) was not tried. The leaks of f1's visits, kf, q and r(n) favour the formula and the
  waves on f1's fold.
- The formula's f3 fold rests on f2's guessed place-runs and the bound on lambda (above).
- Left out, the formula misses t1-2 by 2.17 and f2-1 by 1.52, above D182's 1.5; D182's test is set for when her
  per-request logs are in, so this does not decide it.

## 6. Her per-request logs

None. `git -c core.longpaths=true fetch origin` gave 13 branches. On `origin/work/kit-v3-build` (aba7737c), the folder
`harness-kit-v3/build/` holds the reports, `config.json` and the Rust source. Its `.gitignore` reads "Raw run evidence
stays on the Mac that ran it", covering `runs/`, `pair/`, `unit/`, `looks/` and `probe/`; `REPORT.md` was made from
`pair/final/rows.jsonl`, which is ignored too. No branch holds a kit `facts.jsonl` or the like. The section 6 tests
were not run again.

## What was not tested

The two runs per job; the distribution of check and look times (the spreads in 2g and 2h are assumed); any codebase
but the three of the test; the session's b beyond one job a kind; whether 50 lanes serve as 50. Everything here is
the formula's arithmetic, stressed. It is not a measurement of the kit.

DONE
