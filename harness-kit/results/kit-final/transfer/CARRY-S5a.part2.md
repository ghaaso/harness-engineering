
---

## Part 2. Workflow engines, volunteer computing and short runs

### S5a-16. One store, workers that pull, an atomic take; the store's ceiling in decisions a second
- From: C12: A6-050, A6-051, A6-052, A6-056, A6-058, A6-059, A6-060, A6-062; C12 added (code): A6-063, A6-064,
  A6-065, A6-069, A6-071, A6-072 (fireworks-2015 lines 50 to 77, 106 to 240, 390 to 442, 603 to 715, 1028 to 1056;
  archive `fireworks`: `rocket_launcher.py`, `launchpad.py`, `firework.py`, `multi_launcher.py`, `fw_config.py`).
- In the field: very many medium jobs added over years; one database holds every workflow as a document, and
  workers ask it for jobs: pull, make a folder, run, write back the state of the job and its dependants; the graph
  document "contains no control logic" (A6-050 to A6-052) [account]. In the code [account]: a worker holds no state
  between jobs; the take is one find-and-update that sets a READY job to RESERVED, so two workers cannot take one
  job; a job that cannot be decoded is marked failed and the search goes on, so one bad job does not stop the
  queue; a job's state is the rank of its best attempt; every refresh of a workflow takes one lock on its document,
  waited for with pauses of ctr/10 s (A6-063 to A6-065, A6-069). Defaults, opened by search in `fw_config.py`:
  `RAPIDFIRE_SLEEP_SECS = 60` (line 63), `WFLOCK_EXPIRATION_SECS = 60 * 5` (line 60), `WFLOCK_EXPIRATION_KILL =
  False` (line 61). **The ceiling, measured with empty jobs:** "the throughput saturates between 5-6.5 workflows per
  second (300-400 per minute), with job packing improving performance by roughly 20%" (lines 685 to 687) [opened].
  **The rule of thumb:** "utilization will be high when the level of concurrency is kept at or below the number of
  seconds per task. For example, for 100-second tasks, utilization should be high for 100 or fewer concurrent
  tasks"; "over 99% for a 100 second task if the number of tasks per workflow is less than 1000 and the concurrency
  is kept low"; "likely not appropriate for ... small tasks (e.g. 1-second tasks)" (lines 692 to 712) [opened].
  Overhead per job under a second; with a single workflow it grows about linearly with the workflow's size, because
  the workflow's one lock makes workers wait; more workers help one workflow "only when the workflow itself
  contains inherent parallelism" (A6-058) [account]. Many workers in one allocation reach the store through one
  process, about 100 supported (A6-056, A6-071) [account]. Cannot: every worker needs a path to the one database;
  matching of jobs to resources is explicit (A6-062). Depends on: one-document updates being atomic; a clock the
  workers and the checker agree on; the checker being run by someone (A6-072) [account].
