# A speed-up formula for the kit pipeline: a reasoned hypothesis (11 December 2026)

> **Read with `research-tree/build/KIT-CURRENT-FACTS.md` (note added 11 December 2026).** The figures in this file were worked out before the teammate's raw logs were measured, and were not computed again. Measured since on kit v3: the second model's look takes 5.7 s at the median and 7.6 s at the mean, not the fitted 33 s; a wave's own time is 84 s, not 29 s; each failed round failed on one place left without an accepted change, whose old text no longer built against the plan; accepted places always fitted (0 misfits in 1,005). Where this file and that one differ, that one is the later.

Written by session 756774db (kind analyse, Fable) on a card of the positions session. His words are in
`research-tree/build/KIT-FORMULA-STATE.md` and outrank this file.

**Standing. A formula on paper, fitted and tested by programs on figures that were already measured. No model was
called, no pipeline built, no codebase run, and he has not passed it.** Every number is marked: [theorem] proved from
stated assumptions; [identity] true by counting; [fit] a number fitted to the kit v3 runs; [m] measured by the
teammate's report; [assumed] an input nobody has measured; [mine] this session's reasoning.

Not reached by a graph of thoughts: one session read the teaching material itself, derived the formula term by term in the order of section 4, and fitted and tested it by small programs; no separate thoughts were generated or scored.

