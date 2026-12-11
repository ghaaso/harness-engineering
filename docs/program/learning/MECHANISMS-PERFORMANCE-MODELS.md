# What the mechanisms of performance models can and cannot do: stages, lanes, chains, yield, fitting

Compiled 2026-12-11 by session 756774db, which wrote the speed-up formula of the kit
(`docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`), from teaching material it read itself. The
lens is the owner's (CLAUDE.md rule 9): what a mechanism can and cannot do, with the counterexample and the place in
the source. No leaderboard figures. This file holds no choice about the kit; the hypothesis does. Entries marked
"derived here" are short arguments of this session's own that rest on the entries beside them; they are not in the
sources. Line numbers are those of the plain copies named in the state file
`research-tree/build/KIT-FORMULA-STATE.md` (section "Teaching material"), which also gives each source's address,
size and why its scope fits.

## Sources

| short | source | read |
|---|---|---|
| **L2, L3, L5** | Lazowska, Zahorjan, Graham, Sevcik, "Quantitative System Performance", chapters 2, 3 and 5 | whole |
| **GU** | Gunther, "A General Theory of Computational Scalability Based on Rational Functions" (the derivations) | whole |
| **JE** | Jensen, "Closed Queuing Networks" (course note) | whole |
| **BL** | Blelloch and co-authors, "Introduction to Parallel Algorithms" | lines 160 to 300, 405 to 440, 2870 to 2930 |
| **WS** | Williamson and Shmoys, "The Design of Approximation Algorithms", section 2.3, exercise 2.3 | lines 2340 to 2470, 3360 to 3372 |
| **BE** | Beasley, OR-Notes, "Network analysis - uncertain completion times" | whole |
| **TS** | Tsun, University of Washington CSE 312, section 5.10, "Order Statistics" | whole |
| **BI** | Bindel, Cornell CS 5220, "Performance analysis" (lecture note) | whole |
| **GE** | Gershwin, MIT 2.852, "Quality and Quantity" (slides) | slides 1 to 14 and 42 to 52; the middle was cut by the tool that printed it |
| **SH** | Shalizi, "Evaluating Statistical Models: Error and Inference" (chapter 3 of his course text) | whole |
| **J14, J15** | Jain, CSE 567, "Simple Linear Regression Models", "Other Regression Models" (slides) | whole as text; formulas shown as pictures did not come through |

---

## 1. The laws that need no assumption about chance

