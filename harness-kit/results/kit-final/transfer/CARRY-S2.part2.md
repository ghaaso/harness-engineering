## Group 2. Starts prepared ahead and in excess; a reserve that fires by itself

### S2-10. State set up once and shared by many short calls (the task against the actor)
- From: ACC-P38: P38-56; ACC-P39: P39-56, P39-62; ACC-P41: P41-16; ACC-O2: O2-36; ACC-O2b: O2b-42;
  FIELD-KIT-labsched: A7-003, A7-009, A7-024, A7-030.
- In the field: a library is installed on a worker "where it remains running"; shared set-up runs once and each call
  reads it: "the cost of setting up states doesn't have to be paid for every invocation, but instead is paid once and
  shared many times" (`taskvine\index.txt` line 1445 [opened]); meant for functions with "a relatively short
  execution time (10s or less) and ... substantial startup time" (account). Work Queue's co-process is "only
  initialized once, rather than every time per function" (account). Spark reuses Python workers, so that a large
  broadcast "will not need to be transferred ... for every task"; idle ones are evicted least recently used first
  (X-261 852-897). A service rule's output is "kept available until all consuming jobs are finished", one for each
  group job if asked (X-246 1708-1766). Set-up callbacks "run immediately on all currently connected workers" and on
  each worker added later, in the order registered (X-241 1708-1719). The trade as Ray's authors table it: tasks give
  "fine-grained load balancing", "support for object locality", "high overhead for small updates", "efficient failure
  handling"; actors give "coarse-grained load balancing", "poor locality support", "low overhead for small updates",
  "overhead from checkpointing" (account; the table was not opened). A Dask actor is "high-performing, but not
  resilient" (`dask-futures\text.txt` line 453 [opened]) and "forever tied to that worker" (account). What a cold
  start costs: a Python interpreter 100 s; a compiled model 100 s on the first task and 80 s on the second; an
  inference worker a median of 3 minutes; moving a node between kinds of task is "dominated by the time to start a
  Python interpreter (100 s)"; proposed: keep "a smaller number of nodes dedicated ... to leverage the benefits of
  'warmed' nodes" (X-238 lines 246, 282, 324-325). A workflow actor that started its engine for every map and reduce
  task showed "clearly inferior performance" (X-250 L987). With the command line as the join there are
  "disadvantages of process start-up time" (X-256 L294-297).
- In the kit: `TRANSFER.md` group 2 (b), the prefix a model has read. The cached prefix is the resident library:
  written once, read by every request that begins with exactly that text, alive for 5 minutes after its last hit
  (Q4). A held session is the actor.
- Law carried [mine]: the set-up share of a call = set-up / (set-up + work); resident state pays where that share is
  large and the calls are many. For workers of one request on a cached prefix, k calls cost P·w_write + k·(P·w_read +
  p). A held session doing the same k steps costs the sum of its growing windows, about Q6 times what it takes in.
  Ray's table in the kit's terms: the task form pays the prefix read at every small step and loses nothing with a
  worker; the actor form pays little for a small step and loses its state with the worker.
- Condition carried: "paid once" needs Q5 (a request reads what another wrote: assumed, not exercised) and hits less
  than 5 minutes apart. The field's limit that a library's state cannot be handed to another worker is met in
  another way: the prefix belongs to no worker. Whether requests sent before the first has finished share its write
  is not known (S2-29).
- Size carried: the field's cold starts are 80 to 180 s against tasks of seconds. The kit's cold start is P tokens
  at the write weight and the time to read P: both hang on Q3 and Q13.
- Group: 2.
- Competes with, depends on: `TRANSFER.md` group 9 (b) (which prefixes are kept alive is the spending of a budget);
  S2-6 (a resident worker breaks "declared inputs only"); S2-33. Depends on Q3, Q4, Q5.
- Opened: `taskvine\index.txt` line 1445; `dask-futures\text.txt` line 453.

