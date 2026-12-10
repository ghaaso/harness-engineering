# Group 2

22 blocks, from: S1 S2 S3a S3b S4b S6a S8a

### S1-25. The plan grows with the work: obligations are added after each edit, and a check closes the loop
- From: P50-23, P50-24 (CodePlan 1, 2.1, 7, `codeplan/paper.txt` 131-392, 1602-1611); P52-20, P52-25 (lecture 5,
  `lecture4.txt` 137, 337-433); C50-17 (learning file R 2.1, through LANE-C line 397).
- In the field: seed edits trigger derived edits; a plan graph of obligations (block, instruction, pending or done)
  is extended after every merge with the blocks S1-24 names, until none is pending; then the oracle runs and its
  errors seed the next pass. Why online: "the edit actions are carried out by an LLM whose results cannot be predicted
  before-hand and the state-space is unbounded". The textbook's loop is the same with a person: change, find related,
  change; "A Guru is consulted when the maintenance engineer cannot identify more entities"; and "Gurus rarely exist
  and comprehensive test suites are generally incomplete". The learning file: "A plan fixed before the run cannot
  adapt to what is found". Limit of the built system: "it currently focuses on updating one block at a time"
  (`codeplan/paper.txt` 1578-1582 [opened]). Sizes: tasks of 2 to 97 files; a second pass was needed "due to the
  inherent variability" of the model, with no block added or lost between passes. [account]
- In the kit: the open form of a round: the set of places is not closed; each landed place can add places.
- Law carried: places(t+1) = places(t) ∪ affected(edit at t) by S1-24; stop when no place is pending and the check
  passes. In this form the derived places are a function of the edits made, not of the request.
- Condition carried: the field's own built form is serial (one block at a time); nothing in it says how the loop
  behaves with many writers at once. A place added while its neighbours are being written is the record's case of
  two pictures of one state (its group 8).
- Size carried: none for how many places are derived per seed (the table that holds it is scrambled in the copy).
  For the owner's jobs: files per job median 3, mean 7 (C50-24; `MEASUREMENTS.md` line 409 [opened]).
- Group: 2 and the record's section 5, row 3 (work found while working); `new: locating`.
- Competes with, depends on: against closure during a round (the record's group 2, point 5) and against S1-32's
  static case. What decides between them is S1-24's condition: how much of the kind of each change is known before
  it is made: list (d) 5.
- Opened: `codeplan/paper.txt` 1542-1582; `MEASUREMENTS.md` line 409.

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

### S3a-27. Follow-on work read by a program from a worker's last output and sent to an idle worker
- From: `ACC-P48` P48-36 (Codeswarm l.328-341), P48-37 (l.371-381).
- In the field: prompts are routed by selectors (all, named nodes, the first idle, idle with a reply); routes to
  idle workers "use the router queue and dispatch to the first target node with no outstanding work". The backend
  "inspects task_complete final assistant output and auto-submits any line that matches cross-swarm syntax", which
  "enables self-sustaining multi-swarm workflows where one swarm emits follow-on work for another". No bound on
  such chains is given; no sizes.
- In the kit: work found while working, added at once (`TRANSFER.md` section 5, row 3), here by a fixed syntax in
  the worker's last output.
- Law carried: none.
- Condition carried: only lines in that syntax, only in the final output: a program can read it without a model.
- Size carried: none.
- Group: 2
- Competes with, depends on: `TRANSFER.md` group 2, point 5 (the set of places closed while a round runs).
- Opened: account only.

### S3a-32. The next step started on a guess and kept only on a match
- From: `ACC-P46` P46-16 (speculative actions l.28-137, 182-325), P46-17 (l.103-109, 320-325), P46-22 (l.334-414),
  P46-23 (l.416-472, 928-935, 1177-1193), P46-24 (l.474-498, 937-981).
- In the field: every step of an agent is a blocking call. While the real call of step t runs, a faster guesser
  proposes k responses; for each, the implied next call is started ahead and kept under the call as key; when the
  real response comes and the next call is issued, a hit only waits for what was started: "validation, not waiting,
  is the critical path". Assumption 1: the guess implies the true next call with probability p > 0. Assumption 2:
  "pre-launched calls that do not correspond to the realized trajectory have no externally visible side effects (or
  can be rolled back)" [opened X-308 utf8 copy l.113]. Three devices keep the result that of the sequential agent:
  guards that confirm equivalence before commit, "only idempotent, reversible, or sandboxed speculative side
  effects", and repair paths; "speculation must be limited to cases where mispredictions are reversible". Guessers:
  smaller models, the same model with less prompt and reasoning, rules of the domain. Sizes: a board game, 3
  guesses: 54.7 % of rounds guessed, 19.5 % of time saved (5 runs, 30 steps); a dialogue agent: 22 to 38 % of the
  calls of the user's next request guessed, in 2 to 3 s against about 30 s of typing; a retrieval agent: the next
  call matched "up to 46% of the time" with three guesses under strict matching, where "stronger models often yield
  lower accuracy" because their calls vary more. Conditions: where the guessed state is trivial "little
  acceleration is realized"; latencies vary from run to run.
- In the kit: `TRANSFER.md` section 5, row 5 (starting on what is not yet checked): while the check of one place
  runs, the place that builds on it is started on the guess that the check passes.
- Law carried: commit if and only if the call started ahead equals the call the real result implies.
- Condition carried: assumption 2 is met where proposals are made in copies and a program lands. Assumption 1 in
  the kit [mine]: the guess is "it passes", so p is the pass share q (Q8) and no guesser is needed; the match is
  strict: the earlier place landed exactly as written.
- Size carried: in S3a-33.
- Group: 2
- Competes with, depends on: `TRANSFER.md` group 3, point 5 (a writer does not outrun the first look); S3a-33.
- Opened: X-308 utf8 copy l.113. The rest: account only.

### S3a-33. The laws of starting early: breadth, its ceiling, its token cost, how many branches, depth
- From: `ACC-P46` P46-18 (speculative actions l.294-309, 832-923), P46-19 (l.570-602, 1120-1173), P46-20
  (l.604-669, 1255-1388), P46-21 (l.671-690, 1390-1491).
