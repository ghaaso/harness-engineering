## Group 5, continued

### S2-22. The size of the pool follows the work that waits and the time workers stand idle
- From: ACC-P38: P38-66, P38-77; ACC-P41: P41-59; FIELD-KIT-labsched: A7-006, A7-007, A7-036, A7-039, A7-049.
- In the field: the number of workers follows the backlog. The factory of TaskVine and of Work Queue keeps "as many
  workers as the indicated managers have tasks ready to run", between 5 and 100, "reconsidered once per minute", at
  most 5 new in 30 s; when need drops it removes none and waits for them to exit when idle, after 300 s; it can be
  capped at the manager's measured capacity (account; Work Queue's page states a known bug: the capacity figure
  "assumes single-core tasks"). Parsl: `parallelism` is "the ratio of the number of workers available to the number
  of tasks"; at 1, "Request as many workers as tasks until max_blocks is met", blocks = min(max_blocks,
  ceil(num_tasks / (workers_per_node * nodes_per_block))); at 0.5, "Maintain one worker for every two tasks in
  queue"; at 0, the fewest possible (`parsl\configuration_providers_elasticity.rst` lines 37-50 [opened]); growth
  and shrinking only in whole blocks (account). Measured: "Without elasticity, we observe average worker utilization
  of 68.15% and a makespan of 301 s ... with elasticity enabled, average worker utilization is 84.28%"
  (`parsl\text.txt` lines 301-303 [opened]) and a makespan of 331 s: "Utilization is increased by 23.6% at the
  expense of a 9.9% increase in makespan" (account). Spark asks for executors when tasks have waited 1 s and again
  at each further interval, and "the number of executors requested in each round increases exponentially from the
  previous round": 1, 2, 4, 8, "cautiously in the beginning in case it turns out that only a few additional
  executors is sufficient. This echoes the justification for TCP slow start"; it removes one after 60 s idle; "there
  is no definitive way to predict whether an executor that is about to be removed will run a task in the near
  future" (X-262 lines 133-151; X-261 3093-3213). At the start, scheduling begins when 0.8 of the expected resources
  have registered or after 30 s (X-261 2623-2640). HyperQueue asks for allocations by backlog (1 queued by default),
  only above a minimal expected use, and pauses a queue after 10 failed submissions or 3 failed starts in a row
  (account). In a batch system "elasticity may be complicated by queue delays" (account).
- In the kit: the width W over time, and which prefixes are held warm.
- Law carried: W(t) = min(W_max, ceil(r × ready(t))), r the workers per ready task (0 to 1) and W_max from the
  meter. Growth in rounds of 1, 2, 4, 8 while a backlog lasts; shrinking by letting idle workers lapse.
- Condition carried: a worker of the field costs while it stands idle, which is why pools shrink. A request slot
  costs nothing idle, so only the upper bound and the ramp carry. The ramp's reason carries in other terms: the
  first results of a round are seen before the width is spent (`TRANSFER.md` 4.2, the particular of K7). What does
  cost while idle is a warm prefix, and its idle time-out is the platform's 5 minutes (Q4): the same figure as the
  field's common default (300 s; 5 minutes), and not a setting.
- Size carried [mine]: a doubling ramp reaches W in log2(W) rounds: 16 in four. The field's trade (a tenth longer
  for a quarter more use) is between idle machines and time. The kit's is between writes of the cache for areas
  that fall quiet and the time to warm them again: Q3.
- Group: 5 (and 2 b).
- Competes with, depends on: section 5 row 2 (how much is prepared ahead); `TRANSFER.md` group 9 (b). Depends on
  S2-23, S2-26.
- Opened: `parsl\configuration_providers_elasticity.rst` lines 37-50; `parsl\text.txt` lines 301-303.

### S2-23. A small stock of ready work held ahead of free slots
- From: FIELD-KIT-labsched: A7-005, A7-044, A7-047.
- In the field: TaskVine: "submit a small number of tasks, then alternate waiting and submitting to keep a constant
  number in the manager. The hungry will tell you if more submissions are warranted" (`taskvine\index.txt` lines
  1080-1083 [opened]). Two tuning values: `hungry-minimum`, "Smallest number of waiting tasks in the manager before
  declaring it hungry", 10; `hungry-minimum-factor`, "Queue is hungry if number of waiting tasks is less than
  hungry-minumum-factor x (number of workers)", 2 (lines 2539-2545 [opened]). The old account and `TRANSFER.md` write
  the rule as "fewer than the larger of 10 and twice the workers"; the page gives the two values and not how they
  combine. Flux's production run kept "a small buffer of already setup simulations ... so available GPU resources
  can be utilized as soon as they become available", and a priority queue of candidates re-evaluated "when new
  resources become available" (account). HyperQueue sends some tasks to a worker ahead of need, and a drained worker
  returns those it has not started (account).
- In the kit: `TRANSFER.md` group 5 point 5 (a variable held constant) and the hedging point of D5: ready places per
  free slot.