### S2-11. A second copy of a slow task, fired by a rule on measured times
- From: ACC-P38: P38-71, P38-75; ACC-C37: C37-7; ACC-O2b: O2b-32; FIELD-KIT-labsched: A7-005, A7-010.
- In the field: Spark: "if one or more tasks are running slowly in a stage, they will be re-launched". A task is a
  candidate when it is slower than a multiplier times the median of the stage's finished tasks, once a set fraction
  of the stage's tasks have finished, and when it has run for a least time; the scheduler checks at an interval.
  Defaults: off; multiplier 3; fraction 0.9; interval 100 ms; least run time 100 ms, "to avoid launching speculative
  copies of tasks that are very short" (X-261 2873-2906). With the efficiency rule only inefficient tasks are copied:
  a data rate below 0.75 of the average rate of the finished ones, or a duration over 2 times the time threshold
  "regardless of it's data process rate" (2937-2954). For a stage with no more tasks than one executor's slots a
  fixed duration threshold applies instead (2913-2921). The page does not say what becomes of the slower copy
  (P38-71). A killed task is "monitored by the executor until that task actually finishes executing"; the executor
  may kill itself after a time-out, "a safety-net to prevent runaway noncancellable tasks" (2994-3034); with
  interruption off "all running tasks will remain until finished" (5128). TaskVine: "statistics are kept on tasks
  execution times and statistical outliers are terminated. If two different tasks are canceled in the same worker,
  then the worker is disconnected and blacklisted" (`taskvine\index.txt` lines 1151-1155 [opened]); the setting is a
  "multiplier of the average task time at which point to disconnect a worker; disabled if less than 1. (default=0)",
  2 in the example (1158-1159, 2536-2537 [opened]); each retry may run longer; transfers are ended at 10 times the
  average; the rule needs "a large number of small tasks" to form its statistics (account). Work Queue has the same
  rule under the name Fast Abort (account). Dask: cancelling a future removes "this result and all dependent
  results" (X-241 901-916).
- In the kit: `TRANSFER.md` group 2 point 4, the reserve "with no decision in it". The field gives the lap rule its
  form and its defaults.
- Law carried: for a kind of place with finished times t_1 to t_m in this round, a second start fires for a running
  place when its elapsed time > c × median(t), and m ≥ φ × (the places of that kind), and its elapsed time is above
  a floor. In one system c = 3 and φ = 0.9; in another c = 2 on the mean, and the slow one is stopped, and after two
  stops on one worker the worker is stopped. For a kind with few places: a fixed lap. The efficiency form: a rate of
  progress below 0.75 of the mean of the finished.
- Condition carried: statistics need many like tasks; a kind with few places has none (the fixed threshold is the
  field's answer). At φ = 0.9 the rule acts on the last tenth of a kind only: it buys the tail, as `TRANSFER.md`
  says. The copy helps only if the slowness is the request's and not the place's; for a place that is long for every
  worker the field's answer is "each retry may run longer". The loser spends until it stops: whether a sent request
  can be stopped, and what a stopped one has cost, is not known. A rate of progress needs the platform to show
  tokens as they arrive: not stated in any text read here.
- Size carried [mine, illustration only]: the share of places that pass 3 medians is the tail of the spread of
  times: 1.4 % for a log-normal spread with σ = 0.5, 13.6 % at σ = 1. The spread is `TRANSFER.md` measurement 12.
- Group: 2.
- Competes with, depends on: S2-34 (the same clock used to declare a worker dead: a time-out replaces, a lap adds);
  S2-4 (a slow place inside a cluster); `TRANSFER.md` group 4 (variants are copies started together, not on a lap)
  and section 5 row 1. Depends on S2-6, S2-26.
- Opened: `taskvine\index.txt` lines 1151-1159, 2536-2537.

### S2-12. A placeholder taken once from the slow outer scheduler; tasks bound late inside it
- From: ACC-P37: P37-8, P37-9; ACC-P38: P38-8, P38-25, P38-27, P38-28; ACC-P41: P41-27; FIELD-KIT-labsched: A7-018,
  A7-039.
- In the field: a placeholder job (a pilot) is submitted once to the machine's own scheduler; "once active, each
  pilot accepts and executes tasks directly submitted to it by the application": the machine decides once, and the
  application binds its tasks itself, late (RADICAL-Pilot, account). Why: "It is impossible to schedule hundreds of
  thousands of single core tasks to an HPC scheduler" (X-254 line 215); batch systems "provide a mere 'job'
  abstraction instead of workflow-aware abstractions" (X-252 126-138); the native launcher allowed 1,000 concurrent
  applications per batch job and short tasks strained it to "around 100" (account). Inside the allocation a master
  hands tasks to workers "when their DAG dependencies are satisfied", counts cores and memory as consumable, and
  writes a rescue log (X-253 304-340; X-243 513-592). A small engine "staged with the job" finds its directory,
  fetches the inputs, runs, stages out and cleans up: "late binding, or decision making at runtime" (X-254 253-264;
  X-253 286-302). Parsl's standard executor is the same model: "it avoids long job scheduler queue delays by
  acquiring one set of resources for the entire program" (account). Sizes: "more than 100 tasks/second", "up to 16K
  concurrent tasks", 16,384 units on more than 130,000 cores; one launch process per task met "network socket race
  conditions and system resource limits above 16000 concurrent tasks" (account). Its condition: a launch method that
  starts many tasks inside one batch job "independent of" the machine's launcher (account).
- In the kit: the outer scheduler is the platform's starting of sessions and helpers (Q1: 20 helpers a session and
  16 workflow agents by default; a sixth desktop session refused [record]); the inner one is the kit's dispatcher
  sending requests itself.