- In the field: one step ahead with k branches: p(k) = 1 - (1 - p)^k. With the guesser's latency exponential at
  rate alpha, the real call's at rate beta < alpha, steps independent: expected time over sequential time tends to
  1 - [p(k) / (1 + p(k))] [alpha / (alpha + beta)] for long runs; a hit leaves the next step with no window of its
  own, so hits cannot follow one another; hence "an upper bound of 50%, occurring when p = 1 and alpha = infinity"
  [opened utf8 l.225]. Tokens (P46-19): the extra over sequential tends to k~ - (k~ + alpha/(alpha + beta)) p(k) /
  (1 + p(k)), k~ being "the number of distinct actions produced across the k speculative branches", duplicates
  being killed; the cost model is a fixed token rate per unit of time, the same for guessed and real work.
  Measured on the board game: 1, 2, 3 guesses give about 31.3, 41.3, 54.7 % of rounds guessed and 11.8, 15.0,
  19.5 % of time saved (the pairs read from a flattened figure; the text states the last pair only), for about 100
  to 180 % more tokens. How many branches (P46-20): with a confidence per branch, add branches in falling
  confidence while Delta* x dq(m; p) >= c, where dq(m; p) = [product over j <= m of (1 - p_(j))] p_(m+1) does not
  rise ("diminishing returns"), c is a branch's cost and Delta* = l - g with g = max over m of [q(m) l - c m] /
  (1 + q(m)); in the experiment a fixed threshold of 50 % gave "the lowest additional token cost" at the latency
  of three fixed guesses. Depth (P46-21): guesses on top of guesses, at most "a/b speculative steps ahead" (a the
  real call's time, b the guess's) [opened utf8 l.536]; time saved ((T - 1)/T) p (1 - b/a); extra cost about
  ((T - 1)/T) [(1 - p)(a/(2b) - 1/2) + p] (the main text's form; the appendix's exact form is garbled in both
  copies and is not carried); the ceiling rises from 1/2 to 1. No experiment of depth is reported.
- In the kit: the size of an early start, for `TRANSFER.md` section 5, row 5.
- Law carried: [mine] for a chain of places, each written in time w and checked in time a_c, the next one started
  when its predecessor's check starts, on the guess "it passes": p becomes q; alpha/(alpha + beta) becomes 1 (the
  guess takes no time); k and k~ become 1. Hits per step tend to q / (1 + q); a hit saves at most the check's
  wait, so the share of the chain's time saved is about [q / (1 + q)] a_c / (w + a_c); a miss throws away one
  written place, so wasted writes per step tend to (1 - q) / (1 + q). The guesser has no counterpart: the kit's
  guess is a constant. For depth, a/b becomes the number of places that can be written during one check.
- Condition carried: steps independent: whether one place's pass says anything about the next along a chain is Q9,
  not known. Reversibility: as S3a-32. The cost law assumes guessed work costs what real work costs: it does here,
  a guessed place being a whole write.
- Size carried: [mine] q = 0.6: a hit on 0.375 of the steps, 25 % more writes; q = 0.9: 0.47 and 5.3 %. Where a
  check lasts as long as a write, 19 % and 24 % of the chain's time. In group 4's terms the same law prices
  variants: only distinct ones (k~) add to the chance, all of them cost.
- Group: 2
- Competes with, depends on: `TRANSFER.md` group 3, point 5; group 4, points 2 and 7 (how many variants).
- Opened: X-308 utf8 copy l.225, 536. The formulas: account only (the reader restored their symbols from that copy).

### S3a-35. The next tool call foretold from patterns mined in traces, its values bound late; the life of a job started ahead
- From: `ACC-P46` P46-29 (PASTE l.407-486, 636-643, 868-903), P46-30 (l.419-537, 644-652), P46-33 (l.885-941).
- In the field: from earlier traces the system mines short recurring sequences (search then visit, edit then run
  the test) and the way a later call's arguments are found in an earlier output. An event is split into a
  signature (stable facts) and a payload (values); a pattern is kept only if its "empirical probability is high
  enough"; "the pattern decides what is likely to happen next, while the current session supplies the concrete
  values". Sizes: "55% of successful file_editor calls are followed by terminal execution, and in 95% of web visits
  the URL is a strict substring of the preceding search output"; on tasks disjoint from the mined ones: first
  guess right up to 27.8 %, one of three 43.9 %, some started job matching the next call 93.8 %; better for
  "compilation/test loops" than for open exploration. A job started ahead is "reused if it has completed and later
  matches, promoted if it is still running when the match arrives, discarded if no match arrives before expiry, or
  preempted if authoritative work needs the resources. Only the first two outcomes can commit a result". It is
  started only if it can run as given, is safe by policy, has enough confidence and expected gain, and fits a
  budget; tools with side effects run dry or against staging "or are not speculated"; such jobs have lower
  priority and are pre-empted first. Audit: 602 actions with possible side effects among over 20,000 started ahead,
  all kept from committing; "no task produces a different final result". Cost: tool latency down 48 % with 1 to 3
  idle cores and 250 MB; the predictor adds under 100 ms.
- In the kit: `TRANSFER.md` group 2 (starts prepared ahead by a program): what follows a written proposal is known,
  so a program can start the check, or prepare its inputs, before it is asked for.
- Law carried: four outcomes of a job started ahead; a result commits only through a real call that matches.
- Condition carried: the field's work started ahead is the running of tools (machine time), not model requests. In
  the kit a check run ahead costs machine time and no tokens; a model request run ahead is S3a-33.
- Size carried: [mine] the field's 55 % (an edit is followed by a run) is 100 % in the kit by construction: every
  proposal goes to its check, so nothing has to be predicted, only started.
- Group: 2
- Competes with, depends on: S3a-36 (what the saved time does downstream); the record's machine limit (Q11).
- Opened: account only.

### S3b-11. A large shared input is fetched once per node under a lock and checked before reuse; loaded once into shared memory, with a file that says which one is loaded
- From: `ACC-AR1` AR1-13 (X-094 `S/utils/HalvadeFileLock.java` 21 to 78; `S/utils/HalvadeFileUtils.java` 62 to 401),
  AR1-14 (`S/hadoop/mapreduce/StarAlignPassXMapper.java` 25 to 109; `D/hadoop.rst` 214 to 226).