- In the kit: the ledger and the hand-out: one program, places pulled by free workers, a claim made by one write
  (the record's group 5, point 1, and group 10).
- Law carried: the rule of thumb puts the centre's load, (workers at once)/(seconds per task), at or below one
  decision a second against a ceiling near six: a sixth of the ceiling [mine]. In the kit: p/(seconds per place)
  decisions a second against the dispatcher's ceiling. A second serial step is in the field's own figures: every
  state change of one job passes that job's one lock.
- Condition carried: met: the dispatcher is a program (thousands of decisions a second, by the record). Broken
  wherever a model turn sits in the hand-out: a centre that takes a minute a decision has a ceiling near 0.02 a
  second, and by the same rule keeps utilisation only below about one start in five minutes [mine].
- Size carried: places of 30 s at p = 4 are 0.13 decisions a second, at p = 100 about 3 [mine, for illustration]:
  below this store's ceiling even at a burst, and far below a program's. The field's figures agree with the record
  that nothing is lost by one dispatcher.
- Group: 5; also 10.
- Competes with, depends on: S5a-7 (work handed out in collections, the list read once a job); the record's row 7.
- Opened: fireworks-2015 `text.txt` lines 661 to 715; `fw_config.py` lines 52 to 63 by search. The rest of the code
  entries and A6-050 to A6-058 rest on the account.

### S5a-17. A job changes the graph while it runs: a closed list of actions, the detour, the continuation
- From: C5: A5-026; C12: A6-053, A6-061; C12 added (code): A6-066 (toil-2017 lines 247 to 249; fireworks-2015
  lines 326 to 390, 726 to 937; `firework.py` `FWAction`, `apply_action`, `append_wf`).
- In the field: workflows may be "declared statically, or generated dynamically, so that jobs can define further
  jobs during execution and therefore as needed" (toil-2017 lines 247 to 249) [opened]. In the other system a task
  returns an action from a closed list: pass data to the children; change their inputs; cancel them; skip the rest
  of this job; store data; add workflows; or a detour, which inserts workflows before the original children "to
  handle an exception and implement a 'self-healing' workflow"; the authors' reason against fixed graphs: they
  "constrain the user to workflows that can be fully defined at the time of creation" (A6-053) [account].
  **Condition, in the code:** a detour may be added only while every child of the job is still waiting ("else the
  DETOUR is not well defined"); the inserted jobs inherit the job's children at their leaves (A6-066) [account].
  In production: one step adds 24 runs by its action; a fit waits for all 24; those that fail a check are submitted
  again with other parameters by rule; a known fault is repaired by a detour where by hand it was impossible "with
  tens or hundreds of thousands of molecules that involve thousands of such failures"; the store's error statistics
  "prioritize the most egregious failures"; a run longer than the wall time checkpoints and adds its own
  continuation, in place of 7 hours of a person per system (A6-061) [account]. The codes run fail about 10 % of the
  time (A6-054) [account].
- In the kit: work found while working (the record's row 3). As a rule the kit could follow: a worker returns, with
  its result, one action of a fixed list (pass a fact on, add places, insert a repair before its dependents, cancel
  them, continue itself); a program applies it, and refuses an insert once a dependent has started.
- Law carried: none in numbers. The field's condition is the law: a change to the plan is well defined only before
  anything that depends on the changed point has started.
- Condition carried: this is the side of the record's row 3 that adds at once; it gives up the cell's closure
  during a round and guards "once and only once" by states and one lock (S5a-16). Whether inserts arrive before
  dependents start depends on how early a worker knows: not known.
- Size carried: the field's failure share of about 10 % is what made repair by rule worth building there. In the
  kit the counterpart is the share of places that fail their check (the record's f).
- Group: new: when the plan is made; also 2 and 7.
- Competes with, depends on: the record's row 3; S5a-29 (a system of agents that plans only between cycles).
- Opened: toil-2017 `squeezed.txt` lines 241 to 249. The other entries rest on the account.

### S5a-18. Failure is found by kind, each kind with its own clock
- From: C3: A4-060; C6: A5-055; C12: A6-054; C12 added (code): A6-067; C5 added (code): A6-079, A6-080, A6-081,
  A6-084; C3 added (code): A6-089, A6-090, A6-091; C6 added (code): A6-095, A6-098, A6-100 (fireworks-2015 lines
  286 to 326; `fw_config.py` lines 52 to 61; toil `leader.py`; VFVS `all.ctrl`, `one-queue.sh`,
  `template1.slurm.sh`; fah `Unit.cpp`; virtualflow-2020 line 23).
- In the field: the system "is built on the premise that jobs will fail for myriad reasons" (lines 293 to 294).
  Three kinds, three detectors: an error the task raises (the job is marked failed with its trace stored, to be
  searched, fixed and rerun with what depends on it); a death without warning, found by "a separate thread to send
  a heartbeat", a job whose heartbeat stops being a "lost run"; and a job lost in a queue, resubmitted when "stuck
  in a queue for longer than a set period (e.g., several weeks)" (lines 299 to 324) [opened]. The clocks, opened by
  search: `PING_TIME_SECS = 3600`, `RUN_EXPIRATION_SECS = PING_TIME_SECS * 4`, `RESERVATION_EXPIRATION_SECS = 60 *
  60 * 24 * 14` (`fw_config.py` lines 52, 53, 57). The same pass finds a result written but the graph not advanced;
  nothing runs the checker by itself (A6-067) [account]. In the engine's code [account; its defaults not opened]:
  the leader waits up to 30 s to see the worker's result in the store, else the job is failed; a job the batch
  system no longer lists is counted once a check and killed and reissued at the third; the check runs only in a
  pass in which nothing else happened; services that alone remain running are a deadlock, raised after 60 s (A6-079
  to A6-081); a loss is found late and a stale read reports a finished job as unfinished (A6-084). In the screening
  platform: no new collection is started with less than `minimum_time_remaining=10` minutes left (`all.ctrl` line
  127); the default `error_response=fail` (line 181) [opened by search]; each item is marked in work, succeeded or
  failed with its reason and its time, and one item's failure does not stop the collection; a job submits its own
  successor while work remains (A6-089 to A6-091) [account]; the stated requirement: "run robustly (e.g., skip
  incorrectly encoded ligands, resist temporary I/O problems, and resume following unexpected termination)"
  (virtualflow-2020 line 23) [opened]. In the volunteer client [account; `isStalled` is at `Unit.cpp` line 561, its
  body not opened]: a unit is stalled when no progress came for ten times its reporting interval, bounded below by
  10 minutes and above by 1 hour, with the machine's sleep taken out; a unit past its deadline is deleted whatever
  its progress, the deadline counted from the time of the request (A6-095, A6-098, A6-100). Machines are "somewhat
  unreliable even when running at factory specifications", and some errors go unnoticed (A5-055) [account].
- In the kit: how a lost, stuck or silent worker is told from a slow one, and when the dispatcher acts (the
  record's groups 8 and 2). As a rule: each kind of failure has its own detector and clock: a returned error (at
  once, the trace kept); silence (a multiple of the expected time); waiting to start (its own long clock); a result
  written without the ledger advanced (a pass that looks for exactly that).
- Law carried: time to detect a silent loss = k times the reporting interval; k is 4 in one system and 10 in the
  other, with a floor and a ceiling. A larger k gives fewer false alarms and more time lost. In the kit a worker of
  one request reports once, at its end: the interval is the request, and the clock is the record's lap, a multiple
  of the measured time of that kind of place (Q13).
- Condition carried: telling stalled from slow needs progress reported during the work. Whether a program can see a
  request's progress before it ends is a fact of the platform not read here.
- Size carried: k = 4 and k = 10 are the field's two sizes for the multiple. For a place of 30 s they would give
  laps of 2 and 5 minutes [mine, for illustration]; the record's group 2 wants the measured spread of times first
  (measurement 12).
- Group: 8; also 2.
- Competes with, depends on: the record's group 2, point 4 (the lap rule); S5a-19.
- Opened: fireworks-2015 lines 286 to 326; `fw_config.py` lines 52 to 61, `all.ctrl` lines 127, 181 by search;
  virtualflow-2020 line 23. The engine's and the client's code entries rest on the account.

### S5a-19. Tries, waits that grow, a request that grows, and giving up that is reported
- From: C5 added (code): A6-075, A6-077, A6-078; C6 added (code): A6-096, A6-097 (toil `job.py`
  `setupJobAfterFailure`, `leader.py`; fah `Unit.cpp` `retry`, `dumpWU`).
- In the field: the engine: by default one retry, so two tries; a try is charged for a failure, except the loss of
  the machine when retries for machines that can be taken away are switched on; the request grows with the kind of
  failure (memory doubled if the memory limit was hit, wall time likewise); a failed job waits a back-off, first 2
  s, times 3 per retry (A6-077) [account; opened by search: `self._retry_backoff_seconds *=
  self._config.retry_backoff_factor`, `job.py` line 1439, and "We have doubled the memory of the failed job ... due
  to doubleMem flag", line 1495; the default values not opened]. A parent whose subtree failed is run again whole
  if it is a checkpoint job with tries left, else it fails what depends on it (A6-078); what a ready job becomes is
  decided in a fixed order (A6-075) [account]. The volunteer client, opened by search in `Unit.cpp`: other
  receivers are tried `csRetryDelay = 5` seconds apart before a retry is counted (line 78); then "if (++retries <
  10 || getState() == UNIT_ASSIGN || (retries <= 50 && UNIT_UPLOAD <= getState()))" the wait is "std::pow(2,
  std::min(9U, retries))" seconds (lines 1036 to 1038); beyond that "Too many retries ..., failing WU" (line 1043);
  the count is cleared once the unit has run two minutes (line 969; not in the account). A unit given up after its
  work began is reported to the server before it is removed (A6-097) [account].
- In the kit: the record's group 3, point 4 (few tries, then discard) and its row 4. The field adds four things to
  "few tries". (i) What is charged: a loss that is not the work's fault is not a try. (ii) The second try differs
  from the first in the means the failure names. (iii) The limit differs by phase: none for getting work, the
  largest for handing in finished work. (iv) Giving up is told to the centre at once.
- Law carried: wait after the i-th failure = base times factor to the power i, capped (2 s times 3^i; 2^i s up to
  512 s). In the kit: a refusal by the platform (a rate limit, an overload) is the loss of the machine and is not
  charged to the place; a failed check is charged. The doubled request has a counterpart in what the second attempt
  is given: a wider margin or a stronger model, by what the failure names.
- Condition carried: the engine can tell the kinds of failure apart because the batch system reports a reason. In
  the kit a check's output names the failure only as far as the check is written to.
- Size carried: two tries by default in the engine, which agrees with the record's "one or two tries" from another
  field. No size for the kit before Q8 is counted by tries.
- Group: 7; also 3 and 5.
- Competes with, depends on: the record's row 4; S5a-42 (repair from the error message inside one agent system).
- Opened: `job.py` lines 1426 to 1439, 1492 to 1495 and `Unit.cpp` lines 78, 969, 1029 to 1046, by search. The
  engine's default values rest on the account.

### S5a-20. A leader, a job store that outlives every machine, and capacity that can be taken away
- From: C5: A5-028, A5-030, A5-031, A5-032, A5-033, A5-034, A5-035, A5-036, A5-037; C5 added (code): A6-074,
  A6-076, A6-083 (toil-2017 lines 265 to 287, 297 to 302, 323 to 352; toil `leader.py`, `fileJobStore.py`).
- In the field: intermediate files and checkpoints live in a "job store" outside the workers; "the leader delegates
  jobs to workers" (lines 265 to 273). **Law:** "Toil is robust to job failure because workflows can be resumed
  after any combination of leader and worker failures. This robustness enables workflows to use low-cost machines
  that can be terminated by the provider at short notice"; these "lowered the cost of our RNA-seq compute job
  2.5-fold, despite encountering over 2,000 premature terminations" (lines 280 to 285) [opened]. Each job states
  its cores, memory and storage "for scheduling efficiency" (lines 285 to 287) [opened]. Sizes: about 32,000
  cores, 90 hours, 368,000 jobs, 1,325,936 core hours, $1.30 a sample, "an estimated 30-fold reduction in cost"
  against the earlier workflow, 98 % agreement with it (lines 323 to 327) [opened]; twice "all worker nodes were
  terminated and subsequently restarted"; the cost per sample rose at 32,000 cores because "aggressive instance
  provisioning directly affected the spot price" (lines 297 to 302) [opened]. The 30-fold has two causes that the
  letter does not separate, the algorithms and the engine (A5-036); the data were placed in the machines' region
  (A5-035) [account]. In the code [account]: the leader alone decides, learns of an end from the batch system and
  then reads the job again from the store; a job with several predecessors runs when all have finished; the job's
  record is written beside the old one and renamed over it (A6-074, A6-076, A6-083). Cannot: the letter gives no
  account of the leader's own limit; workflows of this kind "are I/O bound" (line 276) [opened].
- In the kit: the record's group 8, point 5: since no worker holds state, capacity that may be withdrawn or delayed
  can be used. Whether the plan has such a class is Q14.
- Law carried: saving = the price ratio of the capacity that can be taken away, less the work lost at each taking.
  There: 2.5, with terminations on about 0.5 % of the jobs (2,000 over 368,000) [mine]. In the kit the work lost at
  a taking is one request when the state is on the work.
- Condition carried: met by the record's D92 (the worker holds nothing). Not known: Q14. A second condition is in
  the field's own figures: its demand moved the price; the kit's own burst moves the meter (R3).
- Size carried: none for the kit before Q14 is read.
- Group: 8; also 5.
- Competes with, depends on: S5a-22 (a checkpoint inside the unit); the cost pages carried by session S4b.
- Opened: toil-2017 `squeezed.txt` lines 241 to 287, 297 to 302, 323 to 327. The code entries rest on the account.

### S5a-21. A worker carries on with the next step itself when that step is the only one and needs no more
- From: C5: A5-027, A5-029; C5 added (code): A6-082 (toil-2017 lines 273 to 280; toil `worker.py` `nextChainable`).
- In the field: "To reduce pressure on the leader, workers can decide whether they are capable of running jobs
  immediately downstream to their assigned task (in terms of resource requirements and workflow dependencies)";
  "Where possible, successive jobs that share files are scheduled on a single node, and caching prevents the need
  for repeated transfers from the job store" (lines 273 to 280) [opened]. The condition in the code: exactly one
  successor; the job has no services and is not a checkpoint; the successor needs no more memory, cores or disk,
  can be taken away alike, and has one predecessor; otherwise the worker returns to the leader (A6-082) [account].
- In the kit: when a worker goes on to the next request on the same place or chain without a new hand-out (the
  record's group 7, point 3, and its reading of the clamp as the cached prefix).
- Law carried: go on if and only if there is exactly one next step, it depends on this one alone, and it needs no
  more than the worker already holds. In the kit: the same prefix, the same strength of model, and a window still in
  its good range after the step (the record's group 9 (b), admission). What is saved per step carried on: one
  hand-out and one transfer from the store; in tokens, a fresh start against a cached read [mine].
- Condition carried: "needs no more" can be tested by a program from the place's declared needs. Co-location needs
  the next request to hit the cache entry within its lapse (Q4).
- Size carried: none; the letter gives none for this device.
- Group: 7; also 2 and 5.
- Competes with, depends on: S5a-6 (many small instances): the two meet at the law for the end of a pass.
- Opened: toil-2017 lines 270 to 287. A6-082 rests on the account.

### S5a-22. A checkpoint inside the unit
- From: C6: A5-047; C12 added (code): A6-068 (foldingathome-beberg-2009 lines 128 to 139; fireworks `rocket.py`).
- In the field: "a volunteer's PC may crash or be turned off at any time. Since work units can run for days,
  checkpointing reduces the amount of work that is lost to several minutes"; adding it "is the most significant
  part of making code that is designed to run on a single system run in a distributed system" (lines 129 to 139)
  [opened]. In the workflow system the number of the task in hand and the data gathered so far are written with the
  heartbeat before each task, and a rerun starts from that task (A6-068) [account].
- In the kit: what is lost when a worker is lost. For a worker of one request the unit is the request and nothing
  lies inside it to save; for a chain kept in one hand the record written after each request is the checkpoint
  (S5a-8's trade).
- Law carried: the loss per failure is bounded by the stretch between two checkpoints; the field took it from days
  to minutes. A checkpoint is worth its cost where (length of the unit) times (chance of loss) times (cost of the
  unit) exceeds the cost of writing it [mine].
- Condition carried: the saved state has to be complete ("the exact state"); the field notes that most programs
  save "without the complete state needed". In the kit that is the record's sufficiency (group 8, point 1).
- Size carried: for a place of tens of seconds the bound is already the request; the device sizes only chains.
- Group: 8.
- Competes with, depends on: S5a-8; S5a-26.
- Opened: foldingathome-beberg-2009 `squeezed.txt` lines 128 to 139.

### S5a-23. A finished job is not run twice: equality of the job's document
- From: C12: A6-055, A6-057; C12 added (code): A6-070 (fireworks-2015 lines 448 to 521; `dupefinder.py`,
  `launchpad.py`).
- In the field: "Two Workflows mapping to the same JSON document will produce the same result, provided that the
  jobs are themselves deterministic (the same input reliably produces the same output)"; the same holds for one
  job, and with the full output stored this gives "duplicate checking at the sub-workflow level"; where several
  users submit, "redundancies are automatically eliminated" (lines 457 to 468) [opened]. A job with a duplicate
  that has run or is running is not run; its launch data and output are copied and its actions applied (A6-055)
  [account]. In the code only a job that carries a finder is checked, at check-out, by a query and optionally a
  pairwise test that "might slow FireWorks performance somewhat" (A6-070) [account]. Kept by default: the tasks,
  parameters, input, machine, times and error traces; not kept: the versions of the code (A6-057) [account].
- In the kit: the record's group 6, point 6: a place whose prefix, text and joins equal those of a place already
  done is not run.
- Law carried: equal document, equal result, under the field's condition.
- Condition carried: "provided that the jobs are themselves deterministic" is broken: a model's output is not. What
  equality gives in the kit is weaker: a result that passed its checks exists for this exact input. What is not in
  the key (there the code's versions; here the rest of the code the checks ran against) can make the copy stale.
- Size carried: none. The share of a job's places that repeat an earlier place is not known.
- Group: `new: invalidation and reuse`; also 6.
- Competes with, depends on: S5a-34 (an update that stops where the change dies).
- Opened: fireworks-2015 lines 448 to 470. The code entry rests on the account.

### S5a-24. The law of waiting: M independent runs see the first event M times sooner, up to the time the event itself takes
- From: C6: A5-038, A5-039, A5-040, A5-041, A5-042, A5-043, A5-044, A5-045, A5-051, A5-052, A5-054
  (foldingathome-genomeathome lines 45 to 60, 150 to 157, 199 to 343; foldingathome-beberg-2009 lines 64 to 84).
- In the field: the usual parallel form does "not scale to more than tens to hundreds of processors with high speed
  networking", and between volunteers communication "is easily thousands of times slower"; "the great challenge ...
  lies in the development of novel algorithms, often requiring new ways to look at old problems" (lines 46 to 60)
  [opened]. **Law:** for one barrier "P1(t) = k exp(-k t)"; for the first of M copies "PM(t) = M k exp(-M k t)":
  "the folding rate for one of the M simulations ... is M times faster ... What would normally take 30 years on a
  single CPU could be simulated in 10 days using 1000 CPUs" (lines 230 to 245) [opened]. **Coupled form:** "When
  the first simulation undergoes a transition ..., we restart all of the simulations from that intermediate state.
  This essentially reduces the problem to a chain of single barrier crossing problems, each characterized by a
  linear speed-up"; the transition is declared when a variance passes a threshold "chosen empirically" (lines 250
  to 260) [opened]. **Uncoupled form:** the share crossed is "F(t) = 1 - exp(-kt)", about k t for short t: "If we
  simulate 10,000 such trajectories, we should observe 10 folding events"; the rate is read from the slope, and "a
  few folding events in thousands of short trajectories are sufficient" (lines 264 to 267; beberg lines 72 to 84)
  [opened]. **Where it stops:** "There is an upper limit on the number of processors M ... no single MD simulation
  can fold a protein faster than the time it takes to transit the folding barrier"; the limit is measured from the
  scaling itself: "if our simulations of a protein which folds in 10 [microseconds] scale up to 10,000 processors,
  then the fastest time is ~ 1 ns" (lines 307 to 318); the uncoupled form "can get stuck in steps that are not
  rate-limiting experimentally, but are too slow computationally", with "a minimum time that each simulation must
  complete" (lines 268 to 272); for the coupled form "the identification of transitions is the most difficult
  scientific issue", while for independent runs "the meaning of the data is absolutely clear" (lines 319 to 327)
  [opened]. The unit of work: "very little memory ... little data transfer (~100K), but a large number of computer
  cycles (e.g. several hours to a few CPU-days per work unit)" (lines 151 to 153) [opened]. Checks against
  measurement, the project's scale in 2009 and the mixed form for a million processors (1,000 per run times 1,000
  runs): A5-051, A5-052, A5-054 [account].
- In the kit: racing attempts at a place (the record's group 4, point 8). The waiting of the field is, in the kit,
  the number of attempts until one passes.
- Law carried: [mine] with pass share q a try, one line needs 1/q tries on average; M at once need 1/(1 - (1 -
  q)^M) rounds. The gain in rounds is (1 - (1 - q)^M)/q: close to M while M q is small, and never above 1/q. The
  field's limit (no run is faster than the transit) is the time to write one place (Q13). The uncoupled form gives
  a way of measuring: the share of M attempts that have passed by time t, read as a slope, gives the pass rate of
  a kind of place. The coupled form reads: when the first attempt passes a stage's check, every attempt of the next
  stage starts from that state; it rests, as in the field, on there being a check per stage.
- Condition carried: the M runs must be independent; the field has that from thermal noise, the kit has to make it
  (Q9). A check that marks a stage as crossed must exist.
- Size carried: [mine, for illustration] q = 0.05 and M = 10 give 8.0 of a possible 20; q = 0.6 and M = 3 give
  1.56 of a possible 1.67. So the M-fold law is a law for places with a small pass share, which is the record's
  statement with its numbers.
- Group: 4.
- Competes with, depends on: the record's row 1; S5a-36 (how independent ten candidates of one proposer were).
- Opened: foldingathome-genomeathome `squeezed.txt` lines 45 to 60, 150 to 157, 224 to 272, 304 to 327;
  foldingathome-beberg-2009 lines 64 to 90. A5-051, A5-052 and A5-054 not opened.

### S5a-25. The servers round unreliable workers; results steer the next work; the back end becomes the limit
- From: C6: A5-046, A5-048, A5-049, A5-050, A5-053; C6 added (code): A6-099 (foldingathome-beberg-2009 lines 64 to
  90, 104 to 221, 371 to 378; fah `Unit.cpp` lines 275 to 330).
- In the field: a client asks one assignment server for a work server, takes a unit there and returns the result
  there; the assignment weighs which results are most pressing and the client's reliability and means (A5-046)
  [account]. The work server's part is "to generate work units ... and to accept, store, log, and analyze completed
  work"; where earlier results decide later work, "This planning represents a majority of the computation done by a
  server" (lines 202 to 212) [opened]. "When a client cannot upload the results of a work unit to the originating
  work server, it instead returns the work to the collection server ... This allows the client to continue to make
  progress even when the servers are down ... When the server returns, it is not flooded with requests from waiting
  clients" (lines 206 to 220) [opened]. **Results steer the next work:** "Each element of the rate matrix can be
  efficiently tested for its impact on the uncertainty of an eigenvalue of interest ... This calculation therefore
  predicts what additional simulations would be required"; run, test, propose, rebuild "until the uncertainty is
  reduced to acceptable levels"; the costly regrouping "must be done more sparingly" (lines 64 to 89) [opened].
  **The limit:** "scaling to more clients is now limited by the backend rather than the algorithms employed" (lines
  375 to 378) [opened]. The client and the computing core are separate programs and results are signed (A5-049)
  [account]. The client keeps its own estimate of the run time, and credit for early return is multiplied by
  "sqrt(0.75 * (double)deadline / delta)" (`Unit.cpp` line 319, by search), nothing after the timeout (A6-099).
- In the kit: the back end is the check and the landing, as the record says. Three further parts have counterparts:
  a second receiver for finished proposals when the check is busy, so that workers neither wait nor all return at
  once; the next attempt chosen by where one more result most reduces what the job waits on (the record's group 4,
  point 7); and the share of the centre's own work that is planning.
- Law carried: throughput is the smaller of the workers' rate and the back end's. For the steering: the next work
  goes where the tested gain in certainty per run is largest; the cheap test is run every round, the costly
  regrouping rarely.
- Condition carried: the steering needs a quantity whose uncertainty a program can compute from results so far. In
  the kit: the weighted chance that a place still fails (needs q per kind of place, Q8). The credit rule has no
  counterpart: the kit's workers are not volunteers.
- Size carried: none.
- Group: 5; also 4.
- Competes with, depends on: the record's group 5, point 3 (the rate set at the bottleneck); S5a-26 (waves).
- Opened: foldingathome-beberg-2009 lines 64 to 90, 198 to 221, 371 to 378; `Unit.cpp` line 319 by search. A5-046,
  A5-049 and the rest of A6-099 rest on the account.

### S5a-26. Many short runs joined through a table of step probabilities
- From: C7: A5-056, A5-057, A5-058, A5-059, A5-060, A5-061, A5-062, A5-063, A5-064, A5-065, A5-066, A5-067, A5-068
  (msm-chodera-noe-2014 lines 76 to 121, 150 to 151; msm-schwantes-2014 lines 44 to 49, 88 to 184, 208 to 243, 294
  to 303).
- In the field: **Law:** the matrix "only contains conditional transition probabilities (which can be computed from
  short trajectories of length ~ τ, usually orders of magnitude shorter than the longest relaxation timescales)",
  yet "the global stationary distribution π can still be computed from P. The MSM correctly recovers the
  equilibrium thermodynamic and kinetic properties of the system, even if the short trajectories used to construct
  it were not initiated from equilibrium"; the slow times are "t_i = − τ /ln| λ_i(τ)|"; the step matters: "larger
  τ providing models of higher fidelity but coarser temporal resolution" (chodera lines 80, 84, 88) [opened].
  **Two errors, pulling opposite ways:** the estimated slow times "are always underestimated except when linear
  combinations of the true eigenfunctions ... are used" (line 104); "while a fine partitioning will minimize
  approximation error, the limited quantity of trajectory data means that fine partitionings will increase
  statistical error" (line 107) [opened]; the first error falls as one over the step (A5-058) [account]. **Where
  fineness is needed:** "particularly in the regions where the dominant eigenfunctions ... change rapidly, such as
  transition regions or energy barriers. Unfortunately, these barrier regions are precisely the areas that are most
  poorly sampled" (schwantes lines 122 to 127) [opened]. **The aim changed** "from maximizing lifetimes to
  minimizing approximation error": partitions added near the transition state "will reduce the discrete state
  lifetimes but actually increase the approximation accuracy" (chodera lines 97 to 98) [opened]. **Merging
  afterwards:** "lumping of states will degrade the approximation quality ..., and potentially lead to vastly
  underestimated timescales" (line 117); it "can be dangerous, and we discourage its use", since the fine model
  "is purposely estimated subject to large statistical errors"; "a more direct solution is to construct accurate
  and interpretable models from the start", by reducing first to the slowest-changing coordinates (schwantes lines
  128 to 139, 172 to 184) [opened]. **Waves:** "The starting conformations for the second and third wave were
  selected by uniformly sampling states from an MSM built on the previous waves", a way of "efficiently covering
  all of phase space with many, relatively short simulations" (lines 236 to 243) [opened]. Sizes: "over 2 ms" from
  "tens of thousands of individual MD trajectories, each with a mean length of 10 ns", where "no individual MD
  trajectory traversed the full activation pathway", and "collecting many short trajectories is substantially
  easier than generating a few long trajectories" (lines 224 to 234); 100 processors give 10 microseconds a day and
  "a millisecond ... in three months" (lines 297 to 303) [opened]. Counts are pooled over all runs and the model is
  made only over the largest connected set of states (A5-063) [account]. Depends on: dynamics that forget their past
  within the step once the state is known; runs that between them connect the states (A5-066). Cannot: "the
  definition of the state space remains a substantial hurdle" (lines 226 to 228) [opened]; steering the sampling
  without supervision "remains elusive" (A5-068) [account].
- In the kit: the record's group 8 whole: short workers composed through a record that has to be sufficient. The
  opening adds three things to what the record carries. (i) The second error: a record cut too fine for the amount
  of work behind it is noisy, so the record's fineness has an optimum and not only a floor. (ii) Not merging
  afterwards: a coarse view made by summarising many fine records is worse than one made from the start in the
  right terms; the slow things (what holds across many places) are named first and recorded as such. (iii) Waves:
  the next round's starts are spread evenly over the states the record holds, the rarely visited ones included, and
  not put where most workers already are.
- Law carried: the record's prediction (faults per place fall as about one over the length of the worker when the
  record is too coarse) is the first error. The second gives a further one [mine]: with the work fixed, a field of
  the record that has been filled only a handful of times carries no information, and the count of fillings per
  field is its measure.
- Condition carried: "forgets its past within the step once the state is known" is the record's sufficiency: not
  known for any job; tested by the record's measurement 13.
- Size carried: none carries; the field's ratio of the whole to one run (2 ms over 10 ns) is its own.
- Group: 8; also 4 (the waves).
- Competes with, depends on: S5a-29 (a shared model updated between cycles); S5a-38.
- Opened: msm-chodera-noe-2014 `squeezed.txt` lines 79, 80, 84 to 88, 96 to 98, 104 to 107, 117 to 119;
  msm-schwantes-2014 lines 109 to 145, 172 to 184, 221 to 243, 294 to 303.

### S5a-27. Stages of rising cost on a falling number; several cheap tries; the time law with its set-up term
- From: C3: A4-055, A4-059, A4-061; C3 added: A5-070, A5-071, A5-073, A5-074 (virtualflow-2020 lines 22, 28, 32,
  38, 41 to 44, 63 to 72, 162).
- In the field: "several virtual screens are executed in succession. The number of top-scoring compounds that
  advance from one stage to the next is successively reduced, with concomitant increases in docking accuracy and
  computational cost" (line 38); about 1.3 billion at the lowest accuracy, then the top about 3 million again with
  two programs (line 162) [opened]; 590 chosen and 69 confirmed (A4-059) [account]. Why width is worth having: the
  scores of the best 50 improve as the library grows from 0.1 to 1,000 million, "repeated independently five times
  with similar results" (lines 41, 162) [opened]. **The time law:** "T ≈ P N / C" and "P ≈ (E Θ + ζ)/η", ζ being
  "the initial setup time required by the docking program", E the thoroughness and Θ the time per unit of it; P is
  "roughly 5 seconds using the fastest docking settings", so that 5,000 processors do 100 million in "roughly 30
  hours" (lines 65 to 69) [opened; 5 x 10^8 / 5,000 = 10^5 s = 27.8 h, mine]. **Cheap tries:** "Since most docking
  programs utilize a probabilistic search algorithm, the results of separate iterations with the same starting
  set-up can differ. This circumstance can be beneficial as it can be more efficient to carry out multiple less
  exhaustive docking iterations than to run one highly exhaustive iteration" (line 72) [opened]. Preparation is a
  module of its own, measured to 20,000 processors, with a second program as "a fallback option" where the first
  fails (line 63) [opened]; the prepared library serves any number of later screens (A4-061) [account].
- In the kit: the record's group 4 (the funnel) and group 2 (the prepared library), and its remark that the set-up
  term is the read of a prefix.
- Law carried: cost per item = set-up + thoroughness times unit cost. ζ becomes the start of a request and the
  read of its prefix (P r in tokens); E Θ becomes the output and the effort asked. k tries at thoroughness E/k cost
  k ζ + E Θ against ζ + E Θ: the extra is (k - 1) ζ [mine]: several cheap tries pay only where the set-up is small
  against the work and the tries differ by chance. For the funnel: N items at c1, a share f going on to c2, cost
  N (c1 + f c2).
- Condition carried: the cheap stage's order has to carry over to the dear one. The field's f is about 0.23 %
  (3 million of 1.3 billion), and at its end 69 of 590 were confirmed, 12 % [mine]: the order by score is weak in
  absolute terms and is used all the same. Whether P r is small against a place's output is Q3.
- Size carried: none for the kit before Q3. The field's fallback rule carries as a rule: a second, unlike program
  where the first fails on an item.
- Group: 4; also 2.
- Competes with, depends on: S5a-28 (reviews in tiers); S5a-48.
- Opened: virtualflow-2020 `text-from-xml.txt` lines 38, 41, 63, 65 to 72, 162. A4-055, A4-059's laboratory
  figures and A4-061 rest on the account.