- Law carried: outer decisions = one per placeholder; inner decisions = one per task, at the inner scheduler's rate
  (S2-19). The kit's counterpart of the allocation is a rate of tokens (R3), not a number of cores: the placeholder
  is one process that holds the right to send requests up to the set rate.
- Condition carried: the launch method. Single requests with no session around them, sent from one process: this is
  Q14, not known. Where every unit is the start of a session, the kit is in the field's case of a job per task,
  whose ceiling the platform sets (Q1).
- Size carried: none can be derived before Q14 and Q1 are tried (`TRANSFER.md` section 6, items 3 and 4).
- Group: 2 (late binding) and 5.
- Competes with, depends on: helpers started by a lead session; S2-22 (the pool inside the placeholder). Depends on
  Q14, S2-19, S2-33 (the rescue log).
- Opened: account only.

## Group 3. Accuracy from independent looks, with a reset between them

### S2-13. Errors raised at the earliest stage at which a program can see them
- From: ACC-C37: P37-21, P37-27, C37-8, C37-11, C37-12, C37-52; ACC-P38: P38-64; ACC-P41: P41-47; ACC-O2b: O2b-11.
- In the field: "An implementation should raise an error as early as possible": a static analysis checks the types
  of "all declarations, expressions, and calls" before anything runs; evaluation happens only when the inputs are
  there (X-257 3953-3977). An enumerated type lets the engine "validate the input prior to executing the workflow";
  with a plain string "the error will not be caught until runtime, perhaps after the workflow has already run for
  several hours" (1904). The path of a file "must exist at value creation time. If the path does not exist, an error
  occurs immediately" (1120-1125). "If the engine is not able to provision the requested resources, then the task
  immediately fails"; accelerators are guaranteed "or immediately fail the task prior to instantiating the command"
  (5715, 5986). Where a form is ambiguous the engine raises an error and does not guess (a Pair to JSON "results in
  an error", 12733). Spark: a failing format class fails "at resolution time" by default and otherwise later "on an
  executor" (X-261 4195-4199); a value that breaks a declared rule fails, is converted, or passes "silently", by a
  stated policy (4039-4043, 4994-4998); corrupt or missing input fails the job by default (2223-2237, 4051-4073).
  Editors and linters warn before a run of "disconnected inputs ... missing outputs" (X-260 140-148) and of missing
  log files and software definitions (X-247 415-417). No text counts the faults caught early.
- In the kit: `TRANSFER.md` group 8 point 4 (a program checks every precondition before a start) and group 3 (the
  cheapest look first).
- Law carried [mine]: a fault found at stage k costs everything spent up to k. Before a request: no tokens. After a
  request: its prefix read and its output. After a round: the round. So each check a program can make on a request
  (its declared inputs exist and are the fixed versions, its names resolve, the graph has no ring, the answer's
  schema can be met) is made before sending, and each check on an answer's form at the moment it returns. The
  policy for each declared rule is one of three: fail, convert, pass silently; the field's default is to fail.
- Condition carried: a static check sees form and not meaning: the engine "is not responsible for interpreting the
  contents of the command" (X-257 5266). Met for everything a program assembles. Nothing here looks at a model's
  reasoning.
- Size carried: none. To be measured: the share of failed requests whose cause a program could have seen before
  sending.
- Group: 3 (the order of looks) and 8 (point 4).
- Competes with, depends on: nothing found to compete. Depends on S2-40 (declared interfaces), S2-3.
- Opened: account only.

### S2-14. Done means the declared outputs exist and pass their declared checks
- From: ACC-C37: P37-23, P37-28, C37-33; ACC-P39: P39-16; ACC-O2: O2-32; ACC-O2b: O2b-25; FIELD-KIT-labsched: A7-017.
- In the field: a step is finished when what it declared exists and passes, not when it returns. "All File and
  Directory outputs are required to exist when the output section is evaluated ..., otherwise the task will fail";
  outputs are evaluated "only after the task's command completes successfully" (X-257 5378, 5592). The codes that
  mean success are declared: 0 by default, a list, or any (6181-6187). Snakemake's `ensure`: non-empty, or a
  checksum, checked "before considering a job to be successful"; "a good idea to combine ensure annotations with
  retry definitions" (X-246 1340-1372). A model step's answer is validated against its schema, and "If the agent
  doesn't write a required output file, a missing-output error is reported" (X-245 ag:187-191). AiiDA validates
  outputs against declared ports at the end of each step and at termination, and declares its known ways of failing
  as exit codes (account). Spark validates "that all StateStore instances have committed", which "helps detect cases
  where user-defined functions ... don't process all partitions" (X-261 5078-5080). The stated limit: "Being able to
  reproduce exactly the same figure on a different machine tells us that the analysis is robust and valid from a
  technical perspective. However, it does not tell anything about the methodological validity" (X-247 1173-1174).
- In the kit: the first look of group 3, by a program, and the completeness of a gather (S2-1).
- Law carried: done(place) = returned ∧ each declared output present ∧ its form valid ∧ each declared check passed;
  done(round) = every piece of the cut has committed a result, counted by a program. A look of this kind misses none
  of the faults it tests for (missing, empty, wrong form, wrong count) and all others (`TRANSFER.md` group 3 point
  2: a program's m is its cover of the kinds).
- Condition carried: outputs and checks are declared before the request (met by choice). The field's limit holds
  unchanged: a valid form says nothing of a wrong change.
- Size carried: none.
- Group: 3.
- Competes with, depends on: nothing found to compete. Depends on S2-13, S2-30 (a retry on a failed check), S2-16.
- Opened: account only.

### S2-15. Tests made from checked runs; conformance by executable examples
- From: ACC-P37: P37-15, P37-16; ACC-P38: P38-42; ACC-P39: P39-75, P39-86; ACC-P41: P41-28, P41-49; ACC-O2b: O2b-4,
  O2b-10.
- In the field: the system that runs the work is itself tested with small real jobs whose results are known. WDL: an
  engine is compliant only if it passes "100% of the compliance tests"; the specification's examples carry inputs
  and expected outputs, and `"fail": true` where an example must fail (X-257 lines 3, 674-680). CWL: a conformance
  suite for each version; implementers "self-certify" (X-256 L479-506). Snakemake: "From a given source workflow
  with already computed results that have been checked for correctness, Snakemake can automatically generate a suite
  of unit tests ... Each unit test consists of the execution of one rule, using input data taken from the source
  workflow. The generated results are by default compared byte-by-byte" (X-247 384-386). Pegasus: a full build "at
  each code check-in", "an extensive test suite nightly" with "end-to-end workflow integration tests", and "a suite
  of realistic test workflows" on each new machine, because "changes made for one particular infrastructure often
  broke compatibility with others" (X-254 250-301; X-253 927-975). Wrappers are tested "to run without errors prior
  to inclusion ... and upon each committed change" (X-247 409). Shared workflows are reviewed and then "continuously
  checked for best-practice conformance and tested during each new Galaxy release" (X-260 169-171); every proposed
  change runs the test suites (X-259 L360). Benchmarks are to be "configurable in size" and "For all configurations,
  also the output of the workflow must be provided to allow functional testing"; "Under-specifying execution
  platforms and logistics may render the pattern not useful, but over-specifying them could render the pattern too
  niche" (X-252 182-191). Sizes: 100 %; nightly; a first set of 5 to 10 patterns.
- In the kit: `TRANSFER.md` group 3 point 6 (every layer proof-tested with planted faults), in the field's form: a
  standing set of small jobs with known results, some of which must end in a refusal, run at every change of the
  kit and on a clock.
- Law carried: one test for each kind of place, its input taken from a real job whose result was checked; the set
  holds cases whose expected result is a failure; the pass mark is 100 %. The rate of testing is every change and
  nightly, where `TRANSFER.md` has 2 to 5 times the rate of demand (K5).
- Condition carried: the byte-by-byte comparison is broken: a model's output differs from run to run. The comparison
  is then by the place's checks (in the field the user "may override the comparison"). Realistic jobs cost tokens
  at every run of the set: in the kit this is a budget, where in the field it is machine time.
- Size carried: tokens for a run of the set = its places × the tokens per place (Q7): not known.
- Group: 3 (point 6).
- Competes with, depends on: the meter (tokens for tests against tokens for work). Depends on S2-28 (an unchanged
  place is not run again), S2-40.
- Opened: account only.

### S2-16. Attempts compared by a checksum; a difference re-runs the consumers
- From: ACC-P38: P38-54; ACC-P39: P39-18; ACC-C37: C37-22.
- In the field: each mapper computes a checksum "that is independent of the input row order", which "is used to
  detect whether different task attempts of the same partition produce different output data or not ... In case the
  output data has changed across retries, Spark will need to retry all tasks of the consumer stages to avoid
  correctness issues" (X-261 4808-4818; on by default since 4.1.0). A corrupt block is "retried once and if it fails
  again with same exception" the previous stage is run again (1291-1293). For a model step the engine promises less:
  "Because language models are non-deterministic, resuming an agent run only replays a stored run. It is
  reproducible only in the sense that the inputs (task hash components) are the same" (X-245 ag:493).
- In the kit: what follows when a landed result is replaced: by a retry, by a second copy (S2-11), or by a kept
  spare put in later (`TRANSFER.md` group 4 point 6).
- Law carried: if the part of a result that its consumers read differs between the old attempt and the new one,
  every consumer built on the old one is run again; if it does not differ, none is. The checksum is taken over that
  part only, in a form blind to order (for a place: its outward text, the margin its neighbours were given).
- Condition carried: the field compares whole outputs because its tasks are deterministic. Two attempts by a model
  always differ as wholes, so the rule carries only on the interface part, and that needs a program able to tell
  the interface from the rest (the structure of code: group S1). Putting in a spare is free of re-runs only when the
  spare keeps the interface.
- Size carried: none. To be measured: the share of second attempts that change the interface part.
- Group: 3 (and 4, point 6).
- Competes with, depends on: `TRANSFER.md` group 4 point 6 (M^n whole results used "one swap at a time" holds only
  under this condition); S2-28. Depends on S2-36.
- Opened: account only.

## Group 4. Many variants, a target held on display, the winners expanded

### S2-17. A deciding process apart from the running, choosing the next test from all results so far, under a budget
- From: ACC-P41: P41-9, P41-10, P41-13, P41-14, P41-15, P41-16, P41-20, P41-22.
- In the field (Colmena): the search is put as a problem of experiment design. A record D of tests d = (entity,
  assay, property, value); the score V(D) is the best score of any one entity; the cost C(D) is the sum of the costs
  of the tests; wanted is a set of tests with the greatest V subject to C(D) ≤ B, B a resource bound
  (`colmena\text.txt` lines 31-40 [opened]; the symbols are lost in the copy and are read from the sentences around
  them). "The order in which tests are performed then matters. For example, do we focus on lower-cost assays that
  may identify promising entities, or on higher-cost assays that may confirm (or eliminate) promising entities?"
  (line 41 [opened]). Several assays of unlike cost and accuracy may exist for one property; a learned assay "can be
  improved as more data are added to the record", and retraining it is a task of its own, which adds "another
  dimension": tests that widen the training data against tests that characterise the promising (lines 42-43
  [opened]). Three kinds of process: a Thinker that decides "in response to results being communicated or other
  events", a Task Server that dispatches, Workers; requests "can be executed in any order"; the Thinker is several
  agents, each woken by one kind of event; an Allocator moves nodes between kinds of task "by controlling the amount
  of requests sent" (X-238 55-82, 101-157, 235-239). Sizes: ordering by results found over 100 times more of the
  wanted molecules than random choice; success rate 0.5 % at random, 64 % with a model trained once, 78 % with
  retraining; retraining gave "10% more ... even though it spends 5% less time on simulations"; the cheap assay
  3 × 10^-6 node-hours an item and the dear one about six node-hours (lines 53-54, 242, 331-332). Staleness: 57
  minutes on average from a result to the updated ranking, in which 63 of 537 tests (15 %) were chosen on the old
  ranking; "Dedicating fewer nodes to the retraining or inference task would slow how quickly the application
  responds to new data" (line 333). Ensembles and sweeps: "several workflows may be executed first to analyze the
  results and determine the next set of workflows to run" (X-249 682-693). Other steering systems tie planning to
  workflow events or keep it on one node (X-238 449-466).
- In the kit: `TRANSFER.md` group 4 points 5 and 7 (rounds; the allocation law) and group 6 point 2 (a target for
  each job): the dispatcher's policy for which place gets the next attempt, and of which kind, given every result so
  far.
- Law carried: greatest V(D) subject to C(D) ≤ B, with: an entity = a candidate text for a place; the assays = the
  looks, from a program's check (cheap) to a strong model's look or the whole check (dear); c(d) = the test's tokens
  as they weigh on the meter; B = the job's cap in tokens. The question of order is the field's own: cheap looks at
  many candidates first, or dear looks at few. Staleness share = the decisions taken during the delay of an update /
  all decisions.
- Condition carried: a score that a program can compute (group 4's limit: "no check, no selection"). Candidates many
  against the budget: the field has 10^5; a place has, by `TRANSFER.md`'s law, 2 to 9 variants, so the search among
  the variants of one place is small and the choice between places is the larger part. Agents woken by events need
  S2-27.
- Size carried: the field's 78 % against 0.5 % belongs to a search over 10^5 candidates with a cost gap of about two
  million between the assays; neither holds for a place. No size for the kit can be derived.
- Group: 4.
- Competes with, depends on: section 5 row 1 (the first to pass against the best at a deadline); `TRANSFER.md` group
  4 point 7; S2-24. Depends on S2-26, S2-27.
- Opened: `colmena\text.txt` lines 31-43.

### S2-18. Rounds that stop unproductive runs and restart from chosen points
- From: ACC-P41: P41-31, P41-34, P41-35, P41-36.
- In the field (DeepDriveMD): a loop of four stages: run an ensemble; aggregate its output; train a model on it; use
  the model to "decide which simulations to run next, and/or to terminate less productive" ones, "Select N
  simulation restart points" (X-239 13-45). Its picture is the expert who sees one run exploring, a second "stuck in
  an uninteresting local minimum" and a third "mirroring the trajectory of the first", and restarts the last two.
  Restart points are the outliers of a learned low-dimensional space, then ranked by a known measure of progress.
  Three strategies, 10 trials each, 120 runs at once, 12 hours: the learned choice alone "is not effective"; the
  known measure alone "quickly filters out the high RMSD states, but its subsequent sampling is stagnant",
  "trapping in some intermediate states"; the two together overtake it: best distance to the target 1.81 ± 0.21
  against 2.37 ± 0.30 (lines 126-156, 218, 239). Coverage is measured against one long reference run: the share of
  500 clusters of reference states visited by time T (line 213): 80 % with about 10 ns of each of 120 runs, against
  "at least 100 microseconds" of the single long run for a somewhat lower share; one run alone for 12 hours under
  20 %; 120 runs with no selection close to 50 % (193-239). Candidates are pruned and later brought back: 120 cut to
  40 within two iterations, then about 60 (157-191). Stated limits: the number of clusters "reflects a tradeoff";
  the second use case has no baseline, "only a qualitative evaluation".
- In the kit: `TRANSFER.md` group 4 point 5 (rounds on islands for a hard place) and the coupled form of the law of
  waiting ("we restart all of the simulations from that intermediate state").
- Law carried: at each round keep the attempts that are both unlike the others and ahead on the known measure; stop
  those that repeat another or stand still; restart from the kept ones; bring dropped candidates back when the kept
  ones are used up. Coverage(T) = the distinct outcomes reached by T / all those of the reference.
- Condition carried: a measure of progress short of a pass (for a place: the number of its checks passed;
  `TRANSFER.md` 4.1, B2: the reward is graded); a way to tell that two attempts are alike (Q9; group 9 (c)'s tag); a
  reference for coverage, which does not exist for a place. A run of the field restarts from any saved point; an
  attempt by a model restarts only from its text.
- Size carried: 80 % against under 50 % at equal width without selection is the field's, for a search of many
  rounds. The share of places that need more than one round is Q8.
- Group: 4.
- Competes with, depends on: `TRANSFER.md` group 3 point 4 (few tries, then discard: rounds are many tries); section
  5 row 4; S2-17. Depends on Q9.
- Opened: account only.

## Group 5. Control: layers of simple loops, the rate set at the bottleneck, no centre

### S2-19. The ceiling of a central decision-maker, and what moves it
- From: ACC-P39: P39-50; ACC-P41: P41-55; ACC-O2: O2-53; FIELD-KIT-labsched: A7-020, A7-026, A7-035, A7-042, A7-043,
  A7-052.
- In the field: how many decisions a second one deciding process makes depends on what one decision costs it. Flux:
  "the throughput of the depth-1 scheduler plateaus at 10 jobs/sec, artificially limiting the overall performance of
  the ensemble workflow and creating idle resources"; with levels added the peak rises "by an order of magnitude";
  "With a job throughput of 100 jobs/sec, the scheduler is no longer on the critical path of the workflow and the
  compute resources are 100% utilized" (`flux\text.txt` line 145 [opened]). With jobs that exit at once: 370 and 760
  jobs a second at depths 2 and 3, "a 23.5x and 48x increase" (account; the base of that test is then about 16 a
  second [mine]). The root stays light because mapping a job to a child "is significantly less than the work
  required to schedule and launch a job" (account). Ray schedules at the task's own node first and globally only on
  overflow: "beyond 1.8 million tasks per second at 100 nodes", 100 million tasks in 54 s (`ray\text.txt` line 430
  [opened]); central schedulers decide "at latencies in the tens of ms" (account). RADICAL-Pilot: one scheduler's
  "throughput rate declines as more units are scheduled" (`radical-pilot\text.txt` line 478 [opened]; 150 falling
  to 50 units a second, account), because it searches a list of cores; for equal tasks a partition made at the
  first task gives "partition lookup and assignment ... in constant time" (lines 449, 475 [opened]). Parsl: latency
  per task 3.47, 6.87 and 9.83 ms by executor (`parsl\text.txt` line 206 [opened]); 1,181 tasks a second; a system
  with one central scheduler 2,617 a second but connection failures at 8,192 workers; a system on a central
  database 4 a second and 1,024 workers; one executor for each range of task length and machine size, and apps
  routed to executors by label (account). HyperQueue: "the overhead of HQ is around 0.1 ms per task"
  (`hyperqueue\faq.md` line 49 [opened]). Dask: "each task comes with about 1ms of overhead"
  (`dask-futures\text.txt` line 72 [opened]). One node evaluating the workflow "may constitute a bottleneck"; an
  engine spread over nodes: more than 20,000 tasks a second (X-250 L908). Workers take load off the leader: they
  "decide whether they are capable of running jobs immediately downstream" (X-258 397-400). A learned scheduler
  decides in under 15 ms, about 50 times less than the interval between events (X-248 842-843). A condition from
  HyperQueue's authors: the highest figures need "tasks submit new tasks from worker nodes dynamically"; a
  predetermined workflow "might be unable to achieve such high performance" (account).
- In the kit: `TRANSFER.md` group 5 point 1.
- Law carried: decisions needed a second = W / Q13. The ceiling of a centre = 1 / (its time for one decision): in
  memory 10^3 to 10^6 a second in the field; with a database transaction per change of state 4 to 10; with a search
  that grows with the load, falling as the load grows.
- Condition carried [mine]: at W of some tens and a place of some tens of seconds the kit needs about one decision a
  second (100 requests of 30 s: 3.3). Every centre in memory above clears that by two orders or more, and the limit
  that nesting relieves does not bind at these sizes. A centre that writes a database row at every change of state
  sits within one order of it (4 to 10 a second in the field). A centre made of model turns is far below it
  (minutes a turn; `TRANSFER.md` group 5 point 2).
- Size carried: as in the condition. The margin depends on how the ledger is written (S2-36).
- Group: 5 (point 1).
- Competes with, depends on: S2-36 (a record written at every change of state is the costly decision); S2-12.
  Depends on Q13, R3.
- Opened: `flux\text.txt` line 145; `ray\text.txt` lines 244, 430; `radical-pilot\text.txt` lines 449, 475-478;
  `parsl\text.txt` line 206; `hyperqueue\faq.md` lines 47-50; `dask-futures\text.txt` line 72.

### S2-20. Named resources with limits: the scheduler adds up declared amounts and never passes the limit
- From: ACC-P38: P38-16, P38-17, P38-18, P38-19, P38-35, P38-72; ACC-P39: P39-3; ACC-O2: O2-14, O2-23, O2-24, O2-27;
  ACC-O2b: O2b-27, O2b-46; FIELD-KIT-labsched: A7-004, A7-016, A7-050.
- In the field: a resource is a name with a limit; each task declares an amount; a task starts only if the sum of
  the declared amounts stays within the limit. "resources are just names to the Snakemake scheduler, i.e., Snakemake
  does not check on the resource consumption of jobs in real time" (X-246 654); "Resources are always meant to be
  specified as total per job" (652); threads are a maximum, cut to the cores given (619). Scopes: memory, disk and
  threads are local to one submission; "All other resources are considered 'global' ... tracked across all jobs
  across all submissions"; with api_calls limited to 5 and one a job, "only 5 jobs would be scheduled at a time,
  even if more job submissions were available" (757-760). HyperQueue: pools of identities and pools of amounts; a
  fraction of an identity "is always taken from a single index", so two identities each 0.75 used cannot serve a
  request of 0.5 although 0.5 is free in sum (account). Slots: tasks at once = floor(executor cores / task cpus)
  (X-261 2963-2964). TaskVine divides a worker "according to the maximum proportion of specified task requirements
  over worker resources ... rounded up so that only whole number of tasks could fit" (`taskvine\index.txt` lines
  1766-1769 [opened]). Pegasus: one transfer job for every 10 compute jobs of a level and a ratio of 5 for cleanup;
  caps per category (stage-in 10, stage-out 10, cleanup 4, registration 1); these throttles "are per workflow, and
  don't work across workflows", and limits across workflows are a separate mechanism (X-243 1239-1402); stage jobs
  are grouped per level so that transfers "don't overwhelm the remote file servers by opening too many concurrent
  connections" (X-253 699-701). Nextflow: a queue size and a poll interval for each executor (X-245 ex:44-71).
  AiiDA: one connection to a remote machine shared by all the jobs of a worker and opened at most once per safe
  interval, since "Exceeding said limit can lead the client to be banned entirely"; the interval holds per worker
  only (account; X-237 111-112). Dask: a semaphore of at most max_leases holders; abstract resources per task
  (X-241 928-984, 2567-2649).
- In the kit: the meter as a global named resource (tokens a minute against R3's set point); the strong model's
  tokens as a second; check slots on the machine as a local one (Q11); sessions as a count (Q1).
- Law carried: admit a request iff, for every resource, the sum of the declared amounts of the running requests plus
  its own is within the limit. Global and local scopes as in the field: limits across all the owner's sessions need
  the global scope, since they share one meter.
- Condition carried: the scheduler trusts declarations. For a worker of one request the declaration is exact for the
  input (a program built it) and a cap for the output (the request's maximum): met by construction. For a session
  it is a guess: this repository's note is that helpers guess about half of what they spend [record, a memory note;
  not opened]. The meter is read late and from outside (`TRANSFER.md` section 6 item 6), so a limit on the meter
  cannot be kept by declarations alone: group 5 point 4's back-off stays.
- Size carried: the field's numbers (10 to 1; 5 at once) are its own. The kit's limits come from R3: about 0.17 M
  tokens a minute sustained [record, a bound from two intervals].
- Group: 5.
- Competes with, depends on: S2-21 (a rate set by feedback, not by declaration); S2-22. Depends on S2-26, Q2, Q3.
- Opened: `taskvine\index.txt` lines 1766-1769.

### S2-21. Back-pressure: a bounded buffer makes the producer wait; the rate of taking in follows the rate of working off
- From: ACC-P38: P38-51, P38-68; ACC-P41: P41-11, P41-33; ACC-C37: C37-30, C37-35; ACC-O2: O2-37; ACC-O2b: O2b-17.
- In the field: a producer is slowed to its consumer's pace by a buffer of fixed size. DeepDriveMD: "blocking
  communication with a fixed size buffer to force producers to wait for consumers to read data before writing more"
  (X-239 line 105). Spark Streaming sets the receiving rate "based on the current batch scheduling delays and
  processing times so that the system receives only as fast as the system can process", under a configured maximum
  and from a set first rate (X-261 5405-5445; off by default; the controller's formula is not on the page). Pipes:
  producer and consumer run "at the same time on the same computing node" through "a small in-memory buffer", with
  one consumer only (X-247 593; X-246 1684-1707). When a bounded queue is full the field does one of two things: it
  stops ("stream will stop with an error", 10,000 entries, X-261 5006-5010) or it drops ("listener events are
  dropped", 10,000, 2659-2713). Fetches are throttled so that serving nodes do not "fail under load" (1011-1040).
  What streaming saves: "a write out to disk followed by reading in" (X-249 694-699); I/O was 0.8 % of the wall
  time of tasks; in the largest case the read time per iteration fell from 1,464 ± 78 s to 9 ± 4 s and from 2,239 ±
  20 s to 12 ± 2 s after streaming and after compression was dropped, of which "eliminating compression ...
  delivers the largest time reduction" (X-239 247-251, 357-367).
- In the kit: `TRANSFER.md` group 5 point 3 (starts pulled by the free capacity of the bottleneck), between the
  writers and the checks and between the checks and the landing.
- Law carried: a writer starts only while fewer than b results wait before the check; in steady running, fresh
  starts a minute ≤ checks a minute × (1 − f), f the share that fails a check at each pass (`TRANSFER.md` group 7
  point 4) [mine]. On a full queue: stop starting (the field's "stop"), or discard the newest results (the field's
  "drop", which here loses the tokens spent on them).
- Condition carried: producer and consumer run at the same time (met: checks run beside the work). What waits in the
  field's buffer costs nothing to hold; a result that waits for a check holds its place open and, past 5 minutes,
  lets the prefix lapse (Q4) [mine].
- Size carried: no text gives b beyond "small" and 10,000. The field's saving is disk I/O and has no counterpart. To
  be measured: the time of a check against the time of a write, per kind of place.
- Group: 5.
- Competes with, depends on: section 5 row 8 (the first move under overload: here stopping is built in) and row 5;
  S2-23 (the buffer on the other side: ready work waiting for workers). Depends on S2-26.
- Opened: account only.
