# Stage C0: the kit's speed-up formula repaired and stressed again (programs only; 11 December 2026)

> **Read with `research-tree/build/KIT-CURRENT-FACTS.md` (note added 11 December 2026).** The figures in this file were worked out before the teammate's raw logs were measured, and were not computed again. Measured since on kit v3: the second model's look takes 5.7 s at the median and 7.6 s at the mean, not the fitted 33 s; a wave's own time is 84 s, not 29 s; each failed round failed on one place left without an accepted change, whose old text no longer built against the plan; accepted places always fitted (0 misfits in 1,005). Where this file and that one differ, that one is the later.

Kind analyse, Opus. Brief: `briefs/C0-REPAIR.md`; the owner's words (`OWNER-WORDS.md`) outrank it. No model was called;
nothing was installed, downloaded or committed. Two helpers: the first built the repairs and stopped at its window's line;
the second (this text) ran the stress, found and repaired two numeric faults, and decided the tests. Programs in
`C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/`, outputs in `.../kit-sandbox/runs2/formula/stress-v2/`.

## Answer

**C0 passes all three tests.** Every figure below is the formula's own estimate on eight measured runs (sizes 5 to 352
places). None of it is a new measurement.

1. **No value inside the stated range gives nonsense: passes.** `sweep-v2`: 25 inputs over 36 bases. It found 0 kinds of
   nonsense and no place where the time runs the wrong way. The guard refused 540 evaluations outside the range; they
   are counted apart. Endless times come only where a law says so: as built at 10^6 places (H = 0 under its cap on
   rounds, the yield law), and in the design at rho = 17 phi >= 1 (the rework never settles). This stage found and
   repaired two faults in `formula-v2.mjs` (see "Numeric repairs"). After them, a 2 % step causes a sudden jump in only
   one place: rho = 1, the pole of the forced flow law. T (1 - rho) holds near-constant from 1 - rho = 0.1 down to
   1e-15. Past that point the cap m <= n takes over, at a distance from rho = 1 that floating point cannot resolve.
   8,047 other steps are steep stretches of a continuous curve; a 12-step bisection showed each one shrinks with the step.
2. **Every limit equals its theorem, or the disagreement is written into the formula: passes.**
   - Large jobs: speed-up over the limit b (1 - rho)/(u_bot (1 + w)) is 0.974 to 0.995 at 10^8 places, 0.996 to 0.999
     at 10^10, 0.9994 to 0.9998 at 10^12. The gap is the front, which grows as n^0.55 and so has a vanishing share.
   - Beyond p*: more lanes give nothing (time at 4 p* over time at p* = 1), as the bottleneck law says.
   - Rounds settle for rho < 1 and diverge for rho >= 1. As built, H goes to 0.
   - The positions law, the part 2 law and Amdahl's form are matched exactly.
   - The part 9 law differs, and the difference is written into the formula (item iii).
   - 480 of 480 simulated greedy schedules fall inside the bound [max(A, B, L), A + B + L].
3. **Left-one-job-out error, root mean square over all eight, not worse than 1.81: passes, only just.** It is 1.8006
   after against 1.8052 before. The median is 1.475 (1.48 before). The largest is still 2.81 (e1-1). With e1 out of both
   fitting and scoring: 1.531 (1.538). The formula still beats every rival: the best rival by rms is "waves on slots" at
   2.32. The repairs fix structure at the edges of the range. They hardly change the fit inside it: the in-sample error
   is 1.74 (1.75 before).

**Speed-up with the set-up out**, at 3,000 places. Each cell is the median of 1,500 draws, given for the four kinds:
many like places / linked / need thought, quick checks / need thought, slow checks.

| pipeline | variant | before | after |
|---|---|---|---|
| design 16/4 | front out (the set-up out; rounds kept) | 0.24, 0.55, 1.46, 0.79 | 0.28, 0.65, 1.58, 0.90 |
| design 50/16 | front out | 0.62, 1.45, 3.22, 2.26 | 0.73, 1.78, 3.45, 2.59 |
| design 16/4 | front and rounds out | 0.28, 0.65, 1.83, 0.91 | 0.36, 0.81, 2.16, 1.10 |
| design 50/16 | front and rounds out | 1.00, 2.31, 5.80, 3.35 | 1.32, 3.05, 6.48, 4.18 |
| as built 16/4 | front and rounds out | 0.11, 0.31, 0.95, 0.49 | 0.11, 0.30, 0.98, 0.48 |
| as built 16/4 | front out | 0.06, 0.17, 0.50, 0.27 (per attempt) | 0.01, 0.03, 0.08, 0.04 (per job done) |