- In the field: every task needs the reference files locally. A task takes the node's lock, copies a file only if it
  is absent, and if present checks it and fetches it again on a failed check: `lock.getLock(); if(!f.exists()) {
  fs.copyToLocalFile(...); } else { ... if(!checkCrc(lfs, to)) { f.delete(); ... fs.copyToLocalFile(fromPath, toPath);
  } }` [opened]; other tasks wait, polling the lock every second [account]. For one aligner the first task on a node
  loads the index into shared memory and writes into the lock file which pass's index it is; a later task reads the
  value, and if it is the other one, unloads it and loads the right one [account]. Conditions: before the job the
  driver checks that every required file exists and stops with the list of those missing; a job ended before its time
  can leave the locks so that the fetch "does not happen correctly", the remedy being to delete them; the test for
  "last task, unload" compares the task's number with the total and "does not see whether other tasks on the node
  still run"; the cluster's own memory check has to be off, since it counts the shared memory against each task
  [account]. Sizes: a task's container is 6 GB with the shared index against 32 GB with a private one; poll 1,000 ms;
  a full check of one large file "52m 16s" by the code's comment [account].
- In the kit: the shared input is the prefix; shared memory is the cache; the lock file's value is which prefix is
  live. A rule the kit could follow: the first worker of an area writes the prefix; each later one confirms from its
  reply's usage figures that it read it; a prefix of another generation is replaced and never mixed.
- Law carried: take the lock; if absent, fetch; if present, verify, and on failure delete and fetch again. Need per
  worker falls from the private copy to the shared one. No counterpart: the cache offers no lock a worker can take,
  so two first requests at once both write (S3b-24 holds the field's remedy for that); shared memory stays until
  unloaded, while the cache entry lapses 5 minutes after its last hit (Q4).
- Condition carried: met: one machine, one directory (Q4). Broken: the lock. Not known: Q5 (whether a request reads
  what another wrote), and Q3.
- Size carried: [mine] on the documentation's node of 128 GB and 24 cores (S3b-14): 128 / 32 = 4 tasks with a private
  copy and min(24, 128 / 6) = 21 with the shared one, five times the workers on one node. In the kit, by R3, width
  rises by (P + d) / (cP + d) for a prefix P, own text d and a cached read weighing c of a fresh one: 5.5 at P = 20 K,
  d = 2 K, c = 0.1, and 1 at c = 1.
- Group: 2 (state set up once and shared). Also 6 (1 (a), text already paid for).
- Competes with, depends on: S2-10; S5b-38 (the platform holds helpers until one has written the prefix); S3b-24;
  S3b-17. Depends on Q3, Q4, Q5.
- Opened: `S/utils/HalvadeFileUtils.java` 94 to 112.

### S3b-15. At the tail, when fewer tasks remain than slots, the last tasks take the idle capacity
- From: `ACC-AR1` AR1-19 (X-094 `S/tools/AlignerInstance.java` 94 to 96; `S/hadoop/mapreduce/GATKReducer.java` 105 to
  114; `DnaGATKReducer.java` 41 to 52; `D/options.rst` line 51).
- In the field: a task computes how many tasks remain after it; if fewer remain than there are containers it raises
  its threads. Law: `if(tasksLeft < containers ) threads = Math.max(6, threads);` and, in the second phase,
  `tasksLeft = Integer.parseInt(context.getConfiguration().get("mapred.map.tasks")) - taskNr; if (redistribute &&
  tasksLeft < containers) { threads = 6; }` [opened]. Conditions: off unless asked for; "Only use when the cores per
  container is less than 4" [account]. Its limits as the account states them: the second-phase test sets the number
  of first-phase tasks against the task's own second-phase number; the container's size is not changed, so the extra
  threads use cores the scheduler counts as given to others [account; the first seen in the lines opened]. Sizes: 6
  threads.
- In the kit: when the places left are fewer than the slots, the free slots go to the places still in work. One
  request cannot use a second slot; its counterpart is a further variant or a second start of a remaining place (the
  record's groups 2 and 4).
- Law carried: if left < slots then share per task = max(6, share). In the kit: starts per remaining place =
  floor(slots / left) [mine].
- Condition carried: met for the count of slots. Broken for the capacity: in the kit the capacity is the meter, and a
  free slot is not free tokens (R3); the field's own flaw has the same form (the threads were never the task's).
  Not known: Q3.
- Size carried: 6 threads, where the paper's instances have 6 or 8 (record line 279) [record]. None for the kit.
- Group: 2 (what free capacity is given to). Also 4 and 5.
- Competes with, depends on: the record's group 2, point 4 (a second start fired by the lap of time, with no rule
  about idle slots); v2's rule 11; S2-11; S3b-3 (with heaviest first the tail is the light pieces).
- Opened: `S/tools/AlignerInstance.java` 94 to 96; `S/hadoop/mapreduce/GATKReducer.java` 105 to 114.

### S3b-47. A time limit on every unit, and what is done at the limit: fail and run again, keep the partial output, answer once from what there is, or kill
- From: `ACC-AR1` AR1-24 (X-093 `G/ds/OutFormatter.scala` 25 to 96; `G/ds/GenomicDataset.scala` 775 to 778);
  `ACC-AR5` AR5-4 (X-101 `src/paperqa/agents/main.py` 155 to 183; `settings.py` 651 to 657).
- In the field: (a) A piped program that exits with an error fails the task: `throw new RuntimeException("Piped
  command %s exited with error code %d."...)`. With a time limit set, a partition that runs past it is destroyed
  and what it has given so far is kept: "If the partition times out, the partial results will be returned, and no
  exception will be logged" [opened]. As the lines stand, the wait after the output has ended is
  `process.waitFor(timeLeft(timeout), ...)` with `timeLeft` = `(timeout * 1000L) - currTime`, where `currTime` is
  the clock's time and not the time elapsed [opened]: the value is negative, so a program that has not yet exited
  at that moment is destroyed and counted as exit code 0. (b) Every run of the literature agent is inside a time
  limit; a timeout gives the status truncated and any other exception the status failed; then, if the run was
  truncated or never called the answer tool, the wrapper calls the answer tool once on the state as it is: "Fail
  over after truncation (too many steps, timeout): just answer" [account]. In the blocks above: a task limit of 30
  minutes followed by a rerun (S3b-10); 600 s on a thread that cannot be stopped cleanly, and in the same system's
  older form a process that is terminated and, one second later, killed (S3b-29, S3b-40); 300 s per call and 600 s
  per cell (S3b-40). Sizes: 500 s by default in (b), "Matches LangChain AgentExecutor.max_execution_time"; none by
  default in (a).