- Law carried: refill when ready < max(10, 2 × W), as the account reads the two values. The stock is made by
  programs (the place's text, its margins, its checks) and costs no tokens (`TRANSFER.md` group 2 (a)).
- Condition carried: ready work exists only if the cut has run ahead of the workers: met where a program cuts (group
  1 point 2), not where each piece waits for a planner's turn. A place whose inputs are not yet fixed is not ready
  (S2-3).
- Size carried: 10, or 2 × W: 32 ready places at W = 16.
- Group: 5 (point 5).
- Competes with, depends on: S2-21 (the buffer on the other side); S2-8. Depends on S2-3.
- Opened: `taskvine\index.txt` lines 1080-1092, 2539-2545.

### S2-24. Order among ready work: who gets the next free worker, and how many workers a job gets
- From: ACC-P38: P38-67; ACC-P41: P41-58, P41-61, P41-62; ACC-O2: O2-29, O2-46, O2-47, O2-48, O2-49, O2-50, O2-51,
  O2-52, O2-53; ACC-O2b: O2b-28; FIELD-KIT-labsched: A7-044, A7-047, A7-050.
- In the field: Decima's baselines, on a real cluster of 50 executors and batches of 20 jobs in which "23% of the
  jobs contain 82% of the total work": first come first served; the shortest job first along its critical path;
  equal fair shares; shares in proportion to total work; and a tuned form "that gives each job T [exponent lost] /
  [sum over i] T_i [exponent lost] of total executors, where Ti is the total work of each job i and [alpha] is a
  tuning factor. Notice that [alpha] = 0 reduces to the simple fair scheme, and [alpha] = 1 to the naive weighted
  fair one", swept from -2 to 2 (`decima\text.txt` lines 638-649 [opened]; the exponent is lost in the copy; from
  the two limits the share is T_i^α / Σ T_j^α). Results: shortest-first and fair beat first-come "by 1.6x and 2.5x";
  fair beats shortest-first because it works "on multiple jobs, while SJF-CP focuses all executors exclusively on
  the shortest job"; the proportional form is worse than fair, since it "grants small jobs fewer executors than
  their fair share"; the tuned form is best at α "usually around -1" and beats fair "by 11%"; the learned policy
  beats that by 21 % (X-248 669-692). Under continuous arrivals at 85 % load the tuned form is "the only baseline
  algorithm that can keep up"; shortest-first "inflates total work" and its backlog grows; the learned policy "only
  increases the parallelism limit when extra executors are still efficient" (693-722). With its parts removed one at
  a time, "parallelism control has the greatest impact": without it the policy is unstable "Even at a moderate
  cluster load (e.g., 55%)" (738-739). The objective changes the policy: for average completion time small jobs are
  finished early; for makespan "Decima no longer works to finish jobs early ... which gives the scheduler more
  choices of jobs throughout the execution, increasing cluster utilization" (737-797). A policy learned on one
  pattern of arrivals "underperforms" the tuned heuristic on another: 104.8 s against 91.2 s (823-831). Its
  packing of unlike executors "trades off memory fragmentation against clearing the job queue more quickly"
  (725-734). Each decision takes under 15 ms (842-843). Simpler forms: Spark runs jobs first in first out by default,
  or round robin "so that all jobs get a roughly equal share"; pools have a minimum share that is met first and
  weights after; an application holds its own executors and by default tries to use all nodes (X-262 43-75,
  184-299; X-261 2578-2586). Flux: the queue's depth set to one "so that the scheduler does not have to look ahead
  for later jobs" (`flux\text.txt` line 154 [opened]), "inappropriate for a center-wide scheduler ... but that
  provides significant performance benefits for this application" (account). Snakemake: priority 0 by default; a
  function of input size "so that larger jobs start first"; `--prioritize` gives a target "and all its dependencies
  highest priority" (X-246 801-820). HyperQueue: a priority "can completely block lower-priority tasks", a weight
  "never" does (account). Dask: calls within a window (100 ms; 60 s) count as one priority (X-241 945-949).
- In the kit: across the owner's jobs that share one meter: the share of the rate each gets. Inside one job: which
  ready place goes first and how many attempts a place gets (with `TRANSFER.md` group 4 point 7).
- Law carried: across jobs, where the measure is average completion: share_i in proportion to T_i^α with α near -1
  (T in tokens), and never all capacity to the shortest. Inside one job the measure is its makespan, and the field's
  own finding is that the policies for average completion do not hold there; what the field has for that case is
  the critical path first (the target and its dependencies) and a limit on parallel attempts set where one more is
  "still efficient".