With the set-up included, after: 16/4 gives 0.24, 0.58, 1.33, 0.81 and 50/16 gives 0.54, 1.35, 2.49, 2.00. The design
gains for two reasons. Its writing now sits at the balanced bound, which the simulated schedules match (median ratio
1.00, 0.81 to 1.23), rather than at the old geometric middle, which ran 13 % high. And its rounds follow the phi in use.
As built is run again until a job is handed back; at 3,000 places it hands back about one job in eleven when phi is
0.33 %.

**Break-even size** (full formula, set-up included; median of 400 draws; four kinds as above):

| lanes/slots | before | after |
|---|---|---|
| 50/16 | none, 1,637, 121, 206 | none, 906, 105, 163 |
| 16/4 | none, none, 675, none | none, none, 459, none |
| 16/16 | none, none, 517, 933 | none, 11,860, 473, 517 |
| 50/4 | none, none, 125, none | none, none, 99, none |

With the front out, the break-even at 50/16 is 1, 90, 1, 1 (before 1, 396, 1, 1). A figure of 1 means the kit is faster
from the first place, where the session's own 150 s start dominates. For many like places it is slower again at large
sizes: 0.73 at 3,000. Which term sets the kit's time, size by size, is in `setup-v2.md` section 4a.

## The list of repairs, each with its result

| item | finding (STRESS) | repair | basis | result |
|---|---|---|---|---|
| (a) | speed-up reported for jobs never handed back | the result carries H; the speed-up is the session over attempt time / H; the design has no hard stop (audit B6) | yield law (notes 6.2, Gershwin); Wald's identity; audit B6 | as built, the speed-up per job done falls to 0 with n (H 0.56 at 1,000 places, 0.09 at 3,000); the design keeps H = 1; no speed-up for a job not handed back |
| (b) | r(n) uses the fitted phi whatever phi is in use | r(m) = min(m, 17 m phi / (1 - (1 - phi)^m)); rounds summed to the fixed point and closed by the geometric tail | conditional mean of a binomial [identity]; forced flow law (notes 1.2): visits 1/(1 - rho) | rounds settle for rho < 1 and diverge at rho >= 1 (limits-v2 2d/2e); T is proportional to 1/(1 - rho) near the pole |
| (c), (i) | stated limit b/u leaves out (1 + w) and the rounds | limit b (1 - rho)/(u_bot (1 + w)) for the design; 0 as built | bottleneck law (notes 2.2, 2.3) with the rework visits | ratio to the limit tends to 1 (0.9994 at 10^12) |
| (d), (ii) | writing at the geometric middle; more lanes credited beyond p* | no barrier: writing at tau + (m - 1) max(A, B)/m, or L if longer, kept inside [max(A, B, L), A + B + L] | balanced system bound, D + (N - 1) Dmax (Lazowska ch. 5, 5.4, table 5.2) | flat beyond p*; against 480 simulated schedules, sim/point median 1.00 (0.81 to 1.23), rms of the log 0.074 (old middle 0.18) |
| (e) | chain overstated | L = d tau + sqrt(d) sd_tau e(m/d) | notes 3.5 (normal path sum), 3.4 (largest of k) | e(m) exact to 4 places; every simulated schedule inside the bound |
| (f) | medians where the law of demands needs means | every service time at its mean, median x exp(sigma^2/2); the look implied again | demand law (notes 1.2) | u 13.24 s and lambda 28.7 s unchanged; look 30.1 s (33.0); f1's slot demand 85.8 min (82.0); in sample 1.74 (1.44 without e1) |
| (iii) | part 9 law holds only for a chain of one request | written into the formula; see "The repaired formula", the slots' threshold | notes 3.3 | with one request a level the formula gives 2, 5, 10, 2 places (law 1.9, 1.5, 9.6, 1.3); it differs only for linked, whose d = 3 makes the chain three requests where the law takes one; with a place's own chain: 29, 61, 153, 24 |
| guards | p = 0, c = 0, v < 1, w = -1, d = 0, n = 0 not refused | `refuse()` names every input outside its range | the stated range | all refused; sweep-v2 refused 540 evaluations, none passed through |