**1.1 The quantities, and three identities.** Over an observation of length T with C completions and a resource busy
for B: throughput X = C/T, utilisation U = B/T, service per request S = B/C. Then U = X S (the utilisation law). With
W the request-seconds accumulated in the system, the mean number present is W/T and the mean time in the system is
W/C, so the number present equals X times the time in the system (Little's law). (L3 lines 21 to 133)
- Can: hold for any distribution of times, at any level: one resource, one resource with its queue, a subsystem, the
  whole. "The key to success is consistency": the population, the throughput and the time must be defined for the
  same box. (L3 lines 160 to 176)
- Cannot: say anything by themselves about a system that was not observed. They relate measured quantities; they
  predict only when some of them are assumed to stay the same under a change (2.1).
- End effects: the time in the system matches intuition only if the requests passing through are many beside those
  present at the start and the end, exactly so if the interval starts and ends empty. (L3 lines 143 to 158) A single
  job run from an empty start to an empty end meets this exactly.

**1.2 The forced flow law and the service demand.** If a job makes V visits to a resource, the resource's throughput
is V times the system's. The demand of a job on a resource is D = V S: visits times service per visit; U = X D. The
demand is what a model needs and is easier to measure than V and S apart: D = B / C. (L3 lines 308 to 430)
- Can: turn a loop into a number. A job that returns to a station after a failed pass simply has more visits; its
  demand is still visits times service.
- Cannot: tell why the visits are what they are. A change that alters the number of visits (a better first try, a
  check that sends less back) changes the demand, and the law does not say by how much.

**1.3 The response time law.** For a fixed number of users who each think for Z between requests: R = (users / X) - Z.
(L3 lines 253 to 268)
- **Counterexample (errors do not carry over evenly).** 64 users, 30 s of thinking, true throughput 2 a second, so
  R = 2 s. A model whose throughput is wrong by 5 % (1.9) must give R = 3.7 s, wrong by 85 %. "Throughputs and
  utilizations typically are projected with greater accuracy than residence times." (L3 lines 278 to 294)

---

## 2. Bounds from the busiest resource

**2.1 One assumption.** The bounds below are valid on a single assumption: "that the service demand of a customer at
a center does not depend on how many other customers currently are in the system, or at which service centers they
are located". (L5 lines 102 to 106)
- Cannot: hold where a resource slows as more use it at once (a machine whose side-by-side runs share memory or
  processor), or where the work per job grows with the crowd. Then the demand itself must be measured at the load of
  interest (5.3 is the law of speed-up for that case).

**2.2 The bounds.** With Dmax the largest demand at any one resource, D the sum of the demands, and Z the think time:
throughput is at most the smaller of 1/Dmax and users/(D + Z); the time in the system is at least the larger of D and
users x Dmax - Z, and at most users x D. The two optimistic lines cross at users* = (D + Z)/Dmax: below it the
light-load line holds, above it the bottleneck's. (L5 lines 210 to 281, table at 304 to 325)
- Can: be computed by hand, before any detailed model, for a whole group of designs that share the bottleneck.
  (L5 lines 19 to 52)
- Cannot: give a pessimistic bound for work that arrives from outside: with arrivals in bunches the time in the
  system can be made as long as one likes at any arrival rate. (L5 lines 143 to 164)
- **Counterexample (a faster part that makes the whole slower).** A site was to move from one machine to another said
  to be 1.5 to 2 times better. Its disks were twice as fast, its processor slightly slower, and the processor was the
  bottleneck: above about fifteen terminals the new machine was the slower one. (L5 lines 327 to 476)

**2.3 Only the bottleneck moves the heavy-load line.** "An important lesson to be learned is the futility of improving
any center but the bottleneck"; lowering another demand improves only the light-load line, "and the improvement
usually is insignificant". When the bottleneck is relieved, the resource with the next largest demand (the secondary
bottleneck) sets the new limit. (L5 lines 478 to 512)
- **Worked case.** Processor 2.0 s a job, slow disk 0.5 s, fast disk 3.0 s: doubling the processor's speed does
  almost nothing, while moving files to balance the two disks, with no new hardware, does nearly as much as adding a
  second fast disk. (L5 lines 566 to 649)

**2.4 Between the bounds.** With the demands balanced the throughput of K resources and n jobs has a closed form; the
true curve lies between the balanced bounds and is asymptotic to the two optimistic lines. (L5 lines 651 to 840, 960
to 964) The exact curve for single servers with exponential times comes from a recursion: the time at a station with
n jobs in the system is its service time times one plus the number found there with n - 1 jobs. (JE lines 147 to
190)
- Cannot: be exact without those assumptions about the times and the order of service; the bounds of 2.2 need none.

---

## 3. Tasks that depend on each other, on a fixed number of workers

**3.1 Work, span, and what they bound.** Work W is the time on one worker; span D is the longest chain of tasks that
must follow one another. On P workers the time is at least the larger of W/P and D, and for a scheduler that never
leaves a worker idle while a task is ready it is at most W/P + D. W/D says "how many processors can be effectively
used". (BL lines 178 to 185, 215 to 217, 2895 to 2916)
- The proof of the upper bound: call a step busy if all P workers work and incomplete otherwise; there are at most
  W/P busy steps; every incomplete step finishes all ready tasks of the earliest unfinished level, so there are at
  most D of them. The greedy schedule is within twice the best; finding the best is NP-hard. (BL lines 2887 to 2920)
- Cannot: be used with steps of unequal length as it stands; the proof counts equal steps.

**3.2 Jobs of unequal length.** No schedule is shorter than the longest job or than the total work over the machines.
Starting any available job whenever a machine falls idle is within twice the best; with precedence between jobs the
same rule is again within twice the best. (WS lines 2352 to 2371, 2436 to 2463, 3363 to 3370)

**3.3 Two kinds of worker and a chain (derived here from 3.1 and 3.2).** Let every task need one worker of one of two
kinds: lanes (P of them) or slots (C of them). Let A be the lane work over P, B the slot work over C, and L the
longest chain measured in time. A schedule that never leaves a lane or a slot idle while a task of its kind is ready
takes at least max(A, B, L) and at most A + B + L.
- Proof. At any moment either all lanes are busy, or all slots are busy, or neither. The first lasts at most A in
  total, since lane work is then done at rate P; the second at most B. In the third, every ready task is running. The
  longest remaining chain always starts at a ready task (were its first task waiting for another, putting that other
  in front would give a longer chain), so in the third state the longest remaining chain shrinks at rate one, and
  that state lasts at most L. The lower bound is the three separate lower bounds of 3.1 and 3.2.