Programs and their outputs are in `C:\Users\User\Documents\projects\kit-sandbox` (`scripts/v2/formula/`,
`runs2/formula/`). The learning notes behind every term: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md`
(called "the notes" below, with entry numbers).

## 1. What he asked

"We should be able to compute our own speed up formula for this specific pipeline itself, which we can test and see
and refine such that it gives an accurate result of what type of code changes, what type of things grant how much
speed up and how much we have improved that from the baseline"; "We need a formula, an arithmetic that explains this
behavior of our pipeline. Does that require the whole pipeline to be built? What type of testing it requires?"; and
that a session first "intensively learn how such formulas are made from scratch for pipelines and how they're proven",
so "that we can mathmatically map out behavior and be confident on the trustability of the results and map the curve
on a graph".

## 2. The answer in short

1. **There is one formula, and most of it is not fitted.** The kit's time is its front, plus for each round the
   writing and the whole check. The writing of a round lies between the largest and the sum of three demands:
   request seconds over the lanes, check seconds over the check slots, and the longest chain [theorem]. A round
   fails when one place is left, so the chance of a second round grows with the size of the job [theorem on one
   assumption]. The plain session is one line of work: a start plus its seconds a place. Fitted: the scan, the plan
   request against size, the look's time, the share of places left, the session's seconds a place.
2. **How well it predicts.** Given a run's own counts it gives the kit's time within a factor 1.37 over the eight
   runs, 1.47 over the five whose writing was not fitted on them. From the job's size and its codebase's check time
   alone: 1.75, or 1.45 without the two runs that lost their rounds to the build's crashing stand-ins. Four of the
   eight measured speed-ups lie inside the formula's band. That is a test on five jobs on one machine; it is not
   more.
3. **What it says.** One pass of the kit for one place (write, check, look) takes about 40 to 60 s; the plain session
   spent 1.5 to 10 s on a place. So the kit has to do many places side by side to be level, after a front of 3 to 12
   minutes that the session does not have. It loses on any job under about 50 places, on wide jobs of like places at
   every size, with slow checks at 4 check slots, and at 4 lanes on every kind of job. Its best case is places that
   need thought, with quick checks, at about 50 lanes: level at about 100 places, 1.3 times at 350 (band 0.8 to 2.1)
   and 1.7 at 1,000 (1.1 to 2.5). The limit of 4 to 6 times belongs to jobs far larger than any measured: at 1,000
   places the plan request and the rounds still take about half the kit's time. Of the 900 counted changes, 2.1 %
   have 100 places or more; for the typical one the formula gives 0.14 to 0.24.
4. **It does not need the whole pipeline to be built.** It needs six inputs, each measurable at its own stage, four
   of them with no pipeline at all; the pipeline is needed once, to verify the projection on a few jobs chosen in
   advance (section 10).
5. **Not known.** The session's seconds a place for a kind of job (one job a kind, and one pair of runs that differ
   four times); the look's time and the wave latency apart from each other (one fit on three runs); tries a place
   without second writers; whether 50 requests in flight are served as 50; every codebase and language but the three
   of the test.

## 3. The formula

The job: n, its places; d, the levels of places that must wait for one another; s, the seconds of the checks that
reach one place; C, the seconds of the whole check; and for the plain session a, its start, and b, its seconds a
place. The pipeline: p lanes (requests in flight); c check slots; t_w, t_r the seconds of one write and one look;
v_w, v_c, v_r the writes, checks and looks a place gets in a round; phi, the share of places left unaccepted in a
round; r(n), the places a failed round writes again; h, the plan requests before the first place; w, the share of
time in no phase.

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

| term | standing | value, and where it comes from |
|---|---|---|
| phases add | [identity] | her report's phases: scan, head, writing, whole checks, hand-back |
| writing between the largest and the sum | [theorem] notes 3.3; assumes times that do not depend on how many run at once | as built (a barrier inside each wave) it is the sum: f1 163.7 min by the terms, 161.8 measured [fit, on the run] |
| B on f1 | [identity] | 1,377 checks x 14.3 s / 4 slots = 82 min of the 162 min of writing [m] |
| scan | [fit] | 145 s, from 92 to 249, the same at 5 and at 352 places |
| plan request | [fit] | 17.1 x n^0.55 s a try; 1.4 tries before the first place; one more for each later round |
| t_w | [m] | 7.2 s median, 13.8 s at the 90th (her unit stage, one request, no tools) |
| t_r | [fit] implied | 33 s: what is left of f1's writing after the checks and the waves, shared over its looks |
| v_w, v_c, v_r as built | [m] f1 | 2.07, 1.98, 2.53 a place-run (two writers a place, a look on each passing attempt, planted faults) |
| v for the design | [assumed] | 1.05 for like places (f1 without the second writer), 1.3, 1.5 for places that need thought |
| phi | [fit] | 4 of 1,205 place-runs: 0.33 % (90 % interval 0.11 to 0.76 %) |
| a round fails with 1 - (1 - phi)^n | [theorem] if places fail independently | 350 places: 69 % (33 to 93 %); 70 places: 21 %; 5 places: 1.6 % |
| r(n) | [fit], two runs | as built 0.95 n on f1, about 0.2 n on f2; by design the places a need touches: 17 on f1's last round |
| a, b | [fit], one job a kind | a = 150 s; b = 1.5 s (f1), 4.2 s (f2), 4.4 to 10 s (e1, f3, t1's second run) |
| w | [fit] | 8.6 % as built (set-up, each round's frozen copy) |

## 4. The graph of decisions, and the decisions

D174 (what kind of formula) decides D175 (the writing of a round), D176 (tries and looks), D177 (rounds), D178 (the
front) and D179 (the plain session). D175 to D179 decide D180 (the speed-up, its lines, the kinds of job). D176 and
D178 decide D181 (tokens). D174 decides D182 (how it is fitted and tested). D180 and D182 decide D183 (what has to be
measured, and what needs the pipeline). The numbers continue the kit's own (D125 to D173).

### D174. The kind of formula: laws for the structure, inputs measured where they arise, few fitted numbers

**Depends on.** His question; the three results of 10 and 11 December; notes 7.1, 7.6, 8.3.

**Alternatives.** (a) A curve fitted to the eight runs: time against places. (b) One of the laws of speed-up taken
whole, its numbers fitted. (c) A simulation of the pipeline, event by event. (d) The time written as the sum of the
pipeline's phases, each phase bounded by a law that needs no assumption about chance, each input measured at its own
stage, and a fitted number only where no law exists.

**Ruled out.** (a): eight runs of five jobs on three codebases carry two fitted numbers a side at most (notes 8.3),
and a fitted curve says nothing of a pipeline changed in any part (notes 7.2, 8.6). Tried on the plain session, a line
and a power of the places miss the job left out by a factor 1.5 to 3.7 (section 6). (b): those laws describe workers
that return to one shared station (notes 4.1, 5.1 to 5.3); the kit has a front, two limited resources, a chain and
rounds, and is compared with another program, not with itself on one lane (notes 5.4). They come out of (d) as
special cases: the limit b / u and the lanes p*. (c): it needs every distribution the run logs hold, which are on her
machine, and it explains nothing by itself; the note on chains with uncertain times uses simulation to check a
formula (notes 3.5).

**Choice.** (d).

**Why.** "The function class C is the degree of freedom available to the system's designer" and a larger class is
not better (N 1.1): with eight runs the class must be fixed by structure, not by data. The course text on performance
says the same of this field: with many free numbers a model is over-fitted, "so a simple, theory-grounded model is
often preferable" (notes 7.6). The laws used (notes 1.1, 1.2, 2.2, 3.3) hold for any distribution of times, so what
has to be fitted is only what no law gives: the front, the look's time, the share left, the session's seconds a
place.

**Rests on.** record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ; N 1.1 ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/FIT.md`

**Refuted if.** With the per-request logs in hand, the sum of the phases, each computed by its own term from the
run's counts and times, misses runs by more than the spread between two runs of one job (a factor 1.3 for the kit);
or a two-number fitted curve predicts jobs left out better than the formula does.

### D175. The writing of one round: three demands, and the time between the largest and their sum

**Depends on.** D174; the final design's parts 8 to 10 (lanes, check slots, no barrier inside a generation); the
audit's B4 (the build's barrier inside a wave).

**Alternatives.** (a) Requests over lanes only: the positions law, F + max(n/p, d) t + C. (b) The largest of the
lane, slot and chain demands (the first reading put to him). (c) Their sum. (d) Both: the largest as the least any
schedule can take, the sum as the most a schedule takes that never leaves a free lane or slot idle while work is
ready; the place between them a property of the build.

**Ruled out.** (a): it leaves out the checks, and on f1 the check slots alone carry 82 of the 162 minutes of writing
[identity]. (b) alone: it is the lower bound only; nothing promises a schedule reaches it, and a build with barriers
is at the sum by construction (notes 3.3). (c) alone: it overstates a build without barriers by up to three times.