### Numeric repairs made in this stage (found by the stress; both in `formula-v2.mjs`, marked in its header)

1. **H through logs.** The first sweep-v2 run found the as-built time per job done jumping 1.8 to 2.5 times between 2 %
   steps of n near 42,000 places. Cause: H = 1 - reach was computed by subtraction where H is near 1e-15, so H could
   only move in whole rounding steps. Repair: H = -expm1(sum of log1p(-keep)). After it, the 72 jumps are gone and
   every other output is unchanged to the last printed digit.
2. **Rounds near rho = 1.** A direct check (design 50/16, 350 and 3,000 places) found three things:
   - T (1 - rho) stays constant from 1 - rho = 0.1 to 1e-4, as the law says.
   - For 1 - rho from 1e-6 to 1e-8, the sum was cut at 100,000 rounds. The time came out too low, up to 15 times.
   - Below 1e-9, the 1e-9 test of a fixed point mistook a slow approach for a fixed point at m = n. The time came out
     up to e^(n phi) too high.

   Repair: m* is known in closed form, (1 - phi)^m* = 1 - rho. A fixed point is now accepted only at m*, at the cap
   m = n or at the floor m = 1. A slow approach (after 1,000 steps) is summed B rounds at a time, with m moving at most
   0.1 % a step along the local contraction. After it, T (1 - rho) is 1.2e3 to 2.2e3 (350 places) and 7.9e3 to 1.1e4
   (3,000 places) all the way to 1 - rho = 1e-15, settled, in 2 ms or less. Every stress output is unchanged.

## The repaired formula (formula-v2.mjs), in full

Inputs. Places n >= 1. The job:
- s: the check's median, in seconds a place;
- C: the whole check;
- d >= 1: the depth.

The pipeline:
- p >= 1 lanes and c >= 1 check slots;
- visits a place: v_w and v_c >= 1 (write and check), v_r >= 0 (looks);
- pass share q, at most K tries, phi = the share of places left after a round (0 to 1);
- w = time in no phase, kf = the failed whole check's factor;
- t_w and t_r: the write's and the look's means;
- sigma_w, sigma_s, sigma_r: the spreads of the logs;
- the front: scan + h1 headA n^headB;
- r = 17 (design) or rerun(m) = m/2 (as built); a barrier and a cap of 3 rounds (as built only).

The session: a + b n. The guard refuses every input outside these ranges and names it.

- One place: s_bar = s exp(sigma_s^2/2). The lanes' demand is l = v_w t_w + v_r t_r, the slots' demand is sg = v_c s_bar,
  and tau = l + sg. Its variance is E[T] Var(t_w + s_bar) + Var(T)(t_w + s_bar)^2 + v_r t_r^2 (e^(sigma_r^2) - 1) +
  f(1 - f) t_r^2, where T is the tries a place (from q and K), f is the fractional part of v_r, and a lognormal mean t
  has variance t^2 (e^(sigma^2) - 1).
- One round of m places:
  - A = m l / p and B = m sg / c;
  - the chain L = d tau + sqrt(d) sd e(m/d) (as built: d x passes x lambda);
  - the bound [max(A, B, L), A + B + L];
  - the writing W(m) = A + B + L with a barrier; with none, min(A + B + L, max(lo, L, tau + (m - 1) max(A, B)/m)).
- Rounds:
  - keep(m) = (1 - phi)^m, pf = 1 - keep.
  - Next round: m' = max(1, min(m, r m phi / (1 - keep(m)))) in the design; m/2 as built.
  - A round costs W(m) + C (1 - pf + pf kf), plus one plan request after the first.
  - The design runs until every place is accepted. At m* (or at the cap or the floor) the tail is geometric: pf/keep
    more rounds.
  - As built stops after 3 rounds: H = 1 - product of pf, taken through logs.
- Time: T = (front + W(n) + C + the expected later rounds) (1 + w). The time per job done is T / H, and the speed-up is
  (a + b n) / (T / H).
- Limits:
  - The design tends to b (1 - rho) / (u_bot (1 + w)), with rho = r phi and u_bot = max(l/p, sg/c), when rho < 1; to 0
    when rho >= 1.
  - As built tends to 0.
  - p* = c l / sg: no lane beyond it adds anything.
- The slots' threshold (item iii, written in): the slots set the pace from the first n with n v_c s_bar / c >= L(n). With
  the chain taken as one request a level this is the part 9 law, n v s / c >= d x 7.2 s. The law's own statement holds
  for d = 1 only. With a place's own chain, the slots take over later (29 to 153 places for the four kinds).