- In the kit: the lap of time of a place (the record's group 2, point 4). The record's rule says what fires at the
  lap (a second start, the first to pass kept); these entries say four things that are done to the first.
- Law carried: at t > L: (fail, run again) or (keep what there is, no error) or (one forced finish on the state as
  it is) or (kill). No law says which; each has a condition.
- Condition carried: "keep what there is" holds where a part of the output is itself a valid, shorter output (the
  field's records are independent); a part of a code change is not (the record's group 7: a failed attempt leaves
  half-made edits). "Answer once from what there is" has a counterpart only where a unit may answer "unsure"
  (S3b-53). A clean kill needs a unit in a process of its own (S3b-40). Not known: L, a multiple of Q13.
- Size carried: the field's limits are 300 s, 500 s, 600 s and 30 minutes, with one second of grace.
- Group: 2 (the lap of time). Also 7 (the way out), and new: running unattended.
- Competes with, depends on: S5b-23 (a cut attempt is dropped, not mended); S2-11 (a second copy of a slow task);
  S3b-25; S3b-23.
- Opened: `G/ds/OutFormatter.scala` 36 to 72; `G/ds/GenomicDataset.scala` 770 to 779.

### S3b-50. An index built by a program before the run: a content hash per file, a failure recorded and saved at once, bounded width, commits in batches
- From: `ACC-AR5` AR5-14 (X-101 `src/paperqa/agents/search.py` 260 to 436, 487 to 720; `settings.py` 508 to 602).
- In the field: the source folder is indexed file by file under a semaphore. A file already listed, with an equal
  hash of its body, is skipped. A file whose parsing fails is marked as an error and the index is saved at once,
  "so we 1. can resume the build without rebuilding this file if a separate process_file invocation leads to a
  segfault or crash. 2. don't have deadlock issues after"; such failures are not retried. The commit is left to the
  caller "to allow for batching". Files gone from the folder are removed from the index. Contention for the index's
  lock is retried with random, growing waits. Sizes: 5 files at once; a commit every file by default; up to 1,000
  tries for the lock, each wait at most 60 s; a warning above 999 files; a page limit of 1,280,000 characters, "10X
  larger than a 128k tokens context limit" [all account].
- In the kit: v2's part 1 (the map), built before a round. A rule the kit could follow: per file, skip on an equal
  hash; on a failure mark the file and save; commit every B files.
- Law carried: build(file) unless listed with an equal hash; a failure is a stored state of the file, not a reason
  to stop or to try again; w files at once.
- Condition carried: met; all of it is a program's work. It is the preparation of the record's group 2 made by a
  program (no tokens), which that group says holds in excess.
- Size carried: w = 5, B = 1 in the field.
- Group: 2 (preparation finished before the work). Also `new: invalidation and reuse` (S1's group) and 8.
- Competes with, depends on: S3b-28; S2-28. S3b-31 and S3b-55 depend on it.
- Opened: account only.

### S4b-15. A worker's givens are a snapshot taken at its start
- From: `ACC-O7c`: O7c-10 (`how-claude-code-works.md` lines 121 to 130), O7c-38 (`claude-projects.md` lines 396 to
  415), O7c-52 (`sub-agents.md` lines 245 to 252), O7c-79 (lines 1135 to 1137).
- In the field: "Changes to instructions, repositories, and environment in Project settings reach new threads, not
  threads already running" (O7c-38); of an edited definition, "the next delegation uses the updated definition"
  (O7c-52) [account]. The git status in a subagent's start is "a snapshot Claude Code reads from your repository
  when the subagent starts"; the roster of siblings "is a snapshot taken when the subagent starts, so agents named
  later don't appear" (`sub-agents.md` lines 1135 to 1137) [opened]. CLAUDE.md: "Claude Code reads these files at
  session start and holds them in memory" (`prompt-caching.md` line 229) [opened]. The one thing pushed into a
  running worker: "A note that a file Claude edited earlier has since changed on disk" (O7c-10) [account]; in bare
  mode not that either (`headless.md` line 66) [opened].
- In the kit: group 1, kit's side 1 ("a piece all of whose inputs are fixed before it starts") and group 2, point
  5 (preparation closed while a round runs). The platform already runs its instruction side so.
- Law carried: a change made at a time t reaches the workers started after t and no others; a running worker's
  givens are stale by at most its own running time.
- Condition carried: met for instructions, definitions and settings. Broken for the files themselves: a worker
  reads a file when it reads it, not at its start, and two workers in one directory see each other's writes
  (S4b-22). In the kit a place's text given inside the request is a snapshot by construction.
- Size carried: none.
- Group: 2. It is also group 1, point 1.
- Competes with, depends on: the record's section 5, row 3 (work found while working, added at once or held).
- Opened: `sub-agents.md` lines 1124 to 1149; `prompt-caching.md` lines 227 to 231; `headless.md` lines 63 to 67.

### S6a-1. Starts prepared in excess, a minority used, the unused cleared at no further cost
- From: `FIELD-GENETICS.md` B1 items 1, 4 and 7 and the details list, bullet 3 (map rows A1-001, A1-002, A1-003,
  A1-009, A1-013, A1-114); `courtot2018-dormant-origins` lines 15 to 35, 45 to 94, 226 to 242.
- In the field: before copying starts, the start machinery is loaded onto far more places than will be used, and
  loading belongs to the phase before copying. Law: a ratio, not a formula. Sizes: "About 100,000 potential
  replication origins ... only 20-30% of them are active" (lines 15 to 16); copying "takes about 10 h and involves
  the activation of roughly 30,000" (lines 27 to 28); places lie "over about 100 kb" with "only a single origin ...
  active within an individual DNA unit" (lines 28 to 30); "about 10% of replicons are activated and replicate
  simultaneously" (line 35); the engines are loaded "in a large excess" over the active starts (lines 237 to 238);
  taking part of the excess away leaves normal copying and gives "hypersensitivity to replication inhibitors due
  to the lack of dormant origins" (lines 241 to 242); engines never used "are removed by the passage of the
  replication fork" (lines 92 to 97, printed twice over each other) [all opened]. Condition: loading is finished
  before the run; an unused start costs nothing more; a neighbour's fork can finish any stretch (the account's
  item 7) [account].
- In the kit: the places a program can name are prepared before the round in excess of what will be used; an
  unused one is dropped. The record has this as group 2, points 1 to 3, with the split by cost.
- Law carried: prepared starts per used start = 1/0.3 to 1/0.2 = 3.3 to 5; units in work at once = a tenth of all,
  so the run lasts about ten unit-times (10 h; a unit is active about 1 h) [mine]. In the kit's quantities: P
  prepared starts per place used; width p as a share of the N places; elapsed time about (N/p) x Q13. No
  counterpart: the fork that clears an unused start for nothing exists only for what a program prepares; a prefix a
  model has read costs its write whether used or not (Q3, Q4) [record].
- Condition carried: "finished before the run" is a choice (S6a-3). "Costs nothing more" holds for program-made
  preparation and breaks for model-read prefixes (the platform's). "A neighbour can finish" needs the state on the
  work, which the kit has by choice (the record, D92).
- Size carried: 3.3 to 5 prepared per used, for program-made starts. A tenth at once: with N = 100 places, 10 in
  work at once; the record's R3 illustration (about four one-request workers sustained if a cached token weighs
  like a fresh one) gives 4 in 100 and about 25 unit-times [mine, on the record's illustration]. To be measured
  first: Q3.
- Group: 2.
- Competes with, depends on: the record's allocation with a cut-off (section 5, row 2); S6a-4 (starts of unequal
  weight); depends on S6a-3.
- Opened: `courtot2018-dormant-origins` lines 12 to 138 and 160 to 300.

### S6a-2. The reserve fires by itself as the neighbour slows; spares of a unit are held once its start has fired
- From: `FIELD-GENETICS.md` B1 item 3 and item 1, last bullet (A1-007, A1-008, A1-005);
  `courtot2018-dormant-origins` lines 83 to 85, 242 to 268, 294 to 300.
- In the field: in normal running a spare start does not fire and is copied over by the fork from next door (lines
  252 to 253). Law, measured: "replication fork speed has a direct impact on the number of active origins. When
  the fork is slowed down ... the density of active origins increases. In contrast, in conditions that accelerate
  fork speed ... fewer origins are active" (lines 255 to 258). The cell "starts compensating ... within half an
  hour" (lines 258 to 259), "at the level of individual clusters" (lines 260 to 261). The mechanism is open: "It is
  currently not clear what drives the firing" (line 296). The first hypothesis has no controller: firing is
  stochastic and a spare has "a precise lap of time to fire before being passively replicated then inactivated by
  forks from adjacent origins" (lines 298 to 299); a slowed fork lengthens the lap. Two further rules: once a
  unit's main start fires, its other starts "are repressed ... by a yet unclear mechanism" (lines 83 to 85); and a
  damage-response kinase "is required for firing of dormant origins within active replication clusters, as well as
  for repression of other replicons that are not yet active" (lines 242 to 244): under slowing the reserve is
  spent inside units already in work and units not yet started are held back [all opened; the last sentence is on
  lines next to those the account cites and is not in the account]. Condition: spares armed before the run; the
  state of a stretch is on the stretch. Not read by anyone: the second, active hypothesis (lines 300 to 602).
- In the kit: every place in work has a second start armed; whether it fires depends on how long the first worker
  has been out. A rule the kit could follow, in two forms: (a) a fixed lap (the record's group 2, point 4); (b) a
  constant chance per unit of time while the first has not delivered.
- Law carried [mine]: form (b): with a firing rate h per armed start and the first worker's time T, the chance of
  a second start is 1 - exp(-hT). Summed over an area, second starts rise as workers slow and fall as they speed
  up, area by area, with no rule about idle slots. Form (a) is the sharp limit: a second start if and only if T is
  longer than the lap L. h or 1/L becomes a multiple of 1/Q13 for the kind of place. The holding of a unit's spares
  once its start has fired is the field's resting state and the lap acts against it only when the first is slow.
  The second rule reads: under slowing, second starts go to places already in work and areas not yet started are
  held back. No counterpart: the fork that passes over a spare and disarms it; in the kit the first worker's
  delivery does that.
- Condition carried: armed before the round: a choice. State on the work: met. That firing is stochastic is one
  of two hypotheses in the field, and the other was not read: the kit's rule would rest on the measured law (starts
  denser as forks slow), not on the hypothesis.
- Size carried: compensation within 0.5 h in a run of 10 h: a twentieth of the run and half of one unit's active
  hour [mine]. In the kit: the reserve answers within about half the time of one place. The number of second
  starts is the share of places whose first worker runs past the lap: it needs the measured spread of times per
  kind of place (the record's measurement 12).
- Group: 2 (touches 5: no controller in it; and section 5, row 8, through the holding back of areas not started).
- Competes with, depends on: the record's order for idle slots (v2 rule 11); S6a-35 (stop starting first: the same
  direction); list (d), rows 3 and 4. Depends on S6a-1 and S6a-3.
- Opened: `courtot2018-dormant-origins` lines 12 to 138 and 160 to 300.

### S6a-3. Preparation is closed while the run lasts; the work is done once and only once
- From: `FIELD-GENETICS.md` B1 item 1, third bullet, and B6 item 8 (A1-004, A1-059);
  `courtot2018-dormant-origins` lines 95 to 106; `libretexts-dalton-young-8-01-checkpoints` line 211.
- In the field: starts may not be loaded once copying runs: "Repression of new origin licensing during the S
  phase is important to avoid re-replication, which can lead to ... DNA double-strand breaks, gene amplification,
  and general genome instability" (lines 97 to 104). The opposite fault is as harmful: DNA "not replicated due to
  an insufficient number of origins" (lines 100 to 106). "The cell must balance its need for sufficient origins to
  replicate the entire genome against the risk of re-replication" (lines 95 to 99) [opened]. At the end the
  copying machinery "must be deactivated ... This ensures that the entire genome is replicated once, and only
  once"; the switch that starts the phase marks the enzymes, "which will lead to the eventual shutdown" (line 211)
  [opened]. Law: two rules and no formula: (i) no preparation during the run; (ii) the start signal schedules the
  end. Sizes: none.
- In the kit: the set of places and their starts is fixed when a round begins; a place found during the round
  waits for the next; the signal that opens a round also sets its end. The record has (i) as group 2, point 5.
- Law carried [mine]: the fault has two sides. Too few prepared: a stretch for which nobody is armed (S6a-5).
  Preparation during the round: the same text done twice. With a share u of places found during a round, closure
  delays u of the work by one round; without closure every found place needs a guard against a second writer (the
  record's leases and generations).
- Condition carried: (i) and (ii) can be met by choice. The cell knows everything it must copy before it starts;
  code work finds places while working, so the field's condition is broken to the degree u (the problem's).
- Size carried: none in the field. u is counted by the record's test step 3.
- Group: 2 (and the record's section 5, row 3).
- Competes with, depends on: the record's "found work ... is added by the dispatcher"; S6a-10 (the waiting state
  holds what was found).
- Opened: `courtot2018-dormant-origins` lines 12 to 138; checkpoints lines 179 to 237.

### S6a-4. Starts of unequal weight; the order of use fixed before the run
- From: `FIELD-GENETICS.md` B1 items 2, 4 (last bullet) and 5 (A1-006, A1-010, A1-011);
  `courtot2018-dormant-origins` lines 107 to 138, 166 to 171, 185 to 203.
- In the field: three classes of start. "Very few origins are activated almost all the time" (constitutive); "The
  majority of origins do not initiate replication in all cell cycles" (flexible); those "activated only when
  replication from adjacent origins is compromised" (dormant) (lines 185 to 189). How likely a place is to fire
  "depends ... mainly on the amount of loaded MCM complexes" (lines 202 to 203). The order: places "fire at a
  defined time that remains the same among cell generations" (lines 109 to 110), early where the material is open
  and in use, late where it is closed, set at a "timing decision point" before the run (lines 126 to 127). Which
  places fire has two theories: a decision point before the run, or random use with "the efficiency of origin
  firing increas[ing] throughout the S phase as the replicative DNA polymerases recycle to new origins" (lines 197
  to 202). Sizes: more than 100,000 places by one mapping; by another, "between 5000 and 10,000 broad initiation
  zones of up to 150 kb", each holding "a single randomly located initiation event" (lines 166 to 171) [all
  opened]. Law: no formula.