- Condition carried: T known before the run: the field's jobs repeat; a job's token total is not known beforehand
  (Q7). "Still efficient" needs the curve of extra work against parallelism, which the field had measured for one
  workload and "the industrial trace lacks"; the kit's curve is group 4's 1 − (1 − q)^M, with Q8 and Q9 unknown.
  Fairness between the places of one job may be given up (one owner, as in Flux's run).
- Size carried: 11 % and 21 % are differences between policies on one cluster's mix of work. Neither is carried as a
  gain.
- Group: 5 (and 4, point 7).
- Competes with, depends on: `TRANSFER.md` group 4 point 7 (attempts spread by the weighted chance of failure);
  S2-25. Depends on S2-26.
- Opened: `decima\text.txt` lines 636-650; `flux\text.txt` line 154.

### S2-25. A plan fixed before the run, a greedy queue, or assignment that follows what the run measures
- From: ACC-P37: P37-12; ACC-P38: P38-33; ACC-P39: P39-40, P39-41, P39-42, P39-43, P39-44, P39-45, P39-46, P39-47,
  P39-49, P39-53, P39-59.
- In the field: three ways to bind tasks to resources. Static: "schedules are assembled prior to workflow execution
  and strictly abided at runtime", good "in controllable or homogeneous compute environments", while "variations in
  resource performance can strongly impair overall execution time"; the HEFT heuristic walks the graph "from the end
  to the beginning" and maps the tasks "with highest expected time to overall workflow completion ... onto faster
  resources". Job queue: ready tasks go into a first-in-first-out queue and "Idle compute resources extract tasks
  from this queue"; the scheduler "is oblivious" to tasks and resources alike. Adaptive: each resource "keeps track
  of its execution times for certain tasks and compares their performance to other resources. Whenever it finishes
  the execution of a task, it chooses to execute a new task for which it knows to exhibit above average performance
  or for which it has not obtained performance statistics yet". On the survey's worked example, with estimates
  that turn out wrong: 34 units of time static, 30 by queue, 25 adaptive; "reorganization of task execution at
  runtime comes at a cost, so there is a tradeoff" (`bux-leser-survey\text.txt` lines 641-652 [opened]). "The
  accuracy of task runtime estimates is known to largely affect scheduling"; estimates come from past runs, from a
  model of the task, or from a small sample run (X-250 L634-637). The problem "is NP-complete in the number of
  workflow tasks", so it is approached "by restricting the scheduling perimeter (i.e., the maximum number of tasks
  considered for scheduling at the same time)" (L633). Why estimates fail on shared machines: response times vary
  "by a factor of four and two", the network by 1.7, I/O by 2.7 (L626). Swift keeps for each resource "a score which
  increases with each successful task execution and decreases with each failed attempt", and more tasks go to a
  higher score (L874). Condor matches by advertised requirements and preferences (L877). Pegasus offers random,
  round-robin, group and HEFT, all static (L900-905; X-253 523-542); Dryad's default is the greedy queue (L920). The
  survey's conclusion: "best approached adaptively, by finding suitable matches between workflow tasks and compute
  nodes based on statistics obtained at runtime" (L1022). A planner that reasoned from a goal was tried and dropped:
  with "at least tens of thousands of tasks with hundreds of thousands of files" it "could not effectively reason
  about and arrive at a viable plan at that scale", and users found the form of request "too abstract" (X-254 65-71,
  107-128).
- In the kit: the binding of a place to a model and to a kind of worker (`TRANSFER.md` group 6 point 1 (b)); and
  whether sizes are fixed before the job or follow measurements made during it (section 5 row 9).
- Law carried: the adaptive rule: when capacity of a model frees, it takes a ready place of a kind on which that
  model's measured pass share is above the average of the models, or of a kind for which it has no figure yet.
  Swift's score, per model and kind: up at a pass, down at a failure. The perimeter: decide over at most a set
  number of ready places at a time.
- Condition carried: unlike resources: met only between models; the request slots of one model are alike, so within
  one model the greedy queue loses nothing against the others. Statistics per kind of place need kinds that repeat
  within a job or across jobs (Q8 per model and kind). The weakness of the fixed plan, its estimates, is
  `TRANSFER.md` group 6 point 5.
- Size carried: 34, 30 and 25 are one worked example in arbitrary units (12 % and 26 % under the fixed plan). Not
  carried as a gain.
- Group: 5 (and 6, point 1 b).
- Competes with, depends on: section 5 row 9 (sizes recomputed against constant set points); S2-24; S2-31. Depends
  on S2-26, Q8.
- Opened: `bux-leser-survey\text.txt` lines 641-652.

### S2-26. Each component measured alone and then together; load, capacity and utilisation as measured quantities
- From: ACC-P37: P37-10; ACC-P38: P38-41, P38-57; ACC-P41: P41-18, P41-19, P41-21, P41-37; ACC-C37: C37-46; ACC-O2:
  O2-41; ACC-O2b: O2b-22, O2b-34, O2b-43, O2b-44; FIELD-KIT-labsched: A7-011, A7-019.
