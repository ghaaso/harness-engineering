# How a system is simulated event by event from traces, and how such a simulator is checked against the real one

Compiled 11 December 2026 by session e39cdd82 (kind orchestrate, Opus) from teaching material it read itself, for the
brief `research-tree/build/briefs/KIT-EMULATOR-2026-12-11.md`. The lens is the owner's: what a technique can and
cannot show, with the counterexample; no "X beat Y". Marks: [quoted] with its source (short quotes only);
[mine] this session's reasoning.

## Sources, and how far each was read

Texts are under `C:/Users/User/Documents/projects/research-runs/kit-emulator-2026-12-11/`, each in its own folder.

| short name | source | what it is | bytes | read |
|---|---|---|---|---|
| J24 | Jain, "Introduction to Simulation", slides of chapter 24 of *The Art of Computer Systems Performance Analysis*, Washington University CSE 567 (2008), cse.wustl.edu/~jain/cse567-08/ftp/k_24its.pdf | a course's lecture on kinds of simulation, common mistakes, event scheduling | 132,843 | whole (44 slides) |
| J25 | Jain, "Analysis of Simulation Results", chapter 25 slides, same course, .../ftp/k_25asr.pdf | the lecture on verification, validation, transients, stopping rules, variance | 232,650 | whole (52 slides) |
| SAR | Sargent, "Verification and Validation of Simulation Models", tutorial, Winter Simulation Conference 2011, informs-sim.org/wsc11papers/016.pdf | the standard tutorial on V&V by the author of the field's paradigm | 319,914 | body whole (sections 1 to 12); references and biography not read |
| LAW | Law, "How to Build Valid and Credible Simulation Models", tutorial, Winter Simulation Conference 2009, informs-sim.org/wsc09papers/003.pdf | a tutorial drawn from the validation chapter of the field's main textbook (*Simulation Modeling and Analysis*) | 343,471 | whole |

Why the scope fits: the task is to build a discrete-event simulator of a pipeline from its traces and measured
distributions, check it against the real runs, and analyse its outputs. J24 covers the kinds of simulation and how
an event simulator is built; J25, SAR and LAW cover verification, validation against an existing system, and the
analysis of outputs; together they are as wide as the task. Fetched and not used: a 1999 conference paper fetched
by a wrong address (on quasi-Monte Carlo, deleted). Not read: the textbooks themselves (Law 2007, Banks et al.),
which are not open.

## 1. Kinds of simulation, and which fits a pipeline of model requests

- **Monte Carlo** is a static simulation with no time axis [quoted, J24]. It can give the distribution of a sum or
  a maximum of random times; it cannot show waiting, because nothing queues in it. [mine] The speed-up formula is of
  this kind in spirit: a closed expression with no queue, which is why it cannot know how many waves a round has.
- **Trace-driven simulation** takes "a time ordered record of events" as its input [quoted, J24]. Its strengths as
  the slides list them: credibility, easy validation (compare the simulation with what was measured), an accurate
  workload with its correlations, fewer repetitions. Its weaknesses: it is detailed, a trace represents one time and
  one machine, it is finite, and "one trace = one point" of validation [quoted, J24]. The trap the slides give: the
  trace **must be independent of the system under study**; a trace of pages fetched depends on the replacement
  policy and is no good for studying another policy, while the pages referenced are [J24, paraphrased].
  [mine] For the kit: the times a request took to be served, a check took to run, and which places failed are
  closer to "pages referenced"; the waits, the number of requests in flight and the wave boundaries are "pages
  fetched": they are products of the kit's own scheduling and must come out of the emulator, never go into it.
- **Discrete-event simulation**: the state changes only at events; time jumps from one event to the next [J24].
  Its parts [J24]: an event scheduler (schedule, hold, cancel), a clock advanced by events, state variables,
  one routine per kind of event, input routines, a report generator, initialisation (with seeds), trace routines
  that can be switched on and off. For a few hundred pending events a heap is the right event set [J24].