- Can: say which of three things holds a job up, and that removing a barrier between stages can gain at most the
  ratio of the sum to the largest of the three.
- Cannot: say where between the two bounds a schedule falls; when the three are equal the bounds are a factor of
  three apart. Cannot be used where a task's time depends on how many run at once (2.1).
- A build that makes every task of one stage wait for the whole previous stage (a barrier) is not greedy: its time
  is the sum of the stages, the upper bound, by construction.

**3.4 The slowest of several.** "In parallel we often run multiple components in parallel and wait for the last to
finish"; "there is no equivalent to linearity of expectations for maximums". (BL lines 423 to 431) For n independent
times with the same distribution F, the largest has distribution F to the power n. The smallest of n exponential
times is exponential with the sum of the rates; the largest has no such simple form. (TS lines 49 to 74, 204 to 232)
- Derived here from TS's result on the smallest: for exponential times of mean m the gaps between successive
  finishes have means m/n, m/(n - 1), ..., m, so the last finishes after m (1 + 1/2 + ... + 1/n) on average: it
  grows like the logarithm of n, without limit.
- Cannot: be read off the mean. Two stages with the same mean time and different spread give different waits for the
  last of a wave.

**3.5 A chain of tasks with uncertain times.** The classical method gives every task three estimates, takes
(t1 + 4 t2 + t3)/6 as its expected time and (t3 - t1)/6 as its spread, finds the critical path from the expected
times, and treats the project's time as normal with the sum of the path's variances. (BE lines 12 to 64, 114 to 132)
- **Counterexample in the note itself.** The chance of finishing within the expected time "is only 50%". (BE lines 71
  to 76)
- Cannot: see a path that is not critical on the expected times but becomes so when its tasks run long: "non-critical
  activities whose completion times have been underestimated are also important". The method assumes a normal sum
  along one path and independent critical paths; on a small network the note's own simulation does not converge to
  the calculated figure, and its advice is to check by simulation. (BE lines 91 to 94, 576 to 622)

---

## 4. The exact loop of a worker and a shared station

**4.1 The machine and its repairman.** p workers each run for Z, then need a shared station for S, waiting if it is
taken. Throughput is p / (R + Z), with R the time at the station including the wait. If all p arrive together the
wait is the longest possible, R = p S, which gives the lowest throughput: p / (p S + Z). (GU lines 173 to 238, 264
to 281)
- This is 2.2 seen from the other side: the station saturates where p S = S + Z, at p = (S + Z)/S workers; in a
  system with no chance in it that is the most workers that never get in each other's way. (L5 lines 259 to 266)

---

## 5. The laws of speed-up, and where each comes from

**5.1 Amdahl.** If a share sigma of the one-worker time cannot be split, the speed-up on p workers is p / (1 +
sigma (p - 1)), at most 1/sigma. (GU lines 86 to 110; BI lines 139 to 168)
- Where it comes from: it is exactly the lowest throughput of 4.1, with sigma = S / (S + Z). "Amdahl's law is the
  synchronous bound": the worst case, in which every worker needs the shared station at the same moment. (GU lines
  307 to 336, 492 to 495)
- So it is a lower bound for a loop of this kind, and it "can be 'defeated' ... by simply requiring that all requests
  be issued asynchronously". (GU lines 713 to 718)
- Cannot: show a speed-up that falls as workers are added. "In practice, this is usually a generous estimate: some
  overheads usually grow with the number of processors, so that past a certain number of processors the speedup often
  doesn't just level off, but actually decreases." (BI lines 160 to 165)

**5.2 Gustafson.** If the work is scaled up with the workers, the speed-up is sigma + (1 - sigma) p: linear. It is the
same loop with the run time Z scaled to p Z. (GU lines 113 to 127, 499 to 525; BI lines 169 to 184)
- Cannot: be compared with 5.1 as a rival claim about one job. One fixes the job and asks about time; the other
  fixes the time and asks how large a job fits.