- In the field: the system measures itself as it measures the work. RADICAL-Pilot measures each component alone
  under real load (one unit cloned 10,000 times), which "measures the performance upper bound of a component", and
  then together, which adds "the performance cost of communication among components" and shared resources
  (account); the experiments "show which component could be the rate-determining factor"
  (`radical-pilot\text.txt` line 478 [opened]); the profiler's own cost was within the noise (144.7 ± 19.2 s with,
  157.1 ± 8.3 s without; account). Work Queue logs the manager's time by activity and reports a load between 0 and
  1 ("If close to 1 ... cannot accept connections from new workers") and a capacity in tasks; the formula is not
  given (account). Colmena: each request carries its own timings; a launch takes 1,015 ms (620 for the result to
  reach the decider, 35 to submit, 360 to launch), 0.03 % of a task of 3,275 s; an inference request 500 ms, 0.6 %;
  a model of over 50 MB 30 s, 3 % (X-238 281-283, 323-324). Utilisation is "the fraction of the time worker
  processes spend performing the computational tasks requested ... and not communicating work" (321); the envelope
  is utilisation against task length, data size and number of workers (448; S2-5). DeepDriveMD: overhead is "all
  time spent not executing any workflow task when resources are available": 254 to 376 s, 310 s on average,
  "relatively independent" of the number of items, of task time and of platform, in the staged form; it "all but
  vanish[es]" in the continuous form (X-239 323-353). For each job: run time, memory, I/O and CPU load into a table
  (X-246 1521-1573; X-247 1132). Pegasus normalises three logs into one database and wraps every job in a recorder
  of its arguments, exit code, duration and host (X-253 862-940; X-254 152-161). The centre's registry answers who
  holds what and what runs where (X-241 1384-1617). Observing has a cost and a bound: a task stream "does not run by
  default"; a full dump can leave the scheduler "unresponsive while the dump is processed"; what is kept is bounded
  (1,000 jobs; 100,000 tasks a stage; logs of 10,000 lines) (X-241 1013-1356; X-261 1576-1598, 5633-5665).
- In the kit: `TRANSFER.md` group 5 point 9 (a map of control for each kind of job).
- Law carried: for each stage: its bound alone, its rate in the whole, its queue. For each request: its time by part
  (built, sent, returned, checked, landed) and its tokens by kind. Overhead = elapsed time with free capacity and no
  request running. Utilisation of the rate = the tokens spent on places that landed / the tokens spent.
- Condition carried: an event with a time at every change of state (S2-36). Tokens by kind for each request: whether
  the platform reports them to a program per request is not stated in any text read here. The observer is a
  program and costs no tokens; a model that reads the measurements does.
- Size carried: the field's fixed overhead is about 5 minutes for a staged job and about 1 s for a task. The kit's
  are not measured (`TRANSFER.md` measurements 7, 12, 15).
- Group: 5 (point 9).
- Competes with, depends on: nothing found to compete. Depended on by S2-11, S2-20, S2-22, S2-24, S2-25, S2-32.
- Opened: `radical-pilot\text.txt` line 478.

### S2-27. A waiting parent holds no slot and does not poll
- From: ACC-P41: P41-46; ACC-O2: O2-12, O2-13; FIELD-KIT-labsched: A7-013, A7-029, A7-045.
- In the field: a parent that waits for children is told when they end. AiiDA sets this against "polling based
  systems, where an entity that is waiting for a particular outcome has to periodically check if the event has
  occurred, often leading to unnecessary loads on the database and to poor responsiveness"
  (`aiida-engine\text.txt` line 868 [opened]); the parent registers as a listener and yields until the child's
  "terminated" message (account). Measured for AiiDA 1.0 on 400 work chains of three processes each: the event
  engine finishes "three times faster than the old one" and in half the time of an event engine held to 4 workers
  and a 5 s interval; about 35,000 processes an hour; in the polling engine "only one is processed per polling
  interval" and completions come "in a few discontinuous jumps" (X-237 601-615). Dask: "each running task takes up a
  single thread, and so if you launch many tasks that launch other tasks, then it is possible to deadlock the
  system"; `secede` moves the waiting task "into an administrative thread that does not take up a slot"
  (`dask-futures\text.txt` lines 250-254 [opened]); `rejoin` waits for a free slot (account). Flux gives status
  "whenever a job changes its state" in place of files (account). Galaxy: "it has become untenable to perform even
  trivial processing ... in the web request-response cycle itself"; long operations were moved onto a task queue
  (X-260 135-139).
- In the kit: a session that has started helpers and waits for them. By `TRANSFER.md` 4.5, "a waiting session
  re-reads its window at each wake (board, r57-0414)" [record; not opened here].
- Law carried [mine]: tokens spent in waiting = wakes × window, at the weight of a cached read. By polling, wakes =
  wait / interval; by event, one wake for each result, or one for each round. Latency by polling = steps × interval.
  A waiting parent counts against Q1 like a working one unless it gives up its slot.
- Condition carried: a channel of events from child to parent: on this platform a helper's return wakes its parent;
  a child session cannot start sessions of its own [record, a memory note; not opened]. A program as the waiting
  parent meets the condition whole: it waits for no tokens at all.