## The two cases no source settles

**Case 1: the as-built job that is not handed back.**
- Option A, run again (the yield law; taken): the time per job done is attempt / H. It predicts a large-job limit of 0.
  At phi 0.33 %, H is 0.56 at 1,000 places, 0.09 at 3,000 and about 1e-36 at 100,000. At 3,000 places with the set-up
  out the speed-up is 0.01 to 0.08.
- Option B, finished by hand: the time is the attempt + a + b x the places left. It predicts a positive large-job limit,
  set by the attempt's three rounds (n, n/2, n/4 places, with the barrier) plus a short session for the places left
  (about phi n/4: some 2.5 places at 3,000). The speed-up would sit near the attempt's own, as STRESS computed it per
  attempt (0.06 to 0.50 at 3,000 places, front out).
- What settles it: the runs that left places unaccepted (f1, 2 of 694; f2, 2 of 362). Were those places run again or
  finished by hand, and how long did it take? Or measure H directly by running one job several times.

**Case 2: where a schedule with no barrier sits between its bounds, beyond the balanced bound's own assumptions.** The
bound is a theorem for separable networks and exact for a deterministic flow line. Our tasks have spreads, and two of the
three are assumed.
- Option A, the balanced-bound point (taken): the simulation over the point has median 1.00 (0.81 to 1.23).
- Option B, the lower end max(A, B, L): the simulation over it has median 1.05 (0.88 to 1.59). This predicts a shorter
  writing, so larger speed-ups.
- Option C, a point placed by the measured spreads.

The check's spread is the lever. Over sigma_s 0 to 0.7, at 50/16 for places that need thought with quick checks:
- the limit moves from 5.81 to 8.3;
- the speed-up at 3,000 places moves from 2.50 to 2.89.

The look's spread changes neither. What settles it: the check's and the look's spreads measured on the runs (plan stages
C1, or C3 and C4), and one run with no barrier at known p, c and n, its writing time set against the bound.

## What was run (in place of "What is left")

All in the sandbox; each run took 5 s or less. formula-v2 was run again after each numeric repair, and the stress
programs after it. The final outputs match the formula as it now stands.

- `node scripts/v2/formula/formula-v2.mjs`: self-checks and refit (`fit-v2.md`). At zero spread it gives formula.mjs's
  kitTime to 1.7e-8 on 21 cases.
- `stress/limits-v2.mjs`: 2b to 2h (`limits-v2.md`).
- `stress/rivals-v2.mjs`: rivals.mjs with only the formula model changed. Look = ((u - check a place-run at its mean) x 16
  - v_w x 8.18) / v_r; the prediction is kitTime as built, upper end, attempt time. The f3 fold keeps its way round: f2's
  place-runs at 372, lambda held at 0. Its check reproduces fit-v2 to 0 (`rivals-v2.md`).
- `stress/setup-v2.mjs`: the band and kitTime of formula-v2. Covers front out, front and rounds out, like for like, the
  regions, and the break-even at 16/4, 16/16, 50/4 and 50/16 (400 draws). The writing sits at the formula point, not at a
  drawn position (`setup-v2.md`, with a summary at its end).
- `stress/sweep-v2.mjs`: sweep.mjs through `speedup()` in a try/catch. Refused inputs and lawful endless times are counted
  apart. The spreads replace the old "t_w alone". Each flagged step is bisected into jumps and steep stretches. The pairs
  are left to limits-v2 (`sweep-v2.md`).

## What was not tested

- No new measurement. Every figure at 3,000 places, and every figure for the design (no barrier, r = 17, w = 5 %), comes
  from the formula; the design has never run. The left-out test rests on eight runs of five jobs, 5 to 352 places, on
  three codebases.
- The check's and the look's spreads (0.3 and 0.5) are assumed. The balanced bound was checked against simulated
  schedules only, not against real runs without a barrier.
- The band's Monte Carlo (`kitSample`) still sums rounds one by one. It is drawn only with phi <= 0.76 % (rho <= 0.13), so
  it never comes near the pole. It was not repaired for rho near 1.
- The two cases above are not settled. The as-built figures per job done depend on Case 1.
- One form of the formula was stressed. A different chain or rounds model was not tried; nothing here rules out another.

DONE