- In the kit: a prepared start carries a weight (how much was loaded for it) that sets its chance of use; the
  order of areas is fixed before the round, the most used first; inside a zone the one start used is drawn at
  random.
- Law carried [mine]: where one start per zone fires, a start of weight w among a zone's total W is used with
  chance w/W. The second theory is a rule without a plan: starts are used at random and the chance per start rises
  as workers come free; in the kit's quantities the rate h of S6a-2 scales with the free slots. No counterpart:
  "open" and "closed" material is the cell's own reading of where work goes on; the nearest in the kit is the map's
  count of use, which belongs to the field on the structure of code.
- Condition carried: the cell's order is inherited; the kit would compute it per job from the map, by a program.
  Which theory holds is open in the field.
- Size carried: one used start per zone of up to 150 kb, against about 100 kb per unit; 10 to 20 candidate places
  per zone if the 100,000 lie in the 5,000 to 10,000 zones [mine; the two counts come from different methods and
  the text does not combine them]. In the kit: about 10 to 20 prepared starts per area of which one is used per
  round, against S6a-1's 3.3 to 5. Which applies is not settled by the text.
- Group: 2 (touches 9 (b): a share by need).
- Competes with, depends on: every place armed alike against a share by need (the record's section 5, row 2);
  S6a-1.
- Opened: `courtot2018-dormant-origins` lines 12 to 138 and 160 to 300.

### S6a-5. The stretch with no start inside it is where the work breaks
- From: `FIELD-GENETICS.md` B1 item 6 (A1-012); `courtot2018-dormant-origins` lines 269 to 293.
- In the field: the regions that break under mild slowing have "a paucity of replication origins within the core"
  and "an incapacity to activate additional origins in response to replicative stress" (lines 280 to 282); "their
  fragility correlates with the absence of additional replication origin firing when replication is slowed down"
  (lines 284 to 286). "Most ... correspond to long genes (>300 kb), which might increase the risk of collision
  between the transcription and replication machineries" (lines 286 to 287). The break follows "entry into mitosis
  before their complete replication" (lines 290 to 291) [opened]. Law: no formula; fragility goes with length
  without a start and with a second kind of worker on the same stretch. Size: over 300 kb, against about 100 kb for
  an ordinary unit.
- In the kit: a chain kept in one hand, or a piece too long to hold a second start; and a stretch on which two
  kinds of worker act at once.
- Law carried [mine]: a unit is fragile when (i) its length is more than about three times the spacing at which
  starts are armed elsewhere (300/100), (ii) no start is armed inside it, and (iii) the gate ahead can be reached
  before it is finished. The failure is specific: the job passes its gate with the stretch unfinished.
- Condition carried: (ii) holds in the kit wherever a chain is true dependence (the problem's) and wherever a piece
  is long by habit (a choice) (the record, group 2, point 6). (iii) depends on S6a-7: where every place holds the
  job's gate until its own check clears, the cell's failure cannot occur in that form and shows as a late job.
- Size carried: three unit-lengths. In the kit: a chain of more than about three places' work with no point where
  its state can be put down. To be measured: the lengths of chains per job (Q12).
- Group: 2 (point 6).
- Competes with, depends on: S6a-7; the record's group 8 (a cut where the state can be put down).
- Opened: `courtot2018-dormant-origins` lines 160 to 300.

### S6a-8. Armed in advance, held by one brake, released at once; the start also sets its own end
- From: `FIELD-GENETICS.md` B6 items 4, 5, 6 and 10 (A1-055, A1-056, A1-057, A1-060);
  `libretexts-dalton-young-8-01-checkpoints` lines 164 to 166, 179, 184 to 200, 216 to 224, 232 to 237.
- In the field: the switch is an engine of constant amount with a partner whose amount rises through the phase
  (lines 164 to 166) [account]; its activity "must hit a certain level before the checkpoint can be passed" (line
  179). The partner is "necessary ... not sufficient" (line 184): an activating mark and an inhibiting mark are
  both put on, and "Once everything else is ready and it's time for the checkpoint to be passed, a third protein
  ... removes the inhibitory phosphate ... and the CDK becomes fully active" (line 185). The text's picture is a car
  running "with the break on" so that it "can leave the starting line as quickly as possible once the signal to
  start is received" (line 187). Brake and remover oppose: more brake, division "later at a larger-than-normal
  size"; more remover, "early at a smaller-than-normal size" (lines 195 to 200). The active engine activates the
  remover of its own brake, "a positive feedback loop ... M-CDK activity rises increasingly rapidly" (line 223),
  and the complex that tags its own partner for destruction, "a negative feedback loop ... which will result in its
  eventual deactivation" (lines 224, 233); with the partner gone "all of the phosphorylation targets ... can then
  be dephosphorylated and returned to their original state" (line 237). One switch marks many targets in one step;
  the change "requires an almost complete rearrangement" (lines 216 to 224) [opened]. Law: no formula. Sizes:
  "potentially hundreds of enzymes" act on the switch (line 182).
- In the kit: all that a phase needs is prepared and one hold remains; a program lifts it when the last condition
  reports; the lift starts every part of the phase at once and schedules the phase's end and its clearing up.
- Law carried [mine]: the delay from the last condition to the start is the time to lift one hold, not the time to
  prepare. The balance of brake and remover is a setting: more hold, a later start with more gathered; less, an
  earlier and smaller one. No counterpart is needed for the positive feedback: it makes many molecules act as one,
  and one program's decision is already all or none.
- Condition carried: what is prepared must stay valid while it is held. In the kit a prefix a model has read
  lapses five minutes after its last hit (Q4): an armed start that waits longer has lost its preparation. The
  platform's.
- Size carried: none in the field. In the kit: a hold on a model-read preparation shorter than the lapse (5
  minutes, read and not exercised); no limit for a program-made one.
- Group: 2.
- Competes with, depends on: the record's group 9 (b) (a prefix held ready is a spending of the store).
- Opened: checkpoints lines 179 to 237.

### S6a-12. Spares cut the long wait for the last few: any k of n are enough
- From: `ACC-P01-genetics.md` P01-6, P01-7, P01-9; X-016 lines 495 to 534, 663 to 718, 881 to 968.
- In the field: n coded strands are written for k of information so that any k of the n are enough; reading stops
  at the k-th distinct strand. Laws [account]: Claim 2, "E[ν1p(n, k)] ≤ E[ν1p(C)], where equality is obtained if and
  only if C is an MDS code" (lines 522 to 523): no code of the same n and k needs fewer reads. Claim 1, "For all
  n ≥ k, E[ν1(n, k)] > E[ν1(n + 1, k)]" (lines 499 to 514): every added spare lowers the count. Theorem 2: at a
  constant rate R = k/n the reads per information strand tend to "(1/R) log(1/(1−R))", and to 1 as R falls to 0
  (lines 676 to 718). Lower tail, Lemma 1: "P[νt(n, k) ≤ n log(n/(n−k)) − nc] ≤ e^(−c)(1 + 1/(n−k))" (lines 888 to
  891): fewer reads than the mean succeed with a chance that falls exponentially. The floor is printed, in the copy
  with symbols, as "bounded from below by k log e if k/n = Θ(1)" (lines 491 to 493; the k stands on the line
  above, and the account printed "n = Θ(1)") [opened]. Condition: uniform draws; no errors; the code is made of
  sums of strands. Sizes: none beyond the constants.
- In the kit: wherever n interchangeable things are prepared and any k finishing is enough: the variants of one
  place (k = 1), the starts armed for one stretch (S6a-1), a set of faults of which a stated number may be left.
- Law carried [mine]: draws per needed item at R = k/n: (1/R) ln(1/(1 − R)): 5.2 with no spare at k = 100 (that is
  H_100), 2.56 at R = 0.9, 1.39 at R = 0.5, 1.15 at R = 0.25, 1.05 at R = 0.1. Exact at k = 100, n = 200:
  200(H_200 − H_100) = 138, or 1.38 per needed item. So doubling what is prepared takes random draws from 5.2 to
  1.4 per needed item, and a list takes them to 1 with no spare. At the cell's own ratio of S6a-1 (R = 0.2 to 0.3)
  the law gives 1.12 to 1.19. What has no counterpart: the code. A coded strand is a sum of others; a piece of
  code text cannot be had as a sum of other pieces. "Any k of n" holds in the kit only where the n are
  interchangeable from the start.
- Condition carried: interchangeable items: met for variants of one place and for starts on one stretch; broken
  for distinct places. Uniform draws: S6a-13.
- Size carried: as above. Where k = 1 this law and the record's group 4, point 2 (the number of variants from the
  pass share) count the same event from two sides.
- Group: 2 (excess; touches 4, point 2).
- Competes with, depends on: a hand-out by list; S6a-1; S6a-14.
- Opened: `X-016-utf8.txt` lines 484 to 495 (the wording of the floor); the rest account only.

### S8a-7. Resistances in a tree: a block starves all below it, a wider path takes from its parallels, a loop is the reserve
- From: `ACC-P35`: P35-1 (lines 213 to 251, 273 to 276). `ACC-P36`: P36-2 (lines 83 to 104), P36-32 (lines 1157 to
  1200), P36-63 (lines 104 to 116).
- In the field: a vessel is a resistance, "R=Δp/Q"; "Rseries=R1+R2 and Rparallel=R1R2/(R1+R2)". Raising one
  segment's resistance lowers flow "in all dependent segments of a tree-like structure"; lowering it on one pathway
  raises flow there and lowers it on the parallel ones: flow is "stolen" (P35-1) [account]. Doubling the pressure
  while the resistance doubles leaves the flow as it was (P36-2). The flows of a whole network come from "solving a
  system of linear equations for the pressures at the junction points", repeated because what flows changes the
  resistance (P36-63). The reserve of a tree is a loop: when a vessel is blocked "vascular loops dilate around the
  blockage within minutes", then "Collateral vessels grow size, forming many small channels rather than one large
  vessel"; "Normal blood flow is restored, though maximal blood flow capability may not be attainable" (P36-32)
  [account]. Conditions: steady flow; resistance set by geometry and viscosity only; the view "is simplistic for
  many reasons" and "an essential basis". No size is given for a network.
- In the kit: the units of the tree of work as resistances between a supply (the plan's meter, the slots) and the
  leaves. As rules: a unit that stalls stops every leaf below it; under a fixed total, what one branch gains the
  others lose; a second feeder to the same leaves is what a tree lacks.
- Law carried: under a fixed total F, f_i = F g_i / sum of g, g a branch's readiness to draw (1/R); under a fixed
  head, f_i = P g_i whatever the other branches do [mine: the field's two formulas with the source read both ways].
  Which holds in the kit is R3: where the meter's rate binds the total is fixed and the first form holds. What a
  branch's g is in the kit: its tokens a minute when nothing holds it back; the record gives about 1.1 M a minute
  for a reading session and about 45 K for a one-request worker as it describes one (lines 232 to 235, 316 to 318).
- Condition carried: "dependent segments of a tree": met by any unit through which its crown's work must pass. The
  loop needs a second path that can widen within the time the field names, minutes; in the kit a second path to a
  place is a second prefix or a second parent, whose cost is Q3 and Q4. Not known.
- Size carried: for illustration, two equal branches under a fixed total, one made four times readier: shares 80 %
  and 20 %, the other falling from 50 % [mine]. The field's minutes and "may not be attainable" are its own.
- Group: 2 (touches 5).
- Competes with, depends on: the record's group 2, points 4 and 6 (a second start armed; no stretch without a
  reserve): that reserve is a second start in time, this one a second path in structure; S8a-9; S8a-15 (which of
  two parallel paths is removed).
- Opened: account only.

### S8a-14. Paths are made in excess where need passes a threshold, then each is put to a test of redundancy
- From: `ACC-P35`: P35-31 (lines 141 to 162), P35-37 (lines 154 to 158, 231 to 239, 263 to 264), P35-38 (lines 241
  to 259), P35-39 (lines 191 to 192, 266 to 271), P35-40 (lines 273 to 289), P35-42 (lines 295 to 308). `ACC-P36`:
  P36-11 (lines 77 to 81), P36-40 (lines 79 to 105, 143 to 145).
- In the field: an undersupplied region makes a growth factor; where it "exceeds a threshold" existing vessels put
  out sprouts "at randomly chosen locations, which elongate with randomized directions"; a sprout carries no flow
  and lives on the factor until it meets another vessel (P35-37). The result is a disordered mesh; then "an orderly
  progression of segment diameters along flow pathways" while "redundant segments shrink" and are removed (P35-31).
  "Stochastic angiogenesis inevitably gives rise to some vessels that are redundant", so "overabundant generation
  of new vessels is necessary so that the eventual network has adequate density"; the three processes "occur in
  parallel and not as separate processes" and "cannot be adequately understood if they are considered separately"
  (P35-40). **The test for removal:** "If the shrinking of a given vessel leads neither to local hypoxia nor to
  increased wall shear stress, then it receives no increasing growth stimulus and continues to shrink, eventually
  being pruned. This happens if the local oxygen needs in the vicinity of a given vessel can be met by other nearby
  vessels and if the vessel in question is not the unique flow source to other necessary segments"; for such a
  vessel "a positive feedback loop is set up"; for a needed one either signal gives "the resulting negative
  feedback loop" (`pries-secomb-physiology` lines 266 to 271) [opened]. Sizes, from a simulation in two dimensions:
  at 15 days sprouts, at 25 days most tissue supplied, at 75 days a settled network with the redundant vessels gone,
  its distributions "almost identical" to the observed one (P35-38). After a rise in demand there is "an overshoot
  in vascular density followed by a phase of pruning", and "hysteresis: the increase in vascular density generated
  during a period of higher demand is only partially reversed"; small fluctuations at steady demand "may be
  significant in allowing the network to adjust"; cells turn over in 30 to 300 days (P35-42). Growth is held between
  promoting and opposing factors (P36-11). The first network "contains a large number of redundant and
  nonfunctional vessels"; it is thinned in three ways: segment by segment with the cells kept, a whole bed by
  programmed death, and two vessels fused into one (P36-40) [account]. Conditions: a model's predictions, which
  "merit further experimental investigation"; flow is needed for the removal to run (S8a-15).
- In the kit: paths of work (a unit with its leaves, a prepared start, a second attempt) made in more number than
  will stay. As rules: a path is started where a signal of need passes a threshold; it is removed when the places
  it serves are served by a neighbour and nothing needed is fed through it alone.
- Law carried: the test carries as two conditions a program can decide for a unit u: (i) every place under u has
  another unit that serves it; (ii) no needed unit is fed only through u. Removal is by the standing shrink of
  S8a-12; protection is by the two signals, unmet need and rising use. The field's reason for the excess is that
  placement is random. Where a program names the places from the map (the record's group 2, point 2) that reason
  is absent; where places are found during the work (the record's section 5, row 3) it is present [mine].
- Condition carried: growth, sizing and removal running together: the field says excess with weak removal gives a
  dense, disordered and badly supplied network (S8a-13, P35-43). A signal of need with a threshold: an area's
  waiting places. Flow during removal: a test of this kind cannot run on an idle tree.
- Size carried: settling took three times as long as first cover (75 days against 25) [mine, from the simulation's
  three dates]. The hysteresis has a counterpart with a price: a prefix kept loaded after a burst costs its keeping
  (Q4: it lapses five minutes after its last hit), so in the kit the added capacity reverses by itself unless paid
  for [mine].
- Group: 2.
- Competes with, depends on: the record's group 2 (every place prepared three to five times over; the unused one
  dropped at no cost) and group 4, point 6 (losers kept): list d, 4; S8a-12; S8a-15.
- Opened: `tree\vessels\pries-secomb-physiology\text.txt` lines 262 to 273.