- Size carried [mine, illustration]: a window of 100 K polled once a minute for 10 minutes re-reads 1 M tokens;
  woken once, 0.1 M.
- Group: 5 (and 8).
- Competes with, depends on: a lead session that waits on helpers; S2-12. Depends on Q3 (the weight of a cached
  re-read).
- Opened: `aiida-engine\text.txt` line 868; `dask-futures\text.txt` lines 250-254.

## Group 6. A target computed before any design; what can be recovered

### S2-28. Reuse by a key made from content: a finished step is not run again
- From: ACC-P37: P37-3; ACC-P38: P38-32; ACC-P39: P39-8, P39-9, P39-10, P39-11, P39-12, P39-18, P39-22, P39-49,
  P39-71; ACC-C37: C37-51; ACC-O2: O2-6, O2-30; ACC-O2b: O2b-30, O2b-33; FIELD-KIT-labsched: A7-001, A7-002, A7-005,
  A7-034, A7-040.
- In the field: a finished step is found again by a key. What the key holds differs. Cromwell: "the exact same
  command and exact same inputs" (`cromwell-cache\text.txt` line 6 [opened]) and three runtime attributes, not
  memory or CPU (account). Nextflow: session, task name, container, environments, inputs, script, the globals the
  script names, bundled scripts (X-245 cr:22-36); a file counts by "its full path, last modified timestamp, and file
  size" (cr:131); for a model step also "runner, model, provider endpoint, instruction, goal, max iterations, prompt,
  inputs, output schema, skills, tools" (ag:479-491), so that "a replay is served only for that exact configuration.
  Editing a tool invalidates it" (ap:41). AiiDA: a hash of a node's immutable content, and for a calculation "the
  hashes of all its inputs" (X-237 616). Parsl's paper: "the function name, body hash, and arguments as the key"
  (`parsl\text.txt` line 147 [opened]); Parsl's current guide: "Parsl determines app equivalence using the name of
  the app function: if two apps have the same name, then they are equivalent" (`parsl\workflows_checkpoints.rst`
  lines 57-58 [opened]), and changes inside the app "will not invalidate cached values" (account): two versions of
  one system, two keys. Dask: the function's name and a hash of the call, with `pure` true by default; tasks whose
  keys match futures already held are replaced by them (X-241 1525-1546, 2054-2084). TaskVine: names "computed from
  its contents and metadata", and a cache of task results by a fingerprint of function and arguments (account).
  Pegasus: the mere existence of the named output: "If the outputs exist, the task is removed and the operation gets
  applied to task's immediate parents", "similar to 'make'" (X-254 183-192; X-253 559-578). Snakemake: time stamps,
  and checksums for inputs up to 1 MB (X-246 1326-1328). CWL: reuse "even from a different workflow, as long as the
  inputs are identical" (X-256 L405-419). The condition for reuse has three parts: the key matches, "the task
  outputs are still present in the work directory", and "the exit code is valid" (X-245 cr:42, 85). Stated ways it
  goes wrong: Cromwell "currently does not check that the contents of the output directory changed" (line 22
  [opened]); inputs merged without a key are "incorrect and non-deterministic"; time stamps that differ on shared
  file systems; a race on a global (cr:119-207); "If several identical calls to an app are made concurrently having
  not yet cached a result, many instances of the app will be launched"; "caching an app that returns a random
  number will result in every invocation returning the same result" (Parsl's guide, account); a key set by hand that
  equals a string argument elsewhere is substituted (X-241 2099-2105); "There is no guarantee that executing a
  workflow multiple times with the same input file or directory URIs will result in the same outputs", hence an
  explicit listing with checksums (X-257 12614-12635). A miss is diagnosed by comparing the keys of two runs
  (cr:221-256; lin:114-121). A failed job is resumed through it: "rerun from scratch ... it will effectively
  continue from where it previously failed" (X-237 273-275). No account gives a hit rate or a saving.
- In the kit: `TRANSFER.md` group 6 point 6. The field gives the contents of the key for a model step, the
  three-part condition, and the list of ways it goes wrong.