**Choice.** (d). A = n (v_w t_w + v_r t_r)/p, B = n v_c s/c, L = d x passes x (slow write + s + t_r), where passes is
the expected largest number of tries among the round's places. The lanes that c slots can feed, p*, is where A = B.

**Why.** The proof is short (notes 3.3): at any moment all lanes are busy, or all slots are, or neither; the first
state lasts at most A, the second at most B, and in the third every ready task runs, so the longest remaining chain
shrinks at rate one and that state lasts at most L. It is the textbook's bound for one kind of worker (notes 3.1,
3.2) carried to two. Its one assumption is the bounding analysis's own: a task's time does not depend on how many run
(notes 2.1). That is nearly true of the slots (four heavy runs at once gave 3.67 of a perfect 4 on the test machine
[m: her decision 3-check-slots]) and was not true of the test machine as a whole (the audit's T1), so s is taken as
measured in the run. As built, f1's three demands are 71.1, 82 and 10.5 min; their sum is the measured time; with no
barrier the same requests and checks need between 82 and 164 min. As built on Fomi p* is 13.9 lanes: at 16 lanes the
lanes and the slots were nearly balanced, and more lanes alone would have bought nothing ("the futility of improving
any center but the bottleneck", notes 2.3).

**Rests on.** record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ; record: `harness-kit-final/ARCHITECTURE.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/FIT.md` ;
assumption: the 71.1 min of lane demand on f1 is a remainder (writing less checks less waves), not a count of request
times, which are in her logs.

**Refuted if.** A build with no barrier takes longer than A + B + L computed from its own counts and times, or less
than the largest of the three; or f1's logs show the writing phase is not that sum (lane time far from 71 minutes
with the rest unexplained).

### D176. Tries and looks are visit counts, measured for a kind of job; failures come together

**Depends on.** D174; her joint table of three models on 92 places; her counts on f1; notes 1.2, 6.1 to 6.4.

**Alternatives.** (a) One pass share q and independent tries: (1 - (1 - q)^K)/q tries a place, (1 - q)^K of the
places left. (b) A mixture: a share of places no like try lands, the rest passing at q. (c) No law of tries: two
measured inputs for a kind of job, the visits a place gets (v_w, v_c, v_r) and the share left in a round (phi).

**Ruled out.** (a): it is wrong both ways. Three models' first tries all fail on 35.9 % of places against 7.1 % if
independent [m], so tries made alike fail together (notes 6.4); and with q = 0.66 and three tries it leaves 3.9 % of
places where the runs left 0.33 % [fit], because a remake told the verdict, a wider view and a stronger model are not
like tries. (b): it fits the joint table (a floor of 36 %, 0.98 passing on the rest) and not the remakes: one remake
and one widening raised the landed share from 0.66 to 0.81 in her unit stage [m].

**Choice.** (c); (a) and (b) are kept as the reference cases the measured counts are read against. A second writer on
another model is counted as what it was: extra visits to the lanes and the slots that land nothing the first does not
(her table: Opus passed no place Sonnet failed).

**Why.** By the forced flow law a job's demand on a resource is its visits times the service of one visit, whatever
makes the visits (notes 1.2); visits can be counted in any run. The material read has no law for how a model's pass
share depends on what it is shown (notes 9), so a law here would be invented.

**Rests on.** record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/FIT.md` ;
assumption: the design's visits a place without second writers (1.05, 1.3, 1.5) are not measured; f1's 1,440 writes
for 694 place-runs at two writers a place say that second passes were rare there, and the final design's own range is
1.3 to 1.5.

**Refuted if.** The logs show tries a place varying inside one kind of job by more than between kinds; or phi differs
between codebases by more than its interval.

### D177. Rounds: a round fails when one place is left, so large jobs meet more rounds

**Depends on.** D176 (phi); the audit's B1 and B2; notes 6.2, 6.5.

**Alternatives.** (a) Rounds as a free input ("rounds times whole check", the first reading). (b) One round assumed.
(c) A round of n places fails with chance 1 - (1 - phi)^n; the next round writes r(n) places after one more plan
request; the expected time is summed over the rounds. (d) Failures in clusters.

**Ruled out.** (a) and (b): the runs used three rounds on the jobs of 277 and 352 places and one on the jobs of 5 to
75 (e1's three came from the build's crashing stand-ins); no constant gives both. (d): four events cannot fit it.

**Choice.** (c). The whole check of a failed round costs 5.15 times a passing one on f1 (the search for the place)
[fit, one run].

**Why.** If each place is left with chance phi, all n are finished with chance (1 - phi)^n (notes 6.5): 98 % at 5
places, 79 % at 70, 31 % at 350. Yield is a property of the system, not of its parts (notes 6.2): what a failed round
costs is the build's choice. As built one place left on f1 sent the whole plan back and 329 of 348 places were written
again (the audit's B2); by design only the places a need touches run again. The formula takes r(n) as an input for
that reason.

**Rests on.** record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/FIT.md` ;
assumption: places are left independently of one another; the design's r(n) rests on one round (17 places).

**Refuted if.** Over at least ten runs, jobs of 150 places or more pass their first whole check clearly more often
than the 61 % (32 to 84 %) the formula gives; or failures come several to a round and not singly.

### D178. The front: a scan that does not shrink with the job and a plan request that grows with it

**Depends on.** D174; her report's phase times.

**Alternatives.** (a) A constant front (both designs assumed 180 s). (b) A front in proportion to the places.
(c) A scan that is constant, plus plan requests whose time is a power of the places.

**Ruled out.** (a): the measured fronts run from 3.4 min at 5 places to 18 and 26 min at 352 and 277 [m]. (b): the
scan asked about 150 candidates in every run and took 92 to 249 s whatever the job; a plan request grew less than in
proportion.

**Choice.** (c): scan 145 s; one plan request 17.1 x n^0.55 s; 1.4 requests before the first place on average
(1, 2, 2, 2, 1, 1, 1, 1 over the eight runs), and one more for each later round.

**Why.** A power form is a line in logarithms and is the form to try when the data run over two orders of magnitude
with few points (notes 8.4). Left-one-job-out it gives the head phase within a factor 1.48, and the scan's mean gives
the scan within 1.48. The front decides every small job: at 5 places it is 3.4 min against a session of about 3.

**Rests on.** record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/FIT.md` ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ;
assumption: above 352 places the power form is used outside the measured range, which the notes name as a mistake
(8.5); the curves beyond that size are drawn and marked as such.

**Refuted if.** On new jobs of 5 to 350 places the plan request departs from the form by more than a factor two; or a
scan sized to the job takes a time that is no longer constant.

### D179. The plain session: a start, and seconds a place that belong to the kind of job

**Depends on.** D174; her report's stock runs; notes 3.1, 5.4, 7.5.

**Alternatives.** (a) Places times one fixed time (the first reading; the positions law took three requests of 60 s
a place). (b) One line or one power fitted over all jobs. (c) a + b n, with b an input measured for a kind of job.
(d) A model of the session's own steps.

**Ruled out.** (a): the session's seconds a place ran from 1.9 to 35.5 over the eight runs [m]. (b): left-one-job-out
it misses by 1.87 (a line) and 1.49 (a power) without the one run that took four times its twin, and by 3.65 and
2.18 with it; the power form also says a session gets cheaper a place without end. (d): its steps are reported for
one run (113 on f1).

**Choice.** (c), with a = 150 s and three kinds from the five jobs: many like places, 1.5 s (f1); linked places,
4.2 s (f2); places that need thought, 4.4 to 10 s (e1, f3, t1's second run). t1's first run (33.5 s a place, on a
loaded machine, the kit's own run slow too) is kept as a point and left out of the range.

**Why.** One session is one line of work: its time is its work (notes 3.1 with one worker). A speed-up is measured
against "the best serial code available", and comparing a parallel program with itself on one lane is the named sin
(notes 5.4); here the best serial program is the plain session, whose seconds a place are 6 to 30 times below one
pass of the kit. b is the input that decides the answer and the least known: "the dominant source of error is apt to
lie with the workload characterization" (notes 7.5). The five jobs were picked for the kit's test, not drawn from a
population: all of the data is still a sample of convenience (D 1.2).

**Rests on.** record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/FIT.md` ;
record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ; D 1.2 ;
assumption: a = 150 s, read off the two runs of the smallest job.

**Refuted if.** Sessions on new jobs of one kind differ in seconds a place by more than two runs of one job did (a
factor 1.8): then the kind as defined here does not fix b and a finer description of a place is needed.

### D180. The speed-up, its limit, the break-even size, and the kinds of job

**Depends on.** D175 to D179; the count of the 900 changes; the real test runs of the three codebases.

**Alternatives.** (a) One speed-up a pipeline. (b) A ceiling by formula (the count's bound; one over the largest
piece; work over the heaviest chain). (c) The ratio of the two times as a function of the job and the pipeline, with
its limit for large jobs, its break-even size and its regions by the demand that binds.

**Ruled out.** (a): the measured speed-ups of one build ran from 0.06 to 2.36. (b): the ceilings compare the kit with
itself on one lane and leave out the front, the checks and the rounds; the count's median ceiling of 3 in places at
50 lanes stands beside 0.14 to 0.24 by the formula for the same changes.

**Choice.** (c). The lines (design: one writer a place, a look on every accepted change, no barrier, 4 slots unless
said; the first figure of a pair is the sum of the lane and slot seconds, the second their largest):

| kind of job | kit s a place at 4 lanes | limit at 4 lanes | kit s a place at 50 lanes | limit at 50 lanes | limit at 50 lanes, 16 slots | the median passes 1 at |
|---|---|---|---|---|---|---|
| many like places, slow checks | 12.6 + 3.8 | 0.09 to 0.12 | 1.0 + 3.8 | 0.31 to 0.40 | 0.77 to 1.49 | never up to 1,000 places |
| linked places, slow checks | 13.1 + 4.7 | 0.24 to 0.32 | 1.0 + 4.7 | 0.74 to 0.90 | 1.9 to 3.6 | never up to 1,000 places |
| places that need thought, quick checks | 13.4 + 0.8 | 0.49 to 0.52 | 1.1 + 0.8 | 3.8 to 6.5 | 5.6 to 6.5 | about 100 places, at 50 lanes |
| places that need thought, slow checks | 13.4 + 5.4 | 0.37 to 0.52 | 1.1 + 5.4 | 1.1 to 1.3 | 2.9 to 5.2 | about 240 places, at 50 lanes and 16 slots |

The limits are reached only far beyond the sizes measured, because the plan request grows with the job and a job of
1,000 places meets a second round 96 times in 100. What the formula gives at sizes near those measured (median, with
the 10th and 90th of its band, at 50 lanes):

| kind of job | at 110 places | at 350 places | at 1,000 places | at 350 places with 16 slots |
|---|---|---|---|---|
| many like places, slow checks | 0.26 (0.17 to 0.35) | 0.22 (0.16 to 0.31) | 0.22 (0.16 to 0.31) | 0.35 (0.23 to 0.56) |
| linked places, slow checks | 0.40 (0.24 to 0.58) | 0.43 (0.29 to 0.65) | 0.49 (0.34 to 0.68) | 0.67 (0.42 to 1.14) |
| places that need thought, quick checks | 1.03 (0.59 to 1.58) | 1.32 (0.83 to 2.14) | 1.68 (1.10 to 2.52) | 1.39 (0.87 to 2.29) |
| places that need thought, slow checks | 0.60 (0.39 to 0.87) | 0.67 (0.45 to 0.96) | 0.72 (0.51 to 1.02) | 1.17 (0.75 to 1.86) |

At four lanes the median is 0.10 to 0.43 at every size and kind; the build as it ran, 0.06 to 0.55. So at the sizes
measured no kind of job is clearly won: the best case is level at about 100 places and 1.3 times at 350, with 1 inside
its band.

Lanes that four slots can feed: 13, 11, 72 and 10 for the four kinds. Any job under about 50 places is lost on the
front. At four lanes the requests alone take about 13 s a place, above the session's 1.5 to 10; without looks they
would take 1.9 to 2.7 s, and the limit for places that need thought with quick checks would be about 2 [mine, by the
formula].

**Why.** For a large job the fixed parts vanish beside n and the ratio tends to b / u: the heavy-load line of the
bounding analysis, set by the busiest resource (notes 2.2, 2.3), read against another program's rate (notes 5.4). The
kinds are the regions in which a different demand is the largest. The reach of real tests says which region is
common: the tests that reach a changed place take a median 6 to 13 s on Hono, 38 to 167 s on Vue core and 285 to
338 s on Black, against the 14.3 s of the test's codebase (section 7), so on two of three counted codebases the check
slots bind harder than in the test. Applied to the 900 counted changes (median 6 places, 2.1 % with 100 or more) the
formula gives a median 0.14 to 0.24 and 0 to 0.6 % of changes at 1 or more, at 4 or at 50 lanes.

**Rests on.** record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/FIT.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/APPLY900.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/REACH.md` ;
record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ;
record: `docs/program/hypotheses/KIT-POSITIONS-RECHECK-2026-12-10.md` ;
assumption: the pipeline's times and the session's seconds a place carry from Go jobs on one machine to the three
counted codebases.

**Refuted if.** Over at least six paired runs of a repaired build on jobs chosen in advance, more than a third of the
measured speed-ups fall outside the formula's band (10th to 90th) for their kind and size; or the build clearly beats
the session on a job the formula puts on the losing side at every point of its band (under 50 places; like places at
4 slots; any kind at four lanes with looks).

### D181. Tokens: a fixed part, then requests times the tokens of one request

**Depends on.** D176 (visits); D178 (the front); her report's token counts.

**Alternatives.** (a) "The same tokens in total except redone work" (the record book's reasoned row on work side by
side). (b) Kit tokens = a fixed part + requests x the tokens of a request; session tokens = its steps x the window it
re-reads; compared a place.

**Ruled out.** (a): the kit used 2.0 to 8.0 times the session's tokens on the eight pairs [m].

**Choice.** (b). The kit's fixed part is 2.1 M (its whole use on the job of 5 and 6 places); a write or look request
on f1 took 13.6 K tokens, 4.6 of them a place-run, 63 K; the session used 25 to 82 K a place.

**Why.** Each request reads its shared text again, and a look is a request, so the kit's tokens a place are its
visits times a request's size (notes 1.2); the session's are its steps a place times its window. With one writer and
one look a place the kit would use about 32 to 38 K a place, about the session's, and the fixed 2.1 M is more than
the session's whole use on any job under about 25 to 85 places. So by the formula the kit does not save tokens on any
measured kind of job, and can come level only on large ones.

**Rests on.** record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/FIT.md` ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
assumption: the tokens of a request carry from f1 to other codebases (t1's figures suggest about two thirds of it).

**Refuted if.** A build with one writer and one look a place uses clearly fewer tokens a place than the session on
the same jobs; or the fixed part falls well under 1 M with a scan sized to the job.

### D182. How it is fitted and tested: each number from the place it is measured, whole jobs left out

**Depends on.** D174; notes 7.2, 8.1 to 8.7; the repository's notes on few clusters.

**Alternatives.** (a) Fit every constant at once on the runs' total times. (b) Take each constant from the stage that
measures it; test the phases against the report's phase times; leave whole jobs out; give every error as a factor
with the runs named. (c) Fit nothing until the logs arrive.

**Ruled out.** (a): the check time and the whole check take one value a codebase, so off the Fomi codebase they are
not identified apart from anything (notes 8.3); a fit to totals would hide that. (c): the report's phase times and
f1's counts already test the structure.

**Choice.** (b). What the eight runs identify: the scan; the plan request's form; the share of time in no phase; the
writing's two numbers on Fomi (three runs, one degree of freedom left); phi (four events); the session's b for each
job. What they do not: the look's time apart from the wave latency (33 s and 29 s are one joint fit); the check time
of the two other codebases; how the visits depend on the kind of place; r(n).

**Why.** The unit left out must be the independent one, the job, not a run of it; and no number of clusters is safe
by rule, so the errors are shown run by run (notes 8.7). A fit is refuted by data and never proved by it (D 4.2): the
tests below can only fail to refute. The method the textbook gives for earning trust is the cycle: validate on the
system as it is, project the change, verify on the changed system (notes 7.2); this file does the first two.

**Rests on.** record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ;
record: `docs/program/learning/MECHANISMS-INTERVALS.md` ; D 4.2 ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/FIT.md`

**Refuted if.** With the logs in, the same test (inputs taken from other jobs) misses a run that no named fault hit
by more than a factor 1.5.

### D183. What has to be measured, and what needs the pipeline

**Depends on.** D180; D182; CLAUDE.md rules 3 and 8; notes 7.2 to 7.5.

**Alternatives.** (a) Build the whole pipeline again, then run pairs (the route of kit v3). (b) Measure the formula's
inputs stage by stage, most with no pipeline; project; then verify on a few jobs chosen in advance so that a
different demand binds in each. (c) Count more changes only.

**Ruled out.** (a): a pair tells one total for one job; eight of them identified two numbers of the writing phase.
(c): a count gives the job's side only (n, d, the reach of tests); the answer turns on b, s and the front.

**Choice.** (b); section 10 lists the measurements. Nothing is run by this session, and each needs his word.

**Why.** The formula says which inputs move the answer (section 6, the last table): for small jobs the scan and the
chain; for large jobs with slow checks the slots, the check time and the tries; for large jobs with quick checks the
plan request, the look's time and the lanes. Each of those can be measured where it arises. The one thing only a
built pipeline can give is the verification of the whole (notes 7.2).

**Rests on.** record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ; record: `CLAUDE.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/FIT.md`

**Refuted if.** Inputs measured stage by stage, put into the formula, miss whole runs of jobs chosen in advance by
more than a factor 1.5.

## 5. Consistency across the decisions

- D175's bounds need D176's visits and D178's times as inputs and nothing else; D177 multiplies D175 by the rounds
  and adds D178's plan request for each; D180 is the ratio of D179 to their sum. No term is counted twice: the looks
  are in the lane demand only, the checks in the slot demand only, the whole check in the round.
- D176 takes no law of tries and D177 needs phi only, so the two do not lean on one another's assumptions; D177's
  independence between places is the one assumption about chance in the whole formula.
- D179's seconds a place and D175's seconds a place are measured in the same unit and on the same jobs; the limit
  b / u is their ratio and inherits both errors (notes 1.3: errors do not carry over evenly).
- D180's table and D181 use the design's visits of D176, which are assumed; the as-built figures use f1's measured
  ones. Where the two differ the text says which.
- The final design's own law of part 9 ("the slots set the pace when places times variants times a row's slot time
  over four exceeds one request's time") is D175 with unlimited lanes; its part 2 law for the width is D180's
  break-even with the session replaced by one line of the same work. The positions law is D175 with B left out.
- D182's errors bound what D183's verification may claim: a projected difference under a factor 1.5 is not told
  apart.

## 6. The fits and the tests

Made by `scripts/v2/formula/formula.mjs`; the whole output is `runs2/formula/FIT.md` in the sandbox.

**The plain session, each job left out in turn** (error: the root mean square of the log ratio, as a factor).

| form | fitted on all | error factor | without t1's first run | error factor |
|---|---|---|---|---|
| a + b n | 585 + 1.8 n | 3.65 | 260 + 2.25 n | 1.87 |
| a power of n | 82 n^0.49 | 2.18 | 83 n^0.43 | 1.49 |

Two runs of one job differ by a factor 1.83 for the session and 1.29 for the kit (three pairs).

**The writing phase as built.** On the three Fomi runs with known place-runs: writing = 13.24 s x place-runs +
28.7 s x waves, of which 7.09 s is the check slots [identity] and 6.15 s the requests on 16 lanes. f1 1.01, f3 0.92
and 1.06 (fitted on them). f2, not fitted: 4,452 to 6,332 s predicted for its 308 to 450 possible place-runs against
5,114 measured; exact at 358.

**Each run against the formula.**

| run | kit, measured s | given the run's counts | ratio | from places and check time alone | ratio |
|---|---|---|---|---|---|
| e1, run 1 | 1,644 | 1,241 | 0.75 | 602 | 0.37 |
| e1, run 2 | 1,452 | 1,264 | 0.87 | 644 | 0.44 |
| f1 | 11,924 | 12,967 | 1.09 | 9,131 | 0.77 |
| f2 | 9,672 | 8,500 | 0.88 | 7,045 | 0.73 |
| f3, run 1 | 468 | 386 | 0.82 | 459 | 0.98 |
| f3, run 2 | 350 | 346 | 0.99 | 432 | 1.23 |
| t1, run 1 | 1,128 | 1,586 | 1.41 | 1,534 | 1.36 |
| t1, run 2 | 654 | 1,344 | 2.05 | 1,338 | 2.05 |

Given the counts (rounds, waves, plan requests, place-runs; the scan and the plan request from the other jobs; the
whole checks as measured): a factor 1.37 over eight, 1.47 over the five whose writing was not fitted on them. From
places alone (rounds, waves and plan requests by the formula): 1.75, and 1.45 without e1. The two misses have causes
outside the formula's inputs: e1 ran three rounds where the formula expects 1.05, which the audit traces to the
build's crashing stand-ins (B1); t1 is given the Fomi codebase's check time and request counts as a stand-in, and its
own are lighter (its tests were taken out).

**The measured speed-ups against the as-built band** (10th, median, 90th of the formula with its inputs varied over
their measured ranges): f1 0.06 against 0.05, 0.08, 0.13; f2 0.14 against 0.13, 0.20, 0.32; f3 0.45 and 0.44 against
0.37, 0.48, 0.60; e1 0.13 and 0.18 against 0.33, 0.42, 0.53 (below: B1); t1 2.36 and 0.97 against 0.32, 0.54, 0.78
(above: the stand-in). Four of eight inside.

**The same jobs with the build's faults out** (a projection; minutes, lower bound to upper bound).

| job | places | session, measured | 4 lanes | 16 lanes | 50 lanes | 50 lanes, 16 slots | front alone |
|---|---|---|---|---|---|---|---|
| f1 | 352 | 11.4 | 103 to 131 | 47 to 71 | 47 to 57 | 30 to 39 | 12.4 |
| f2 | 277 | 21.8 | 88 to 123 | 47 to 74 | 47 to 63 | 34 to 45 | 11.2 |
| t1 | 69 | 10.6 | 27 to 31 | 14 to 18 | 13 to 15 | 13 to 14 | 6.5 |
| e1 | 16 | 4.0 | 9 to 14 | 9 to 11 | 9 to 10 | 9 | 4.3 |
| f3 | 5 to 6 | 3.1 | 7 to 9 | 7 to 8 | 7 to 8 | 7 | 3.4 |

Beside the audit's own estimates, made by hand from the same report: f1 with every fault out, 60 to 100 min (the
formula: 47 to 71 at 16 lanes); one round of e1, about 10 min (9 to 11); f3 lost on its scan alone (front 3.4 against
3.1). On t1 the projection is no better than what the build did (10.9 and 18.8 min): that job met none of the faults,
and its time is front and chain, which lanes do not shorten. "How much we have improved from the baseline", by the
formula: f1 from 0.06 measured to 0.16 to 0.24 projected at 16 lanes and 0.29 to 0.38 at 50 lanes with 16 slots;
f2 from 0.14 to 0.29 to 0.46 and 0.48 to 0.64; the small jobs stay near 0.4.

**How much each input moves the kit's time** (per cent for one per cent; design, 50 lanes, 4 slots).

| job | lanes | check slots | a look | tries a place | places left | scan | plan request | check time | whole check | chain depth |
|---|---|---|---|---|---|---|---|---|---|---|
| 5 places, slow checks | -0.01 | -0.03 | 0.18 | 0.03 | 0.02 | 0.37 | 0.15 | 0.10 | 0.12 | 0.32 |
| 70 places, quick checks | -0.04 | -0.02 | 0.20 | 0.03 | 0.15 | 0.20 | 0.38 | 0.03 | 0.11 | 0.24 |
| 350 places, slow checks | -0.05 | -0.51 | 0.07 | 0.51 | 0.11 | 0.04 | 0.28 | 0.52 | 0.06 | 0.06 |
| 350 places, quick checks | -0.21 | -0.04 | 0.23 | 0.08 | 0.18 | 0.08 | 0.49 | 0.05 | 0.10 | 0.08 |

The time of one write moves the answer by 0.04 at most. The session's seconds a place move the speed-up one for one.

## 7. The tests that reach a place, and the 900 counted changes

Made by `scripts/v2/formula/reach.mjs` and `apply900.mjs` (outputs `REACH.md`, `APPLY900.md`). No test was run.

| codebase | suite, one file after another | test files reaching a place's file, median | their seconds, by file | by name | one check for a whole change against place by place |
|---|---|---|---|---|---|
| Black | 424 s | 5 | 338 | 285 | 33 % |
| Hono | 275 s | 6 | 12.6 | 6.3 | 50 % |
| Vue core | 1,256 s | 26 | 167 | 38 | 50 % |

The seconds of one test file are a stand-in (the run's wall time shared over its files; for Black by number of
tests); 55 to 86 % of the changed code places lie in a file some test ran. The plain session can run a change's tests
once; the kit checks place by place, which costs two to three times the union.

The 900 changes: median 6 places, 90th 22; 3.7 % have 50 or more, 2.1 % have 100 or more. By the formula (design,
1.3 tries a place, the session at 4.2 or 7 s a place, check time by name or by file): median speed-up 0.14 to 0.24;
90th 0.37 to 0.48; share at 1 or more 0 to 0.6 %, the same at 4 and at 50 lanes. The kit's time for the median change
is 881 s, of which the front is 27 %, against 192 s for the session. This carries the pipeline's times from Go jobs
on another machine to three other codebases: an estimate, not a test.

## 8. The curves

`runs2/formula/curves.json` holds, for the four kinds of job of D180 and for sizes from 3 to 1,000 places, the 10th,
50th and 90th of the speed-up for the build as it ran and for the design at 4 lanes, at 50 lanes, and at 50 lanes
with 16 slots; the band comes from varying every input over its measured range and drawing the rounds. The eight
measured pairs are its points. The page for the owner draws them, with the break-even line.

## 9. His questions, answered

- **Does it need the whole pipeline to be built?** No. The formula is built from the stages. Four of its six inputs
  need no pipeline (the session's seconds a place; the check time and its reach; the job's places and depth; the
  requests in flight), one needs single requests (tries, the look), one needs the scan and the plan request only.
  The pipeline is needed once, repaired, for verification.
- **What testing does it need?** Three kinds, in this order: the run logs that already exist, to turn three fitted
  numbers into measured ones; stage measurements of the inputs that move the answer; then whole runs on jobs chosen
  in advance so that each demand binds in one of them, with the prediction written down before each run.
- **What type of code changes grant how much?** Section 2, point 3, and the table of D180.
- **Is it publishable?** The two-resource bound with rounds and a front, set against a measured serial program, is a
  clean result; what is in hand validates it on five jobs. It would need the verification of section 10 first.

## 10. The measurements still missing (none is run here; token costs are estimates from her measured runs)

| | measurement | cost | what it settles |
|---|---|---|---|
| 1 | Her per-request logs of the eight runs, pushed from her machine | none | the times of a write, a look and a check by codebase; the counts of every round; whether checks slowed under load. Makes f2, e1 and t1 a sharp test and replaces the implied 33 s and 29 s |
| 2 | The plain session on 4 to 6 jobs of 20 to 300 places, two of each kind, three runs each | 40 to 90 M tokens | the session's seconds a place for a kind of job, and its spread: the input the answer turns on, now one job a kind |
| 3 | On the target codebase, by programs only: the tests that reach each changed place, timed alone and four at once | machine hours, no tokens | the check time a place, its reach, and whether slots slow one another (the bound's one assumption) |
| 4 | One request a place on about 200 places across the kinds, with a second try and a look | 8 to 17 M tokens | tries a place without second writers, the look's time, how tries fail together, per kind, with no round run |
| 5 | The scan and the plan request alone on 8 jobs of 5 to 400 places | about 20 M tokens | the front against size, which decides every job under about 100 places |
| 6 | 4, 16, 32 and 50 requests in flight, 50 requests each | 3 to 6 M tokens | whether 50 lanes are 50, and whether a request slows as more are in flight |
| 7 | The repaired pipeline against the session on 4 jobs, one where each demand binds, twice each | 80 to 200 M tokens | whether the projection holds: the only step that needs the pipeline |

## 11. The first reading put to him, term by term

"Kit time = front + rounds times whole check + the largest of (places times tries times the time of one write over
lanes), (places times tries times the time of one check over check slots), (longest chain times the time of one
write); stock time = places times stock's time for a place; four kinds of job by which term is largest."

| term | holds? | replaced by |
|---|---|---|
| the phases add | yes [identity] | kept |
| front as one number | no: 3.4 to 26 min measured | a constant scan plus a plan request that grows with the job (D178) |
| rounds times whole check | in part | each round also writes again and asks for the plan again; and the number of rounds is not free: it follows from the share of places left and the size of the job (D177) |
| the largest of three | it is the lower bound only | between the largest and the sum; a build with barriers is at the sum, as kit v3 was (D175) |
| tries as one number | no | visits measured for a kind of job; the looks are visits to the lanes too, and at 33 s each the larger part of the lane demand (D176) |
| chain times one write | no | chain times passes times one whole pass: slow write, check and look (D175) |
| stock = places times a fixed time | no: 1.9 to 35.5 s a place | a start plus seconds a place that belong to the kind of job (D179) |
| four kinds by the largest term | in part | the kind also needs the session's side: the same demand wins against one kind of job and loses against another (D180) |

## 12. What was read, what was not, and the limits

Read in full by this session: the teaching material listed in the state file (eleven texts on operational laws and
bounds, scheduling, order statistics, uncertain chains, the laws of speed-up, yield, the modelling cycle, regression
with few points and cross-validation); the rules, the gate's brief and both gate learning files; the results page, the
audit, the final design, the positions work's section 6 and recheck block; her report, summary, template, looks,
needs and unit files and the seven-page PDF.

Not read or not had: her per-request logs (on her machine; section 10, row 1 says what they add); Eijkhout's chapter
on parallel theory (two fetches failed); the middle slides of the yield lecture; the session tree's reports.

Limits. Five jobs, eight runs, one machine under load, Go only, one build of one design. The check time and the
whole check are known for one codebase of three. Two kinds of job rest on one job each. The curves beyond 352 places
are outside the measured range. The formula's band covers its inputs' measured ranges, not what was never measured.
Nothing here says the family of methods is ruled out: it says which inputs would have to change, and by how much, for
the answer to change.

DONE