**5.3 The law with a second term.** If each visit to the shared station takes longer the more workers are waiting
(time at the station p (S + (p - 1) S')), the relative capacity is p / (1 + sigma (p - 1) + kappa p (p - 1)). It has a
maximum near the square root of (1 - sigma)/kappa and falls beyond it. (GU lines 133 to 166, 412 to 490)
- Can: describe contention (the first term: waiting for a shared thing) and incoherence (the second: work that grows
  with the number of pairs of workers) with two numbers fitted to measured throughput.
- Cannot: say what the two numbers will be before a measurement; they are fitted. A fit over a small range of p says
  nothing about where the maximum lies outside it (8.5).

**5.4 Against what.** Speed-up is the time of "the best serial code available" over the parallel time. "A common sin
in scaling studies is to compare the performance of a parallel code on p processors against the performance of the
same code with p = 1. This ignores the fact that the parallel code may have irrelevant overheads, or (worse) that
there may be a better organization for a single processor." (BI lines 139 to 150, 426 to 437)
- **Counterexample.** Accelerator codes reported an order of magnitude faster than a processor; with both sides tuned
  alike two ordinary processors gave about the same. (BI lines 438 to 445)

---

## 6. Yield: work that has to be done again

**6.1 Two kinds of failure.** Common cause: "successive failures are equally likely, regardless of past history".
Special cause: "something happens to the machine, and failures become much more likely"; in the simplest form all
parts after the first bad one are bad until a repair. (GE slides 9 and 10)
- Cannot: be told apart by a mean failure rate; they differ in whether trying again helps.

**6.2 Yield belongs to the system.** "Yield is a system attribute. It is not a simple function of machine yields. It
depends on the operation policy, the buffer sizes, etc." The rate of good output is the total rate times the system's
yield. More inspection can lower quality if placed badly; a few inspections placed well do as well as many placed
badly. (GE slides 44, 47, 51, 52)

**6.3 Tries that are independent draws (derived here; elementary probability).** If each try at a part passes with
chance q whatever happened before, the chance of needing at least k tries is (1 - q) to the power k - 1; with at most
K tries the mean number of tries is (1 - (1 - q)^K)/q and the share of parts left after K tries is (1 - q)^K.
- By 1.2 the mean number of tries is the visit count of the stations a try uses.

**6.4 Tries that fail together (derived here).** If parts differ in their chance q, the share left after K tries is
the mean of (1 - q)^K over the parts, which is never below (1 - mean q)^K and is far above it when some parts have q
near zero: then that share is a floor no number of like tries removes. This is 6.1's special cause seen at the part.
- Cannot: be found from the pass share of single tries. It takes the joint table of several tries at the same part.

**6.5 A job of n parts that must all be right (derived here).** If a part is left unfinished with chance phi,
independently of the others, all n are finished with chance (1 - phi)^n, about e to the power -(n phi): the chance of
at least one failure grows with the size of the job, and is past one half once n phi exceeds 0.69.
- Cannot: hold where failures cluster in one part of a job (6.1); then fewer jobs fail and each failing job has more
  failures.

---

## 7. Making a model, and how it earns trust

**7.1 Top-down, with the assumptions written.** A model keeps what has "a primary (as opposed to secondary) effect"
on the result. Assumptions are introduced for simplicity, for want of measurements, and for ease of evaluation; "it
is important to be explicit concerning the assumptions that are made, the motivations for their introduction, and the
arguments for their plausibility". (L2 lines 14 to 92)

**7.2 The cycle of three phases.** Validation: a model of the system as it is, checked against its measurements.
Projection: the inputs changed to stand for a change of the system. Verification: the changed system measured and
compared, its outputs with the model's and its measured inputs with the inputs assumed. (L2 lines 105 to 202)
- Cannot: take a good fit to the present system as proof of the projection: "the absence of such discrepancies does
  not guarantee that the model will project properly the effect of system or workload modifications". Confidence
  comes from repeated validation over several measurement intervals, some with small changes, and from verification.
  (L2 lines 139 to 181)
- "The accuracy of a model's performance projections can be no greater than the accuracy of the workload projections
  furnished as input." (L2 lines 200 to 202)

**7.3 Relative before absolute.** A model may "project relative performance with greater accuracy than absolute
performance". **Worked case:** a response time measured at 5.2 s that the model gave as 4.8 s, and 5.0 s after the
change: read as a 4 % rise; the measured rise was 7.5 %. (L2 lines 294 to 303)

**7.4 Sensitivity.** Where an assumption is doubtful, either evaluate the model over variations of it, or evaluate at
its extremes to bound the result. **Worked case:** three equally reasonable ways of sharing out unattributed
input-output gave response times of 6, 7 and 11 s against a measured 10 s; the projected change was near 20 % under
all three, so the change could be stated though the level could not. (L2 lines 640 to 720)

**7.5 The workload is the weakest input.** "The dominant source of error is apt to lie with the workload
characterization, even when queueing network models are employed." (L2 lines 485 to 493)

**7.6 Theory and experiment.** "With four parameters, I can fit an elephant"; a model with many free numbers needs
much data or is over-fitted, and performance experiments are not cheap, "so a simple, theory-grounded model is often
preferable". "Any model has limits of validity, and extrapolating outside those limits leads to nonsense."
Measurements vary with what else the machine is doing. (BI lines 206 to 236, 303 to 322, 469 to 473)

---

## 8. Fitting a model to few measurements, and testing it

**8.1 What a fit is.** The line that makes the sum of squared errors smallest. The share of the variation it explains
is R squared. The errors have as many degrees of freedom as there are observations less the parameters fitted. (J14
lines 59 to 110, 213 to 266)
- "High R2 is necessary but not sufficient for a good model." (J15 lines 664 to 671)

**8.2 Intervals.** Every fitted parameter has an interval; one that includes zero is not told apart from zero. A
prediction has an interval too, wider for one future observation than for the mean of many, and "goodness of the
prediction decreases as we move away from the center". (J14 lines 295 to 320, 401 to 431)

**8.3 Inputs that move together.** Two predictors that rise and fall together cannot both be estimated: the fit as a
whole passes its test while no parameter is told apart from zero. "Adding a predictor variable does not always
improve a regression." (J15 lines 225 to 297)
- Derived here: with fewer independent observations than parameters, or with an input that takes one value in all of
  them, the parameter is not identified at all; any value fits.

**8.4 The form.** A power relation becomes a line in logarithms. Transform when physics says so, when "the range of
the data covers several orders of magnitude and the sample size is small", or when the spread grows with the mean.
(J15 lines 471 to 496, 541 to 577)

**8.5 The mistakes named.** Not looking at the plot; attaching meaning to a coefficient's size; no intervals;
"using regression to predict far beyond the measured range"; "measuring only a small subset of the complete range of
operation"; too many predictors; taking a good predictor for a lever (the faster part will not lower the count it
predicts). An outlier is investigated, and the analysis given with and without it. Which of two fitted forms is right
is a question for knowledge of the system, not of the statistics. (J15 lines 426 to 467, 615 to 766)

**8.6 Error on the data fitted and on new data.** The error on the fitted data "tends to exaggerate how well it will
do in the future", because the parameters were chosen to match that data. A more flexible form always fits the old
data at least as well and may predict far worse. (SH lines 176 to 215, 274 to 311, 426 to 452)

**8.7 Testing on data left out.** Fit on one part, predict the other; with k parts, each left out in turn. Leaving
out one point at a time is the simplest; its forecasts share almost all their fitting data and so are strongly
correlated. (SH lines 464 to 527, 602 to 715)
- Cannot: say anything when the new cases differ in kind from the old: these methods aim at new data "if it follows
  the same distribution as old data". (SH lines 718 to 728)
- "Predicting well is not necessarily the same as getting the true theory": a parameter of a wrong form "becomes the
  best approximation to the truth within a systematically wrong model". (SH lines 730 to 735, 793 to 803)
- With the repository's own notes: the unit left out must be the independent one (a job, not a run of a job), and no
  number of clusters is safe by rule (`MECHANISMS-INTERVALS.md` 1.3, 4.1); more runs of a biased comparison give a
  more exact wrong answer, and a difference found on a convenient sample is a difference on that sample
  (`MECHANISMS-TRIALS.md` 1.1, 1.4).

---

## 9. What the material read does not cover

Networks of stations with several kinds of job at once (Lazowska's later chapters); the exact solution with several
servers at one station; schedules where moving work between workers costs time; a law for how a model's first-try
pass share depends on the text it is shown; the middle of the yield lecture (slides 15 to 41, cut in extraction);
Eijkhout's chapter on the theory of parallel speed-up (two fetches failed); how many requests a provider serves at
once and whether a request's time rises with their number, which is a measurement, not a text.