- Law carried: key = hash(the model and its endpoint, the instruction, the prefix text, the place's text, its margins
  and joins, the answer's schema, the tools, the cap on iterations). Reuse iff the key is equal ∧ the stored result
  is present ∧ that result passed its checks ∧ the text it applies to is unchanged since (the check Cromwell
  lacks). Equal requests issued together are issued once, and the first is waited for.
- Condition carried: a stored answer of a model is replayed, not reproduced: reuse returns the one answer again.
  Where unlike variants are wanted (group 4) the key has to carry the variant's number, or reuse undoes them. Keys
  from content, where the field's weak forms are existence, a name, a time stamp.
- Size carried: none in the field. The kit's hit share is the share of places whose whole key comes again: after a
  failed job, the places already landed; within one job, few. To be counted on real jobs.
- Group: 6 (point 6).
- Competes with, depends on: `TRANSFER.md` group 4 (variants) and group 3 point 4 (a place made again has the key of
  the one discarded unless the key carries the try). Depends on S2-6, S2-36.
- Opened: `cromwell-cache\text.txt` lines 6, 22; `parsl\text.txt` line 147; `parsl\workflows_checkpoints.rst` lines
  54-58.

### S2-29. Work goes where its inputs already are, after a bounded wait for that place
- From: ACC-C37: P37-24; ACC-P38: P38-29, P38-35, P38-65; ACC-P39: P39-71, P39-83; ACC-P41: P41-55, P41-57;
  FIELD-KIT-labsched: A7-002, A7-008, A7-026.
- In the field: TaskVine's workers keep files between tasks and dispatch prefers "workers that already have more of
  the required input files"; when many tasks need one source the manager "is careful to limit the number of
  concurrent transfers" and copies inside the cluster (account). Ray's global scheduler "selects the node which
  provides the lowest estimated waiting time. At a given node, this time is the sum of (i) the estimated time the
  task will be queued at that node (i.e., task queue size times average task execution), and (ii) the estimated
  transfer time of task's remote inputs (i.e., total size of remote inputs divided by average bandwidth)"
  (`ray\text.txt` line 244 [opened]); "tasks placed without data locality awareness ... suffer 1-2 orders of
  magnitude latency increase at 10-100MB input data sizes" (line 391 [opened]). Spark: "How long to wait to launch
  a data-local task before giving up and launching it on a less-local node", 3 s, stepping through process, node,
  rack and any (X-261 2588-2621). Toil: "successive jobs that share files are scheduled on a single node, and
  caching prevents the need for repeated transfers"; data and compute were put in one region "to provide optimal
  bandwidth when scaling to thousands of simultaneous jobs" (X-258 395-412, 468-476). Pegasus chooses replicas
  "preferring datasets already present on the target execution site"; a shared file system "is an efficient
  approach but limits the execution of the workflow to nodes, which have the shared filesystem mounted" (X-253
  660-705, 416-451). WDL localises an equal resource once (X-257 4596). CWL engines place steps "based upon data
  location, resource needs, and/or cost of data transfer" (X-256 L405-419). Galaxy serves 5 TB of reference data
  from one modifiable source through read-only copies (X-259 L341). Work Queue: an input "downloaded once per worker
  and then shared among all tasks that require it" (account).
- In the kit: `TRANSFER.md` group 6 point 1 (a), text already paid for. "Where the data is" is the cached prefix: a
  place of an area is cheap for a request that begins with exactly that area's prefix.
- Law carried [mine, from Ray's]: sending a place now on a cold prefix costs P × (the write weight − the read
  weight) more tokens; waiting for the warm one costs the wait. It goes cold when the wait, priced in tokens,
  exceeds that difference. Spark's form: wait up to a set time for the warm prefix, then go cold. The warming rule,
  from TaskVine and from Parsl's caveat: the first request on a new prefix goes alone and the others follow it.
- Condition carried: in the field the locality is a node. In the kit it is an exact text that no worker owns (if Q5
  holds), so no queue forms at a "node" and the wait is only for the first write. The bounded wait then applies once
  for each prefix, and what remains is the reverse rule: the places of an area are issued within 5 minutes of each
  other or the prefix is written again (Q4). Whether a second request sent before the first has finished reads the
  first's write is not known: a platform fact to try with `TRANSFER.md` section 6 item 2.
- Size carried: one to two orders in latency is the field's, at 10 to 100 MB. The kit's is P × (write − read weight)
  for each cold start: Q3.
- Group: 6 (point 1 a) and 2 (b).
- Competes with, depends on: section 5 row 2; `TRANSFER.md` group 9 (b); S2-8 (a barrier longer than 5 minutes lets
  prefixes lapse). Depends on Q3, Q4, Q5.
- Opened: `ray\text.txt` lines 244, 391.

## Group 7. Conversion per pass as a design variable: the loop, the size of a piece, the end of a pass

### S2-30. The retry ladder: counted retries with growing waits, blame for the right party, a changed form, then a held state
- From: ACC-P37: P37-4; ACC-C37: P37-28, C37-6, C37-44; ACC-P38: P38-40, P38-48, P38-52, P38-70, P38-73, P38-74;
  ACC-P39: P39-48, P39-70; ACC-O2: O2-14, O2-33; ACC-O2b: O2b-29; FIELD-KIT-labsched: A7-005, A7-015, A7-048.
