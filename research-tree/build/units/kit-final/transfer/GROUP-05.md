# Group 5

70 blocks, from: S1 S2 S3a S3b S4a S4b S5a S5b S6a S6b S7 S8a

### S1-33. Three ways to order the work: fixed beforehand, restart on a missing input, suspend on a missing input
- From: P49-34, P49-35, P49-36, P49-37, P49-45, P49-46, P49-52 (`bsac/paper.txt` 57-84, 346-392, 953-1073,
  1389-1616, 1999-2026); P52-29 (the audit's copy).
- In the field: a build system is a scheduler (the order) composed with a rebuilder (does this key need work), and
  the two choices are independent: of 12 combinations 8 are existing systems and the other 4 work. Topological: the
  order is computed first; "any missing keys or dependency cycles can be detected from the graph and reported to the
  user before any work has commenced"; static dependencies only. Restarting: start in any order; a task that fetches
  an out-of-date key is aborted and later "restart[ed] from scratch"; "not minimal in the sense that a task may start,
  do some meaningful work, and then abort"; one system keeps the order it found and "uses it as the starting point for
  the next build", reducing aborts "often to zero". Suspending: the task waits while its dependency is built, then
  resumes; minimal; suspension is by blocked threads ("can require significant resources, especially if a large number
  of tasks are suspended") or by captured continuations. The rule between the last two: suspending "is better than a
  restarting scheduler only if the cost of avoided duplicate work outweighs the cost of suspending tasks. Note,
  furthermore, that the cost of duplicate work may often be just a fraction of the overall build cost"
  (`bsac/paper.txt` 1002-1073 [opened]). Parallel building "is restricted to the scheduler"; with a restarting
  scheduler a key is sometimes requeued "only because of races", and a kept order separates such keys "over time".
- In the kit: a worker that finds it needs a place that is not finished can be discarded and started again later
  (restart) or kept waiting (suspend); or the order is fixed so that this never happens (topological, S1-32).
- Law carried: suspend iff cost(work repeated on restart) > cost(holding the worker). In the kit's quantities
  [mine]: for a worker of one request the repeated work is at most that one request (its output, and its prefix read
  from the cache), while a held session is re-read at every wake and loses its cached prefix after five minutes
  without a hit (Q4, Q6): the smaller the unit, the further the rule leans to restart. The remembered order becomes a
  fact kept per repository from earlier jobs.
- Condition carried: restart needs a discard that leaves nothing behind (v2: proposals in a copy). The order
  remembered from an earlier job can be out of date and is only a starting point.
- Size carried: none in the field ("often to zero", "a fraction" have no numbers). The costs on both sides hang on
  Q3 and Q13.
- Group: 5 (dispatch) and `new: invalidation and reuse`.
- Competes with, depends on: restart is the record's "discard and make again" (section 5, row 4) met from another
  field; suspend is v2's chain kept in one hand.
- Opened: `bsac/paper.txt` 1002-1073.

### S1-39. Work, span and the greedy bound: never leave a slot idle while something is ready, and the finish is within twice the best with no knowledge of durations
- From: P52-97, P52-98, P52-99, P52-100, P52-101, P52-102, P52-103, P52-104 (CMU 15-210 notes on parallel
  scheduling, `t2-cmu210/scheduling.txt` 5-291); P51-38 (the heartbeat paper's related work); C50-1, C50-2 (Graham
  1966 through LANE-C lines 440-447).
- In the field: a computation is a graph of dependences; work W is its nodes, span S its longest path. With p
  processors at least max(⌈n/p⌉, d) rounds are needed; "Any greedy strategy will take at most n/p + d rounds", so
  greedy is "at most twice" the optimum; "time = Θ(W/p + S)"; W/S is "the parallelism ... about how many processors
  can be usefully utilized ... Beyond that, the returns begin diminish". Finding the best schedule is NP-complete;
  "There exists an optimal greedy strategy", and not every greedy one is optimal. Graham's system: identical
  processors, a partial order, a priority list; a free processor "immediately ... scans the list L" for the first
  task not begun whose predecessors are complete; no task is interrupted (`kit-algorithm-2026-12-01/text/
  05-graham-ocr.txt` lines 32-64 [opened]); finish at most total work over n plus (n−1)/n of the longest chain,
  hence within 2 − 1/n of the best [account]. The proofs use only which tasks are ready. Limits of the models: no
  cost for starting a task, no wrong precedence, no redo; unit tasks in the pebble game.
- In the kit: W is the sum of the places' times; S is the longest chain of places that truly depend on each other,
  with the spanning piece at its head and the whole check at its tail; p is the slots the meter carries (R3).
- Law carried: finish ≤ W/p + S for any dispatcher that starts a ready place whenever a slot is free; useful width
  ≈ W/S; nothing about durations is needed. The record's bound 1/(s + (1 − s)/p) is the same statement with s = S/W.
- Condition carried: "ready" must be known (S1-32); starting must cost little against a place (the model has no
  start cost: S1-41 puts it back); a place redone after a failed check is new work not in W.
- Size carried: "The true span of any past job" was not counted (C50-24). One bound from what was counted: the
  largest piece held 21 % of the work pooled, so S ≥ 0.21 W and W/S ≤ 4.8 for jobs cut as they then were [mine].
- Group: 5 (one simple dispatcher suffices; its distance from the best is bounded) and 1 (the size).
- Competes with, depends on: against a dispatcher that estimates durations or optimises an order (the record's
  group 5 gives the price of a model-based controller from another field).
- Opened: `05-graham-ocr.txt` lines 1-420 (the system and examples 1 to 3). The course notes: account only.

### S1-40. Under greedy dispatch, more slots, shorter tasks or fewer constraints can each finish later; the damage is bounded
- From: C50-3, C50-4 (Graham 1966 through LANE-C lines 448-451); P52-40 (the audit, from the abstract).
- In the field: "an increase in the number of processing units can cause an increase in the total length of time
  needed to process a fixed set of tasks" (`05-graham-ocr.txt` lines 8-12 [opened]); the same for shortening tasks
  and for relaxing the order [account]. The ratio of the two finishing times is bounded by 1 + (n − 1)/n', "best
  possible in the sense that it cannot be replaced by any smaller function of n and n'" (lines 441-443, found by
  search [opened]). The list alone matters this much: in the paper's third example, "by simply using a different
  list L', we have shortened ω by nearly a factor of two" (lines 376-420 [opened]). With the list ordered by longest
  remaining chain the ratio to the best is still up to 2 − 2/(n+1) [account].
- In the kit: a change that looks like pure gain (another slot, a faster model on some places, a dependence removed
  by S1-5) is not guaranteed to shorten a job run by a greedy dispatcher; the loss cannot pass the bound.
- Law carried: finish(after)/finish(before) ≤ 1 + (n − 1)/n', n and n' the slots before and after: 1.75 at
  n = n' = 4, 1.875 at 8 [mine].
- Condition carried: the model's (fixed list, no interruption, known precedence). The kit's dispatcher may reorder
  when a place finishes, which the model forbids; whether anomalies survive that is not in the text.
- Size carried: the bound only; how often an anomaly occurs is not given.
- Group: 5.
- Competes with, depends on: qualifies S1-39 and every "more width" statement of the record's group 1: a
  comparison of two widths needs the same order of hand-out.
- Opened: `05-graham-ocr.txt` lines 1-420 and lines 441-443, 884, 1381 by search.

### S1-42. A plan written by a model as a graph of calls, handed out by a program as inputs arrive: what the model's turn costs and where it stops paying
- From: C50-5, C50-6, C50-18 (LLMCompiler and the learning file R 3.1, through LANE-C lines 566-578, 397-399);
  P52-33 (the audit's copy).
- In the field: a planner model writes tasks with placeholders for earlier outputs; a fetching unit "with no model"
  starts every task whose placeholders are filled; tasks are started as they are written (streaming). Sizes
  (`kit-arch-2026-12-01/C/llmcompiler/paper.txt` 259-263, 915-923, 987-993, 1091-1103, found by search [opened]):
  streaming gave 1.30 (21.72 s → 16.69 s) where tool calls were long enough to "hide the Planner's latency", and 1.01
  and 1.03 where they were short; it is "not achieving the N× latency speedup", "mostly due to the overhead
  associated with [the] Planner and final answering process that cannot be parallelized": 1.88 s and 1.62 s, "more
  than half" of one benchmark's latency; and "the straggler effect": the slowest of the parallel calls took 1.13 s
  against a mean of 0.61 s. Its conclusion: "(i) reduce the planner overhead and (ii) minimize the occurrence of
  stragglers". Limits [account]: a task depends on another "exactly when it uses its placeholder" (calls without
  shared state: nothing expresses two tasks that touch one file); "for more complex branching it may be better to do
  a recompilation or replanning". From the learning file: a split finer than the problem's joints adds wrong
  branches; expanding the points of an outline one by one "ignores dependencies between points".
- In the kit: the planner as the one centre made of model turns (the record's group 5, point 2), with a measured
  case of its share and of the straggler at the join.
- Law carried: time = planner + max over parallel tasks + join; with the planner and the join fixed, width shortens
  only the middle, and the middle is its slowest member.
- Condition carried: tasks there are look-ups of about a second; places take tens of seconds, so the planner's
  share is smaller in the kit and the straggler's larger [mine]. Dependence as "uses an output" misses S1-1's anti
  and output dependences.
- Size carried: the field's figures are for look-up tools and are not carried. The straggler ratio (slowest about
  twice the mean of a handful) is the kind of spread the record's group 2 lap rule needs measured (Q13's spread).
- Group: 5 and 1 (the planner off the default path); 2 (the straggler).
- Competes with, depends on: against a program's cut (S1-17, S1-24) for who names the pieces: the record's section
  5, row 11.
- Opened: `llmcompiler/paper.txt` at the lines above.

---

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

### S3a-24. Waiting on a helper: blocking, or a background job with three tools
- From: `ACC-P48` P48-21 (LangChain subagents l.87-175).
- In the field: a call blocks when "tasks have order dependencies" or a helper's failure is to stop the answer;
  else a background job with three tools: start (returns an id), check status (pending, running, completed,
  failed), get result. The background form has no completion signal of its own: the caller polls or the
  application notifies. No sizes.
- In the kit: `TRANSFER.md` group 5 and its section 4.5 (waiting is by event, not by polling).
- Law carried: none.
- Condition carried: an event needs something outside the model to raise it; the pages leave that to the builder.
- Size carried: [mine, by R1] each poll made by a session costs one more read of its window.
- Group: 5
- Competes with, depends on: S3a-27 (a program routes on completion).
- Opened: account only.

### S3a-36. Shortening one stage moves the bottleneck; returning work released by gain per unit of pressure
- From: `ACC-P46` P46-27 (PASTE l.27-227, 316-346), P46-28 (l.214-346), P46-31 (l.439-612, 653-661), P46-32
  (l.663-865).
- In the field: generation and tool run form one serial path; tools take 45 to 57 % of an agent's end-to-end time
  when one request runs alone. Sessions alternate the two phases out of step, so the engine's load swings; faster
  tools make "many sessions become ready for LLM generation earlier and closer together", and the saved time "can
  reappear as bursty LLM arrivals". From 1 to 192 sessions at once "LLM generation time grows by more than 17x,
  while tool execution time changes only modestly"; with tools made twice as fast and nothing else changed, under
  high load the gain is absorbed "and in the worst case makes end-to-end latency worse than the baseline". The
  remedy: sessions "are not released merely because their tools finished"; priority(i) = (ExposedToolGain(i) +
  Aging(i)) / LLMPressure(i, load), and the engine's pressure is held inside a band, P_low <= DecodeLoad + gamma x
  KVLoad <= P_high (no values given). Sizes: tools started ahead alone 419 s end to end with 65 s of queueing,
  "worst"; scheduling alone 342 s; both 270 s with 45 s; at best the mean latency falls 43.5 % and the 99th
  percentile 55.4 %; exposed tool time 34 s against 84 to 89 s.
- In the kit: `TRANSFER.md` group 5, point 3 (the rate set at the bottleneck): making the check side faster sends
  workers back together onto the limit that is read late (the meter) or onto the provider's queue, which the kit
  does not see.
- Law carried: work that returns is released in the order of gain over pressure, inside a band of pressure.
- Condition carried: the field runs its own engine and reads its load. The kit reads the meter and the latency of
  its own requests: what "pressure" is in the kit's terms is not known.
- Size carried: both halves were needed there: 419, 342 and 270 s.
- Group: 5
- Competes with, depends on: S3a-35; `TRANSFER.md` group 5, point 4 (the back-off from the window).
- Opened: account only.

### S3a-44. One station: everything grows as 1 / (1 - rho); sizing for a mean or a percentile
- From: `FIELD-KIT-learning.md` A8-010 (D5 mechanism 2); `ACC-Q1` Q1-1 (Gallager l.1049-1128), Q1-12 (Zukerman
  l.6197-6394), Q1-13 (l.6260-6685), Q1-15 (l.6457-6574), Q1-16 (l.6584-6623), Q1-17 (l.6687-6728), Q1-18
  (l.7380-7763), Q1-19 (l.7632-7678), Q1-21 (l.7889-7954), Q1-22 (l.7956-8012), Q1-23 (l.8014-8069), Q1-25
  (l.8223-8265).
- In the field: Poisson arrivals at rate lambda, one exponential server at rate mu, rho = lambda / mu < 1: the
  number present is geometric, (1 - rho) rho^i; mean number rho / (1 - rho); mean time 1 / (mu - lambda); mean
  wait rho / (mu - lambda); P(time > t) = e^-(mu - lambda)t; all "approach infinity as 1/(1 - rho)" (Q1-1, Q1-18;
  two texts, the same forms). The busy share of any stable single server is lambda / mu (Q1-12). Mean number =
  arrival rate x mean time, "applicable to almost any queueing system" in steady state (Q1-13). Poisson arrivals
  see the time average; not so when arrivals depend on the queue (Q1-16). Those who wait, wait 1 / (mu - lambda)
  (Q1-19); the busy period is 1 / (mu - lambda) (Q1-21). Sizing: for a required mean time D the least rate is
  mu* = lambda + 1 / D, and no rate meets a D below one service time (Q1-22); for "no more than a share alpha
  later than t", mu* = lambda - ln(alpha) / t (Q1-25). At a fixed mean time rho = 1 - 1 / (mu D) goes to one as
  the server grows faster: at rho = 0.952 a fast link still has a mean time of 10^-5 s (Q1-23). Carried work =
  offered work x (1 - blocked share); a capacity in bits becomes a service rate on division by the mean item
  size (Q1-15, Q1-17).
- In the kit: `TRANSFER.md` group 5: any stage that takes one at a time (a landing program, a whole check, the
  one hand on a spanning piece).
- Law carried: mean time at a serial stage 1 / (mu - lambda); for a target D, mu at least lambda + 1 / D. mu is one
  over the stage's time per item; lambda the places reaching it per unit of time, with S3a-43's factor.
- Condition carried: Poisson arrivals and exponential service are not the kit's (S3a-43). Little's formula and the
  busy share need steady state only; a job starts and ends empty, so they describe its long middle (the record
  says the same of group 5).
- Size carried: [mine, for illustration] 2 places a minute with f = 0.3 send 2.86 a minute to the check; a mean
  time of one minute at a single slot needs 3.86 checks a minute: a check of at most 15.5 s, the slot busy 74 %.