- **Which fits** [mine]: a hybrid. Discrete-event, because what the formula missed is queueing and ordering (waves,
  requests in flight, checks waiting for a slot); driven by the traces for the inputs that do not depend on the
  kit's policy (service times, outcomes of checks, the shape of a job); sampled from the traces' distributions
  (resampling the measured values, not fitting a curve) when a run is left out or a design is tried on a job
  that never ran. A fluid or analytic queue model cannot represent a round that fails at the whole check and writes
  places again; a pure replay cannot try a policy that never ran.

## 2. Common mistakes, and what each means here

From J24's list [quoted headings, J24], with what each would look like in this emulator [mine]:
1. **Inappropriate level of detail**: more detail, more time, more bugs, more parameters, not more accuracy. Here:
   model each request and each check (they are the units the logs record), not each token or each file read.
2. **Unverified models (bugs)** and 3. **invalid models**: separate tasks. Verification is "the program does what
   the spec says"; validation is "the spec matches the kit". A program that matches the logs only because its inputs
   were tuned to them is neither verified nor validated.
4. **Improperly handled initial conditions** and 5. **too short simulations**. Our runs are *terminating* (a job
   starts empty and ends when handed back), so there is no transient to remove [J25: terminating simulations do not
   need transient removal]. What is needed is replication: many independent draws of the whole job, giving a
   median and a 10th to 90th band.
6. **Poor random generators and seeds**: use one known generator with separate, non-overlapping streams; the same
   seed for the same configuration so two designs see the same draws (common random numbers) [mine; J25 warns
   variance reduction "may backfire" if careless, so it is used only for pairing configurations, not to shrink bands].
- Of the other causes of failure [J24]: no achievable goal, and **mysterious results**. Here: every result the
  emulator gives must be traceable to an event log that a person can read.

## 3. Verification: does the program do what the spec says

J25's list of techniques, each with whether it applies [mine]:
- **Deterministic models**: run with every time fixed at a constant; the job time must equal a hand computation.
  Applies: a test of its own.
- **Run simplified cases**: one place, one request, one check slot; result checkable by hand. Applies.
- **Trace**: a time-ordered list of events and variables, switchable [J25]. Applies: every run can print its event
  log; the validation reads the log, not only the totals.
- **Continuity test**: a slight change of input gives a slight change of output. Applies (one test).
- **Degeneracy tests**: extreme configurations (one request in flight; infinite slots). Applies: at one request the
  writing phase must equal the sum of request times; at unlimited slots the check phase must equal the slowest check.
- **Consistency tests**: inputs that have the same effect give similar results. Applies: 16 requests whose CLI
  start is free should match 16 requests on a machine with no start cost.
- **Seed independence**: similar results for different seeds. Applies.
- **Anti-bugging**: self-checks inside the program, such as "jobs left = generated - serviced" [quoted, J25].
  Applies: every place written is checked exactly once a try; every event time is not before the clock.
SAR adds: static testing (walk-through of the code against the spec) and dynamic testing (traces, internal
consistency checks, **reprogramming critical components** to see that the same results come out). [mine] The
existing log readers (`kit.mjs`, `timeline.mjs`) compute the same phases from the logs; the emulator's replay mode
must agree with them on the phases they compute: that is the reprogramming check.

## 4. Validation: does the spec match the real kit

What the sources say, with what they cannot do:
- **Purpose first** [SAR, LAW]: a model is valid for a purpose and a set of experimental conditions, not in general;
  the accuracy required "should be specified prior to starting the development of the model" [quoted, SAR]. Can:
  stop the bar being moved after the result is seen. Cannot: say what the bar should be; that comes from what the
  result is for. Here the brief sets it from the real test (two runs of one job differed by a factor 1.3).