- In the field: failure is met on rungs, each with a count. (1) Retry the task. Spark: "Number of continuous
  failures of any particular task before giving up on the job ... If any attempt succeeds, the failure count for the
  task will be reset", 4; a stage, 4 attempts in a row (X-261 2983-2992, 3036-3049); a flow, 2 (4675-4679). WDL: 0
  by default, "A value of 0 means that the task as not retryable"; success may be any declared code (X-257
  6163-6187). Dask and Parsl: 0 by default. TaskVine: without limit by default, so that "a task that always fails is
  retried for ever" (account). Snakemake: `--retries 3` in its example, the rule's own count for "platform
  independent behavior" and the run's for "unreliable cluster or cloud systems" (X-246 1396-1410). (2) Wait longer
  each time: "The wrapper reschedules failed tasks a maximum number of times, each time doubling the initial waiting
  interval, after which the parent process ... is paused" (`aiida-engine\text.txt` line 847 [opened]); fetches: 3
  retries 5 s apart, "The maximum delay caused by retrying is 15 seconds" (X-261 1120-1121). (3) Blame the right
  party. HyperQueue: "When a worker is lost, then all running tasks on the worker are suspicious ... If the count
  reaches the limit, then the task is set to the failed state. By default, this limit is 5"
  (`hyperqueue\jobs_jobs.md` lines 431-436 [opened]); the count does not rise when the worker stopped for a known
  reason (account). Spark excludes workers: a task is tried once on an executor and twice on a node; two different
  tasks failing on one executor exclude it for the stage; an exclusion ends after 1 h; the application fails after
  max(2 × executors, 3) executor failures, and failures older than a set interval do not count (X-261 2759-2871,
  592-607). (4) Change the form. A transfer is first tried with 6 parallel connections and after a failure with "the
  safer, but slower single connection" (X-253 799-849); an optimised path "will fallback automatically to
  non-optimized implementations if an error occurs"; alternatives are tried "in order. The first ... that
  successfully produces [a result] is used" (X-261 3841-3845, 4021-4031). (5) Stop without losing what is done.
  Past the count "the job is marked as a fatal failure"; a rescue DAG marks the finished nodes and a resubmission
  restarts "from the point of failure"; replanning moves the rest to another resource (X-253 815-849; X-250 L895);
  recovery at three levels: mapper, executable workflow, scheduler (X-254 183-205). AiiDA pauses for a person,
  because otherwise a lost network would make every job fail "and, in a big cascade, all their parent processes
  too"; it cannot "tell a temporary from a permanent fault before the retries run out" (account; X-237 111-112).
  CWL names temporary and permanent failure and leaves the policy to the engine (X-256 L397-403).
- In the kit: `TRANSFER.md` group 7 (the way back and the way out) and section 5 row 4.
- Law carried: for each place a count of failures in a row, with a limit; waits w_k = w_0 × 2^k; a failure caused by
  the carrier (a refusal, a time-out, a rate limit) is charged to the carrier and not to the place; a carrier (a
  model, a prefix, a route) on which several different places fail is taken out for a set time; the second try
  changes form; at the limit the place is held with its state, its dependents wait and the rest of the job goes
  on; a later run starts from what has landed.
- Condition carried: the field's counts (3 to 5) are for faults it takes to be passing ones, and it has no rung for
  wrong work that returns normally. So the ladder carries whole for failures of transport; for failed checks it
  meets `TRANSFER.md` group 3 point 4 (one or two tries). The two can be told apart in the kit (a check's verdict
  is not a transport error), where the field cannot tell temporary from permanent beforehand.
- Size carried: 4 in a row; 5 crashes; 3 × 5 s; exclusion for 1 h; two forms of a transfer. In the kit each retry
  costs a whole request, and a wait that outlasts the cache (5 minutes, Q4) pays the prefix again [mine].
- Group: 7.
- Competes with, depends on: `TRANSFER.md` group 3 point 4 and section 5 row 4; S2-31 (raise the class at a retry);
  S2-11 (a second start in place of a retry). Depends on S2-6, S2-33.
- Opened: `aiida-engine\text.txt` line 847; `hyperqueue\jobs_jobs.md` lines 431-436.

### S2-31. Resources per task and per stage: the cheap class by default, raised at a retry, learned from the first tasks
- From: ACC-C37: P37-27, P37-29, C37-40; ACC-P38: P38-20; ACC-O2: O2-25, O2-26; FIELD-KIT-labsched: A7-004, A7-024,
  A7-042.
- In the field: the class of resource is declared for each task or stage, small by default and larger only where
  declared or after a failure. Ray: needs declared per task let CPU-only tasks run on cheaper machines: cost down
  "by a factor of 4.5", and 18 times with machines that can be taken away (account). Spark, per stage: "one ETL
  stage runs with executors with just CPUs, the next stage is an ML stage that needs GPUs ... rather then having to
  acquire executors with GPUs at the start of the application and them be idle while the ETL stage is being run"
  (X-261 5733-5738). Parsl routes apps to executors by label for "different resource requirements between tasks"
  and "different scales between workflow stages" (account). Raised at a retry: Pegasus, 1 GB at the first try and 4
  GB "for remaining tries" (X-243 1403-1414); Snakemake, `attempt * 100` MB, "to adjust resources based on how often
  the job has been restarted" (X-246 697-753); WDL gives the task its attempt number and the previous attempt's
  allocation, with the example memory 256 × 2^attempt MB and cpu attempt + 1 (X-257 6705-6865). The first ask from
  the input: memory = min(max(2 × input size, 1,000), 8,000) MB, "conservatively assuming that they are loaded
  entirely into memory ... we stop at 8GB, in order to avoid artificially high requests"; disk twice the input, or
  50 GB with no input, since "we cannot know what the rule will need" (X-246 688-693). Learned: TaskVine first runs
  some tasks of a category on whole workers to measure, then gives smaller allocations "if such a change would
  increase throughput"; a task that exhausts its allocation is retried at the category's maximum; a new maximum
  counts after 25 successful tasks (account). WDL: minimums are enforced or the task fails at once; the engine "may
  provision more" (X-257 5715, 5873, 5930).