- Group: 5
- Competes with, depends on: S3a-45 (more slots in place of a faster one).
- Opened: account only (Q1-1 and Q1-18 are two readers' restorations of the same formulas from two texts).

### S3a-46. No room to wait, blocking, a server that slows as its queue grows, work that needs several things at once
- From: `ACC-Q1` Q1-7 (Gallager l.712-765), Q1-8 (l.2533-2548, 2817-2857), Q1-14 (Zukerman l.6424-6454,
  6576-6582), Q1-30 (l.10629-10760), Q1-31 (l.15254-15341).
- In the field: under congestion a system makes arrivals wait, or turns them away ("blocked and cleared"), or
  both (Q1-14, Q1-8). With rates that depend on the number present ("capacity is added ... and/or traffic is
  throttled back as queue size increases") pi_i = rho_i pi_(i-1), rho_i = lambda_(i-1) / mu_i; the share of
  arrivals lost is lambda_k pi_k / sum of lambda_i pi_i, which is not the share of time full unless arrivals are
  constant (Q1-30). A server that "becomes increasingly rattled and slow as the queue builds up" (rate 2^-i with i
  present): "the number of transitions per unit time goes to 0" and the process "can not be viewed as having any
  sort of steady state" (Q1-7). A call that needs a free circuit on every link of its route is blocked with
  1 - product of (1 - B_i); the links' loads are thinned by blocking elsewhere and the whole is solved by
  iteration, under the assumption that links are independent; no guarantee that it converges is given (Q1-31).
- In the kit: `TRANSFER.md` group 5 (admission, overload). Three carryings. Throttling starts as the queue grows
  is the state-dependent station, which keeps a steady state. A start that needs several things free at once (a
  slot, a check slot, room under the meter) is the route over several links. And [mine, by R1] a session that
  takes its queued items into one growing window is a server whose rate falls with the load it has taken on.
- Law carried: blocked share of starts = 1 - product over the needed resources of (1 - B_i); arrival rates lowered
  with the queue: pi_i = rho_i pi_(i-1).
- Condition carried: the third carrying is of the rate's direction only: the field's server slows with the number
  waiting, a session with the number already done. Independence of the resources: not known.
- Size carried: none.
- Group: 5
- Competes with, depends on: S3a-36 (release by pressure), S3a-53.
- Opened: account only.

### S3a-48. A stage that fails and recovers; the stock held ahead of it; where buffer room goes
- From: `FIELD-KIT-learning.md` A8-008 (D4 mechanism 3), A8-009 (D5 mechanism 1), A8-011 (D5 mechanism 3).
- In the field: a machine goes down with probability p a step and comes back with r: it is up a share r / (r + p)
  and its mean rate is mu r / (r + p); steady state means "the probability distribution stops changing", not the
  system [opened probability l.698]. The hedging point: with surplus x (made minus asked for), "if x < Z, u = mu,
  if x = Z, u = d", nothing above Z, nothing while down [opened l.1562-1565]; the surplus then has density
  proportional to e^(bx) with b = r / d - p / (mu - d), which needs mu r / (r + p) > d; "if Z is changed, the
  distribution shifts without changing its shape" [opened l.2029]; "How do we choose Z?" is left open there
  [opened l.1574]. Buffers: twenty machines, each alone at 0.95, with no buffers make 0.487 a minute [opened
  line_opt l.1004]; a target of 0.88 needs total room 430, or 485 with one machine failing twice as often, or 523
  with one machine twice as long in repair at the same isolated rate [523 opened l.1023]; "Buffer space is needed
  most where buffer level variability is greatest!" [opened l.1288].
- In the kit: `TRANSFER.md` group 5, point 5 and its section 4.5 (Z as a stock of ready places and prepared starts
  held ahead of free slots).
- Law carried: hold Z ready places ahead of a stage that stalls; fill at full rate below Z, at the rate of use at
  Z. A steady stock needs (the preparing stage's rate) x (its share of time up) > the rate of use. mu is places
  prepared per unit of time, d places taken by slots, p and r how often and how long preparation stalls.
- Condition carried: exponential up and down times, continuous material, constant use: none shown for the kit. The
  text gives no Z.
- Size carried: [mine] the line's own figure: twenty stages in a row, each up 95 % of the time and with no stock
  between them, run at 0.487 against 0.95: about half the rate is lost to waits that stock between stages recovers;
  long stalls need more stock than frequent short ones at the same share of time up.
- Group: 5
- Competes with, depends on: `TRANSFER.md` group 2, point 3 (a prepared prefix lapses: stock that costs to hold).
- Opened: probability l.698, 1562-1565, 1574, 2029; line_opt l.1004, 1023, 1288.

### S3a-50. What a loop on a late reading cannot do; where the reading is taken; how hard the loop can act
- From: `FIELD-KIT-learning.md` A8-027 (D15 a, mechanism 1), A8-029 (mechanism 3), A8-032 (mechanism 6).
- In the field: a designer has "a process with given sensors and actuators" or sensors, actuators and controller
  "designed simultaneously" [opened limits l.61]. A limit that comes from where one measures goes when one
  measures elsewhere (the vehicle steered backwards); delays "cannot generally be avoided by choice of sensor or
  actuator location" and "should be avoided by proper design of the system's computing and communications
  architecture" [opened l.289]. Bounds on the speed of a loop (crossover w, allowed phase lag phi of 30 to 90
  degrees): a delay tau gives w tau <= phi; a slow zero z gives w below about 0.6 z; an unstable mode p gives w
  above about 1.7 p; a mode and a delay together cannot be held by a stable controller if p tau >= 2. Of the same
  kind: "product development projects where the cost initially increases" [opened l.728]. Large signals: what the
  actuators can deliver bounds what can be countered (a tug "could not have helped" [opened l.1537]).
- In the kit: `TRANSFER.md` group 5, point 4 (the set point backed off from a window read with delay).
- Law carried: [mine] a loop that corrects the spend rate on a reading tau old acts no faster than once per 0.64
  tau to 1.9 tau (phi = 1.57 to 0.52 radians). A runaway that doubles in time T (p = 0.69 / T) can be held only if
  tau < 2 / p = 2.9 T. The delay goes only if tokens are counted where they are spent (the kit's own count per
  answer): that is the architecture's answer, not another place to read the meter. The loop's reach is the spend
  rate times the time it takes to stop the workers (the record's 4.2, K5).
- Condition carried: linear, time-invariant loops; not shown for the kit: orders of size only.
- Size carried: [mine] a reading ten minutes old: corrections no faster than every 6 to 19 minutes; a runaway is
  held only if it doubles more slowly than every 3.5 minutes.
- Group: 5
- Competes with, depends on: S3a-36, S3a-54.
- Opened: limits l.61, 289, 728, 1537. The bounds: account only.

### S3a-51. How far a design tuned on one case survives another
- From: `FIELD-KIT-learning.md` A8-033 (D15 b, mechanism 1), A8-034 (mechanism 2), A8-038 (limits of robust design).
- In the field: what is known to vary is swept: a controller designed at one mass, gear and speed, run over the
  range, shows that "a design based on a simple nominal model will give satisfactory control" [opened robperf
  l.124]; what is not modelled is bounded, not swept. Whether two plants are alike is judged with the loop closed:
  two with near-identical open responses give one stable and one unstable loop, distance 0.89 where "1.0 is as big
  as it can get" [opened l.476]; two that look unlike are 0.02 apart. "There is a limit to what can be achieved by
  robust design" [opened l.1637]: past it, settings are chosen by a measured signal that goes with the variation
  ("gain scheduling" [opened l.1644-1646]), with care that switches "do not create undesirable transients"
  [opened l.1649]; or tuned automatically.
- In the kit: `TRANSFER.md` section 4.5, D15 (b): a change is judged on whole jobs, not on a part's own figures.
- Law carried: none in numbers. As rules: sweep the kit's sizes over the kinds of job they will meet; where no one
  setting serves, choose the setting from a measured property of the job.
- Condition carried: linear models; the kit's "plant" is not one.
- Size carried: none.
- Group: 5
- Competes with, depends on: S3a-41 (the same question measured on agents); `TRANSFER.md` section 5, row 9.
- Opened: robperf l.124, 476, 1637, 1644-1649.

### S3a-53. Partitions, so that one part's exhaustion does not take the rest
- From: `FIELD-KIT-learning.md` A8-042 (D17 mechanism 3).
- In the field: a consumer's resources are split by what they are for (a connection pool per called service): an
  unresponsive service otherwise holds connections until "the consumer can't send requests to any other services"
  [opened azure-bulkhead l.27]; with the split "it only affects the connection pool assigned for that service"
  [opened l.31]. Its cost: "less efficient use of resources" [opened l.59]. No sizes.
- In the kit: `TRANSFER.md` group 5: a share of slots or of the window per area or kind of place.
- Law carried: none in the text. [mine] its cost is the pooling saving given up: ((N - 1) / N)(1 - rho) (S3a-45).
- Condition carried: a failure that holds a resource without releasing it (in the kit: a looping redo, a hung
  check).
- Size carried: [mine] four equal partitions half busy: 37.5 % more capacity for the same mean wait.
- Group: 5
- Competes with, depends on: S3a-45: list (d).
- Opened: azure-bulkhead l.27, 31, 59.

### S3a-54. For every resource: its use, its queue, its errors
- From: `FIELD-KIT-learning.md` A8-044 (D17 mechanism 5).
- In the field: "For every resource, check utilization, saturation, and errors" [opened gregg l.90]; it starts
  from a list of resources (or a diagram with each link's maximum, which can show bottlenecks "before a single
  measurement has been taken" [opened l.121]); what cannot be read is written down as a "known unknown" [opened
  l.196]; use "beyond 70%" can hide bursts in an average [opened l.163]; any queueing and any non-zero error count
  are worth a look [opened l.166]; it "solves about 80% of server issues with 5% of the effort" [opened l.86];
  "the first one you find may be a problem but not the problem" [opened l.174]; caches are left out [opened l.116].
- In the kit: `TRANSFER.md` group 5, point 9. The list [mine]: worker slots, check slots, the landing program, the
  two meter windows, the machine's cores and memory, live cache entries.
- Law carried: none; three questions per resource and the threshold of 70 %.
- Condition carried: averages over an interval longer than the bursts hide them.
- Size carried: [record] the five-hour meter rose 43 points in ten minutes on 8 December: an average over the
  window does not show that.
- Group: 5
- Competes with, depends on: S3a-50.
- Opened: gregg l.86, 90, 116, 121, 163, 166, 174, 196.

### S3b-14. Workers per machine from a fixed table of needs per kind of job: the smaller of two capacities over two needs
- From: `ACC-AR1` AR1-2 (X-094 `S/HalvadeResourceManager.java` 28 to 127; `D/hadoop.rst` 146 to 173).
- In the field: each kind of job has a memory need for a first-phase and a second-phase container, held in a table.
  Containers per node are the smaller of the cores and the memory over the need, at least one; threads per container
  are the cores over the containers. Law: `opt.mapContainersPerNode = Math.min(tmpvcores, Math.max(tmpmem / mmem,1));`
  `opt.mthreads = Math.max(1, tmpvcores/opt.mapContainersPerNode);` `opt.maps =
  Math.max(1,opt.nodes*opt.mapContainersPerNode);`; a need above the node's memory stops the job ("Not enough memory
  available on system"); the second phase starts only when the first is nearly done: `"mapreduce.job.reduce.slowstart
  .completedmaps", "0.99"` [opened]. Conditions: the user may override needs and counts; "the table is fixed per job
  type; the code does not measure a task's real memory" [account]. Sizes: needs of 2, 4, 6, 10, 16 and 32 GB by kind
  of job [account]; the task's own process gets 40 % of its container, 80 % in the joining job, the rest left to the
  programs it starts [opened]; the documentation's node has 128 GB and 24 cores [account].
- In the kit: this is R3 with two resources. A rule the kit could follow: workers at once = the smaller of the count
  the platform starts (Q1) and the meter's rate over the spend rate of that kind of worker, from a table of spend
  per kind of worker fixed before the run.
- Law carried: w = max(1, min(C1 / n1, C2 / n2)). C1: cores, the platform's count; C2: memory, tokens a minute the
  window sustains; n1, n2: the kind of worker's need of each. The hold on the second phase carries as: checks and
  landing are not started in force until nearly all writing of the round is done.
- Condition carried: met: both capacities are numbers a program can hold. Broken, as in the field: the table is not
  measured; for coding workers the spend per worker is not known (Q6, Q7).
- Size carried: the record's own figures give about four (0.17 M a minute over 45 K a minute, lines 316 to 319)
  [record]. The field adds the form of the table and nothing to the number.
- Group: 5 (point 3, the rate set at the limiting resource). Also new: how the kit's sizes are computed.
- Competes with, depends on: S2-20 (named resources with limits); S2-31 (needs learned from the first tasks); the
  record's section 5, row 9 (sizes recomputed or held constant). S3b-1 depends on it.
- Opened: `S/HalvadeResourceManager.java` 70 to 120.

### S3b-19. A task queue with slots per worker: a task stays unacknowledged until its whole outcome exists, and a lost worker's tasks go back
- From: `ACC-AR2` AR2-3 (X-095 `brokers/rabbitmq/tasks.py` 48 to 277, 286 to 407; `brokers/rabbitmq/defaults.py` 16 to
  35), AR2-5 (`brokers/zeromq/queue.py` 23 to 272), AR2-6 (`brokers/zeromq/server.py` 35 to 48, 288 to 376, 495 to
  649).
- In the field: task messages are persistent. A worker declares how many unacknowledged tasks it may hold, and is
  handed tasks only below that: "a worker declares a prefetch count when it subscribes and is only handed further
  tasks while its dispatched-but-unacknowledged count stays below it" (`return self._worker_load.get(identity, 0) <
  prefetch`) [opened]. A task's outcome is a future, and the message is acknowledged only when that outcome is done
  ("Rely on the done callback to signal the end of processing") [opened]; for a process task the outcome is the
  whole run, so one slot is held for the life of the process [account]. A cancelled outcome is requeued, "so it is
  not left unacknowledged (which would consume a prefetch slot and leave the sender hanging)"; a message that cannot
  be decoded is dropped [account]. Law: states pending, processing, finished, requeued; requeue only from the first
  two [opened]. The same queue without a broker product: each task one file `{timestamp}_{task_id}.json`; a folder of
  pending and a folder of processing; a push writes a temporary file and renames it; a pop moves the file; an
  acknowledgement deletes it; a refusal puts it at the front; and on start "Processing tasks are moved back to
  pending (crash recovery)" [opened]. Its server answers the sender as soon as the task is stored; finds a dead
  worker by heartbeat and by probing every worker that holds tasks; requeues that worker's tasks; refuses an
  acknowledgement from a worker that does not own the task [account]. Sizes: 200 slots per worker by default; a task
  leaves the queue after 7 days; connection heartbeat 600 s in the one broker (the papers' "two consecutive missed
  heartbeats" is the broker's rule; the code sets only the interval); heartbeat 2.0 s and timeout 6.0 s in the
  other; file names carry microseconds "for uniqueness" [account; the last opened].
- In the kit: the queue is the ledger's rows of places; a worker's slots are the places one dispatcher process drives
  at once; a place is "in processing" until its result has landed. A rule the kit could follow: two folders and a
  rename; a place whose holder is gone goes back to the front of pending by a program's act at start and on a missed
  heartbeat.
- Law carried: hand out while load(worker) < slots(worker); acknowledge at the outcome and not at the hand-out; on
  loss, processing returns to pending. What becomes what: prefetch, the bound on places in work per dispatcher (the
  record's group 7, point 5 fixes one such flow). The file form needs one atomic act, the rename (as the record has
  it of C3's code, line 1158).
- Condition carried: met: v2's claims, leases and generations are this (record section 7, row 5). Its price is
  delivery more than once: a task requeued after its worker had in fact finished comes a second time, and S3b-20 is
  what absorbs that. Not known: nothing here.
- Size carried: [mine] a lost holder is noticed after 6 s in the one broker and on a 600 s beat in the other; the
  record's figure from C3 is 300 s of silence. In the kit a one-request worker that is lost is known by its
  process's exit or by its time limit (S3b-47), so a heartbeat is needed only towards a held session.
- Group: 5 (the dispatcher). Also 8 and 10 (how one item is taken by one worker).
- Competes with, depends on: S2-34 (a lost worker's task returns to the queue); S5b-35 (a file as the lock); the
  record's group 5, point 1 (one dispatcher program holds at the kit's rate). Depends on S3b-18 and S3b-20.
- Opened: `brokers/rabbitmq/tasks.py` 296 to 334; `brokers/zeromq/queue.py` 55 to 80; `brokers/zeromq/server.py` 631
  to 642.

### S3b-23. A passing failure is retried with doubling waits and then the work is paused with its state, not failed; a stop takes effect between steps
- From: `ACC-AR2` AR2-9 (X-095 `engine/processes/generic/process.py` 1096 to 1220, 1310 to 1365), AR2-11
  (`engine/utils.py` 241 to 289; `engine/processes/calcjobs/tasks.py` 88 to 118, 306 to 313, 391 to 409).
- In the field: every remote operation is wrapped in a retry: "If an exception is caught, the function will await a
  `asyncio.sleep` with a time interval equal to the `initial_interval` multiplied by `2 ** (N - 1)` where `N` is the
  number of excepted calls"; at the last attempt the exception is raised again [opened]. That exception is turned
  into a pause of the process, with its checkpoint saved, not into a failure [account]. Not retried: cancellations,
  and an error that "is not transient so we circumvent the exponential backoff"; a retried download starts in a
  fresh temporary folder, since "A retry into a partial directory can nest the complete download beneath stale
  files" [account]. Steps run one at a time ("synchronously with steps in its own process, and asynchronously with
  steps in other processes"); a pause asked for during a step sets an interruption that takes effect at the state,
  and a play before then cancels it [account]. Sizes: first wait 20 s and 5 attempts from the configuration; the
  function's own defaults 10.0 s and 5 [opened]. With 20 s and 5 attempts there are four waits, 20, 40, 80 and 160
  s, 300 s in all before the pause [the account's sum; it follows from the lines opened].
- In the kit: the passing failures are the platform's refusals (a rate limit, an overloaded service, a lost
  connection). A rule the kit could follow: they are retried on their own counter with doubling waits, apart from a
  place's tries at its check; after the last the place is paused with its state in the ledger; a failure that is not
  passing skips the waits; a retry starts from a clean copy.
- Law carried: w_N = w_1 x 2^(N - 1); time to the pause = w_1 x (2^(n - 1) - 1) for n attempts. Two classes of
  failure with two paths. No counterpart for one case: a spent token window opens again at its reset, hours away, and
  not within any such ladder; for that case the pause is the whole mechanism [mine].
- Condition carried: met: a program can tell the classes apart by the kind of error the platform returns (those
  pages are S4a's and S4b's, not read here). Not known: w_1 for this platform.
- Size carried: 300 s to the pause at the configured defaults, 150 s at the function's [mine]. A stop of a
  one-request worker takes effect within one request's time (Q13).
- Group: 5 (overload). Also 7, and new: running unattended.
- Competes with, depends on: S2-30 (the retry ladder); the record's group 3, point 4 (few tries at a check: another
  counter) and its section 5, row 8 (the first move under overload); S5b-15. Depends on S3b-21.
- Opened: `engine/utils.py` 241 to 289.

### S3b-26. A parent waits by event with a slow poll behind it; results keep the order of asking; the next step is released when all are in
- From: `ACC-AR2` AR2-15 (X-095 `engine/runners.py` 322 to 381), AR2-16 (`engine/processes/workchains/workchain.py`
  163 to 375; `awaitable.py` 19 to 68), AR2-22 (`engine/processes/graphs/run.py` 9, 196 to 420; read in part).
- In the field: to learn of a child's end the parent subscribes to the broadcasts of its terminal states, and "As a
  fail-safe, a polling-mechanism is used to check the state of the process, should the broadcast message be missed
  by the subscriber, in order to prevent the caller to wait indefinitely"; the callback is wrapped to run once only;
  the poll re-arms itself every interval until the record is terminal [opened]. This differs from the 2020 paper's
  "without the need to periodically poll" as S5b-15 carries it: the code keeps both. A step that starts children
  puts a placeholder for each into the context at the place where its value will go, so that a list keeps the order
  of asking "since ... the awaitables will not necessarily be resolved in the order in which they are added"; the
  step returns a wait if any placeholder exists; the chain resumes "when `self._awaitables` is empty"; after a
  reload from a checkpoint the pending ones are registered again [account]. A newer kind of process holds a graph
  fixed before the run and starts every step whose predecessors are done (`graph.predecessors(step_id) <= done`),
  "Each productive pass starts at least one previously undispatched step"; only the progress is checkpointed, not
  the graph or the inputs, with a version that has to match on reload [account]. Sizes: poll interval 60 s by
  default [account].
- In the kit: the dispatcher waits on its workers by their ending, with a slow timer behind; results fill slots
  fixed at hand-out; a step starts when all it depends on is done. A rule the kit could follow: any text put
  together from several workers' results is put together in the order of hand-out, never in the order of finishing.
- Law carried: wait = event or poll(I), the callback once; result i goes to slot i; ready(step) if and only if its
  predecessors are all in done. [mine] The slot rule has a use in the kit that the field does not have: text
  assembled in the order of finishing differs from run to run, and a prefix that differs in one token is not read
  from the cache (Q4); fixed slots keep it equal.
- Condition carried: met. The record's own note stands beside it: a waiting session re-reads its window at each wake
  (lines 1232 to 1233), so a poll made by a session costs a window each time and a poll made by a program costs
  none.
- Size carried: with the event lost, the delay is at most one interval, 60 s in the field.
- Group: 5. Also 8, 6, and new: the job's description kept apart from its running (progress kept apart from the
  graph).
- Competes with, depends on: S2-27 (a waiting parent holds no slot and does not poll); S5b-15; S2-1 (a gather that
  keeps the input's order); S2-3 (release by inputs); S3b-43 (replies returned in the order of the calls). Depends
  on S3b-21.
- Opened: `engine/runners.py` 322 to 381.

### S4a-6. The limits a run carries, and what happens at them
- From: `ACC-P43`: P43-4 (`E\plugins_mods_api.md`:353-362), P43-5 (:364-376). `ACC-P42`: P42-13
  (`E\hooks-guide.md`:84-207). `ACC-O7a`: O7a-63 (H:3035-3061), O7a-57 (H:2644-2735).
- In the field: in a `claude -p` run or an Agent SDK session a mod's call is refused with a reason at a limit.
  `--max-turns`: "turns from your mod's prompts and from subagents it spawns count"; "If the run takes another prompt
  ... the turn count resets". `--max-budget-usd`: "The limit applies to the run's total cost so far. That total keeps
  adding up when the run takes another prompt, so a retry returns the same reason". "the host has ended its input":
  final (:359-361). A mod that submits a prompt at the end of every turn runs "until you stop it yourself"; with a
  limit "the mod's next prompt is refused instead of starting a turn, and the run ends" (:366-374) [opened]. A turn
  ended by an API error fires `StopFailure` with `error` `rate_limit`, `billing_error`, `server_error` (also for an
  HTTP 529) and others; nothing can be decided there (O7a-63). At a usage limit the notifications are
  `quota_auto_resume_fired` (the task continues "at the reset or sooner"), `quota_auto_resume_stale` (the computer
  slept more than about 30 minutes: it waits for a key press) and `quota_auto_resume_disabled` (the reset "more than
  24 hours away", or "the continued task kept hitting the limit") (P42-13, O7a-57) [account].
- In the kit: group 5, points 4 and 6 (the back-off from a hard limit; what is given up in order), and this
  repository's rule of an agreed cap [record, CLAUDE.md rule 5]. As a rule: a headless run carries a cap the platform
  itself holds, in turns; the cap in tokens is the kit's own to count (S4a-7).
- Law carried: the platform's caps are in turns and in money, not in tokens or meter points. At a cap, new work is
  refused with a named reason and the run ends; the turn cap is renewed by every outside prompt and the money cap
  never. The plan's own limit has no cap in front of it: it is signalled after it is crossed (`rate_limit`, the
  quota notices).
- Condition carried: `-p` and SDK runs only. Floors: a mod's prompts refused at the limit from v2.1.299, subagent
  turns counted from v2.1.304; on earlier versions "the run can go past the limit". For group 5's back-off the
  signals exist; how late they are is not stated.
- Size carried: the example `--max-turns 5`; about 30 minutes; 24 hours.
- Group: 5.
- Competes with, depends on: S4a-30 (a loop held open by a Stop hook has no cap of its own once tools are called);
  S4a-33 (what is refused after a person's stop).
- Opened: `E\plugins_mods_api.md`:353-376.

### S4a-9. Who decides what runs next: a model turn by turn, or a script
- From: `ACC-P42`: P42-6 (`E\features-overview.md`:44-45, 144-155), P42-41 (`E\plugins_components.md`:147-164).
- In the field: "With subagents, Claude decides turn by turn what runs next. In a workflow, the script decides."
  Dynamic workflows "are scripts Claude writes that run many subagents in the background and return one result";
  they are for a job that "outgrows a handful of subagents" or where "you want the findings cross-checked before
  you see them" (features-overview:146-153). A workflow file is "a `meta` block, then a script body that orchestrates
  several subagents": in the example one `agent(...)` call with a JSON `schema` returns a list of files, then
  `pipeline(found.files, file => agent(..., { label: file }))` runs one agent per file, and the script returns
  `audits.filter(Boolean)` (components:147-164) [both opened].
- In the kit: group 5, point 2 ("The centre that does bind is one made of model turns") and group 1, point 2 (a
  program's cut). The platform's form in which a program hands out the pieces: one call lists them in a fixed
  schema, and a loop starts one worker for each.
- Law carried: inside a workflow no model turn is spent on deciding what runs next, where a lead that starts
  subagents spends one turn per decision, each re-reading the lead's window (R1) [mine]. A `schema` makes a worker's
  return a fixed form that a program reads: the record's facts "come from programs" (group 8, point 6).
- Condition carried: a workflow's agent is a subagent (session kind, n requests each). The page on workflows itself
  (their width, their limits, how a result returns) is not in this group's texts: the record's "16 workflow agents
  by default" (Q1) is not from these accounts.
- Size carried: none ("a handful" is not a number).
- Group: 5.
- Competes with, depends on: S4a-1 (a program that sends single requests itself) for the same place, the hand-out;
  S4a-32 (a timer in a mod as the program that decides).
- Opened: `E\features-overview.md`:144-155; `E\plugins_components.md`:147-164.

### S4a-31. The gate before every turn, including turns no person typed
- From: `ACC-O7a`: O7a-33 (H:1523-1607). `ACC-P43`: P43-23 (`E\plugins_mods_events.md`:263-309). `ACC-P42`: P42-81
  (`E\plugins_mods_api.md`:263-265).
- In the field: the event before a prompt also fires for "a session-scoped scheduled task firing, including a
  `/loop` iteration", "a background subagent reporting back to the session that started it" and "a message another
  session sends to your main conversation". "Because this hook runs before every prompt and blocks model processing
  until it completes, a stuck hook stalls the session"; its default timeout is 30 seconds, after which "The prompt
  still reaches Claude without that context". A block's reason is "shown to the user" and "Not added to context"
  (O7a-33). In a mod the same point can rewrite, add to or drop a prompt (P43-23), and a prompt a background job
  submits passes it too (P42-81) [account].
- In the kit: group 5, point 7 ("Under overload, stop starting first") and point 3 (starts pulled by the free
  capacity of the bottleneck): the place where a program can refuse to start a turn of a session-kind worker,
  whoever asked for it.
- Law carried: a turn that starts is at least one request that re-reads the window (R1); a turn refused here costs
  no tokens. The gate sees wake-ups as well as prompts: the returns of background workers, timers, messages.
- Condition carried: it opens on a timeout; a refused wake-up is not told to the model.
- Size carried: 30 seconds.
- Group: 5.
- Competes with, depends on: row 8 of the record's section 5 (the first move under overload); S4a-32, S4a-33.
- Opened: account only.

---

### S4a-32. Work between events: timers, a prompt held until the session is idle, background commands that wake the model
- From: `ACC-P42`: P42-79 (`E\plugins_mods_api.md`:192-213, 267-269), P42-81 (:263-265), P42-43
  (`E\plugins_components.md`:110-120, 534-559), P42-67 (`E\plugins_manifest-reference.md`:360-390), P42-13
  (`E\hooks-guide.md`:84-207). `ACC-O7a`: O7a-7 (H:449-501), O7a-57 (H:2644-2735), O7a-T12 (H:4261-4369).
- In the field: "Work that outlives one event ... runs on a timer you start from `session.start`"; "The timer's
  callback runs outside any event, so it keeps running between turns and doesn't start one. If the callback throws,
  the error goes to the debug log and the timer runs again at the next interval"; "Timers stop after the module
  reloads" (P42-79). A submitted prompt "waits until the session is idle and then starts a new turn" (P42-81). "A
  monitor is a shell command that runs in the background for the whole session. What it prints reaches Claude as
  notifications, so Claude can react to a log or a status change without being asked to watch it"; it starts at
  session start or the first time a named skill runs, and not in a `-p` run (P42-43, P42-67) [account]. A
  background hook's result waits for the next turn; "an `asyncRewake` hook that exits with code 2 wakes Claude
  immediately even when the session is idle" (H:4367) [opened]. The platform's own idle marks: about 60 seconds
  after the model finished with nothing typed; about 6 seconds for an unanswered permission prompt (P42-13, O7a-57).
- In the kit: group 5 (the record's A9: "a parent waits by events, not polling"; the dispatcher is a program) and
  group 2, point 4 (a reserve that "fires by itself").
- Law carried: a watch kept by a program costs no tokens; a watch kept by a model costs a turn per look, each
  re-reading its window (R1) [mine]. With these forms a session is woken only when the watched thing has happened:
  a line printed, an exit code of 2, a timer's test turned true. The lap rule of group 2 (a second start when the
  first has not delivered within its lap) can be a timer's callback: no model decides it.
- Condition carried: a timer dies with a reload of its module and its errors go only to the debug log; a monitor
  does not run headless; after a person's stop all of these are held or dropped (S4a-33).
- Size carried: the page's interval of 60,000 ms; about 60 and about 6 seconds.
- Group: 5.
- Competes with, depends on: a session that looks again by itself at intervals: list (d), 9; S4a-31.
- Opened: H:4261-4369.

### S4a-33. After a person stops a turn: new work is refused until the next input, and nothing queues it
- From: `ACC-P42`: P42-82 (`E\plugins_mods_api.md`:271-282), P42-31 (`E\hooks-guide.md`:948-963). `ACC-P43`: P43-1
  (`E\plugins_mods_api.md`:271-322), P43-2 (:324-337), P43-3 (:339-351). `ACC-O7a`: O7a-51 (H:2350-2371).
- In the field: after a stop, "calls that start new work in the session are refused until the user's next input ...
  nothing queues or repeats them for you" (P43-1, P42-82). By kind: a submitted prompt is dropped; a subagent start
  "starts no subagent"; a message to a finished subagent is not delivered, while "A subagent that's still running
  receives the message"; a background command, a monitor, a schedule are not started (P43-2). Of what was already
  under way: a queued prompt is dropped; a one-time job due in the gap "runs after that input"; a recurring one
  "loses that run and keeps its schedule"; a monitor "keeps running, and Claude Code drops the events the monitor
  raises"; a resumed subagent's finish notice waits (P43-3). A refused call is made again by the mod itself, from
  the turn-complete hook, and only for the two named reasons; the pending value is emptied first "so that a second
  run of this hook doesn't submit the same text" (P43-1). The finish hooks "don't fire on user interrupts" (P42-31);
  hooks on a result that finished as the turn was ended "have 10 seconds to finish" (O7a-51) [all account].
- In the kit: group 5, point 7 (stop starting first) and group 2's "once and only once": the platform's own rule for
  a person's stop, applied to everything a program of the kit starts in that session.
- Law carried: after a stop a session accepts no start from a program until a person speaks; what runs goes on;
  signals raised in the gap are lost (a monitor's) or held (a finish notice); nothing is replayed. A program that
  keeps its own list of what was refused loses nothing; one that leans on the platform's queue loses the dropped
  prompts and one run of each recurring job [mine].
- Condition carried: v2.1.304 or later; stated for the session that was stopped.
- Size carried: 10 seconds.
- Group: 5.
- Competes with, depends on: row 3 of the record's section 5 (work found while working: added at once, or held);
  S4a-32.
- Opened: account only.

### S4b-7. Width is a rate: the limits that count workers and the limits that count tokens
- From: `ACC-O7c`: O7c-78 (`sub-agents.md` lines 1111 to 1122), O7c-72 (lines 1086 to 1109), O7c-41
  (`claude-projects.md` lines 497 to 521, 582 to 590). `ACC-O7b`: O7b-58 (`agent-view.md` lines 1036 to 1042).
  `ACC-O7d`: O7d-24 (`costs.md` lines 129 to 229), O7d-25 (lines 200 to 219), O7d-26 (lines 231 to 241).
- In the field: **Counts.** "By default, when 20 subagents are running in a session, spawning another with the
  Agent tool fails with `Concurrent subagent limit reached`, and the error tells Claude not to retry. Spawning
  succeeds again when the running count drops below the limit"; the limit is settable "to any positive whole
  number"; sessions with ultracode are exempt; a `/subtask` fork "takes a slot while it runs and is never blocked
  by the limit"; a resume "takes a fresh slot without checking the limit, so resumes can push the running count
  past it"; workflow agents and teammates "follow their own limits"; "There's no limit on the total number of
  subagents Claude can spawn over a session" (lines 1113 to 1122) [opened]. Depth: "up to three layers below the
  main conversation"; at the limit a subagent "does its delegated work itself and returns one summary"; settable,
  `1` turns nesting off (lines 1088 to 1105) [opened]. **Tokens.** "running ten agents in parallel uses quota
  roughly ten times as fast as running one" (O7b-58) [account]. The allowance "resets on a rolling five-hour window
  and a weekly window", is shared with the chat products and is sized by seat tier (O7d-24) [account]. The session
  or weekly limit is "shared across all models, so the developer can't restore access by switching models"; after
  a model-specific limit ("Opus limit", "Sonnet limit") "switching to a model outside that family ... does keep
  the developer working" (`costs.md` line 235) [opened]. At the limit: "A thread that stops at your plan's limit
  waits and by default continues on its own when the limit resets. Its work then counts against your next usage
  window" (`claude-projects.md` line 499) [opened]. **For organisations on the API:** recommended tokens a minute
  per user fall with size, from 200k to 300k at 1 to 5 users down to 10k to 15k at 500 and more, "because fewer
  users tend to use Claude Code concurrently in larger organizations"; the limit is the organisation's, so one user
  "can temporarily consume more than their calculated share when others aren't actively using the service";
  "unusually high concurrent usage ... may need more TPM per user" (O7d-25) [account].
- In the kit: R3, Q1 and Q2 in the documentation's words, and group 5, point 3 (the rate is set at the
  bottleneck).
- Law carried: workers at once <= the smaller of (the count limit) and (the token rate / the tokens one worker
  spends a minute). The count limits (20 at once, 3 deep) are settings: a choice. The token rate is the plan's.
  There are two meters of it, one shared by all models and one per model family: group 6, 1 (b)'s "each strength
  has its supply of tokens in a window" is confirmed in structure. The sizing table's law rests on users who are
  seldom active together; the kit's workers are all active together, so the table's premise is reversed for it
  [mine].
- Condition carried: met: at the default the count does not bind before tokens (R3 concluded the same; the page's
  "ten times as fast" is the same law). Cannot be known yet: the size of either window and of the family limits
  (these pages publish none); whether a bare completion (S4b-2) counts against the 20, being no spawn by the Agent
  tool [mine].
- Size carried: 20 at once, per session, and 3 layers, both by default. The table's highest figure, 200k to 300k
  tokens a minute for one user, is of the order of R3's 0.17 M a minute sustained by one window; one is a
  recommendation for API organisations and the other a bound measured on a plan here, and no text ties them.
- Group: 5.
- Competes with, depends on: the platform's default at the limit (wait, then continue into the next window)
  against the record's group 5, point 6 (a list of what is given up before the limit): list (d), 13. Depends on
  S4b-38 (reading the meter).
- Opened: `sub-agents.md` lines 1086 to 1122; `costs.md` lines 231 to 241; `claude-projects.md` lines 497 to 521.

---

### S4b-9. Starts shifted so that many do not arrive together; the one interval that follows the cache's life
- From: `ACC-O7b`: O7b-10 (`scheduled-tasks.md` lines 182 to 209).
- In the field: "If every session's tasks ran exactly on schedule, many of them would call the API at the same
  moment, so Claude Code shifts each task's run time" (line 184) [opened]. **Law:** "Unless it runs every five
  minutes, a recurring task starts each run late by up to half the gap to the next run, and by at most 30
  minutes"; a task with equal gaps "runs the same number of minutes late every time"; a one-shot on the hour or
  half hour "runs up to 90 seconds early", and one at any other minute is not shifted (lines 190 to 209) [opened].
  **The exception:** "a task written `*/5 * * * *` isn't delayed. A run exactly five minutes after the last one
  would start after a five-minute prompt cache had expired, so each run starts 15 seconds sooner": "4 minutes 45
  seconds after the previous run" (lines 194 to 200) [opened]. **Sizes:** late by 0 to 5 minutes at a period of
  10, 0 to 15 at 30, 0 to 30 at an hour or more.
- In the kit: two rules. (a) The record's C3 ("arrivals are spread by a random 3 to 10 seconds"): the platform
  does the same to its own clocks, with a spread in proportion to the period. (b) A repeat interval set from the
  cache's life: T_L less a margin.
- Law carried: (a) each of N tasks of one period gets a fixed shift between 0 and the smaller of half the gap and
  30 minutes; N arrivals at one instant become N spread over that span; the price is a mean delay of half the
  span. In the kit: N starts released together are spread over a span, at the same price. (b) the interval is T_L
  less a margin; the platform's margin is 15 seconds in 300, 5 %.
- Condition carried: (a) matters only where arrivals together are refused or slowed; whether the plan refuses a
  burst is not in these pages (S4b-7's table gives requests a minute for API organisations only): cannot be known
  yet. (b) is met wherever a prefix is to be kept alive by reads (S4b-8).
- Size carried: for a prefix on the five-minute life, one read every 285 seconds is 12.6 reads an hour, each
  r x P [mine].
- Group: 5.
- Competes with, depends on: group 2's lap rule, which also sets when a start is released; S4b-8's break-even.
- Opened: `scheduled-tasks.md` lines 176 to 215.

### S4b-25. Waiting by event, waking by clock: what each kind of wake costs
- From: `ACC-O7b`: O7b-1 (`scheduled-tasks.md` lines 5 to 38), O7b-3 (lines 57 to 67), O7b-4 (lines 69 to 85),
  O7b-5 (lines 87 to 125), O7b-6 (lines 127 to 138), O7b-7 (lines 140 to 152), O7b-8 (lines 154 to 174), O7b-9
  (lines 176 to 180), O7b-14 (lines 238 to 254), O7b-20 (`agent-view.md` line 156). `ACC-O7c`: O7c-69
  (`sub-agents.md` lines 781 to 865), O7c-71 (lines 940 to 995). `ACC-O7d`: O7d-40 (`headless.md` lines 75 to 92),
  O7d-74 (`cross-session-messaging.md` lines 80 to 107), O7d-79 (lines 239 to 268).
- In the field: **By clock.** "The scheduler checks every second for due tasks and enqueues them at low priority.
  A scheduled prompt fires between your turns, not while Claude is mid-response" (`scheduled-tasks.md` line 178)
  [opened]. "No catch-up for missed fires ... it fires once when Claude becomes idle, not once per missed
  interval" (O7b-14). Three places a clock can run (cloud, desktop, the session); the shortest interval in a
  session is one minute, with seconds rounded up and odd intervals rounded to a clean step (O7b-1, O7b-3). A
  self-paced loop picks each wait "between one minute and one hour" from what it saw, and "can also stop when an
  iteration ends without Claude scheduling the next one" (O7b-4, O7b-6). A one-off fire deletes itself (O7b-7). 50
  tasks a session (O7b-8). With no prompt, a loop works a fixed order: unfinished work, then the branch's pull
  request, then clean-up passes (O7b-5). Each firing is a turn "sending your full context each time" (`costs.md`
  line 390) [opened]. **By event.** A monitor "runs a background script and streams each output line back, which
  avoids polling altogether and is often more token-efficient and responsive than re-running a prompt on an
  interval" (O7b-4). "A background subagent's results reach Claude as a completion notification in a later turn"
  (O7c-71). A notice when another session next goes idle: "Claude Code subscribes without starting a turn or
  spending tokens in the watched session"; dropped after 12 hours; "Only the Claude in your main conversation can
  subscribe, and only to your sessions on this machine" (`cross-session-messaging.md` lines 92 to 107) [opened].
  Hook events at a subagent's start and stop (O7c-69); a notification hook when a background session needs input
  or finishes, only while agent view is open (O7b-20); a hook or command can post to its own session's inbox
  (O7d-79). **A bound on waiting:** a finished `-p` run stops what is still running "after 10 minutes of
  continuous idle waiting by default and drops its partial result"; a monitor's watch "times out five minutes
  after Claude starts it" (`headless.md` lines 79 to 85) [opened]. Unmarked statements [account].
- In the kit: the record's A9 ("a parent waits by events, not polling"; "a waiting session re-reads its window at
  each wake") and group 5.
- Law carried: waiting by clock, with period t, for a thing that comes after a time T costs (T / t) wakes of one
  window W each, at weight r while t < T_L and written again when t > T_L; waiting by event costs one wake
  [mine]. For a centre that is a program a wake costs no tokens (S4b-26).
- Condition carried: an event exists for: a subagent's end; a session going idle (same machine, main conversation
  only); a line of a script's output; a message. None exists for the plan's meter crossing a line: a program has
  to read it (S4b-38). A chain of self-set wakes ends without a sign if one iteration sets none.
- Size carried: for illustration, W = 200 K, T = 1 hour, t = 5 minutes: 12 wakes, 2.4 M tokens through the window,
  against 0.2 M for one event.
- Group: 5.
- Competes with, depends on: list (d), 8. S4b-9 (the period that follows the cache's life).
- Opened: `scheduled-tasks.md` lines 176 to 215; `headless.md` lines 75 to 92; `cross-session-messaging.md` lines
  80 to 107; `costs.md` lines 384 to 398.

---

### S4b-26. A program inside the session that spends no tokens: timers, surfaces, a prompt when idle
- From: `ACC-O7d`: O7d-6 (`api.md` lines 188 to 209, 263 to 265), O7d-7 (lines 211 to 257), O7d-8 (lines 259 to
  261), O7d-13 (lines 412 to 433).
- In the field: "The timer's callback runs outside any event, so it keeps running between turns and doesn't start
  one" (O7d-6). Four surfaces show a result "without starting a turn", one of them a transcript line "that Claude
  doesn't read" (O7d-7). `$.prompt.submit` "waits until the session is idle and then starts a new turn" (O7d-8).
  All [account]. What such a program can reach: files; processes ("uses no shell"; a time-out "30 seconds by
  default"); HTTP; "A JSON key-value store of your plugin's own, kept between local sessions on the same machine";
  the transcript; and `usage()`, which "returns context window use and plan limits" (`api.md` lines 414 to 433)
  [opened]. It can send requests to a model (S4b-2).
- In the kit: group 5, point 1: "One dispatcher program holds at any width the meter allows." The mods interface
  is a place inside the platform where such a program can live: it has a clock, a store, the meter's reading, the
  model call, and a way to start a model's turn only when one is wanted.
- Law carried: what the program decides costs no tokens; only the completions it sends and the turns it starts
  do.
- Condition carried: the module has "no Node.js APIs, no timer globals such as `setTimeout`, and no network or
  file access of its own"; each of its calls "is itself an event" that an earlier mod "can observe, rewrite, or
  refuse" (lines 414, 435) [opened]; "Timers stop after the module reloads" (O7d-6). Cannot be known yet: the time
  limit of a hook and the limits of each call (a reference page not in these accounts); whether the built-in guard
  lets an own mod do all of this (S4a's pages).
- Size carried: 30 seconds for a process call. Nothing else.
- Group: 5.
- Competes with, depends on: S4b-27 and S4b-28 for the place of the centre: list (d), 9.
- Opened: `api.md` lines 412 to 440.

### S4b-27. A program outside: starting, reading and stopping whole sessions
- From: `ACC-O7b`: O7b-19 (`agent-view.md` lines 129 to 154), O7b-36 (lines 514 to 572), O7b-37 (lines 574 to
  586), O7b-47 (lines 784 to 805), O7b-48 (lines 807 to 837), O7b-50 (lines 873 to 892). `ACC-O7c`: O7c-26
  (`claude-projects.md` lines 203 to 223), O7c-51 (`sub-agents.md` lines 181 to 227).
- In the field: `claude --bg "<prompt>"` starts a background session and prints its id; with `--agent`, `--model`,
  `--name`; refused together with `-p` (O7b-36). By id: stop, restart, remove, read the log (O7b-47). "`claude
  agents --json` is the supported way to read session state from outside Claude Code, for example from a status
  bar, a scheduler, or another Claude session that supervises background work. Poll `claude agents --json
  --all`"; states `working`, `blocked`, `done`, `failed`, `stopped`; "`blocked` always means the session needs
  something from you before it can continue"; "The files under `~/.claude/jobs/<id>/` are not a stable
  interface"; a session that reports progress in its own words writes "a file of its own, for example under
  `$CLAUDE_JOB_DIR/tmp`" (`agent-view.md` lines 824 to 837) [opened]. Six states by colour and three facts of the
  process by shape for a person (O7b-19); the scratch directory is per session, so that commands write there
  "without colliding with parallel sessions" (O7b-50). A shell job runs "the command in place of Claude, so no
  model is invoked"; its output is kept in memory about five minutes after it exits (O7b-37). Kinds of worker can
  be passed as JSON for one run and "aren't saved to disk" (O7c-51). A project's own states: ready for review,
  waiting on you, working, landing, idle, resolved (by itself "after a week with no activity") (O7c-26).
  Unmarked statements [account].
- In the kit: v2's dispatcher (part 5) as a process outside the platform, and Q1's test ("start n one-request
  workers from an outside process and count refusals").
- Law carried: an outside program reads state by polling a command. No event reaches it except through hooks
  (S4b-25).
- Condition carried: what is started this way is a whole session (S4b-6), not a request. The states are five, and
  one of them (`blocked`) is the line's stop.
- Size carried: about five minutes of kept output for a shell job.
- Group: 5.
- Competes with, depends on: S4b-26: list (d), 9.
- Opened: `agent-view.md` lines 824 to 859.

### S4b-28. A centre made of model turns: what it sees, how it routes, what it cannot hold
- From: `ACC-O7c`: O7c-18 (`claude-projects.md` lines 57 to 74), O7c-19, O7c-24 (lines 179 to 191), O7c-28 (line
  241), O7c-29 (lines 243 to 256), O7c-70 (`sub-agents.md` lines 869 to 938), O7c-72 (lines 1086 to 1109).
- In the field: the project's conversation "takes what you send, decides what becomes a thread, and keeps track
  of every thread it started. It sees what threads report back, not every step they take" (O7c-18); it works "from
  recent messages, recent threads, and project memory rather than its full history" (O7c-28). Routing is its
  judgment: "New work goes to a new thread or to a thread already working in that area" (O7c-24). Its limits are
  instructions: "They're instructions Claude keeps to, not enforced settings, so a thread limit you give this way
  isn't a hard cap" (O7c-29). Delegation to a subagent is a match the model makes between a task and a
  `description`; naming a subagent in words leaves it to Claude "whether to delegate" (O7c-70). All [account]. Its
  own cost: "Claude uses tokens of its own reading what threads report and deciding what to do next"
  (`claude-projects.md` line 510) [opened]. A subagent that spawns others "waits for each nested subagent's
  report", and "only the top-level subagent's summary returns" (`sub-agents.md` lines 1090 to 1092) [opened].
- In the kit: group 5, point 2: "The centre that does bind is one made of model turns".
- Law carried: every decision of such a centre costs a turn over its window; every report it reads is added to
  that window (S4b-37); a rule given to it holds as far as the model keeps it.
- Condition carried: the record takes this centre off the default path; the platform's product keeps it on. Its
  share of a project's tokens is shown per project (S4b-38); no figure is in the pages.
- Size carried: none.
- Group: 5.
- Competes with, depends on: S4b-26, S4b-27: list (d), 9. S4b-32 (the strengths of a rule).
- Opened: `claude-projects.md` lines 503 to 513; `sub-agents.md` lines 1086 to 1109.

### S4b-35. Hard stops: turns, spend, waiting time, a life for every loop
- From: `ACC-O7b`: O7b-11 (`scheduled-tasks.md` lines 211 to 215). `ACC-O7c`: O7c-39 (`claude-projects.md` lines
  417 to 425), O7c-45 (lines 569 to 612), O7c-54. `ACC-O7d`: O7d-9 (`api.md` lines 267 to 347), O7d-10 (lines 349
  to 358), O7d-11 (lines 360 to 372), O7d-40, O7d-43 (`headless.md` lines 107 to 116).
- In the field: of a subagent's cap on turns: "When the subagent reaches the limit, Claude Code returns its output
  marked as partial, and Claude can resume it to continue" (`sub-agents.md` line 304) [opened]. In a headless run
  the turn cap counts a mod's prompts and its subagents' turns and resets when a new prompt comes; the spend cap
  "applies to the run's total cost so far ... so a retry returns the same reason" (O7d-10); without either, a run
  that prompts itself "goes on until you stop it yourself" (O7d-11). A thread at its turn cap says so and goes on
  when sent a message (O7c-45). "Recurring tasks automatically expire 30 days after creation ... This bounds how
  long a forgotten loop can run" (`scheduled-tasks.md` line 213) [opened]. After a person's interrupt, "calls that
  start new work in the session are refused until the user's next input", and "nothing queues or repeats them"
  (O7d-9). A terminate signal leaves the turn unfinished with no result; an interrupt ends it (O7d-43). A pause
  "interrupts the project conversation and every running cloud thread, and blocks new threads, scheduled task
  runs, and messages" (O7c-39). At the spend cap background work is stopped, not waited for (`headless.md` line
  90) [opened]. Unmarked statements [account].
- In the kit: group 3, point 4 (few tries, then discard); group 5, point 6 (what is given up, in order) and point
  7 (under overload, stop starting first).
- Law carried: a cap on turns turns "finish" into "hand back what is done, marked partial": group 7, point 1, by
  enforcement. A cap that resets (turns) bounds one pass; a cap that adds up (spend) bounds the job.
- Condition carried: the spend cap is in money at list price (S4b-38), not in the plan's meter. No default cap on
  turns is stated.
- Size carried: 30 days; ten minutes of idle waiting (S4b-25).
- Group: 5. It is also group 3, point 4, and group 7, point 1.
- Competes with, depends on: section 5, row 4 (a place that fails its check); list (d), 13.
- Opened: `sub-agents.md` line 304; `scheduled-tasks.md` lines 211 to 215; `headless.md` lines 75 to 92.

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

### S5b-15. Polling replaced by events: under polling one step moves per interval; one connection per machine with a least interval
- From: `ACC-P12` P12-15 (X-087 lines 319 to 361, 885 to 889), P12-16 (lines 334 to 336); `ACC-P08` P08-27 (X-088
  lines 159 to 173, 713 to 762), P08-28 (lines 764 to 788, 730 to 738), P08-29 (lines 740 to 753, 898 to 1001), P08-30
  (lines 715 to 733), P08-36 (lines 210 to 220, 947 to 951).
- In the field: 2015: a background daemon moves each calculation through states kept in the database (new, to submit,
  with the scheduler, finished or failed, with a state for each transition and a failure state for each stage);
  "Periodically, the daemon checks the remote scheduler state"; its three tasks "are run independently"; jobs on one
  machine "are grouped in order to open only one remote connection and avoid to overload the remote cluster". 2020:
  "The key change ... has been the redesign of the engine from a polling-based to an event-based paradigm". Runners
  are separate system processes under a daemon that starts them again; a broker keeps the task queue on disk, "each
  task is only sent to exactly one runner at a time and will eventually be executed", and is kept "until it is
  explicitly acknowledged"; a runner that misses the heartbeat "twice consecutively ... is considered unreachable and
  tasks assigned to it are redistributed"; the broker is answered on a thread of its own that "has no access to the
  database"; a runner runs many processes in one thread and saves a checkpoint of each. A waiting parent is told:
  state changes "are broadcast to subscribed listeners (e.g., a parent workflow waiting for all of its subworkflows to
  finish)", "without the need to periodically poll ..., which would be much more CPU-intensive and less reactive".
  Under polling "the internal logic consists of multiple steps, where only one is processed per polling interval", and
  the old engine's chains finish "in a few discontinuous jumps" [account]. Measured [opened]: 400 chains of three
  processes each on one workstation; the old engine with four tasks at a 5 s interval; the new one held to four
  workers and a 5 s least interval between connections still ends sooner; with twelve workers and no interval it
  completes "three times faster than the old one" and "in half the time required by the constrained one"; "roughly
  35 000 processes per hour"; the old engine submits "slightly faster", "because the procedure was significantly
  simpler with no communication with remote daemon workers". Connections: "new requests are funnelled within existing
  open connections"; a new one only after "a configurable minimal time interval"; the scheduler's list of jobs is
  cached with a least time between refreshes; on the local host "an interval of zero is optimal" [account].
- In the kit: a coordinating session that waits for helpers; the dispatcher's wait for requests; the platform as the
  remote machine. A rule the kit could follow: a waiter is woken by the event (a result written, a child ended), not
  by a timer; calls to a shared service with a rate limit go through one holder with a least interval.
- Law carried: under polling a chain of k internal steps takes at least k intervals beyond its work; a model session
  that polls also pays a re-read of its window at each wake (R1; the record, lines 1232 to 1233). Under events the
  delay is near zero and nothing is re-read while waiting. What becomes what: the polling interval, the wake timer of
  a waiting session; a step, one change of a place's state; two heartbeats missed, a holder silent for two intervals
  loses its claim. No counterpart needed for the broker's disk: the kit's ledger is the kept queue.
- Condition carried: met for a dispatcher that is a program (it can wait on a file event). For a model session it is
  the platform's: a session is woken only by what the platform delivers (S4a and S4b carry which events exist).
- Size carried: field: 3 times at 400 chains of three steps; 2 times from four workers at 5 s to twelve at 0 s; 35,000
  processes an hour is about 10 a second on one workstation [mine]. Kit [mine]: the kit decides fewer than ten starts
  a second (the record, lines 645 to 647), a rate one engine of this kind reaches on a workstation. A polling
  coordinator with a window of w tokens that wakes n times while it waits pays about n x w: at 100 K and 20 wakes,
  2 M tokens for waiting.
- Group: 5.
- Competes with, depends on: S2-27 (a waiting parent holds no slot and does not poll: the same paper from the labsched
  side); S2-34 (a lost worker's task returns to the queue); S2-19 (the ceiling of a central decision-maker); S2-20;
  the record's group 5, point 1.
- Opened: `P\aiida-2020\text.txt` lines 942 to 961 and 985 to 1001.

### S5b-29. Independent stations under one manager, with queues between; a fault stays in its station
- From: `ACC-P13` P13-5 (X-071 lines 93 to 102, 114 to 117, 124 to 125, 456 to 517, 625 to 628), P13-15 (X-070 lines
  208 to 216), P13-20 (lines 261 to 281, 418 to 436, 590 to 613), P13-23 (lines 211 to 212, 249 to 251, 530 to 532).
- In the field: "three integrated stations for sample preparation, heating and characterization, with robotic arms
  transferring samples and labware between them"; "The operations of the lab are controlled through an application
  programming interface, which enables on-the-fly job submission from human researchers or decision-making agents";
  results go back to the managing server. Refilling "can be performed without stopping the workflow of the lab.
  Similarly, hardware exceptions can be handled manually in the affected station without interrupting operations in
  the rest of the lab". "The average exception rate across all stations in the A-Lab is about 3.9% over 1.5 years of
  operation". Only the control computer reaches the outside network [account]. The second system keeps data and
  instructions in "distinct databases which allows for parallelized reading and writing operations. All DBs operate on
  the first-in-first-out (FIFO) principle. Consequently, new requests are queued chronologically, and they are
  processed as soon as parameters and the robotic hardware are available" [opened]; three platforms are run from one
  master ("All communications are supervised and instantiated by ChemOS from the master platform"), the devices in
  another country; "Each ChemOS session is set up for a total of 100 autonomous experiments over a time period of
  about seven hours" [opened]; its claims of "negligible" overhead for the orchestration point to a supplement that is
  not in the text [account].
- In the kit: the record's group 5 (one dispatcher; the bulkheads of D17). A rule the kit could follow: each stage has
  its own queue and its own slots; a request waits on two things, its inputs and a free slot; a failed worker or check
  is dealt with in its stage while the others go on.
- Law carried: the release rule: start when the inputs are ready and a slot is free, the oldest first. No law is given
  for the exception rate. What becomes what: station, stage (writing, checking, landing); arm, the program that moves
  a product on.
- Condition carried: met: a dispatcher that is a program. Oldest-first is against any order by worth (S2-24; the lap
  rule of the record's group 2; S5a's C11, slow pieces first); the field states it with no measured ground. Not known:
  the kit's share of incidents per start (the record's group 8, point 4).
- Size carried: field: 3.9 % exceptions, as stated, over all stations; 100 experiments in about 7 hours, 4.2 minutes
  each [mine]. Kit: not known; 3.9 % is a robot laboratory's.
- Group: 5.
- Competes with, depends on: S2-20, S2-21 (back-pressure), S2-24 (order among ready work), S2-19; the record's group
  5, points 1 and 6.
- Opened: `P\lab-chemos\text.txt` lines 208 to 216 and 430 to 436.

### S6a-35. Overload: the trigger is the damaged product, new starts stop first, and the sensor is held down by the helpers it raises
- From: `FIELD-GENETICS.md` B9 items 1 to 6, 10 and 11 to 13 (A1-080, A1-081, A1-082, A1-083, A1-084, A1-085,
  A1-090, A1-091); `mdpi-2024-heat-shock-response` lines 70 to 79, 135 to 149, 166 to 186, 261 to 264, 465 to
  467, 536 to 541.
- In the field [opened unless said]: causes of quite unlike kinds start one response (lines 70 to 75); what they
  share is damaged product, whose pile-up "appears to be the likely initiating event" (lines 143 to 144, printed
  twice over each other; read with the account). The first move: "protein transcription and translation are
  halted, possibly to reduce the burden of protein damage", while a small set of factors switch on the helper
  genes "until the cells are normalized" (lines 76 to 79). The switch: in yeast it is always bound, with a high
  resting level that "can be induced 10-15-fold by heat shock" (lines 136 to 138, part-legible). The loop: the
  switch "is negatively regulated by the chaperone proteins HSP70 and HSP90. This suggests a negative-feedback
  loop" (lines 166 to 168); the response is "feedback regulation, which includes the synthesis of newly
  synthesized HSPs and disposal of stress-induced unfolded proteins" (lines 145 to 147); blocking one helper
  family "results in induced expression of" another, "which negatively regulates the activity of" the switch
  (lines 536 to 537), and one inhibitor acts "without triggering the feedback increase" (line 541). Further marks
  tune the switch; taking one off, by an enzyme that depends on the cell's energy state, "results in the
  attenuation of transcription"; "The exact mechanism ... has not been fully elucidated" (lines 175 to 182). The
  helpers are there before the stress: one family "makes up 1-2% of cellular protein" in normal conditions (lines
  465 to 467). A first stress protects against a later one: more of the small helpers "increases
  thermotolerance" (lines 261 to 262). Limits [account]: the response buys time only (S6a-36); it cannot tell a
  cell worth saving, and it weakens with age. Law: a loop and no formula. The review does not state the titration
  in so many words (helpers drawn away to damaged product free the switch; helpers in surplus bind it again); it
  gives the halves at the places named. Sizes: 10 to 15 times; 1 to 2 %.
- In the kit: under overload, starting stops first; mending capacity is raised through a sensor that is nothing
  but that capacity's own idleness; the trigger is the pile of failed product, whatever caused it. The record has
  the order as group 5, point 7.
- Law carried [mine; a statement of the loop that the review's halves give]: let H be the mending capacity and D
  the damaged product waiting. The switch is on to the degree the helpers are busy and off when they are free:
  capacity is added while D exceeds what H clears, and the adding stops by itself when H has slack. No separate
  measure of load is needed and the response does not depend on the cause. In the kit's quantities D is the
  places that failed their check and wait, H the slots that remake or mend, and the signal is "no free slot of
  H". A standing reserve: 1 to 2 % of everything is kept as helpers at rest, and the response can raise the
  making of them 10 to 15 times (two figures from two organisms; their product, 10 to 30 %, is an illustration
  only).
- Condition carried: a helper that knows damaged product in general: in the kit, the check. Stopping starts at
  once: possible where the dispatcher is one program (the record's group 5, point 1). The text's own hedges
  carry: "possibly", "suggests".
- Size carried: a resting reserve of 1 to 2 % and a range of 10 to 15 times, in cells. For the kit the resting
  share of check and remake slots is a setting; the field's figure says where it sits in a cell.
- Group: 5 (points 7 and 8).
- Competes with, depends on: more capacity at the loaded stage first (the record's section 5, row 8); S6a-2 (the
  reserve inside units in work); S6a-38.
- Opened: `mdpi-2024-heat-shock-response` lines 68 to 186, 226 to 264, 460 to 468 and 532 to 542.

### S6a-37. A response with a ceiling: the fixed pool; and a steady state that has to be paid for
- From: `FIELD-GENETICS.md` B7 items 1 and 3 (A1-062, A1-064); `libretexts-14-5-steady-state` lines 136 to 199.
- In the field [opened]: three shapes of response at the steady state. Made at a rate that follows the signal
  and removed in proportion to itself: dR/dt = k0 + k1 S − k2 R, so R = (k0 + k1 S)/k2, a straight line (lines 143
  to 155). With a fixed pool R_T switched on by the signal and off at a constant rate: dRp/dt = k1 S (R_T − Rp) −
  k2 Rp, so Rp = R_T S/(k2/k1 + S): "there is a limit on the response ... Increasing S further after saturation
  won't lead to more R" (lines 157 to 189). With several cooperating sites the curve is S-shaped (line 191).
  Inside a pathway the same part answers differently, since there the input "might not change at all as flux
  continues" (line 136). "A system that is in a steady state remains constant over time, but that constant state
  requires continual work"; such systems "are never at equilibrium"; "the organism may sacrifice efficiency for
  robustness" (lines 197 to 199). Sizes: none.
- In the kit: a stage with a fixed number of slots answers a rising load with a curve that flattens.
- Law carried: throughput = (slots x their rate) x S/(K + S), S the load offered and K = k2/k1 the load at which
  half the slots are busy [mine: R_T becomes the slots, k1 S the rate at which a free slot is taken, k2 the rate
  at which a busy one comes free]. Past a few times K, more load adds waiting and no output. It is the curve of
  the record's check slots (group 7, point 4) seen from the side of the load.
- Condition carried: a steady state: the long middle of a large job.
- Size carried: half the ceiling at S = K, nine tenths at S = 9K [mine]. K for the kit's stages comes from the
  time of a check against the rate of arrivals: from timings.
- Group: 5 (point 9; touches 7, point 4).
- Competes with, depends on: S6a-38.
- Opened: `libretexts-14-5-steady-state` lines 136 to 214.

### S6a-38. Small circuits that answer a change and then return to their base
- From: `FIELD-GENETICS.md` B7 items 2, 4, 5, 6 and 8 to 9 (A1-063, A1-065, A1-066, A1-067, A1-069);
  `libretexts-14-5-steady-state` lines 193 to 265.
- In the field [opened]: "The cell needs a way to turn off the response and return to a basal state, even when
  stimuli are constant or changing" (line 193); "All responses must be transient to avoid uncontrolled
  responses" (line 206). A search over the circuits of three parts asked for a strong first response, a return to
  the base, and a return that is "mostly parameter-independent" (lines 208 to 211): "Of over 16,000 models,
  several hundred met the criteria ... The most common motifs were the negative feedback loop and the incoherent
  feedforward system" (line 214). Feedback: the signal switches on the output A, A switches on an inhibitor B,
  and B switches A off: dA/dt = k1 S (1 − A) − k2 A B; dB/dt = k3 A (1 − B)/(K3 + 1 − B) − k4 B/(K4 + B). In the
  page's run the signal rises 5 times and the output "at most" 1.25 times; k1 = k2 = 200, k3 = 10, k4 = 4, K3 =
  K4 = 0.01; "This model works especially well with specific parameter values" (lines 228 to 243). Feed-forward:
  the signal makes the output and, on a second branch, the inhibitor of its making, which acts "with a bit of a
  time lag": dB/dt = k3 S (1 − B)/(K3 + 1 − B) − k4 B; the output shows "a sharp transient spike at each step in
  S, then relaxes almost all the way back", while the inhibitor "tracks S proportionally" and "never senses A at
  all" (lines 247 to 265); k1 = 10, k2 = 100, k3 = 0.1, k4 = 1, K3 = 0.001. Limits [account]: an adapted circuit
  reports a change and no longer the level; the feedback form returns well only for particular constants.
  Condition: a lag between the response and its brake.
- In the kit: a setting that is raised in answer to a change (more variants, more second starts, more check
  slots) and comes back to its base by itself. The record has the requirement as group 5, point 8.
- Law carried [mine]: two forms, each with what it needs. Feedback: the brake is driven by the output and must
  itself run near saturation (K3 and K4 a hundredth of its range); its rate of change then does not depend on its
  own level, which is what makes the return exact: it is the integrating form of control. Feed-forward: the brake
  is driven by the signal on a slower branch and must follow the signal in proportion; it needs no reading of the
  output. In the page's run a five-fold change of signal leaves a quarter more output: the standing change is cut
  16 times ((5 − 1)/(1.25 − 1)). In the kit's quantities the signal is the load or the rate of failures, the
  output is the raised setting, and the brake is a count a program keeps.
- Condition carried: a lag: in the kit a reading of the meter, or a rate taken over a window, gives one. A
  returned setting no longer says how large the standing load is; that has to be read elsewhere.
- Size carried: a few hundred of 16,000 forms return by themselves; 5 times against 1.25. For the kit there is
  nothing to compute; the forms are two.
- Group: 5 (point 8).
- Competes with, depends on: sizes recomputed from rates on every job (the record's section 5, row 9); S6a-35.
- Opened: `libretexts-14-5-steady-state` lines 136 to 214 and 227 to 290.

### S6a-39. A responder with a spent state
- From: `FIELD-GENETICS.md` B7 item 7 (A1-068); `libretexts-14-5-steady-state` lines 266 to 306.
- In the field [opened]: a part with three states: off (can be switched on), on (the response) and inactivated
  (cannot be switched on, and "slowly reverts" to off) (line 270). Type A: dAon/dt = k1 Input (1 − Aon − Ain) −
  k2 Aon; dAin/dt = k2 Aon; k1 = k2 = 1; as written "the inactivation step has no way back" (lines 278 to 288),
  and after the pulses the pool that can answer is near 0 (line 306). Type B: the signal is itself a binding
  partner and the rate depends on the signal less what is already bound; "once the occupied fraction exceeds the
  signal, the flux reverses" and "the responsive pool is essentially fully restored" (lines 296 to 306); k1 = k2
  = 4. Sizes: one membrane channel "has both fast (1-2 ms) and slow (100 ms) inactivation mechanisms. The fast
  one allows repetitive firing" (line 267). The page notes of its own run of Type A, which shows two extra small
  peaks: "We are unsure of the source of the discrepancy" (line 285).
- In the kit: an alarm, an armed second start or a helper that, having answered once, cannot answer again until
  it has been restored.
- Law carried [mine]: with a pool of answering units each spent by one use, the answer to the n-th of a train of
  signals is the pool that is left: nothing once the pool is used, unless there is a way back; the rate of the
  way back against the rate of the signals sets how many can be answered in a row (the fast shut-off is what lets
  the channel fire again and again; the slow one is 50 to 100 times slower). In the kit's quantities: second
  starts armed per place, and the time to arm one again; a prefix that has lapsed is a spent unit, and its way
  back is a new write.
- Condition carried: holds wherever a reserve is used up by firing (S6a-2) and has to be armed again. S6a-3
  forbids arming during a round: the reserve of a round is then of Type A.
- Size carried: 1 to 2 ms against 100 ms, in the field. For the kit the reserve per place per round is what was
  armed before the round.
- Group: 5 (touches 2).
- Competes with, depends on: S6a-3 (closure) against a reserve that has to last a whole round.
- Opened: `libretexts-14-5-steady-state` lines 227 to 306.

### S6b-13. A stock's level is set by making and removal, its response time by removal alone; a delay small against that time is harmless
- From: FIELD-CHEMISTRY: A3-035 (K14 item 2; MIT lines 620 to 661), A3-046, A3-047 (K14 item 9; MIT lines 2093 to
  2182).
- In the field: for one messenger, dC/dt = K_r - (g_r + mu) C; at steady state C = K_r/(g_r + mu); the approach is
  C = K_r/(g_r + mu) x (1 - e^(-(g_r + mu)t)), its time constant "independent of the transcription rate constant
  K_r" (2119 to 2131). For a protein made from it the levels multiply, C_p = K_r K_p/((g_r + mu)(g_p + mu)) (2143
  to 2144). A tank after a start approaches steady state exponentially with characteristic time (residence time)
  /(1 + Da), half way at ln 2 times that (641 to 661). Sizes: messenger half-life in the bacterium about 7
  minutes on average, most proteins hours to days (2159 to 2162); synthesis delays of tens of seconds (2167 to
  2171, the table's columns mixed). "Delay is generally small compared to" the protein's time constant;
  "However, the delay can dramatically destabilize feedback loops" (2179 to 2182).
- In the kit: every stock a dispatcher holds: ready places, places in redo, live cached prefixes, kept losers.
  Rules it could follow: a stock's set point is reached in about one mean stay whatever the making rate, so a
  slow stock is sped up by faster removal, not by making more; a loop that acts on a reading is sized against
  the stock's mean stay.
- Law carried: level = making rate x mean stay; time constant = mean stay (first-order removal). For live
  prefixes with a lapse of five minutes for helper-form workers and an hour for a main conversation (Q4, read
  and not exercised): the stock answers a change of demand in about one lapse [mine]. Two stocks in a chain: the
  levels multiply and the slower one sets the response. At a job's start a pool reaches steady flow with time
  constant (mean stay)/(1 + Da).
- Condition carried: first-order removal. A lapse is not first order: it is a fixed life renewed by each hit,
  so the five minutes is an upper mark, not a time constant. Not known: the delay of the meter's reading.
- Size carried: the field's are its own. For the kit: mean stays per stock are to be read from a run's log.
- Group: 5 (point 9); touches 2 (prepared starts as a stock).
- Competes with, depends on: S6b-17 (layers apart in time scale) and S6b-25 (the factor of four) rest on these
  time constants.
- Opened: MIT 620 to 680, 2093 to 2182.

### S6b-14. Several steady states and which are stable; output that is flat and then falls off sharply
- From: FIELD-CHEMISTRY: A3-042, A3-043, A3-044 (K14 items 7 and 8; MIT lines 1540 to 1547, 1604 to 1649, 1662 to
  1722, 1794 to 1888).
- In the field: in a tank with heat release the removal R(T) is "linear with T", the generation G(T) is "constant
  at high T - not linear with T", and they can cross at three points: "Three steady-state solutions"; "With
  multiple steady states must consider stability" (1627 to 1649). Test: write dz/dt = F(z), expand about the
  steady state, d(dz)/dt = J dz with J the Jacobian; "if eigenvalues ... <0 then stable" (1700 to 1722). To find
  the operating temperature after building is "not a good strategy, for design we want to know ahead of time"
  (1543 to 1546). A growing population in a flow-through tank: at steady state the growth rate equals the
  dilution rate D ("Biological" equals "Mechanical", 1801 to 1806); above D_max = mu_max S0/(Ks + S0) there is
  "no steady-state", "Washout" (1847 to 1852); for Ks much below S0 the population against D "is flat, then drops
  off sharply" (1860 to 1861); productivity peaks at D_opt = mu_max(1 - sqrt(Ks/(Ks + S0))), "Close to washout
  conditions. Operability would be difficult. We would not want to run too close" (1881 to 1888). "Not easy to
  run at steady-state" (1812). The stability test is local [account].
- In the kit: a loop in which the rework made depends on the load: G(L), the rework made at load L (flat while
  checks keep up, steep once they queue and bases go stale, flat again when everything fails), against R(L), the
  rework a check removes (linear up to its capacity). A rule the kit could follow: the curve G is measured
  before a design leans on one operating point, and the point is set back from where the curve turns.
- Law carried: the steady states are the crossings of G and R; a crossing is stable where R rises faster than G
  (the one-variable form of the test [mine]); between two stable crossings lies an unstable one, past which a
  disturbance carries the job to the bad state. The washout law itself has no counterpart (nothing in the kit
  multiplies itself at a bounded rate while being carried off); its shape carries: flat, then a cliff, with the
  best output next to the cliff.
- Condition carried: cannot be known yet whether G bends at all. If the share of places failing does not depend
  on load there is one steady state and the record's 1/(1 - f) is the whole story.
- Size carried: none. To be measured: f against the number of places in work at once.
- Group: 5 (touches 7, the loop).
- Competes with, depends on: S6b-20 (back-off) is how far from the cliff; S6b-22 (the snowball) is the same
  loop's steady-state side.
- Opened: MIT 1540 to 1547, 1604 to 1650, 1700 to 1722, 1794 to 1920.

### S6b-15. A fixed pool saturates; what else binds it enters the law; the slow step and a supply limit read from observed rates
- From: FIELD-CHEMISTRY: A3-048, A3-049 (K14 item 10; MIT lines 253 to 332, 2251 to 2282, 2425 to 2533), A3-051,
  A3-052, A3-053, A3-054 (K14 item 12; MIT lines 2364 to 2394, 2544 to 2602, 2663 to 2767, 2904 to 2917).
- In the field: rate = Vmax S/(Km + S): first order at low load, zero order at high (2687 to 2690), because all
  of the catalyst is bound [account]. For a catalyst that binds several things, r = k[catalyst][A]/(1 + K_A[A] +
  K_B[B] + ...), the denominator "All the things that the catalyst binds to" (2277 to 2280). The slow step sets
  the kinetics; the method is to list the steps, suppose one slow, derive the law, and compare its shape with
  rate data: three suppositions give a straight line, a rise to a plateau, a flat line [account]. At a surface:
  "Slow chemistry limit": the surface sees the bulk and the rate is the chemical one; "Fast chemistry limit":
  the concentration at the surface is near zero and the rate is the transfer's (2380 to 2383). Gas into liquid:
  solubility about 1 mM, a critical level of 0.01 mM (2551 to 2557); growth cannot exceed the transfer
  coefficient times saturation times yield [account]. Inside a particle: when the time to diffuse is long
  against the time to react the inside is starved; the effectiveness factor is the observed rate over the rate
  if the surface level held everywhere [account]. Tests from observed rates alone: no outside limit if (observed
  rate x bed density x radius x order)/(transfer coefficient x bulk level) < 0.15 ("Mears' Test"); no inside
  limit if (observed rate x density x radius^2)/(diffusivity x surface level) is much below 1 ("Weisz-Prater")
  (2904 to 2917).
- In the kit: a pool of fixed size (check slots; requests at once) and what feeds it. Rules it could follow:
  (i) the pool's throughput is read as a saturating curve of offered load, and other work that binds the same
  slots (places in redo, whole checks) is counted in the denominator; (ii) the limiting stage is found by
  supposing each stage slow in turn (hand-out, write, check, landing) and comparing the predicted shape of
  throughput against load with the measured one; (iii) whether supply or the stage itself sets a rate is read
  from the stock at the stage: near empty means the supply sets it and the stage's own speed is hidden; full
  means the stage sets it.
- Law carried: rate_A = Vmax K_A A/(1 + K_A A + K_B B), with Vmax = slots/(time per check); the ceiling of any
  stage = supply rate x yield (the record's R2 and R3 have this form for the meter). The effectiveness factor
  becomes use: observed rate over the rate with every worker fed. No counterpart: the thresholds 0.15 and "much
  below 1" (they belong to diffusion in a particle), the sphere's formula.
- Condition carried: one kind of slot shared by several kinds of work, met. Steady load, broken at a job's
  ends.
- Size carried: none. To be measured: throughput against offered load for the check, with and without redo.
- Group: 5 (points 3 and 9).
- Competes with, depends on: S6b-27 names the limiting stage by use at 100 %; this names it by the curve's
  shape; S6b-21 needs the answer.
- Opened: MIT 2251 to 2282, 2364 to 2394, 2544 to 2560, 2663 to 2700, 2904 to 2917.

### S6b-17. Layers apart in time scale, each writing the set points of the one below; why not one controller for everything
- From: FIELD-CHEMISTRY: A2-074, A2-075 (K11 items 1 and 2; paper lines 18 to 36, 162 to 173; course 1 lines 197 to
  201, 215 to 239); ACC-O6: O6-3 (11-03 lines 73 to 80).
- In the field: "A chemical plant may have thousands of measurements and control loops"; the control system is
  "divided into several layers, separated by time scale": scheduling (weeks), site-wide optimisation (days),
  local optimisation (hours), supervisory control (minutes), regulatory control (seconds); "The layers are linked
  by the controlled variables, whereby the setpoints are computed by the upper layer and implemented by the lower
  layer" (paper 18 to 35). One central optimiser fails on: "Model not available", "Optimization complex", "Not
  robust (difficult to handle uncertainty)", "Slow response time" (course 1, 221 to 226); "Most (all?)
  large-scale engineering systems are controlled using hierarchies of quite simple controllers ... 100's of loops
  ... on-off + PI-control + nonlinear fixes + some feedforward. Same in biological systems" (231 to 239).
  Stabilising "doesn't 'use up' any degrees of freedom", since its set point is there for the layer above, "But
  it 'uses up' part of the time window" (198 to 201). Between two loops in cascade: "a hierarchy of information
  must be maintained"; the "Response period of the primary loop has to be at least 4 times larger than the
  response period of the secondary loop"; "If set up in reverse order, there will be a large propagation of
  error" (11-03, 74 to 80).
- In the kit: the settings of a run fall on layers by how fast they act. For illustration [mine]: per request
  (seconds: the lap timer, the claim, the retry); per round (minutes: starts against free capacity, what is given
  up); per job (tens of minutes: the cut, the floor, variants per kind); per window (hours: which jobs run). A
  rule the kit could follow: each layer only writes set points of the layer below and reads its measures, and
  adjacent layers are at least four times apart in response time.
- Law carried: the factor of four between adjacent layers. With a request of about half a minute (the record's
  illustration) the layers above it act no faster than every 2, 8 and 32 minutes; a five-hour window is 600
  requests long, between 4^4 and 4^5, so at most four layers of loops fit between a request and the window [mine].
- Condition carried: time scales that separate: met between a request and a window. Broken where one reading
  serves two layers at the same pace (the meter read by both the round and the job). Not known: the delay of the
  meter's reading, which sets the fastest layer that can use it.
- Size carried: the factor 4; the field's five layers span seconds to weeks.
- Group: 5.
- Competes with, depends on: competes with one program that recomputes every size from every rate on each event
  (`TRANSFER.md` section 5, row 9); S6b-13 gives the time constants; S6b-23 says when layering costs nothing.
- Opened: paper 18 to 36; course 1, 195 to 201, 213 to 240; 11-03, 73 to 80. Paper 162 to 173 was opened by the
  transfer record.

### S6b-18. The procedure, top-down then bottom-up, and the count of degrees of freedom
- From: FIELD-CHEMISTRY: A2-076, A2-077, A2-090, A2-091 (K11 items 3, 4, 14 and 15; paper lines 61 to 72, 193 to 235,
  751 to 757; course 1 lines 298 to 328).
- In the field: top-down: the objective as one cost with constraints; the degrees of freedom and the optimum
  for the expected disturbances; the primary controlled variables; where the production rate is set. Bottom-up:
  the regulatory layer, the supervisory layer, the optimising layer, validation [account for the table]; it "is
  generally iterative and may require several loops through the steps" (paper 70 to 72). Law of the count:
  "Nss = Nvalves - N0ss - Nspecs", N0ss being inputs with no steady-state effect and outputs with none "that need
  to be controlled (e.g., liquid levels)"; "No. of primary CVs = No. of steady-state DOFs" (course 1, 314 to 326).
  The free ones are those left after the active constraints (paper 194 to 216). "If a manipulated variable
  saturates, then it is effectively lost as a degree of freedom" (233 to 235); too few are mended "by adding
  equipment", a bypass or "a surge tank" (225 to 230). The example of 11 inputs, 4 levels and 7 degrees is
  [account]. It depends on finding the active constraints, which "A good engineer can often guess" (course 1,
  298). The author: "more work is needed in order to understand how to decompose and coordinate the layers"
  (paper 755 to 757).
- In the kit: a rule it could follow: before set points are chosen, count them. Settings a program can move,
  less those spent on holding a stock at its level, less those at a limit, is the number of things that can be
  held at a chosen value.
- Law carried: as printed, with valves read as settings and levels as stocks. For illustration [mine]: nine
  settings (requests at once, variants per kind, tier per kind, piece size, lap multiple, tries, prefixes kept
  live, check slots, ready stock per free slot), three stocks to hold (ready places, places in redo, live
  prefixes) leave six; with requests at once at the meter's limit and the check slots full, four are free. A
  design that names more held variables than that has named some twice.
- Condition carried: a single cost. The kit has seven measures (CLAUDE.md), not one; the procedure starts only
  after they are put on one scale, and no text read says how. A steady-state model: not had.
- Size carried: none beyond the count.
- Group: 5 (touches new: how the kit's sizes are computed).
- Competes with, depends on: S6b-19 fills the free degrees; S6b-24 says what happens when a setting saturates.
- Opened: paper 61 to 72, 193 to 235, 751 to 757; course 1, 296 to 330.

### S6b-19. What to hold constant: the active limits first, then variables whose constant set point loses little; when an optimising layer is not needed
- From: FIELD-CHEMISTRY: A2-078, A2-088, A2-089, A2-100 (K11 items 5, 12 and 13; K12 item 6; paper lines 241 to 324,
  616 to 637; course 1 lines 359 to 414, 549 to 563, 681 to 721; course 5 lines 349 to 351, 660 to 667, 942 to 949),
  A2-023 (K3 item 4; MIT line 778).
- In the field: first "Control active constraints"; then, for the free degrees, "Select unconstrained
  controlled variables so that with constant setpoints the process is kept close to its optimum in spite of
  disturbances and implementation errors" (paper 249 to 255). Law: the loss is L = J(u, d) - Jopt(d);
  "Self-optimizing control ... is achieved if a constant setpoint policy results in an acceptable loss L (without
  the need to reoptimize when disturbances occur)" (256 to 261); "The main issue here is not to find the optimal
  setpoints, but rather to find the right variables to keep constant" (262 to 264). Four requirements: the
  optimal value "insensitive to disturbances"; "easy to measure and control"; "sensitive to changes in the
  manipulated variables. Equivalently, the optimum ... should be flat"; several such variables "independent"
  (298 to 310). Locally: "maximize the minimum singular value of the appropriately scaled steady-state gain
  matrix", "a local analysis" (313 to 324). "NEVER try to control a variable that reaches max or min at the
  optimum - In particular, never try to control directly the cost J": below the minimum "Gives infeasible
  operation", above it "Forces us to be nonoptimal" (course 1, 716 to 721). The aim: "Move optimization into
  control layer" (367); the runner holds heart rate, not speed (391 to 407). An optimising layer recomputes set
  points "about every hour or so" and "is costly in the sense that it requires a detailed steady-state computer
  model to be maintained and continuously updated. If the active constraints do not change, and we are able to
  find good self-optimizing controlled variables, then RTO gives little benefit and should not be used" (paper
  625 to 634); it is not needed when one "Can 'easily' identify change in active constraints" and "For each
  operating region there exists self-optimizing variables" (course 5, 947 to 949). Sizes: regions by which limits
  are active number at most 2^nc; with 5 limits 32, then 16 (one always active), 15, "In practice = 8" (course 1,
  550 to 558); "Only neighboring switches need to be considered" (course 5, 350 to 351). A change of price "Must
  be handled by 'feed forward' since [it does] not affect the process" (course 5, 661 to 662). An optimum sought
  by a zero gradient may be missed, since it often sits on a limit: "you may not find an actual optima" (MIT 778).
- In the kit: the candidates are the record's (`TRANSFER.md` group 5, point 5): ready places per free slot, the
  number of places in redo, the wait at the check as a multiple of one check's time. A rule the kit could
  follow: each candidate is kept only if its loss, at a constant set point across the disturbances a job meets
  (its size, its mix of kinds, a drift of the pass share, the meter's state), is small against re-computing; the
  job's cost itself is never a held variable.
- Law carried: L_c = J at constant c under d, less J re-optimised for d; the four requirements as tests. The
  count of regions: the kit's limits (the meter, a count limit on requests, check slots, the spanning piece,
  the machine's memory) are five, so at most 32 regions, fewer in practice, and only switches between neighbours
  need a rule [mine]. Holding "tokens per place" at a value under what is reachable is the field's infeasible
  case.
- Condition carried: a model good enough to find the active limits and to compute the loss: not had. The
  singular-value rule needs gains that are unmeasured.
- Size carried: none for the kit. The field's rule of preference (constants where the loss is acceptable)
  carries as the test of `TRANSFER.md` section 5, row 9.
- Group: 5 (point 5).
- Competes with, depends on: competes with sizes recomputed from rates on every job (row 9); depends on S6b-18.
- Opened: paper 241 to 330, 596 to 684; course 1, 357 to 416, 547 to 565, 679 to 722; course 5, 347 to 368, 658 to 667,
  940 to 951; MIT 776 to 833.

### S6b-20. Back-off from a hard limit, and margins as rate times response time, level by level
- From: FIELD-CHEMISTRY: A2-079 (K11 item 6; course 1 lines 598 to 655), A3-022, A3-023 (K13 item 7; report lines 848
  to 1034, 3821 to 3991).
- In the field: "If constraint can be violated dynamically (only average matters): Required Back-off =
  'measurement bias'"; if it cannot, "Required Back-off = 'measurement bias' + maximum dynamic control error"
  (course 1, 605 to 608). Worked: purity at least 95 %, bias 1 %, control error 2 %, set point 98 %; into a
  large mixing tank 96 %, "because it averages out" (643 to 654). "Squeeze and shift": "Reduce variance
  ('Squeeze') and 'shift' setpoint" (625 to 628); at a bottleneck "Back-off = Lost production" (636 to 638).
  Margins in a tank: "High level alarms and operator or automatic actions must be adequately spaced" (report 850
  to 851); three response times, each the worst pairing of filling rate and time to act: normal fill level to
  high alarm, high alarm to the independent high-high level, high-high to overfill (994 to 1023). At the last
  "It should be assumed that the action taken to respond to the [high alarm] has not been successful" (996 to
  998), and "The remote and automatic systems must now be assumed to have failed - even if they appear to be
  working" (1031 to 1032). The high alarm "is NOT used to control routine filling (filling should stop before the
  alarm sounds)" (904 to 905); the normal level is "sufficiently far below" it "to avoid spurious activation"
  (909 to 911). The time is a walk-through of the task plus "additional delays due to uncertainty, hesitation or
  communications problems" (951 to 956), "recorded in writing" (1005 to 1006). Sizes: 2 minutes to a full stop at
  1,200 cubic metres an hour is 40 cubic metres, 0.08 m of height; 5 minutes is 100 cubic metres, 0.2 m; the
  normal level a further 0.2 m down, 0.48 m below overfill (3849 to 3851, 3863 to 3864, 3931 to 3933); a company
  without a trip uses a measured 10 minutes for each gap, 0.4 m each (3962 to 3973).
- In the kit: the token window is a hard limit read with a bias and a delay. A rule the kit could follow: three
  levels under the limit, each gap the spend rate times its own response time, the lower response taken as failed
  when the upper gap is sized: the level where starts stop in ordinary running (never the alarm); the level
  where a program sheds what may be given up (S6b-24); the level, read by a second path, where no further
  request is sent.
- Law carried: back-off = reading bias + spend rate x (reading delay + time to stop). A request cannot be
  called back once sent, so the time to stop is the longest request in flight. The record's two intervals give
  the rate: 43 points in 10 minutes, 4.3 points a minute, and 27 points in 14 minutes, 1.9 a minute
  (`TRANSFER.md` Q2) [record]; every minute of delay plus stop is then 2 to 4 points of back-off at such a load
  [mine]. "Squeeze and shift": a steadier spend (equal pieces, a held width) lets the set point move toward the
  limit.
- Condition carried: a hard limit: met for the five-hour window. Whether any of the plan's limits is of the
  kind where only the average matters is not known. The second path for the top level: not had (one meter).
- Size carried: for illustration, a delay of 1 minute and a stop of 2 minutes at the record's reader load is
  about 13 points; at a load that spends the window evenly over five hours (100 points in 300 minutes) it is 1
  point [mine]. The meter's delay is the record's measurement 6.
- Group: 5 (point 4).
- Competes with, depends on: competes with running close to the limit for throughput (the back-off is lost
  work); S6b-14's cliff is another limit to be set back from; depends on S6b-29 (a level that is never reached is
  never tested).
- Opened: course 1, 596 to 657; report 848 to 860, 900 to 920, 945 to 960, 990 to 1034, and the lines of 3821 to
  3991 that hold the worked figures.

### S6b-21. The rate set at the bottleneck, stocks held outward from it, and where variation is let go
- From: FIELD-CHEMISTRY: A2-080, A2-081, A2-083, A2-099 (K11 item 7; K12 item 6; paper lines 294 to 402; course 5
  lines 551 to 570; course 7 lines 96 to 109, 301 to 366, 537 to 540).
- In the field: inventory is held "using the outflow downstream of the location where the production rate is
  set, and using the inflow upstream of this location" (paper 307 to 314). The rate is "commonly assumed to be
  set at the inlet" because structures are decided at design, where the feed is fixed; "during operation the
  feedrate is usually a degree of freedom" (323 to 329). Rule: "Identify the main bottleneck in the plant by
  optimizing the operation with the feedrate as a degree of freedom ... Set the production rate at this
  location" (377 to 380). With a given feed rate the loss from adjusting the rate at the bottleneck by an outer
  loop "is usually zero, as deviations ... can be averaged out over time, provided we have storage tanks" (385 to
  392). "If it moves to another unit, then reassignment of level loops is probably unavoidable" (399 to 402).
  The bottleneck is the "Last constraint to be reached as we increase throughput"; the rate setter is "close to
  bottleneck. Reason: Avoid 'long loop' (and resulting backoff)"; "Never do inventory control across" its
  location (course 5, 557 to 570). The course's plant: rate set at the fresh feed, "Long Loop, Large" back-off;
  at the bottleneck, "Negligible back-off" (course 7, 320, 340, 348). Sizes: "174 kmol/h Nominal maximum";
  "CS1 Self regulatory", "CS2 Overfeeding infeasibility"; "136 kmol/h 147.3 kmol/h" (537 to 540): which figure
  belongs to which structure is not legible. Where variation is put: surge levels "Regulate loosely for
  filtering out flow transients"; energy inventories and product quality tightly; production rate "Often 'loose'
  is OK"; recycle circulation regulated "to avoid large drifts" (course 7, 96 to 109).
- In the kit: rules it could follow: (i) the bottleneck of a job is found by raising the width in steps and
  noting which reading reaches its limit last (the meter's rate, the check's queue, the spanning piece); (ii)
  starts are pulled by that stage's free capacity; (iii) stocks before it (ready places, prepared starts) are
  held by what is put into them, stocks after it (passed places waiting to land) by what is taken out, and no
  rule holds a stock on one side by a flow on the other; (iv) variation is let into the ready stock and the
  job's finishing time, and kept out of the window's margin and of what lands.
- Law carried: back-off grows with the delay of the loop that holds the limit. A rate set at the release of
  places while the limit is the check at the far end has a loop one whole passage long; set at the check, one
  check long. No counterpart: the field's storage tanks for product, over which a rate averages out.
- Condition carried: one bottleneck that stays put. In the kit it can move within a job (the spanning piece
  first, then the meter, then the whole check), which is the field's case where re-assignment is "unavoidable".
- Size carried: the field's two structures give 147.3/174 = 85 % and 136/174 = 78 % of nominal [mine], not
  assignable. For the kit: none.
- Group: 5 (point 3).
- Competes with, depends on: competes with S6b-8 (ii) only in appearance: holding the per-worker load is rule
  (iii) here; depends on S6b-15 or S6b-27 to name the bottleneck.
- Opened: paper 241 to 330, 377 to 402; course 5, 549 to 570; course 7, 94 to 117, 299 to 366, 520 to 541. Paper 354 to
  376 was opened by the transfer record.

### S6b-22. A loop with recycle: the snowball, a way out for everything that enters, and build-up as making less removal
- From: FIELD-CHEMISTRY: A2-082 (K11 item 7; paper lines 389 to 394, 706 to 713; course 7 lines 111 to 117, 155 to
  163, 217 to 222); ACC-O1: O1-13, O1-14, O1-45 (catalyst lines 534 to 582, 2165 to 2242).
- In the field: "Fixing the fresh feed rate of a recycled component is NOT a good idea. Possibility of
  overfeeding induced instability"; the recycle rate against fresh feed shows "Snowballing" and "NO FEASIBLE
  STEADY STATES" (course 7, 111 to 116). "Configure control structure to transform recycle rate variability out
  of the recycle loop" (162 to 163). "Plantwide balances close slowly due to recycle"; "Every component must
  find a way out or get consumed" (220 to 222). A purge avoids "accumulation of intermediate trace components
  that have no 'natural' way out" (paper 391 to 394). The other fixing fails too: with the flow inside the loop
  held constant, a small rise in feed makes a component "accumulate ... and operation becomes infeasible" (706
  to 713). Deposits on a catalyst: "rd = rf - rg. If the rate of gasification, rg, is equal to or greater than
  that of formation, rf, carbon/coke is not deposited"; both rates rise with temperature with unlike constants,
  so the sign changes: nothing is deposited below 600 K, a deactivating film forms at 600 to 700 K, and above
  700 K removal wins again: "the 'safe' regions ... are below 600 K and above 700 K" (catalyst 562 to 576).
  Prevention rests on that balance (2168 to 2174) [account]; once the fast form starts, failure comes "within a
  few hours to days" (552 to 554) [account], so "the importance of preventing the onset ... cannot be
  overemphasized" (2223 to 2225) [account].
- In the kit: the redo loop, and every stock that only grows unless something removes it (junk in a window,
  stale entries of a record, claims never released, kept losers). Rules it could follow: (i) one flow inside the
  redo loop is fixed and fresh starts take up the variation (`TRANSFER.md` group 7, point 5), with fresh starts
  free to fall to nothing; (ii) every kind of item that can enter a loop has a named way out (a discard after n
  tries, an expiry); (iii) a stock is run only where its removal is at least its making.
- Law carried: with X the share passing per pass, the recycle is (1 - X)/X times the fresh feed: equal to it at
  X = 0.5, four times at 0.2, nine times at 0.1 [mine]; a pass share that falls as load rises is the snowball. A
  kind with no way out grows linearly however small its inflow. Build-up = making - removal, and the safe
  settings can be two ranges with an unsafe one between them, as in the field.
- Condition carried: the field's counter-case shows a fixed inner flow is safe only if the feed may fall; met
  if a job has no rate it must keep. Not known: how X moves with load (S6b-14).
- Size carried: the ratios above. The field's 600 and 700 K are its own.
- Group: 5 (touches 7, point 5).
- Competes with, depends on: competes with a fixed number of fresh starts per round; S6b-14 is the same loop's
  stability.
- Opened: paper 377 to 402, 706 to 713; course 7, 94 to 117, 153 to 163, 215 to 222; catalyst 560 to 577.

### S6b-23. The lowest layer of simple loops; when a layer below costs the layer above nothing; a count of complexity
- From: FIELD-CHEMISTRY: A2-084, A2-085, A2-086, A2-087 (K11 items 8 to 11; paper lines 403 to 461, 531 to 609, 596 to
  684).
- In the field: the regulatory layer is of "low complexity", single loops, and its aim is to "stabilize" in an
  extended sense, "both modes which are mathematically unstable as well as slow modes ('drift')" (paper 403 to
  412). A good secondary variable is "easy to measure", "easy to control" with "a 'direct', fast and strong
  effect", detects the unstable mode "quickly", and sits "'close' downstream of an important disturbance" (433
  to 446). Inputs "that may saturate" are avoided here (421 to 424). "no degrees of freedom are lost as the
  setpoints ... remain degrees of freedom for the layer above" (457 to 459). Theorem: closing a lower loop
  "introduces no new control limitations" provided its set points "are available as degrees of freedom at the
  next layer", its measurements "are available at the next layer", and its controller "is minimum phase and
  stable" (610 to 621). Loss enters by (A) improper pairing: where the layer above cannot reach the set point,
  pairing on a negative steady-state relative gain with integral action puts an inverse response into what
  remains (638 to 661); (B) an inner loop that "may introduce sensitivity to the disturbance" where there was
  none (677 to 684). A count: complexity = measurements + manipulators + blocks + tunable elements; with n inputs
  and n outputs a full multivariable controller has n^2 tunable elements, n single loops have n (538 to 560);
  "start with a low complexity number ... and increase it until we get acceptable 'stabilization'" (583 to 586);
  finding the best controller of a given complexity is "non-convex and very difficult numerically" (577 to 579).
  Single loops: "tuning may be done on-line", "no or minimal model requirements", "easy to fix and change";
  against them pairing, some loss, and "complicated logic required for reconfiguration when active constraints
  move" (559 to 568). One multivariable controller: no logic and smooth switching; against it a dynamic model,
  difficult tuning, "more sensitive to uncertainty", "less transparent", and "'Everything goes down at the same
  time'" (596 to 609). Under one, the simple loops are "a back-up if [it] fails" (378 to 380).
- In the kit: the lowest layer is a set of single rules, each holding one fast local reading with one setting (a
  lap per place, a lease per claim, a retry count per place, ready places per free slot). A rule the kit could
  follow: every such rule's set point can be moved, and its reading read, by the layer above; a rule whose
  constant is fixed in its code is the field's "final control" and is where loss enters.
- Law carried: the theorem's three conditions as tests of each rule. Loss (B) in the kit's terms: a retry rule
  per place that turns one failing check into a burst of load on the check passes on a disturbance the layer
  above did not feel before. The count: six held variables as single rules are six tunable elements, as one
  joint optimiser 36 [mine].
- Condition carried: stable lower rules without a wrong-way first response: to be checked rule by rule. The
  relative-gain test needs gains that are not measured.
- Size carried: n against n^2.
- Group: 5.
- Competes with, depends on: competes with one program deciding everything at once (the field's multivariable
  controller: smoother switching, everything down together); S6b-24 is the logic single rules need when limits
  move.
- Opened: paper 377 to 461, 531 to 591, 596 to 684.

### S6b-24. When a limit becomes active: a priority list, a pairing that makes most switches need nothing, and three kinds of switch
- From: FIELD-CHEMISTRY: A2-092, A2-093, A2-094, A2-095, A2-098, A2-101, A2-102 (K12 items 1 to 5, 7 and 8; course 5
  lines 302 to 311, 353 to 368, 370 to 508, 815 to 830, 869 to 926).
- In the field: "P1: MV inequality constraints (can never be violated); P2: CV inequality constraints (may
  sometimes be given up); P3: MV or CV equality constraints (may often be given up); P4: Desired throughput
  (give up when reach bottleneck); P5: Self-optimizing variables (can be given up)" (353 to 358). "Pair a
  manipulated variable (MV) that is likely to saturate with a low-priority controlled variable (CV) (can be
  given up)" (364 to 368); then, when it saturates, "Do nothing. Why? Because control of this CV should be given
  up anyway" (501 to 502), apart from anti-windup (398 to 400). Three switches. Output to output: one input,
  "Design one controller for each CV. Switching: Use min/max selector on controller output" (377 to 384). Input
  to input, when the first saturates: split range ("only one input is active for control at a time", 431 to
  433); several controllers with different set points (between 20 and 22 degrees the "Temperature drifts",
  465 to 475); valve position control ("Advantage: No change in control of CV. Disadvantages: Backoff in MV1 and
  control of MV1 can be slow", resting at "95% of max. valve opening", 477 to 486). Input to output: nothing if
  the pairing rule was followed, else an input-to-input switch (499 to 506). A small fast input does the control
  and a large slow one returns it to its "ideal resting value" ("e.g. 5%") (869 to 926). Procedure: define all
  constraints; the relevant combinations and switches; a structure for the nominal point; switching schemes;
  controllers for all cases (302 to 311). Size: of fifteen combinations of four switchable limits, one structure
  with selectors handles most; four lines are marked "NOT handled" (two of them by pointing at the other two:
  two limits in one unit make it the bottleneck) (815 to 830). The old account counts three.
- In the kit: the record has the list (`TRANSFER.md` group 5, point 6). Rules that add to it: (i) a setting
  likely to reach its limit (requests at once, at the meter; check slots) is paired with something that may be
  given up (throughput, excess variants), so that nothing has to act when it does; (ii) one rule per limit and
  the smallest wins: starts allowed = the least of what the meter, the check's queue and the ready stock each
  allow; (iii) when the first setting is exhausted a second takes over in a fixed order, one active at a time
  (variants down to one before the width is cut); (iv) a small fast setting does the holding and a large slow
  one brings it back to its resting value.
- Law carried: the selector (least of the rules' outputs) and the split range (one output spread over two
  settings in order). Valve position control carries with its price: a resting value below the limit is a
  standing back-off (the field's 5 %).
- Condition carried: the number of limits that move stays small; with many, single rules need "complicated
  logic" (S6b-23). In the field's own case some combinations were left unhandled.
- Size carried: 95 % and 5 % are the field's examples; 4 of 15 unhandled.
- Group: 5 (point 6).
- Competes with, depends on: competes with a give-up list worked through by one program in order; depends on
  S6b-19's count of regions.
- Opened: course 5, 300 to 311, 347 to 368, 370 to 487, 497 to 508, 813 to 830, 867 to 926.

### S6b-25. Cascade: a slow true measure sets the set point of a fast proxy; its conditions, its order of bringing up, its failure
- From: FIELD-CHEMISTRY: A2-096 (K12 item 5; course 5 lines 55 to 86, 116 to 135), A3-062, A3-063, A3-064, A3-065,
  A3-066 (K15 items 4 to 8; 11-03 lines 41 to 80, 90 to 101, 120 to 123, 139 to 148); ACC-O6: O6-1, O6-2, O6-4, O6-6,
  O6-7, O6-9, O6-10 (11-03 lines 41 to 72, 90 to 119, 124 to 142, 155 to 169).
- In the field: the output of the outer controller is the set point of the inner. It helps when the "Effective
  delay for y2 is small (compared to for y1)", when "Important disturbances affect y2", when the inner part is
  nonlinear; "Not always helpful... y2 must be closely related to y1" (course 5, 60 to 71). "First tune fast
  inner loop", then the outer with the inner closed (78 to 81). Conditions: "a clear relationship between the
  measured variables", the inner "must have influence over" the outer, the outer's response period "at least 4
  times larger", "The major disturbance ... should act in the primary loop", the outer able to carry a large
  gain (11-03, 75 to 79). Bringing up: the outer to manual, which "will break the cascade and isolate the
  secondary"; the inner tuned "as if it were the only control loop"; then the outer (92 to 95; the worked
  start-up at 98 to 100 puts the flow controller in manual at its second stage, which differs from the steps; both
  as printed). The inner "must be tuned tightly ... otherwise the primary controller will be responding to
  oscillations due to the secondary" (96). Failure: "A cascade system is not to be confused with a fail-safe
  system. The sole purpose ... is to make the system more responsive, not more robust. ... if the master
  controller fails, the entire system will fail too"; redundancy is several masters with a selector, or the
  master by hand, or "an average of previous readings ... to temporarily send a constant signal" (121 to 123).
  Saturation: with the valve fully open "the controller is demanding more ... than it can supply", a likely
  cause being "increased steam demand from other processes"; "the I- part ... would also windup, preventing the
  system from responding"; the repair lets the demand reach the supply's own input (139 to 141). Several inner
  loops under one outer, "the inner most loop ... tuned first"; three levels around a slow analysis (composition
  sets temperature sets flow); seven steps that follow the sign of each change round the loop; the equations
  did not survive the copy [all ACC-O6]. Sizes: the factor 4; with a delay of 100 s in the outer part and an
  inner loop tuned to 10 s, rejection of the disturbance is "much better" and following a set point "slightly
  worse (tauc increased from 100 to 105)" (course 5, 116 to 135).
- In the kit: the slow true measures are faults found later per landed place, the whole check's result, meter
  points per landed place; the fast proxies are the pass share at a place's own check and tokens per request. A
  rule the kit could follow: the slow measure does not move a setting itself; it moves the set point of a rule
  on the proxy, which moves the setting (variants, tier, piece size). Three levels: the job's quality, the pass
  share, the starts.
- Law carried: the five conditions and the factor of four. Bringing up: the inner rule is tuned with the outer
  frozen. On loss of the outer measure the inner set point is held at the average of its recent values; the
  cascade adds response and no safety. When the inner setting is at its limit the outer stops raising its
  demand.
- Condition carried: cannot be known yet whether the proxy is "closely related" to the true measure: how the
  pass share at a place's check goes with faults found later is Q8 and Q10. Met: the proxy is far faster. The
  field's cause of saturation has its exact counterpart: a supply shared with other work (the meter, with
  sessions outside the job).
- Size carried: the factor 4; the 105 against 100.
- Group: 5.
- Competes with, depends on: competes with a slow measure acting on the setting directly; depends on S6b-17 and
  on Q8.
- Opened: course 5, 55 to 86, 116 to 135; 11-03, 73 to 80, 90 to 101, 120 to 123, 139 to 141.

### S6b-26. Feedback, feed-forward and open loop: what each sees and cannot see; a recipe with a trim
- From: FIELD-CHEMISTRY: A2-097 (K12 item 5; course 5 lines 144 to 164), A3-056, A3-057, A3-058, A3-059, A3-060,
  A3-061 (K15 items 1 to 3; 11-01 lines 39 to 47, 59 to 70, 85; 11-02 lines 65 to 132); ACC-O6: O6-5, O6-11, O6-12,
  O6-13, O6-14, O6-15, O6-16 (11-03 lines 81 to 87; 11-01 lines 38 to 110).
- In the field: feedback "obtains data at the process output", so it acts "regardless of what caused the
  disturbance", needs no model, can stabilise, and "can be easily duplicated from one system to another"; but "a
  process deviation occurring near the beginning of the process will not be recognized until the process
  output", "perfect control ... is theoretically impossible", it takes no action ahead of known disturbances
  (11-01, 61 to 62), and "Can cause instability if incorrectly tuned" (85). Negative feedback goes to the set
  point; positive feedback runs away "toward infinity" or "toward zero, which leads to a total blocking"
  [ACC-O6]. Open loop: "the quality of the control system depends entirely upon the accuracy of the implemented
  model" (11-01, 70); it works "on 'faith'" (11-02, 77). Feed-forward acts on a measured inlet disturbance
  through a balance; its repairs are a correction constant found by trial against manual operation, which "will
  not turn out to be constant" in some cases (71 to 72), and compensation for unlike arrival times (74). In
  practice it "is combined with feedback": feed-forward takes the inlet disturbances, feedback "other
  disturbances ... and model uncertainty" (82), "the disturbances within the system" (126); with both, "the
  system is still somewhat able to adjust ... if one mechanism fails since the two loops use different sensors"
  (84). Eight steps of design, among them ranking disturbances by "the effect ... on the controlled variable, the
  frequency and magnitude of variation, and the capital cost and maintenance of the sensor" (108 to 116). Ratio
  with trim: "Use recipe (ratio control = feedforward), but adjust ratio if result is not as desired (feedback)"
  (course 5, 161 to 162). Choice [ACC-O6]: where a limit must not be crossed and two inputs vary measurably,
  feed-forward with feedback; where one monitored variable drifts a little and it is not critical, feedback
  alone. A cascade is closed-loop if any loop in it is; a feedback and a feed-forward loop can both drive one
  inner loop; mixed negative and positive feedback on one vessel held its state better than either [ACC-O6].
  Sizes: none.
- In the kit: feed-forward is every setting computed before a round from what a program reads at the inlet (the
  count and kinds of places from the map, their sizes, the meter's state); feedback is every correction from
  results. A rule the kit could follow: settings start from a recipe per kind of place and a slower rule trims
  the recipe from the measured result; a change of prices (how tokens weigh) enters by the recipe, since it does
  not show in the work (S6b-19).
- Law carried: feed-forward sees only what is measured at the inlet and is as good as its model; feedback sees
  everything and only after one passage. Positive feedback in the kit: more failures, more retries, more load,
  more failures (S6b-14); a winner given more variants each round (the record's group 4) is positive feedback
  and runs to one of the field's two ends unless bounded.
- Condition carried: an exact model: not had; the record notes that stacked estimates err upward
  (`TRANSFER.md` lines 710 to 711). Disturbances measured at the inlet: met for counts and sizes, not for how hard
  a place is.
- Size carried: none.
- Group: 5.
- Competes with, depends on: competes with a plan computed once and run on faith (the open loop); S6b-25 is the
  form that joins the two.
- Opened: course 5, 144 to 164; 11-01, 59 to 62, 66 to 70, 85; 11-02, 65 to 84, 107 to 132.

### S6b-27. Debottlenecking toward a target: the stage in use all the time, improvements in order of ease, guaranteed before theoretical, then rolled back to just meet it
- From: FIELD-CHEMISTRY: A2-025, A2-026, A2-027, A2-028, A2-029, A2-030, A2-031 (K4; dow lines 104 to 130, 141 to 144,
  161 to 230); ACC-O6: O6-17, O6-18, O6-19, O6-20, O6-21 (dow lines 226 to 315).
- In the field: "A piece of equipment that is used all of the time (100% utilization) is clearly the
  rate-limiting step ... Reducing the time in this equipment speeds up the overall process, and increases the
  utilizations in the other pieces of equipment as well" (167 to 169). With several products the limit differs by
  product and, through variability, by batch (182 to 197). The change is aimed at the most-produced product and
  sized to equalise: one unit's time was cut by 45 minutes "so that Product B would take as much time in Unit III
  as in the other Units" (198 to 200). Four types "represent the relative ease": 1 removing slack ("Unnecessary
  wait times for downstream equipment that are coded in to plant control logic"); 2 upgrades, planning and
  scheduling, operating discipline; 3 changes of policy ("combining two steps ... simultaneously", "conversion
  from parallel to sequential operation in the loading sub-process"); 4 new equipment (206 to 223). Improvements
  that "can guarantee a certain improvement" (types 1, 2 by upgrade, 4) are told from those that improve "in
  theory" (discipline, scheduling, type 3), the latter "inherently hard to guarantee, as they involve imperfect
  human involvement" (237 to 243); "we stack guaranteed improvements ... and then implement theoretical
  improvements on top of these" (245 to 247). Eight steps: simulate; find the gap between largest and smallest
  step times on high-volume products; choose the cheapest option that delivers a specific gain; code it in and
  repeat; if the target is not met, report the best, its cost and the shortfall; "Backtrack - Roll back most
  recent set of cycle time improvements"; simulate again while the target still holds; "Use a binary search to
  converge to precise ... recommendations" met "with high probability" (257 to 276), so that "we do not invest
  excessively by overshooting" (253 to 254). The number of replications per scenario follows a cited sequential
  rule from an absolute error, a confidence level and the deviation of initial replications; its symbols are
  lost in the copy (277 to 283). Shared resources: "required resources may be captured by a train making them
  unavailable and causing a delay in the other trains" (111 to 112); a step that holds two vessels counts
  against both (179 to 181). Data: "segregate the independent data from the dependent data to avoid double
  counting ... some wait times may only be a consequence of the processing times" (142 to 144). Sizes: four
  trains; use "in the high 90s" on two (184 to 185); a cap of 45 minutes per unit, after which the next unit is
  improved and still gives a day (298 to 302); nine iterations, five guaranteed, the ninth the roll-back; an
  average of 29.9 days against the 30-day target (292 to 303). Validating the simulation "is often a
  time-consuming step" (163 to 164). The method is called "very generally applicable" on one case (309).
- In the kit: per kind of job, the use of each stage (hand-out, write, a place's check, landing, the whole
  check) from the dispatcher's log. Rules it could follow: the stage busy all the time is the limit, per kind
  of place; a change is aimed at the commonest kind and sized to make that kind's time equal across stages and
  no more; changes go in the four classes, waits written into the harness's own logic first; a change a
  program makes is counted as guaranteed and one that leans on how a model behaves as theoretical, the first
  stacked before the second; when a target (the job's floor, a time) is passed, the latest changes are rolled
  back until it is just met.
- Law carried: use at 100 % names the limit; equalise and stop. The two-phase stack with roll-back and a binary
  search is a rule for choosing sizes with the fewest trials. The field's class 3 has a direct counterpart:
  writing one prefix fully before the requests that read it fan out is "parallel to sequential ... in the
  loading sub-process". Change-overs and cleaning between campaigns correspond to changes of prefix between
  groups of places.
- Condition carried: a simulation validated against history: not had; the kit has a balance on paper (S6b-5)
  and no fitted spread of times (the record's measurement 12). The double-counting rule carries as it stands: a
  place's wait at the check is a consequence of the checks' times and is not a second datum.
- Size carried: the field's 29.9 against 30. For the kit: none.
- Group: 5 (touches new: how the kit's sizes are computed).
- Competes with, depends on: competes with adding capacity first (the field's class 4 is last); S6b-15 names
  the limit by another reading.
- Opened: dow 100 to 130, 141 to 144, 161 to 316.

### S6b-33. Alarms kept within what can be acted on
- From: FIELD-CHEMISTRY: A3-082 (K5 added, item 7; comah lines 315 to 418; report lines 3337 to 3344).
- In the field: alarm systems "alert operators to plant conditions ... which require timely action or
  assessment" and "have a role in enabling operators to reduce the demand on the safety related systems" (comah
  316 to 321). "The presentation of alarms should not exceed that which the operator is capable of acting upon";
  else they are ranked; means: grouping and first-up, eclipsing a lower alarm by a higher, suppressing alarms of
  what is out of service, shedding, shelving with a return to service; "Matters which are not worthy of operator
  attention should not be alarmed", logging being the alternative; a safety-related alarm has a response that is
  "simple, obvious and invariant"; presentation rate, response times, standing alarms and repeats are watched
  [all account: lines 326 to 418 were not opened]. In the worked tank the alarm is shown "in a way that anyone in
  the control room can respond to it", the response is simple and "no diagnosis is required" (report 3338 to
  3342).
- In the kit: what a dispatcher raises to a model turn or to the owner. A rule it could follow: nothing is
  raised beyond what its receiver can act on in the time it has; everything else is logged; what is raised has
  one fixed response and no diagnosis left to do.
- Law carried: none numeric. The link to S6b-30 carries: an alarm for which better than 1 in 10 is claimed is
  itself a guard and is proved like one.
- Condition carried: a person's rate of acting has no stated figure in the lines opened. For a model turn the
  rate is not known.
- Size carried: none.
- Group: 5 (touches new: running unattended, and 3).
- Competes with, depends on: competes with reporting every event upward; S6b-36 (report by exception) is the
  same rule for counts.
- Opened: comah 286 to 325; report 3252 to 3389.

### S7-12. Each part at its own pace: steps in powers of two, eras, a step that changes by two at most
- From: `FIELD-TREE-barnes-hut.md`: A9-059, A9-061. `ACC-P16`: P16-35. `ACC-P17`: P17-23, P17-24, P17-25, P17-26,
  P17-27, P17-28, P17-29, P17-30, P17-31, P17-32, P17-33, P17-34, P17-35, P17-36, P17-37.
- In the field: one adaptive step shared by all "can correctly follow a close encounter, but ... all the other
  particles of the system are evolved on the timescale of the encounter, which may be several orders of magnitude
  smaller than the global timescale, resulting essentially in a freezing of the system" (P17-37) [account]. So
  each body has its own step, held to blocks: the step at level n is the largest divided by 2^(n-1)
  (`makino-etal2006-blocktimesteps/text.txt` lines 102 to 105; printed "tn = 2n-1 t1" with "t1 ... the maximum
  time step length") [opened]; many bodies then share a step and all positions are predicted "only once per block
  time step" (P17-23). One criterion for the step: tau <= eta ||T||^(-1/4) from the tidal field (P16-35)
  [account]. **Two ways it goes wrong.** (a) A step held to blocks and chosen by iterating a smooth criterion need
  not settle: with h = 0.502 falling at 0.01 the iterates go 0.5, 0.25, 0.5 without end; this holds for
  0.50125 < h < 0.5025, "about one quarter of one percent of the time ... far too frequent to be negligible"
  (lines 118 to 166) [opened]; taking the smaller of the two costs a third force calculation and is still not
  symmetric (P17-27). (b) Trying the largest aligned step first can jump 1,024-fold over what had forced the
  small steps (P17-28) [account]. **The scheme that works** (P17-29) [account]: a step changes by a factor of two
  at most in either direction; it grows only at even times; "The direction of consideration is always from larger
  to smaller, never from smaller to larger"; condition: a criterion strict enough that a factor of two will do.
  **Eras:** a body's step depends on others' futures, "a circular dependence"; it is cut by a longest step, after
  which all are level; inside the era a first pass stores every state and later passes use them (P17-31, P17-32);
  "at least three iterations were necessary", six used; with an era near "the harmonic mean of the time steps of
  all particles" the memory is "less than twice" and the CPU "less than a factor two" more (P17-33, P17-36)
  [account]. **Result:** a drift linear in time becomes one as its square root; the gain "grows with N, as
  N^(2/3)"; at N = 100 "the same effect could be achieved in a computationally cheaper way by reducing the step
  size by a factor of 10"; over 10^7 crossing times it is "a factor of roughly 10^3.5" (lines 374 to 401; the
  exponents' signs are read from "N 1/3", "N 4/3", "N 2/3") [opened]. **Limits:** steps of one's own are not
  formally symplectic (A9-061) [account]; of two orders of the same steps one's error "grows four times slower
  ..., despite being of equal computational cost" (`gadget2-springel2005/text.txt` lines 1039 and 1066 to 1067)
  [opened]. "The reason that our scheme is somewhat complicated is purely empirical: all else failed" (P17-36).
- In the kit: how often each area's view (its prefix, its neighbours' summaries) is made anew, and how long a
  round is.
- Law carried: (1) one shared rate set by the busiest area holds every worker to that area's pace. (2) Rates in
  powers of two under a longest interval, so that many areas renew together and one preparation serves them.
  (3) A setting held to steps and worked out again from its own outcome can alternate without end: it moves one
  step at a time, grows only at aligned points, and is tested downward. (4) A round is an era: every area level
  at its end and nothing from after it needed; with its length near the harmonic mean of the areas' own
  intervals the stores and the work are each under twice. The step becomes an area's interval of renewal; the
  criterion h becomes the landings per unit of time in and next to the area. No counterpart: time symmetry, the
  energy integral, the N^(2/3) law.
- Condition carried: (3) holds for any sizing the kit works out again in steps (variants per place, the size of a
  piece, the model's tier); the quarter of one per cent is the example's. (4) meets the record's group 2, point 5
  (preparation closed during a round) and gives the round a length. Whether areas' own rates differ by orders,
  which is what makes (1) bind, is not known; countable from transcripts as landings per area per job.
- Size carried: the field's: two per change; an era's cost under twice; 0.25 %. In the kit [mine]: Q4's lapse is
  a floor under the longest interval that is of use for a prefix a model reads: an area renewed less often than
  every T_L pays a write to the cache at each renewal in any case.
- Group: 5; also 2 (point 5) and the record's section 5, row 3.
- Competes with, depends on: competes with adding found work at once (section 5, row 3).
- Opened: `makino-etal2006-blocktimesteps/text.txt` 100 to 168 and 374 to 401; `gadget2-springel2005/text.txt`
  1039 and 1066 to 1067. The rest account only.

### S8a-1. The same flow passes every level: how long a unit may hold an item
- From: `ACC-P35`: P35-6 (lines 695 to 710). `ACC-P36`: P36-1 (lines 22 to 75), P36-7 (lines 212 to 216), P36-12
  (lines 31 to 75), P36-21 (lines 551 to 632), P36-22 (lines 635 to 650).
- In the field: the same output of the heart passes the aorta and the whole bed of capillaries, so the speed at a
  level is the flow over that level's total cross-section. **Law:** continuity, v_k = Q / A_k. Sizes: one vessel's
  cross-section falls by 10^6 from aorta to capillary; there are "about 10^9 capillaries", their total cross-section
  "about 1000 times larger than that of the aorta", the speed "about 1000 times slower", from about 40 cm/s to under
  1 mm/s (P35-6; dog, mesenteric bed) [account]. The textbook table, read by order because its column stands one row
  below its names: aorta 2.5, small arteries 20, arterioles 40, capillaries 2,500, venules 250, small veins 80,
  venae cavae 8 cm2; "33 cm/sec", "0.3 mm/sec" and "1 - 3 sec" beside the letters "RT" (`umd-fisher-lecture6` lines
  61 to 71) [opened; the pairing is mine]. 2,500 over 2.5 is 1,000 and 33 cm/s over 1,000 is 0.33 mm/s [mine]. "An
  artery branches 6 to 8 times, forming arterioles"; these "branch 2 to 5 times to form capillaries"; "About 10
  billion capillaries with a total surface area of 500 - 700 m2" (P36-21) [account]. Each tier has one job: arteries
  carry and store pressure, arterioles are the valves, capillaries are "the site of gas, solute, and fluid
  exchange", veins return and store volume (P36-1, P36-12); "The slow flow rate enables time for the exchange"
  (P36-7). Flow in one capillary is intermittent; "the vastness of the capillary bed allows for key averages to be
  considered" (P36-22) [account]. Condition: every unit of flow passes every level; the two counts of capillaries
  (10^9, 10^10) are of different scope and are not reconciled in the accounts.
- In the kit: the levels of the tree of work, from the root through which every place passes to the leaf requests.
  As a rule: the time a unit may hold a place is the number of units working at its level over the tree's rate.
- Law carried: T = N_k / t_k at every level k [mine: Q becomes T; a level's cross-section becomes N_k, the units
  working at once; the speed becomes 1/t_k]. So T is at most the smallest N_k / t_k over the levels, and that level
  sets the rate. Cross-section as a continuous quantity has no counterpart.
- Condition carried: "every place passes every level" holds for work handed down a tree and results handed up; the
  record's group 1, point 3 removes the pass for pieces that do not meet. The field's averaging does not hold: the
  kit's leaves are tens to hundreds, not 10^9, so single leaf times matter.
- Size carried: for illustration, 100 leaves at 30 s a place give T up to 200 places a minute; a single unit above
  them keeps pace only if it holds a place 0.3 s; a unit that is a model turn of 20 s passes 3 places a minute
  whatever the leaves do; a level of such turns keeps pace with those leaves at 200 x 20/60 = 67 units [mine]. The
  time of one request per kind of place is Q13, not measured.
- Group: 5 (touches 1).
- Competes with, depends on: the record's group 5, points 1 to 3 (a program at the centre; the planner as the
  centre that binds; the rate set at the bottleneck) and group 1, point 3; S8a-8 (where the valve sits); S8a-11.
- Opened: `tree\vessels\umd-fisher-lecture6\text.txt` lines 55 to 76.

### S8a-8. The valve sits one tier above the end units, in parallel branches; the fourth power that gives it reach
- From: `ACC-P35`: P35-3 (lines 543 to 628), P35-7 (lines 712 to 727, 1291 to 1294). `ACC-P36`: P36-3 (lines 106 to
  116, 157 to 161), P36-5 (lines 166 to 199, 209 to 210), P36-14 (lines 104 to 165).
- In the field: **Law:** "R=Δp/Q=128Lμ/(πD⁴)"; "a 16% decrease in diameter gives a doubling of flow resistance"
  (P35-3). "About 2/3 of the resistance to flow in the peripheral circulation is in the small arterioles", whose
  diameters change "as much as four times", so "flow can change up to 4^4 = 256 times" (P36-14). Veins at twice the
  diameter have "a 16-fold reduction in flow resistance", so the pressure drop is "in the small arteries and
  arterioles" and "active control of the diameters of these vessels has the potential to modulate blood flow over a
  wide range" (P35-7). "Variation in blood flow to individual tissues/organs is possible because the arterioles are
  arranged in parallel not in series. Total blood flow through all of the arterioles of the body always equals
  cardiac output"; skeletal muscle takes "approximately 20% of the cardiac output" at rest and "as much as 85%" in
  exercise (P36-5) [account]. The price of the fourth power: "precise control of vessel diameters is needed ...
  Lack of such control can lead to maldistribution of blood flow" (P35-3). Conditions: a rigid uniform tube, a
  Newtonian fluid, steady laminar flow; below about 300 micrometres the law departs. Two entries disagree: P36-5 has
  the arterioles' total cross-section as "the smallest"; the table opened for S8a-1 has the aorta smallest at 2.5
  cm2 and the arterioles at 40. Neither is carried as a size.
- In the kit: where the sharing of work between areas is set. As a rule: the valve that shares sits at the level
  where most of a place's waiting is, one tier above the leaves, with the areas side by side under one source.
- Law carried: the rule of place carries with its measure: a level's share of the path's resistance becomes its
  share of a place's waiting, and a valve acts only where the waiting is (the field's two thirds). The parallel
  arrangement carries: the sum over areas equals the total, so one area's share moves without anything changing at
  the root. **The fourth power has no counterpart**: the kit's valve is a count of leaves allowed at once and the
  flow is linear in it. With it go both of its effects, the wide range from a small change and the need for exact
  control.
- Condition carried: areas in parallel under one source: a choice, and the record's group 1 makes it for pieces
  that do not meet. That most waiting lies one tier above the leaves is not known for any job.
- Size carried: the field's range, one branch from a fifth to 85 % of the whole with the total unchanged, is a
  range of sharing and carries as such. Where the kit's waiting lies has to be measured first (list e, 4).
- Group: 5.
- Competes with, depends on: the record's group 5, point 3 (the rate set at the bottleneck, starts pulled by its
  free capacity) places the valve at the bottleneck; this places it by share of waiting (list d, 9); S8a-1; S8a-9.
- Opened: account only.

### S8a-9. The source holds one head; each tissue sets its own flow; the output is the sum of the local flows
- From: `ACC-P35`: P35-2 (lines 253 to 271). `ACC-P36`: P36-4 (lines 118 to 147), P36-6 (lines 176 to 195), P36-13
  (lines 78 to 102), P36-26 (lines 927 to 969), P36-27 (lines 971 to 1038), P36-28 (lines 1044 to 1062), P36-29
  (lines 1064 to 1095).
- In the field: "Blood flow to tissues matches needs of tissues"; "Changes in cardiac output cannot meet the high
  and low demands of blood from a variety of tissues"; "Cardiac output is controlled by the sum of all local tissue
  flows"; "Increased demand causes an increase in output (to a point)"; "Arterial pressure is controlled
  independently of local blood flow control and cardiac output control" (P36-13). **Laws:** "TPR=(MAP−CVP)/CO"
  (P35-2); "CO x TPR = MAP"; "If the flow in is greater than the flow out, blood will collect in the arteries and
  MAP will rise" (P36-4). "Each tissue controls its own blood flow, maintaining the necessary flow but not
  exceeding it", on two time scales, "Seconds to minutes" and "Days, weeks, or months" (P36-26). The local signal
  is the lack of oxygen, by a released substance or directly; the text names both theories and decides neither
  (P36-27). After a cut the flow overshoots, and "Hyperemia lasts in accordance with diminished blood flow - for
  seconds if blood flow has been interrupted for seconds, hours if ... for hours"; muscle flow can rise 20 times
  (P36-28). A rise in pressure raises flow, "but within a minute blood flow returns to normal" (P36-29) [account].
  Conditions: the tissues lie in parallel; the pump is below its limit; one of the two theories of the local hold
  "implies a possible positive feedback loop" and is thought to apply "to a few tissues".
- In the kit: who sets each area's rate. As a rule: the root holds one common quantity steady (a head), each area
  opens and closes its own leaves by its own need against it, and the total is what the areas draw, up to the
  source's limit.
- Law carried: F = sum of f_i; f_i = P / R_i with R_i set inside area i by its own need; the root's one task is to
  hold P as the sum of 1/R_i changes [mine: the field's three formulas with CO as F and MAP as P]. The head has no
  ready counterpart; whatever is held common (a number of starts allowed per free slot, a level of the ready stock)
  would have to act on every area alike and be raised by the root as areas open. The debt rule carries: after a
  cut of length t an area runs above its usual rate for a time that follows t.
- Condition carried: parallel areas: as S8a-8. Below the limit: by R3 the kit's source is at or over its sustained
  rate for the sessions measured, which is the field's "to a point" already passed; there the total is fixed and
  S8a-7's first form holds. A local signal of need: the area's own waiting places (a count a program has).
- Size carried: the field's within a minute, and its 20-fold range for one tissue, are its own. Nothing can be
  computed for the kit before the source's limit in tokens a minute is measured (Q2, Q3).
- Group: 5.
- Competes with, depends on: the record's group 5, point 3 (the rate set at one place, the bottleneck) and point 5
  (variables held constant): here one variable is held and all rates are left local (list d, 2); S8a-10 (what takes
  over at the limit); S8a-12 (a local rule for capacity, not only for opening).
- Opened: account only.

### S8a-10. Loops layered by time, each with its own kind of law: a fast one that resets, a slow one that integrates, and alarms with thresholds
- From: `ACC-P36`: P36-31 (lines 1120 to 1155), P36-33 (lines 1202 to 1289), P36-34 (lines 1290 to 1465), P36-35
  (lines 1468 to 1580), P36-36 (lines 1581 to 1644), P36-37 (lines 1646 to 1826), P36-38 (lines 1829 to 2005),
  P36-39 (lines 2006 to 2097).
- In the field: after a loss, first nervous reflexes, then mechanisms acting "over the course of minutes to hours",
  and "Finally, renal-blood volume control mechanisms dominate" (P36-39). The fast central loop: "Response begins
  within seconds, and pressure can be doubled in 5 to 10 seconds"; a centre holds a tone at all times, so the
  vessels are partly closed at rest and can be moved both ways (P36-34). Its sensor is steep at the normal value and
  "the rate of autonomic reflect is directly related to the rate of change in arterial pressure"; it buffers rises
  and falls alike; "System resets after 1 to 2 days" and "plays no role in the long term maintenance" (P36-35). The
  local loop leaves an error: pressure from 100 to 150 mmHg "causes blood flow to increase 100%, and within 30 to
  180 sec blood flow returns to 15% above normal"; the slow local loop, a change in the number of vessels, "moves
  this 15% elevation back to nearly normal levels within a few weeks" (P36-31). **Law of the slowest loop:** two
  curves, the kidney's output against pressure and the line of intake; "arterial pressure is always returned
  exactly back to the equilibrium point between these two relationships"; "Equilibrium can only be changes by
  shifting one of the two relationships"; a rise in resistance elsewhere raises pressure for a time and leaves the
  equilibrium where it was; the loops of this kind have "an almost infinite gain" (P36-37, P36-39). Alarms: one
  "does not occur until arterial pressure falls below 80 mmHg"; the strongest is "Initiated only when arterial
  pressure falls below 60 mmHg", can raise pressure by 250 mmHg "for up to 10 min", and closes peripheral vessels
  "partially or totally"; neither is "a typical regulator mechanism" (P36-36). When the slow loop's own inflow is
  narrowed, "arterial pressure rises over the course of days to reestablish renal pressure": the level defended is
  the level at the sensor (P36-38). Signals differ by range: carried in the blood to the whole body, to "cells in
  the immediate environment", or to the sender itself (P36-33) [account]. Conditions: slides after a textbook; the
  curves are figures and absent from the plain copy.
- In the kit: the loops that hold the tree of work's rate and its spend on the meter. As rules: loops stand apart
  in time by one to two orders; the fast central loop answers change and lets go; the level is held by the slowest
  loop, which acts until the error is gone; alarms are silent until a threshold well below the normal value.
- Law carried: (1) separation in time: seconds, minutes to hours, days to weeks; the record's group 5 has "at
  least four times faster" from another field. (2) A loop whose answer follows the rate of change and whose sensor
  resets cannot hold a level: the record's group 5, point 8 (a raised setting returns by itself) with its
  consequence. (3) The slowest loop's law carries in form: output rising steeply with the level, intake as a line,
  the level at their crossing; nothing but a shift of one of the two moves it [mine: for the meter, the level
  becomes the window's use, output the rate at which admitted work is stopped or finished, intake the admission of
  new work]. (4) A loop that corrects in proportion leaves a share of the disturbance: the field's 15 of 100. (5)
  The level defended is the one at the sensor: a reading that is late or filtered moves the true level.
- Condition carried: a sensor for the level at the root: the record's section 6, item 6 (how late the meter's
  reading is, and whether a program can read it), not known. The slow loop needs a job long enough for it to act:
  the kit's jobs last minutes to hours, the window five hours and a week.
- Size carried: residue of the fast local loop 15 % of the disturbance after 30 to 180 s; reset of the fast sensor
  1 to 2 days; alarms at 80 % and 60 % of the normal 100 mmHg, the strongest limited to 10 minutes. These are the
  field's proportions; the kit's follow from the meter's own log (the record's group 5, point 4: a rise of 43
  points in ten minutes).
- Group: 5.
- Competes with, depends on: the record's group 5, point 4 (a set point set back from the limit: a fixed set-back,
  where this is an accumulating correction), points 6 and 7 (what is given up in order; stop starting first: the
  field's alarms do the second, at a threshold) and point 8; S8a-9.
- Opened: account only.

### S8a-11. A closed circuit: the pump sends what returns, the stock sits on the return side, a store smooths the pulses
- From: `ACC-P35`: P35-12 (lines 931 to 947), P35-20 (lines 1289 to 1318). `ACC-P36`: P36-9 (lines 256 to 268),
  P36-17 (lines 275 to 318), P36-18 (lines 321 to 437), P36-19 (lines 439 to 504), P36-20 (lines 505 to 548).
- In the field: "the heart can only pump out what enters" (P36-9); "Increase in cardiac output decreases central
  venous pressure"; "Increase in venous flow increases" it (P36-19). "More than 60% of the circulating blood is in
  the veins", which constrict to hold pressure through "up to 20% blood loss"; they are "about 8 times more
  distensible than arteries" (P36-20, P36-17). Valves make the return one-way; standing still the pressure at the
  feet is 90 mmHg, walking 25; where two sets of valves fail a local loop forms, the "private circulation" (P36-20,
  P35-20). **Law of the store:** the large arteries take blood in at each beat and give it out between beats, a
  resistance and a compliance side by side, which gives "the exponential decay of arterial pressure during
  diastole" (P35-12); "Degree of damping is almost directly proportional to the product of resistance and
  compliance" (P36-18); "Vascular Compliance = Increase in Volume / Increase in Pressure"; after a step in volume
  the pressure rises and then "slowly ... is returned to near normal levels" (P36-17) [account]. Conditions: the
  lumped store leaves out waves and their reflection; the curves of the slides are absent.
- In the kit: what goes round is slots, with the places they carry: out to a leaf, back through check and landing,
  free again. As rules: starts a minute equal returns a minute; the stock of places in flight sits where they stay
  longest; a stock next to a source that comes in pulses evens the leaves' supply.
- Law carried: in a closed circuit at rest the flow is the same on both sides, and the share of the whole stock
  found on a side is that side's share of the time round: residence = stock / flow [mine, from continuity]. The
  field puts more than 60 % of its stock on the return side at low pressure, and can press a fifth of the whole out
  of it. The store's law carries only in part: its outflow follows its level, which gives the exponential decay and
  the product of resistance and compliance; the kit's ready stock is drained by free slots, not by its level, so
  the decay law has no counterpart and what is left is that the stock must cover the leaves' rate for the time
  between two pulses [mine].
- Condition carried: a closed circuit: met for slots, not for tokens (tokens are used up). A return that is
  one-way: met where a result, once handed to the check, does not come back to the same leaf (the record's group 7
  sends failures round by another way).
- Size carried: the field's 60 %, 20 % and 8-fold are its own. The share of a place's time spent after its write
  is the record's measurement 15, not measured.
- Group: 5 (touches 7 and 8).
- Competes with, depends on: the record's group 7, points 4 and 5 (the loop's load; one flow in the loop fixed),
  group 5 (the hedging stock, from another field) and group 1 ("limited by the backend"); S8a-1; S8a-9.
- Opened: account only.

### S8a-12. No blueprint: every segment grows or shrinks by one rule on its own signals
- From: `ACC-P35`: P35-25 (lines 1485 to 1507), P35-32 (lines 164 to 176, 327 to 345), P35-33 (lines 182 to 187),
  P35-34 (lines 159 to 160, 187), P35-35 (lines 160 to 161, 188 to 189), P35-41 (lines 291 to 293). `ACC-P36`:
  P36-50 (lines 282 to 323), P36-62 (lines 47 to 132), P36-64 (lines 134 to 147), P36-65 (lines 149 to 158), P36-66
  (lines 160 to 167), P36-68 (lines 219 to 274), P36-69 (lines 276 to 304).
- In the field: with more than 10^9 vessels and changing need, the structure "cannot be predetermined for every
  individual vessel"; it comes from "the more or less autonomous behavior of many individual vessels", against "an
  'engineering' solution ... in which a predetermined and often highly symmetrical structure is designed" (P35-32).
  **Law:** "(1/D_i)(dD_i/dt) = F(S_1,...,S_M)", the same F for every segment; "The outcome is not calibrated
  against a 'blueprint' ... Therefore, the response characteristics must be balanced to guarantee adequate
  structural and functional properties and stability" (P36-62). With shear alone, "F = k(τ − τref)" where "τ =
  32Qη/(πD3)": one segment settles at the target, which is Murray's law (S8a-4) reached without computing it. **Its
  failure:** "two identical segments connected in parallel, and fed by a fixed total flow rate ... if the diameter
  of one segment is increased, it will experience a higher shear stress than the other segment and tend to increase
  further ... the diameter of one segment approaches zero and the other carries the entire flow"
  (`pries-secomb-shear-adaptation` lines 138 to 147) [opened]. **The cure:** "When the diameter of a given segment
  drops to a level at which the flow is inadequate to satisfy metabolic demands ... a growth signal is generated
  which inhibits further decrease", and "inclusion of such a signal can lead to stable network structures including
  multiple parallel pathways" (P36-66). **The full rule** (lines 230 to 252) [opened]: relative growth of diameter
  = k log(shear/reference) divided by a term in wall thickness, + k_md (S_m + k_c S_c), - k_sd; "Sm = log(1 +
  Jm/[Q + QR])", the metabolic signal rising as oxygen falls below a reference; "Sc = Jc/(Jc + J0)", the conducted
  signal (S8a-13); the last term "the tendency for inward remodeling ... in the absence of hemodynamic or metabolic
  stimuli"; a second equation of the same form for the wall's mass. "These steps are iterated until a steady state
  is achieved in which the sum of all positive and negative stimuli for a given segment approaches zero." Seven
  sensitivities; networks of 300 to 1,000 segments, one of 546 (P36-68, P36-69). The pressure signal makes the
  supply side narrow and the return side wide (P35-35, P36-65). A segment's kind is not fixed: "capillaries can
  become conductance vessels" and the reverse (P35-41). The sensitivities cannot be set on one measure: more
  sensitivity to shear evens the shear and saves energy and raises the pressure at the capillaries; reactions
  "cannot be optimized solely with respect to low energy dissipation" (P36-69). The unevenness the rule works
  against is "an inevitable consequence of the geometrical constraints and stochastic mechanisms involved in the
  growth" (P35-25). The preferred level of shear is a set point that a cell's own make-up moves (P36-50)
  [account]. Conditions: vessels "completely plastic", less true of large ones; steady state only; "the model is
  not necessarily complete".
- In the kit: the capacity of each unit of the tree of work (slots, a share of the rate), changed by a rule the unit
  applies to what it sees itself. As a rule: capacity grows where use is above a set point or need below is unmet,
  shrinks where neither holds, and no plan of the tree exists.
- Law carried: (1/c)(dc/dt) = k_u log(u / u_ref) + k_m (S_m + k_c S_c) - k_s [mine: the field's equation 3 with
  diameter as c and shear as u, the unit's use for its capacity; S_m the unmet need of the leaves it feeds; S_c the
  count passed up from below, S8a-13; k_s a standing shrink, which removes a unit that gets no signal]. The failure
  carries with its condition: under a fixed total, two parallel units, the first term alone. If a unit's draw goes
  as c^m and use is counted as f / c^g, then u goes as c^(m - g): unstable above zero. The field has m = 4, g = 3.
  A share of a fixed total in proportion to slots, with use counted per slot, has m = g = 1: the split then drifts
  and nothing brings it back [mine]. No counterpart: the wall's thickness and its equation; the pressure signal.
- Condition carried: a fixed total: met where the meter binds (R3). Complete plasticity: slots can be moved at
  once; a prefix written to the cache cannot (Q4). Steady state: broken; a job starts and ends empty (the record
  says the same of its group 5). Seven sensitivities to balance with no blueprint to check against: the cost the
  record's group 5 quotes from another field for one optimising controller.
- Size carried: none; m, g and the gains are not known for the kit. The field's networks have 300 to 1,000 segments.
- Group: 5.
- Competes with, depends on: the record's group 5 (one dispatcher that recomputes sizes; variables held constant)
  and group 4 (winners expanded; dominance: the same form as the field's failure): list d, 2 and 8; S8a-4; S8a-13;
  S8a-14.
- Opened: `tree\vessels\pries-secomb-shear-adaptation\text.txt` lines 134 to 147 and 219 to 258.

### S8a-13. Need is told upstream and summed at each branching; without it the short path takes the flow
- From: `ACC-P35`: P35-36 (lines 189 to 229), P35-43 (lines 59 to 64, 310 to 325, 342 to 344), P35-65 (lines 553 to
  581). `ACC-P36`: P36-30 (lines 1099 to 1118), P36-67 (lines 169 to 217, 306 to 309).
- In the field: a short path from the supply side to the return side has a steep pressure drop, so high shear, and
  sits in the same oxygen as its feeder; rules on local signals "would therefore favor growth in the short pathway,
  generating a functional arterio-venous (A-V) shunt" at the cost of the long paths (P35-36). Models with only
  local signals "were not capable of predicting observed distributions"; "The additional assumption of upstream and
  downstream information transfer along vessels was needed": downstream by the blood itself, upstream by a signal
  conducted along the wall (P36-67). **Law:** the conducted signal of a segment is that of its downstream end plus
  its own metabolic signal, weakened along its length, "exp(−0.5Ls/L0)" with L0 the length constant; "conduction
  occurs in the upstream direction only at vascular branch points" (`pries-secomb-shear-adaptation` lines 249 to
  250 opened; the legend by the account). Size: "the length constant of the conducted signal should be above 2 mm"
  (P35-36). With conduction cut, "a short proximal arterio-venous shunt ... carries most of the inflow"; further
  out "the arterial vessels nearly disappeared and hypoxia is observed" (P36-67). Local control "can dilate only
  small microvessels"; the vessels upstream widen by another signal, the shear of the raised flow itself (P36-30).
  Where conduction is lost, dense and disordered networks are badly supplied: "high vascularity does not guarantee
  adequate and efficient vascular beds" (P35-43); other models needed "a chemical inhibitor to avoid arteriovenous
  shunts" (P35-65) [account]. Conditions: "Conclusive experimental evidence for this hypothesis has not so far been
  obtained"; the role "was suggested solely based on model simulations".
- In the kit: what a unit between root and leaves knows of the leaves below it. As a rule: each unit receives, from
  below, the count of leaves with unmet need that hang on it, summed at every branching, and keeps its capacity by
  that count as well as by its own use.
- Law carried: S_c(unit) = sum over its children of (S_c(child) + S_m(child)), each weakened by exp(-0.5 l / L0)
  [mine: the field's relation with the sum written out at a branching]. The weakening has no counterpart a program
  must keep: a program passes the exact count (L0 without limit). What carries is the direction and the place of
  the sum: upstream only, added at branchings; downstream the result travels with the work.
- Condition carried: the shunt needs capacity that follows local use (S8a-12) or a keep that goes to the first to
  return (the record's section 5, row 1). Where one program allots all capacity from the whole count, the condition
  is not met and the mechanism has nothing to cure. The field's short path is the kit's cheap, quick place.
- Size carried: none. The field's 2 mm stands against segments of a network of 546.
- Group: 5.
- Competes with, depends on: S8a-12 (it needs this); the record's group 4 (dominance: the first to pass starves the
  rest) and section 5, row 1; group 10, point 2 (talk between running workers does not carry: this signal is a
  count passed by the structure, not a message between workers).
- Opened: `tree\vessels\pries-secomb-shear-adaptation\text.txt` lines 219 to 258.

---

### S8a-16. The busy conduit is doubled in place; two small ones under the highest flow are merged into one
- From: `ACC-P35`: P35-61 (lines 147 to 159), P35-63 (lines 528 to 551), P35-66 (lines 583 to 597, 1818 to 1819).
  `ACC-P36`: P36-42 (lines 120 to 139, 315 to 319).
- In the field: raised flow is "a prerequisite for initiation of capillary splitting aimed to restore blood flow
  and shear stress in the duplicated segments"; it happens only where there is flow (P35-63). Sizes: a sustained
  rise "between 50 and 60%" starts it; in one tissue the value "Prior to splitting" was 11.4 +/- 1.0 where the
  resting value was 5.6 +/- 0.8 (`capillary-pruning-2020` Table 1, lines 375 to 383, 479 to 485) [opened]; the
  first pillar across the vessel in "40 min to few hours", the whole division "in 3 days" (P35-61). It begins at
  spots of low shear inside a vessel of high flow, where the flow has risen sharply after a low: "sharp gradients
  ... promote capillary duplication" (P35-63). The reverse: "two small vessels fuse into one vessel with a larger
  diameter"; this "was restricted to the highest blood flow"; it "automatically select[s] the fused vessel segment
  according to the magnitude of blood flow velocity, which contributes to enlarging the vessel diameter and forming
  a tree-like structure"; the order of sizes stands by embryonic day 9.0 to 9.5, the first mesh at 8.5 (P36-42). Doubling and
  removal are "two different mechanisms ... coordinated in time and space" (P35-66) [account]. Conditions: how the
  raised flow starts the division "is far from being understood"; the two are "still often considered independent".
- In the kit: a unit whose load has risen and stayed up is made two side by side; two small neighbouring units
  where the flow is highest are made one larger. As rules: the trigger is a sustained rise, not a peak; a trunk is
  made by merging where flow is highest.
- Law carried: a unit split in two equal halves carries half the flow in each, so its load for its capacity halves
  [mine]. Read with the field's sizes: started at about twice the resting value in one tissue, the split brings
  each half back to about the resting value, which is what "aimed to restore" says. Merging is the same law run
  backwards at the place of highest flow, and is how a mesh of equals becomes a tree with a trunk.
- Condition carried: a rise that is sustained: the course in time is read (S8a-15, P35-64). Flow present. A unit
  that can be doubled in place: in the kit a second unit on the same prefix (Q5: whether a second request reads a
  prefix the first wrote, not exercised).
- Size carried: a sustained rise of 50 to 60 %; about twice the resting value before the split in one tissue; hours
  to three days. None can be computed for the kit.
- Group: 5 (touches 4).
- Competes with, depends on: the record's section 5, row 8 (the first move under overload: more capacity at the
  loaded stage, or stop starting) and its entry on cutting the slow pieces finer and running them first; S8a-12;
  S8a-15.
- Opened: `tree\vessels\capillary-pruning-2020\text.txt` lines 340 to 489.

---