- **Four kinds of validity** [SAR]: data validity (are the inputs right), conceptual model validity (are the
  assumptions and structure right: tested by traces and by testing each assumption on data), computerised model
  verification, operational validity (does the output match). [mine] Each gets its own line in the spec.
- **Results validation** against the existing system is "in general, the most definitive validation technique"
  [quoted, LAW]. The procedure [LAW]: model the existing system, compare, then change the model to the proposed
  system; "the greater the commonality between the existing and proposed systems, the greater our confidence in the
  model of the proposed system". Cannot: validate the proposed system itself: "there is no completely definitive
  approach" [quoted, LAW]. Counterexample for us: the units design shares little with kit v3 (sessions with tools,
  not one-request calls), so its figures inherit less of the validation than the repairs of kit v3 do.
- **Historical data validation** [SAR]: part of the data builds the model, the rest tests it, driving the model by
  samples from distributions or by traces. [mine] This is the leave-one-job-out test: the left-out job's own times
  are not used to build what predicts it.
- **Event validity** [SAR]: compare the counts of events (the number of fires in a fire department) between model
  and system. [mine] Here: the number of waves a round, of rounds, of failed rounds, of requests in flight.
- **Extreme condition and degenerate tests** [SAR]: outputs must be plausible at extremes.
- **Sensitivity analysis** [SAR, LAW]: change each input and see the effect; inputs that move the output much must
  be made accurate. LAW's warning: varying one factor at a time while the others sit at arbitrary values is not
  correct in general when factors interact. [mine] So the repairs are run alone *and* joined, and each assumed
  input is a band, run at both ends.
- **Comparison by statistics** [SAR 8.2, LAW 2.10]: classical tests assume independent, identically distributed
  observations; real and simulated outputs are autocorrelated and non-stationary, and with few real runs a
  confidence interval is "too large for any practical usefulness" [quoted, SAR]. LAW: a null hypothesis that the
  model and system are the same "is clearly false"; ask instead whether the difference is large enough to change
  a conclusion. [mine] With four real runs, the comparison is a factor per run and per phase against a stated
  bar, shown run by run (graphs, not tests), never a p-value.
- **Comparison with another model** [SAR, LAW]: agreement of two models does not show either valid, since both may
  contain the same error [LAW]. [mine] The formula is the other model here; the emulator must beat it on the
  left-out jobs, and agreeing with it proves nothing.
- **Predictive validation** [SAR]: forecast the system and compare afterwards. [mine] The prediction for the test by
  hand, sealed with its hash before its timed result is read, is this technique.
- **Internal validity** [SAR]: several replications show the model's own variability; a large one makes its
  results questionable.

## 5. Analysing the results

- **Terminating runs**: no warm-up deletion; replicate independent whole runs and report across them [J25].
- **How many replications**: run until the interval is narrow enough; "ten replications generally sufficient" for
  a mean [quoted, J25]. [mine] For a 10th and 90th percentile more are needed: a few hundred draws a configuration
  cost nothing here.
- **Leftover entities** at the end of a run [J25]: count what is unfinished, do not drop it. Here: places with no
  passing check at the end of a job are counted and reported, never silently treated as done.
- **Common random numbers** to compare configurations [mine, from J25's variance-reduction slide and its warning]:
  each configuration is run on the same seeds, so a difference between two designs is not a difference of draws.

## 6. What none of this can show

- A simulator validated on one system shows the proposed systems only as far as they share its parts [LAW]. Four
  logged runs of one build on one codebase and one machine are one trace family: "one trace = one point" [J24].
- A trace carries its machine: the CLI start that grew above 16 in flight was a property of that Mac. A design
  that runs 50 in flight is outside every measured condition, and the emulator can only extrapolate it by an
  assumed curve, shown as an assumption.
- Validation lowers the user's risk of trusting an invalid model; it never makes the model's figures
  measurements [SAR's type II error, "model user's risk"]. Every figure of the emulator is an estimate.