- In the kit: `TRANSFER.md` group 6 point 1 (b): the model's strength, and with it the output cap and the text
  given, for each place.
- Law carried: class(place, attempt) rises with the attempt (in the field ×2 or ×4 a step, for one or two steps);
  the first class comes from a measured property of the input; for each kind of place the first 25 results fix the
  class of the rest. [mine] Weak first costs c_w + (1 − q_w) × c_s against c_s for strong only, so it is the cheaper
  iff q_w > c_w / c_s.
- Condition carried: in the field a class that is too small fails loudly (out of memory) and the retry is safe. A
  weak model can fail silently (a wrong place that passes: e0), which no rung here sees (group 3). That a stronger
  model is at least as good at every kind of place is assumed, as `TRANSFER.md` says of its own cascade.
- Size carried [mine]: with the ratio of 2.7 to 5.6 that `TRANSFER.md` quotes under Q3 (Fable against Opus per fresh
  token; opened neither there nor here), weak first is cheaper in tokens wherever the weak model's pass share is
  above 0.37 to 0.18. The field's 4.5 times is the price ratio of its machines.
- Group: 6 (point 1 b) and 7 (the stronger worker).
- Competes with, depends on: `TRANSFER.md` group 3 point 4 (make again fresh against raise the class); S2-25 (the
  model chosen from what the run measures); S2-30. Depends on Q3, Q8.
- Opened: account only.

### S2-32. The size of a piece or batch: two caps, a set-up term, and re-cutting from measured sizes
- From: ACC-P38: P38-55, P38-61, P38-63, P38-80; ACC-C37: C37-2, C37-9, C37-10, C37-15; ACC-O2b: O2b-31.
- In the field: the size of a piece is set between the fixed cost of a piece and the cost of one that is too large,
  and is corrected from what the run measures. Packing with a set-up term: bytes are packed into read partitions of
  at most 128 MiB and each file adds an "open cost" of 4 MiB; "It is better to overestimate, then the partitions
  with small files will be faster than partitions with bigger files" (X-261 2239-2253); a suggested greatest and
  least number of partitions rescales the cut (4075-4097). Default counts: the cores of all executors "or 2,
  whichever is larger"; 200 for shuffles (2171-2177, 4820-4824). A batch is closed by whichever cap is reached
  first, records or bytes (3831). "Larger batch sizes can improve memory utilization and compression, but risk OOMs
  when caching data"; sizes "carefully chosen to minimize overhead and avoid OOMs" (4243-4245, 4501-4511). Dask:
  "large batches avoid more per-batch overhead, but batches that are too big can take a long time to submit and
  unreasonably delay the cluster from starting its processing" (X-241 1463-1471). Re-cutting during the run
  (adaptive execution, on by default): the plan is re-made "in the middle of query execution, based on accurate
  runtime statistics": contiguous small pieces are merged up to an advisory 64 MB "to avoid too many small tasks"; a
  piece is skewed when it is over 5 times the median and over 256 MB, and is split; on a busy cluster fewer and
  fuller pieces are advised (3427-3557). The sizes of large and skewed pieces are recorded exactly, which "helps to
  prevent OOM by avoiding underestimating shuffle block size" (1232-1251).
- In the kit: `TRANSFER.md` group 7 point 2 (the size of a piece from a measurement) and its C11 (slow pieces cut
  finer).
- Law carried: places are packed into a request up to a cap in tokens, counting for each place a fixed set-up (its
  margins and instructions), over-estimated; a request is closed at the first of two caps (places; tokens); after
  the first results, kinds whose pieces come out small are merged, and a piece that takes more than 5 times the
  median of its kind, and more than an absolute floor, is split.
- Condition carried: sizes measured during the run by a program (met). The field's "too large" is memory. The kit's
  is the good range of a window and the faults per decision as the number of decisions in a request grows
  (`TRANSFER.md` measurement 11: which way that runs for a model is not known).
- Size carried: 128 to 4 (a set-up of 3 % of a full piece); skew at 5 medians; merging up to a quarter of the skew
  floor (64 against 256). Their equivalents in tokens need Q7.
- Group: 7 (point 2) and 1.
- Competes with, depends on: S2-4 (a cluster's size from the overhead alone); group 3 (one place a request). Depends
  on S2-26.
- Opened: account only.
