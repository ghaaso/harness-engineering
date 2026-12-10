# Group 6

31 blocks, from: S2 S3a S3b S4a S4b S5a S5b S6b S7 S8a S8b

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

### S3a-22. Roles with fixed tools and typed outputs; a model per role
- From: `ACC-P48` P48-18 (SWE-AF l.376-419), P48-19 (l.421-466), P48-39 (Codeswarm l.203-238); `ACC-P46` P46-8
  (ADAS l.2165-2167).
- In the field: "22 specialized agents ... Each agent is a reasoner endpoint with typed input/output schemas and a
  defined tool set": planners read only; the reviewer reads and runs but does not write; coder and tester have all
  tools; the synthesiser has none. The model is resolved in order: "runtime defaults → models.default →
  models.<role>"; one runtime's base is a middle model and its synthesiser a small one. Codeswarm resolves a
  worker's runtime and model by five steps, and with a value missing the "launch fails rather than silently running
  with incomplete auth". ADAS: a strong model designs, a cheaper one runs what was designed, "to reduce compute
  cost"; the runs are "the primary expense" ($300 to $500 a search; no token counts).
- In the kit: `TRANSFER.md` group 6, point 1 (b): the least strong-model tokens; CLAUDE.md rule 5's routes [record].
- Law carried: none in the texts; the record's cascade is the law that would size it.
- Condition carried: the role's model comes from a table, not from a measured pass share per kind of place (Q8).
- Size carried: none.
- Group: 6
- Competes with, depends on: S3a-34 (a fast model acting under a slow one).
- Opened: account only.

### S3a-28. Tokens counted by kind, by model, at three levels
- From: `ACC-P48` P48-40 (Codeswarm l.240-258). And X-273 l.2811-2815 (appendix N), read here.
- In the field: usage is "model-aware"; each model has prices per million for input, cached input, output and
  reasoning output; totals stand at swarm, task and project; totals over several models are labelled "mixed".
  ParallACT's one number: effective tokens = input + cache-write + 0.1 x cache-read + 5 x output, weights that
  "approximate Claude Opus 4.8's per-token rates" (S3a-8); across harnesses the cache-write term is left out, being
  "not reported for every model", and one harness "reports no cache reads, so all of its input counts as fresh"
  (l.2811-2815).
- In the kit: `TRANSFER.md` group 6, point 2 (a run reported against its target) and Q3.
- Law carried: effective = the sum over kinds of weight x tokens. A price list's weights (1, 1, 0.1, 5) are a first
  guess for Q3; how the plan's meter weighs each kind stays unknown [record].
- Condition carried: the counts depend on what the harness reports; two harnesses were not comparable there.
- Size carried: [mine] under those weights the one-agent run of S3a-8 (197.6 K effective) is 43 % re-reads of the
  cache (0.1 x 854.8 = 85.5), 37 % output (5 x 14.6 = 73.0), 19 % cache writes (37.7), under 1 % fresh input (1.4).
- Group: 6
- Competes with, depends on: `TRANSFER.md` section 6, item 1 (the four small runs that measure Q3).
- Opened: parallact l.185, 2811-2815, table 18 (l.2223-2344). P48-40: account only.

### S3a-49. A target turned into a price; the price of a limit; the hard constraint swapped for an easy one
- From: `FIELD-KIT-learning.md` A8-007 (D4 mechanism 2), A8-012, A8-013, A8-014 (D10), A8-025 (D6 mechanism 1),
  A8-026 (D6 mechanism 2).
- In the field: maximise J(N) = A P(N) - costs subject to P(N) >= P^: solve without the target; if it is missed,
  raise A to A' and search on A' until P(N*(A')) = P^; this "is essentially finding the unique Lagrange
  multipliers" [opened shi_b l.514], A' - A being the target's price; worked: A = 1500 misses, A' = 4535.82 lands
  on the target [opened l.424]; of 739 random lines 98.92 % are within 6 % of a search over the surface [opened
  l.1111]. A second priced constraint: a part may not wait longer than a window, or it is "sent back to be cleaned
  again" [opened shi_c l.16]; by Little the window becomes mean stock <= window x rate, which bounds the average
  wait, not the longest; five cases by which constraints bind. The swap (A8-007): least room for a required rate
  is hard, since the search creeps along the constraint and "all steps will be small and there will be many
  iterations" [opened line_opt l.585]; the best rate at a fixed total room is easy, and a one-dimensional search
  on the total finishes it. The general law: with a constraint loosened by u, the best value is at least p*(0) -
  lambda* u; with a large multiplier and a tightened constraint the best value "is guaranteed to increase greatly"
  [opened boyd l.14476]; the multipliers "are exactly the local sensitivities" [opened l.14532]; a constraint that
  does not bind "can be tightened or loosened a small amount without affecting the optimal value" [opened
  l.14578]. A lower bound only; needs strong duality.
- In the kit: `TRANSFER.md` group 6, point 2 (a target per job) and its method, part 5.
- Law carried: a required pass share or time is met by raising the worth A given to a landed place in the
  unconstrained trade against tokens until the target holds; A' - A is what the target costs a place. The window:
  a prefix lapses five minutes after its last hit [record, Q4], so places waiting on it obey mean number <= 5
  minutes x the rate of use, and one past the window pays the prefix again.
- Condition carried: P monotone and concave in the sizes and a fast evaluator of P: the kit has no evaluator yet
  (S3a-47). The window law holds the average, not each place.
- Size carried: [mine] at 2 places a minute on one prefix, at most 10 waiting on average inside the window.
- Group: 6
- Competes with, depends on: S3a-47; `TRANSFER.md` section 5, row 9 (sizes recomputed or held).
- Opened: shi_b l.424, 514, 1111; shi_c l.16; line_opt l.585; boyd l.14476, 14532, 14578.

### S3b-17. The small side is sent whole to every worker and the large side is left where it is; the sending is a serial step
- From: `ACC-AR1` AR1-27 (X-093 `G/ds/TreeRegionJoin.scala` 26 to 131; `Doc/api/joins.rst` 1 to 110, 186 to 240;
  `Doc/benchmarks/algorithms.rst` 16 to 21), AR1-28 (`Doc/algorithms/reads.rst`, `dm.rst`, `ri.rst`, `bqsr.rst`;
  `Doc/benchmarks/algorithms.rst`, `storage.rst`).
- In the field: one side of a join is collected into one sorted array, sent to every worker, and each partition of
  the other side looks its items up in it; nothing is regrouped. Law of use, from the documentation: the first form
  (S3b-16) "should be used if the right dataset is too large to send to all nodes and both datasets have high
  cardinality"; this one "when the right side of your join is small enough to be collected and broadcast out, and
  the larger side of the join is unsorted and the data are too large to be worth shuffling, the data are
  sufficiently skewed that it is hard to load balance, or you can tolerate unsorted output" [opened]. Its price:
  "most of the algorithms in ADAM scale linearly as the amount of compute resources is increased. The significant
  exception is BQSR ... The broadcast introduces a serial step that runs for several minutes, as the multiple
  gigabyte mask table is broadcast to all of the nodes" [opened]. Conditions: joins that keep the sent side's order
  or its unmatched items are not offered [account]. From AR1-28, the stages as documented: one stage gathers
  observations per item, sums them into one table and applies it in a second pass (S5b-6 carries it from the
  thesis); one folds overlapping targets into maximal hulls by a merge of sorted sets, and items with no target go
  to a "null" target at random and are not processed (S5b-7); one groups items and keeps the highest-scoring of each
  group, and a variant fed input already grouped "eliminate[s] the first shuffle" [account]. Sizes: strong scaling
  measured from 1 to 32 executors of 32 threads and 200 GB each [opened]; "several minutes" for a table of several
  gigabytes.
- In the kit: what every piece needs and is small goes whole into the shared prefix; the large side (the code) is
  not regrouped for it. The write of that prefix is a step that every worker waits for. A rule the kit could follow:
  the documentation's rule of use, read with "small enough to send to all" as "small enough for the root of the
  prefix".
- Law carried: T(p) = t_send + t_work / p, so the share s of the record's group 1 holds t_send, and it grows with
  the size of what is sent. What becomes what: the broadcast, the write of the root prefix to the cache; the nodes,
  the requests that read it. A second rule from AR1-28: where the input already comes grouped the way a stage needs,
  the stage's regrouping is left out.
- Condition carried: met: the root prefix is written once and read by all (if Q5 holds). Different: the field pays
  the sending once per run; the kit pays it again whenever the entry has lapsed (Q4). Not known: Q5; the time of one
  cache write.
- Size carried: none for the kit. S5b-38 found the platform's own figure for one way of starting helpers: they are
  held until the first one's response has begun, for at most 5,000 ms.
- Group: 6 (1 (a), the order of text by sharing). Also 1 (s is engineered).
- Competes with, depends on: S3b-16; S3b-11; S5b-5 (a shared fact copied into every record); S5b-6, S5b-7. The
  comparisons with another toolkit in AR1-28 (1.4 and 1.1 times) and its storage shares are not carried: list (b).
- Opened: `Doc/api/joins.rst` 15 to 30; `Doc/benchmarks/algorithms.rst` 7 to 25.

---

### S3b-24. One costly opening shared by all who ask within an interval; one status call for all who wait, never faster than a least interval
- From: `ACC-AR2` AR2-12 (X-095 `engine/transports.py` 28 to 143), AR2-13 (`engine/processes/calcjobs/manager.py` 31
  to 303).
- In the field: the first request for a connection schedules its opening after a wait ("Wait for safe interval, then
  open the transport"), opens it only "if transport_request.count > 0", and every request made in the meantime
  receives the same future [opened]: "it will open the transport and give it to all the clients that asked for it up
  to that point. This way opening of transports (a costly operation) can be minimised" [account]. Users are counted;
  at zero the entry is removed before the connection is closed: "This prevents a race condition where a new task
  could get a reference to a transport that is being closed" [opened]. Status is asked the same way: jobs that wait
  for a change register for an update; one call to the scheduler answers all of them; jobs that register while a
  call runs wait for the next. Law: `delay = max(minimum_interval - elapsed, 0.0)`, and zero before the first call
  [opened]. Conditions: "these guarantees only hold per runner": two workers, or two accounts on one machine, each
  open and poll on their own; a failed call hands the exception to every waiting job, and each then retries by
  S3b-23 [account]. Sizes: 15.0 s before a remote connection is opened, 0.0 s for a local one; a least polling
  interval of 10.0 s [account].
- In the kit: (i) the first worker of an area that needs the area's prefix causes one write of it, and workers that
  ask within the gathering interval ride on that write; (ii) one reading of the meter, or of the workers' states, per
  least interval serves every part that waits for it.
- Law carried: open at t_first + D; N who ask within D share one opening; close when the count returns to zero, the
  entry removed before the close. Poll: next at max(I - elapsed, 0). What becomes what: the connection, a cached
  prefix; D, the time a first request needs before a second can read what it wrote.
- Condition carried: (ii) is met. (i) hangs on Q5; for one way of starting helpers the platform's own tool does it
  (S5b-38: held until the first response has begun, at most 5,000 ms). As in the field it holds per dispatcher: two
  sessions do not share a gathering. Not known: D for a direct request.
- Size carried: [mine] ten workers on a prefix of 20 K: unshared, up to ten writes of 20 K; shared, one write and
  nine reads; the price is a wait of at most D for each. How a write and a read weigh is Q3.
- Group: 6 (1 (a), text already paid for). Also 2 and 5.
- Competes with, depends on: S3b-11; S3b-17; S5b-15 (one connection per machine with a least interval, from the
  paper); S5b-38; S2-10.
- Opened: `engine/transports.py` 85 to 143; `engine/processes/calcjobs/manager.py` 232 to 249.

### S3b-46. A model per role, the cheaper one on the map and summary steps; a temperature per kind of run
- From: `ACC-AR5` AR5-20 (X-101 `src/paperqa/settings.py` 603 to 690, 756 to 822); `ACC-AR3` AR3-22 (X-097 `LLM.py` 1
  to 187); `ACC-AR4` AR4-7 (X-098 `src/virtual_lab/constants.py` 49 to 50; `run_meeting.py` 47).
- In the field: one system has three model roles with separate settings: the agent that picks tools, the model that
  writes the answer, the model that summarises and scores each chunk; the embedding model is a fourth. Another
  sends every call through one entry point that routes by the model's name, logs each call with its prompt, its
  reply and both token counts, and sends summarising work to a named older, cheaper model at low temperature. A
  third sets the model per agent and has two named temperatures, one per run. Law: none stated. Sizes: temperatures
  0.01 for summaries, 0.5 by default in the second system; 0.2 "consistent" and 0.8 "creative" in the third; a
  reply limit of 2,000 tokens in the second [all account].
- In the kit: the record's group 6, 1 (b): each kind of work at the least model strength that passes it. The entries
  give the roles three codes separate (choose the next step; write; summarise and score), not a law.
- Law carried: none in numbers.
- Condition carried: met by the repository's routes by kind of job (CLAUDE.md rule 5). Not known: the pass share per
  model and kind of place (Q8), without which the record's cascade cannot be computed.
- Size carried: none.
- Group: 6 (1 (b)).
- Competes with, depends on: S3a-22 (a model per role); S5b-22 (a cheaper worker makes width affordable); the
  record's group 4, point 3 (variants made different on purpose: a higher temperature is one named source of
  difference).
- Opened: account only.

### S4a-3. The prompt cache's rules as the platform states them: prefix, breakpoint, lifetime, what restarts it
- From: `ACC-P42`: P42-77 (`E\plugins_mods_api.md`:127-180), P42-78 (:182-190), P42-48 (`E\plugins_create.md`:160-221),
  P42-37 (`E\plugins_components.md`:284-318). `ACC-P43`: P43-46 (`E\plugins_mods_reference.md`:47-55). `ACC-O7a`:
  O7a-28 (H:1287-1348), O7a-T4 (H:3633-3667).
- In the field: "The API caches the start of a request, called the prefix, up to a cache breakpoint that you set ...
  Later calls then read it from the cache instead of paying the full input price for it" (:129). Static text first,
  changing text after the breakpoint. "`system` comes before `prompt` in the prefix, so a breakpoint in `prompt`
  covers `system` too, and a call with a different `system` misses the cache" (:167). **Lifetime:** "a cache entry
  lasts five minutes after its last use. The TTL comes from the user's Claude Code settings, not from the call. For
  one hour, set `subagentPromptCacheTtl` to `1h`" (:156). **Breakpoints:** "up to four" a request; one more returns
  an `api-error` (:157). **The check:** `usage.cache_creation_input_tokens` and `usage.cache_read_input_tokens`;
  "the first call writes tokens and later calls within the TTL read them"; every call writing and none reading means
  "the prefix differs between calls or the calls are further apart than the TTL" (:171-173). **Silent misses**, both
  fields at zero: "The prefix is too short: the API doesn't cache a prefix under the model's minimum length, and it
  returns no error"; caching disabled by a variable; a gateway strips the field "and still return[s] success";
  another mod rewrote the start (:175-180). A hook that appends to another's prompt keeps the breakpoints; one that
  "changes the start of `prompt` removes them" (:190) [all opened]. **In a running conversation:** a changed
  system-prompt section, tool description or tool list reaches the model only with `breakPromptCache: true`, and then
  "the prompt cache starts over, so that turn is slower and more expensive" (reference:49-55) [opened]; a plugin
  whose loading mid-conversation "would invalidate the prompt cache" is held (P42-48) [account]. **The cache belongs
  to the model:** `prompt_cache_warm` is "Whether the current model's prompt cache is likely still warm, meaning the
  switch forfeits it"; a main conversation's lifetime is `"5m"` or `"1h"` (H:3644-3645) [opened]. **On resume:**
  `prompt_cache_likely_expired` is true "when the last response is older than the session's prompt cache lifetime or
  a later compaction replaced the cached conversation"; the example is 182,340 tokens re-sent after 90 minutes
  (H:1328-1346) [opened]. An agent file may carry `experimental.cacheTtl` (P42-37) [account].
- In the kit: Q4 and Q5, and group 6, point 1a (text already paid for; the tree of prefixes).
- Law carried: a request reads at weight r every token of its start that equals, block for block, a start written
  for the same model with the same system text and last used less than T_L ago; from the first difference on,
  everything is fresh or written. T_L runs from the last use, not from the write, so a prefix read at least once
  every T_L does not lapse [mine, from "after its last use"]. Keeping a prefix of P tokens alive through an idle
  stretch T costs about (T / T_L) r P; letting it lapse costs w P at the next start: keeping it is the cheaper while
  T < T_L w / r [mine; w and r are Q3]. In the record's tree of prefixes each cached level needs a breakpoint, so
  one request can mark at most four levels (root, area, sub-area, the place's own static text) [mine].
- Condition carried: a choice: the order of text and where the breakpoints sit. The platform's: T_L (five minutes,
  or an hour by a user setting that the call cannot set); four breakpoints; a minimum length whose value is not in
  these pages; one cache per model. Breaks without an error in the four ways listed: whether a write and a read
  happened is known only from the two usage fields.
- Size carried: T_L = 5 minutes or 1 hour; four levels; the page's case of a resumed conversation (182,340 tokens
  written again after 90 minutes). No weight is stated: the size of group 6 still hangs on Q3.
- Group: 6.
- Competes with, depends on: S4a-5 (a prefix written for one model serves no other: list (d), 1); S4a-14 (text put in
  after the prefix against text put into it); group 9 (b) (which prefixes are kept alive is a spending of r P a
  lapse-time each); group 2's split of preparation into program-made and model-read.
- Opened: `E\plugins_mods_api.md`:127-190; `E\plugins_mods_reference.md`:47-55; H:1324-1347, 3633-3667.

### S4a-5. The model chosen by a program: per request, per worker at its start, and what a change costs
- From: `ACC-P43`: P43-24 (`E\plugins_mods_events.md`:311-347), P43-47 (`E\plugins_mods_reference.md`:57-69).
  `ACC-P42`: P42-37 (`E\plugins_components.md`:284-318). `ACC-O7a`: O7a-10 (H:601-608), O7a-42 (H:2033-2062), O7a-T4
  (H:3549-3702), O7a-T5 (H:3704-3755), O7a-T10 (H:4121-4160).
- In the field: `turn.step` fires when "Claude Code is about to send one request to the model. A turn with tool calls
  has several"; a hook can "send it to a different model with `next({ ...e, model })`, or answer without calling the
  model"; it "runs for subagents' requests too" (events:318, 339, 347). `agent.spawn`: "To choose the model of one
  that is starting, call `next({ ...e, model })`"; for a resumed run, "Claude Code ignores the change" (reference:59-65).
  An agent file names `model`, `effort`, `maxTurns` (P42-37) [account]. What ran can differ from what was asked:
  `resolvedModel` "may differ from the requested model"; `modelsUsed` is set "only when the model was swapped
  mid-run" (H:2051-2052). A requested switch of a session's model passes PreModelSwitch, whose input says what it
  costs (`context_tokens` re-sent, the warm cache forfeited); an automatic fallback does not pass it and is seen only
  afterwards (O7a-T4, O7a-T5). Prompt and agent hooks run by default on "the one Claude Code uses for background
  functionality" (H:4125) [all opened but P42-37].
- In the kit: group 6, point 1b (the cascade of model strength; v2's D100, a model per part). The platform's three
  places where a program sets the model: a mod's own request (S4a-1), each request of a turn, each worker's start.
- Law carried: because the cache is per model (S4a-3), a request sent to another model in the middle of a worker
  reads nothing the first model wrote: it costs the whole context again as a write, w x `context_tokens`, on the new
  model [mine, from H:3643-3646]. So the cascade costs nothing extra where the model is fixed at a worker's start,
  and a full write of the window where it changes inside one.
- Condition carried: per-request routing needs a mod; a resumed worker keeps its model; a fallback can change a
  worker's model without the kit's leave, and shows in `resolvedModel`, `modelsUsed` and the per-request `model` of
  S4a-7. Assumed by the record and not stated here: that a stronger model passes every place a weaker one passes.
- Size carried: the page's case of 182,340 tokens re-sent on a switch; 30 seconds for the gate; 5 seconds before a
  late PostModelSwitch output is put off to the request after.
- Group: 6.
- Competes with, depends on: S4a-3 and the tree of prefixes, which wants one model for all places under a shared
  prefix (list (d), 1). This repository's tier routes are its present form [record, CLAUDE.md rule 5].
- Opened: `E\plugins_mods_events.md`:311-347; `E\plugins_mods_reference.md`:57-69; H:2044-2062, 3549-3755, 4121-4160.

### S4b-8. The cache: an exact start up to a breakpoint, a life that restarts at each use
- From: `ACC-O7d`: O7d-3 (`api.md` lines 123 to 163), O7d-4 (lines 165 to 176), O7d-5 (lines 178 to 186), O7d-18
  (`costs.md` lines 40 to 56). `ACC-O7c`: O7c-54 (`sub-agents.md` line 316, `cacheTtl`), O7c-80 (line 1173, the
  resumed run), O7c-83 (lines 1299 to 1301).
- In the field: "The API caches the start of a request, called the prefix, up to a cache breakpoint that you set
  ... Later calls then read it from the cache instead of paying the full input price for it" (`api.md` line 125)
  [opened]. **Its laws.**
  1. *Order.* "`system` comes before `prompt` in the prefix, so a breakpoint in `prompt` covers `system` too, and a
     call with a different `system` misses the cache" (line 163) [opened]. "Tool definitions sit in the system
     prompt layer, so the cache invalidates when the set of tool definitions in the request changes"
     (`prompt-caching.md` line 114) [opened].
  2. *Match.* "two requests share a cache only when their model, speed, and prefix match"; caches are isolated
     between organisations. In Claude Code "the cache is effectively scoped to one machine and directory", because
     the system prompt embeds memory paths and the conversation opens with the directory; "Sessions you run in
     parallel in the same directory build matching prefixes and can read each other's cache"; sequential sessions
     share "only when the git status snapshot taken at startup matches" (`prompt-caching.md` lines 315 to 320)
     [opened]. "Each model has its own cache" (line 79) [opened].
  3. *Life.* "Cached prefixes expire after a period of inactivity. Each request that hits the cache resets the
     timer" (line 265); and of an earlier, shorter prefix: "Every turn since then has read through that prefix,
     which kept the entry warm even if the original turn was longer ago than the TTL" (line 253) [opened].
  4. *Which life* (lines 271 to 301) [opened]. Two buckets. Main conversation ("your interactive turns,
     non-interactive `-p` runs, and Agent SDK turns"): one hour on a subscription "within your plan's included
     usage", five minutes on usage credits, an API key or a cloud provider. Everything else ("subagents, workflows,
     in-process teammates, forks, compaction, and session titles"): five minutes. Each bucket can be set to `5m` or
     `1h`; a subagent's own `cacheTtl` comes fourth in the order of precedence and "Claude Code ignores a `1h`
     there while your Claude subscription is using usage credits". The one-hour life "charges a higher rate for
     cache writes" (line 267). A mod's completion takes its life "from the user's Claude Code settings, not from
     the call" (`api.md` line 152) [opened].
  5. *Count.* "Breakpoints per request: the API accepts up to four, and one more comes back as an `api-error`"
     (`api.md` line 153) [opened].
  6. *Floor.* "the API doesn't cache a prefix under the model's minimum length, and it returns no error" (line
     173) [opened].
  7. *What breaks it and what keeps it* (`prompt-caching.md` lines 63 to 255) [opened]. Breaks: a change of model;
     of effort on most models (kept "on Fable 5.1 and later, Opus 5.5, Sonnet 5.5, and Haiku 5.5" with an API key
     or a subscription); of speed; of the tool definitions when tools load upfront; compaction (the conversation
     layer); an upgrade. Keeps: appending; editing files; a subagent's spawn; a rewind to an earlier turn.
  8. *A program that rewrites.* A hook that changes the start of another's request removes its breakpoints;
     appending keeps them (O7d-5) [account].
  9. *Reading it.* "Expect a write on the first call and reads on later calls within the TTL. If every call writes
     and none reads, the prefix differs between calls or the calls are further apart than the TTL" (`api.md` lines
     167 to 169) [opened]. A resumed subagent "can keep reading the prompt cache the original run warmed"
     (`sub-agents.md` line 1173) [opened].
- In the kit: group 6, 1 (a) ("text already paid for"; the tree of prefixes) and Q4, Q5. As a rule the kit could
  follow: every request is ordered from the most shared text to the least, with a breakpoint where a level of
  sharing ends; all workers that are to share run on one model, at one speed, with one tool set, in one directory.
- Law carried: a prefix P read by n requests, none further than T_L after the one before, costs w x P + (n - 1) x
  r x P [mine, from laws 1 to 3]. The tree of prefixes has at most four levels with a breakpoint on any one request
  (law 5): for example root, area, sub-area, the place's neighbours. A read through root and area resets both
  timers (law 3): the root stays alive while any area is being worked. **The record's two cascades cross:** a
  prefix written for one model is not read by another (law 2), so a job spread over k models writes its shared text
  k times [mine]. Nothing lacks a counterpart; the law is the platform's.
- Condition carried: met: the exact match is a program's to keep. Broken: sharing between workers on different
  models, speeds or tool sets; a background subagent's tools are filtered and a fork's are not (S4b-4), so those
  two do not share. Cannot be known yet: the model's minimum length (on a page not in these accounts); how the
  plan's meter weighs a one-hour write against a five-minute write (Q3 is then at least five numbers a model: fresh,
  two writes, read, output); where Claude Code itself puts breakpoints in a session's or a subagent's request (the
  page's table of layers, lines 1 to 59, not opened; S4a's).
- Size carried: Q4 as the record has it ("5 minutes ... for helpers, forks and workflow agents, after an hour for a
  main conversation") holds on a subscription inside the plan's included usage; past it the main conversation drops
  to five minutes. Q5 is now read, with its conditions (law 2), and still not exercised. Keeping a prefix alive by
  idle reads against letting it lapse and writing it again: reads every t < T_L through an idle time T cost
  (T / t) x r x P; one rewrite costs w x P; so the reads are the cheaper while T < t x w / r [mine]. For
  illustration, t = 4.75 minutes and w / r = 10: about 48 minutes. The ratio w / r on the plan's meter is Q3.
- Group: 6.
- Competes with, depends on: group 9 (b)'s allocation with a cut-off (which prefixes are kept alive): list (d), 4
  and 5. S4b-16 (a model per place) wants the same tokens: list (d), 3. Depends on Q3.
- Opened: `api.md` lines 123 to 176; `prompt-caching.md` lines 60 to 344; `sub-agents.md` lines 316, 1173, 1292 to
  1301; `costs.md` lines 40 to 56.

### S4b-10. A standing context set once: what every worker of a project starts with
- From: `ACC-O7c`: O7c-4 (`how-claude-code-works.md` lines 62 to 73), O7c-20 (`claude-projects.md` lines 63 to
  70, 358 to 369), O7c-32 (lines 302 to 314), O7c-34 (lines 339 to 348), O7c-37 (lines 379 to 394), O7c-66
  (`sub-agents.md` lines 668 to 711).
- In the field: a session starts with the directory's files in reach, the git state, CLAUDE.md, auto memory and
  the configured extensions (O7c-4). In a project "Project memory, project instructions, and the project's
  repositories, files, and environment carry context across threads. You set each one once"; instructions are
  "Text sent to each new thread"; of the memory, "Every cloud thread reads the index file `MEMORY.md` when it
  starts and opens the other files when it needs them" (O7c-32). **The price of the root:** of a repository added
  to the project, "Every cloud thread from then on clones it and starts with its `CLAUDE.md` loaded, whether or
  not the task touches it"; the page's rule: "add the one or two repositories nearly every task touches and name
  the others in project instructions ... Cloud threads then start small and pull in the other repositories only
  for the tasks that need them"; the price of pulling in late: "that repository's `CLAUDE.md` wasn't there when
  the thread started" (O7c-34). The environment's set-up script runs "before Claude starts" (O7c-37). What a cloud
  thread does not get from a repository: its hooks, its permission rules, its MCP servers, its `env` (O7c-20).
  **Sizes:** instructions "up to 16,000 characters" (O7c-32); of a memory index, "The first 200 lines or 25KB ...
  whichever comes first" (O7c-4, O7c-66). All [account].
- In the kit: the root of group 6's tree of prefixes, and group 9 (b)'s allocation: what most need is loaded for
  all; what few need is named and fetched on need.
- Law carried: the root's tokens are paid by every worker whether or not its place uses them: after the first
  write, (workers) x r x P_root. An item belongs in the root when (the share f of workers that need it) x (what it
  costs to fetch on need) is more than (its size) x r [mine]. The page's cut-off is in words: "nearly every task".
- Condition carried: met, and better than for the platform's user: after group 1's cut a program knows each
  place's needs before the round, so f is counted per item, not guessed. The late-fetch penalty has a counterpart:
  a margin fetched during the work was not in the worker's start.
- Size carried: 16,000 characters; 200 lines or 25 KB. Nothing else before f is counted on a real job.
- Group: 6. It is also group 9 (b) and group 2, point 1.
- Competes with, depends on: group 2, point 2 (prepare every place, three to five times over): free for what a
  program prepares and nobody reads, not for what stands in a start. S4b-11.
- Opened: account only.

### S4b-16. A model by kind of work: per session, per worker, per request, in a fixed order of who decides
- From: `ACC-O7c`: O7c-2 (`how-claude-code-works.md` lines 25 to 31), O7c-28, O7c-47, O7c-56 (`sub-agents.md`
  lines 347 to 364), O7c-57 (lines 366 to 402), O7c-58 (lines 404 to 419). `ACC-O7d`: O7d-29 (`costs.md` lines 276
  to 278), O7d-90 (`events.md` lines 311 to 347). `ACC-O7b`: O7b-22 (`agent-view.md` lines 164 to 174), O7b-41
  (lines 663 to 688).
- In the field: the pages' advice: "Sonnet handles most coding tasks well ... Reserve Opus for complex
  architectural decisions or multi-step reasoning"; for simple subagent tasks, `model: haiku` (O7c-2, O7d-29).
  **Who decides a subagent's model, the first that applies:** the parameter on the call; the definition's `model`;
  an environment variable; the parent's model (O7c-56). A nested subagent defaults to the model of the subagent
  that spawned it; one pair of variables forces one model on "every subagent, teammate, and workflow agent"
  (O7c-57). Where an allowlist blocks a model another is substituted by a three-step rule, with a warning (O7c-58).
  "Each background session can run on a different model" (O7b-41); a project has one model for threads and one
  for its coordinator (O7c-28). **Small-model jobs the platform runs itself:** a row's status text "updates at
  most once every 15 seconds from the session's own recent output without sending a model request", and "a
  Haiku-class model" writes a summary at each turn's end, "one short request" (O7b-22); under a Fable parent the
  built-in searcher runs on Opus (O7c-47). All [account]. **Per request:** a hook on `turn.step` can "send it to a
  different model with `next({ ...e, model })`, or answer without calling the model" (`events.md` line 318)
  [opened]. **Against the cache:** "Each model has its own cache. Switching ... means the next request reads the
  entire conversation history with no cache hits, even though the content is identical" (`prompt-caching.md` line
  79) [opened].
- In the kit: group 6, 1 (b): the least strength that passes each place. The platform offers the assignment at
  three grains.
- Law carried: no law of which model passes which kind of place is in these pages, only the advice quoted. What
  carries is the price of the assignment itself: a change of model inside one conversation rewrites its whole
  window; a model per worker costs nothing extra where the worker starts fresh; a model per request, by hook,
  inside one conversation pays the rewrite at each change [mine, from line 79].
- Condition carried: met for workers that start fresh on their own model. Broken for "send this one request of a
  long conversation to a weaker model" at no loss: the weaker model holds no cache of that conversation.
- Size carried: none for strength. The platform's figures for a watching load: one status text per 15 seconds at no
  tokens, one short request a turn.
- Group: 6.
- Competes with, depends on: S4b-8 (one model for all that share a start): list (d), 3. S4b-17 (effort, the second
  scale of strength).
- Opened: `events.md` lines 311 to 347; `prompt-caching.md` lines 77 to 93.

### S4b-17. Effort and thinking: output that is not the answer
- From: `ACC-O7c`: O7c-59 (`sub-agents.md` lines 421 to 439). `ACC-O7d`: O7d-34 (`costs.md` lines 347 to 353).
- In the field: "Thinking tokens are billed as output tokens, and the default budget can be tens of thousands of
  tokens per request depending on the model"; it is lowered by the effort level; "You can't turn off thinking on
  Opus 5.5, Sonnet 5.5, Haiku 5.5, or the Fable models, which always use extended thinking"; "Adaptive-reasoning
  models ignore nonzero budgets, so use effort levels there instead" (`costs.md` lines 349 to 353) [opened]. A
  subagent has an `effort` field and a parameter on the call, both under one environment variable; "There is no
  per-subagent thinking setting" (O7c-59) [account]. Five levels: "`low`, `medium`, `high`, `xhigh`, `max`;
  available levels depend on the model" (`sub-agents.md` line 312) [opened]. A bare completion takes `effort`
  (`api.md` line 121) [opened]. Changing effort inside a conversation breaks the cache on most models and keeps it
  on the newest ones with a subscription or an API key (`prompt-caching.md` lines 97 to 99) [opened].
- In the kit: the o in every cost above. R3's illustration of a small worker ("writing 2 K in half a minute")
  names the answer only.
- Law carried: o = thinking + answer; thinking is up to "tens of thousands" a request by default and is set by
  effort, in five steps, per worker or per bare request.
- Condition carried: met: effort is settable where the kit would set it. Cannot be known yet: the thinking tokens
  of a place-sized request at each level on each model, and the time they add (Q13): list (e), 8.
- Size carried: for illustration, thinking of 10 K on an answer of 2 K makes o six times the record's figure
  [mine].
- Group: 6. Effort is a second scale of strength beside the model (1 (b)).
- Competes with, depends on: S4b-16.
- Opened: `costs.md` lines 347 to 353; `sub-agents.md` line 312; `api.md` line 121; `prompt-caching.md` lines 95
  to 101.

---

### S5a-13. A shared fact copied into every record: free where repeats are stored once, ruinous where every copy is paid
- From: C4: A5-003, A5-007, A5-012, A5-023; C4 added: A6-032 (adam-2013 lines 105 to 110, 329 to 338;
  nothaft-sigmod-2015 lines 409 to 418, 751 to 757; nothaft-thesis-2017 lines 1755 to 1790).
- In the field: a file with one central header "is difficult to use in multiprocessing environments"; an existing
  adaptation's "scalability is limited to ... less than eight machines" (adam-2013 lines 106 to 110) [opened]. The
  2013 choice: "We remove the file header ... and instead distribute these values across all of the records ...
  This dissemination eliminates global information and makes the file much simpler to distribute across machines";
  because the store notes repeats once, it "has a negligible cost in terms of file size on disk" (lines 329 to 338)
  [opened]. In 2015: it "has the side effect of making data consume significantly more space in memory than on
  disk" (nothaft-sigmod-2015 lines 754 to 756) [opened]. In 2017: "Although the information consumes less than 5%
  of space on disk, a poor deserializer implementation may replicate a string per field per record ... a dataset
  that was 200GB on disk would balloon into more than 5TB in memory", with "the memory explosion after the first
  shuffle"; this "led to a major refactor" to "track metadata alongside" the data (nothaft-thesis-2017 lines 1766
  to 1787) [opened]. **The reverse device, in the same system:** older algorithms "require the reference genome to
  be present on all nodes"; the needed part is embedded in each record, which "allows us to avoid broadcasting the
  reference, and provides O(1) lookup" (nothaft-sigmod-2015 lines 409 to 418) [opened].
- In the kit: where a fact needed by many places sits: in each place's own text, or once in the prefix they share
  (the record's remark on C4). The store that keeps a repeat once is the cache; the memory in which every copy is
  paid is fresh input, and one window, where copies add.
- Law carried: [mine] a fact of f tokens needed by n places costs n f fresh tokens when copied into each place's
  text, and f w + n f r when it sits once in a shared prefix. The reverse device has its own side of the same law: a
  large shared text of F tokens of which a place needs a part f_i costs the sum of the f_i when the parts are put
  in the places' texts, and F w + n F r in the prefix. Small and needed by all: the prefix. Large and needed in
  parts: the part, in the place's text.
- Condition carried: the prefix side needs Q5 and holds only while the prefix is hit within its lapse (Q4); the
  place where the two sides cross depends on r (Q3), not measured.
- Size carried: the field's 25-fold (5 TB over 200 GB) [mine] is its own. In the kit the ratio between a copy paid
  fresh and a copy read from the cache is 1/r.
- Group: 6; also 9 (a).
- Competes with, depends on: S5a-3 (the merged table is such a fact, and it changes); S5a-14.
- Opened: adam-2013 lines 105 to 110, 329 to 341; nothaft-sigmod-2015 lines 409 to 418, 751 to 757;
  nothaft-thesis-2017 lines 1755 to 1790.

### S5a-33. The plan as an AND-OR tree: one costly call per step, chosen by cost so far plus estimated cost to come
- From: B2: A4-027, A4-028, A4-029, A4-030; `ACC-O4`: O4-1, O4-2, O4-4, O4-5, O4-8, O4-9, O4-12 (plan-retro-star
  lines 9 to 60, 63 to 339, 573 to 627).
- In the field: [the O4 entries on the account; two places opened] the planner calls a one-step proposer that, for
  one item, returns at most k ways of making it with their inputs and costs (k = 50); one call takes about 0.3 s
  and "> 99% of running time" (lines 393 to 395) [opened]. An item is an OR node (any one way will do), a way is an
  AND node (it needs all its inputs); a sub-problem solved once serves every plan that holds it. **The loop:**
  pick the unexpanded item whose best whole plan is estimated cheapest, expand it with a single call, update.
  **Law:** "Vt(m|T) = gt(m|T) + ht(m|T)": the cost of the steps already in the tree on the plan through m, plus
  the estimated cost of every sibling input that the ways on that path still need (O4-5). **The guarantee:** if the
  cost to come is never overestimated, the search returns a best plan, provided it halts when "the total costs of a
  found route is no larger than" the least value on the frontier; with cost as a negative log-likelihood, zero is
  such a bound; in practice it returns at the first plan found (O4-8). The earlier form counted the leaves to be
  proved and disproved and was built "for the speed of a proof, not necessarily the overall solution quality"
  (O4-2). Searched as a tree where the space is a graph, it "may possibly find sub-optimal solution due to the
  repetition in state representation" (O4-9). Sizes: a hard limit of 500 calls; over seven searches, success 86.84
  %, 79.47 % (the same search with the estimate set to zero), 53.68 %, 55.26 %, 35.79 %, 33.68 %, 22.63 %, at
  156.58, 208.58, 289.42, 279.67, 365.21, 370.51 and 388.15 calls (Table 1, lines 352 to 354) [opened]. **On task
  planning** (tasks as OR nodes, methods as AND nodes needing a sequence of sub-tasks; synthetic): success within
  15, 20, 25, 30 and 35 expansions .67, .91, .96, .98, 1.0 with the learned estimate, .50, .86, .95, .98, .99
  without, .02, .33, .74, .93, .97 for the leaf-counting search, whose plans cost 1.5 times the best on average and
  3.9 at worst (O4-12). The field's open problem: "the ambiguous definition of 'good synthesis routes'" (A4-030).
- In the kit: a job's plan as pieces (several ways of doing a piece) and ways (a way needs all its sub-pieces): O4-12
  states that mapping itself. The costly call is a model's request that proposes ways of cutting one open piece.
  As rules: a sub-piece planned once serves every plan that holds it; the next piece to plan is the one on the
  cheapest estimated whole plan; the budget is counted in planning requests.
- Law carried: V = g + h. g: the requests or tokens already committed on the plan through this piece. h: the
  estimate for every piece that plan still leaves open. h = 0 is allowed and keeps the guarantee.
- Condition carried: a cost per way known when it is proposed: in the kit an estimate of tokens per kind of place
  (Q7, not measured). The record's caution on stacked estimates (group 6, point 5) meets a search that runs with no
  estimate at all.
- Size carried: by the field's table the tree's form with no estimate solves 79 % where the other forms solve 23 %
  to 55 %, and the estimate adds 7 points; these are its field's. For the kit one size can be set beside them: a
  planning request takes on the order of a minute where the field's call takes 0.3 s, so the 15 to 35 expansions of
  the task-planning case are 15 to 35 minutes in one line [mine, for illustration], and 500 are out of reach.
- Group: 6; also 4 and new: when the plan is made.
- Competes with, depends on: the record's row 11 (a planner's turns against a program's cut); S5a-34; S5a-35.
- Opened: plan-retro-star `squeezed.txt` lines 350 to 358, 393 to 395. All else: account only.

### S5b-5. A shared fact copied into every record is free only where repeats are stored once; the store is cut into equal groups as it is written
- From: `ACC-P08` P08-8 (X-074 lines 668 to 676, 744 to 757, 534 to 535), P08-23 (lines 1833 to 1917, 307 to 313).
- In the field: "the schemas are fully denormalized, which reduces the cost of metadata access and simplifies metadata
  distribution"; the law given: "a denormalized schema to achieve O(1) parallel access to metadata"; a central header
  "must be replicated to all machines". It is cheap because the store's run-length and dictionary encoding "allows for
  a single object to be allocated for highly repetitive elements on read": the metadata "consumes less than 5% of space
  on disk". It fails in memory when "a poor deserializer implementation may replicate a string per field per record,
  which greatly increases the amount of memory allocated" [account]. Four years on the choice was reversed, 200 GB on
  disk having become over 5 TB in memory [record, lines 1161 to 1165; S5a's entry]. The store is cut as it is written:
  116 row groups, mean 105 MB, standard deviation 7.4 MB, one outside 105 to 110 MB; a splitter over the legacy format
  "must pick splits, which adds non-trivial overhead", and "there is no guarantee that the split is well placed. It is
  only guaranteed that the split position will not cause a functional error". Compression is bounded by the field of
  high entropy: sequence and quality take about 30 % and 60 % of the space; the gain over the legacy format is 1.25
  [account].
- In the kit: the facts every worker of a job needs (conventions, the texts of the joins, the map's summaries) and
  where they stand: in every place's text, or once in the cached prefix. The cache is the kit's store of repeats held
  once. A rule the kit could follow: a fact every worker needs is written once into the shared prefix, and a worker
  has it without asking a centre; the list of places is cut into equal pieces when the map is made, not by a later
  pass that hunts for cut points.
- Law carried: tokens for a shared fact of size F over N requests: in the prefix, F x (one write + N cached reads); in
  every place's text, N x F fresh. O(1) parallel access becomes: no request waits on a shared look-up. The field's
  failure (every copy paid in full) is the kit's case where a cached read weighs like a fresh one (Q3) or the entry has
  lapsed (Q4).
- Condition carried: met by the documentation, not exercised: a cache by exact prefix (Q4). Cannot be known yet:
  whether a request reads a prefix another wrote (Q5), and the weights (Q3). Stricter than the field's: the repeat has
  to be identical and at the start; one changed token ends the shared part (the record, group 6).
- Size carried: field: under 5 % on disk; 25 times larger at the failure (200 GB to 5 TB). Kit [mine]: N = 100 requests
  and F = 20 K give 2 M fresh tokens if copied; if a cached read weighed a tenth of a fresh token (a figure for
  illustration, not a measured weight) about 0.2 M and one write. Pieces cut at writing come out within about 7 % of
  one another (7.4 over 105).
- Group: 6 (point 1 a, text already paid for); also 1 (the cut by rule into equal pieces).
- Competes with, depends on: it sharpens the record's C4 particular (lines 1165 to 1167): the condition is the store's
  encoding, and the kit's encoding is the cache with Q3, Q4 and Q5 open. The record's competition 7 (what one request
  carries); S7-20 (keeping by temperature); S5b-38 (the platform's held start).
- Opened: account only (the reversal from the record's lines).

### S5b-22. A cheaper worker makes width affordable; what selection can and cannot make up for
- From: `ACC-P12` P12-12 (X-068 lines 545 to 597, 627 to 633).
- In the field: cost per task is the working measure "in a high-throughput setting, in which agents are tasked to
  solve thousands of problems in parallel". Prices used: the large model 3 and 15 dollars a million input and output
  tokens, the small one 0.03; per run of 7 to 10 calls "$0.07 on average" against "$0.00066"; "Using an 8B model
  reduces the inference costs such that it is feasible to vote amongst 1000 rollouts per task". The small trained
  model with a vote reaches the same accuracy on one environment "for 100x less cost"; on the other it passes one run
  of the large model "for 3x less cost" but "cannot match the Sonnet agent if it also uses majority voting".
  Conditions: the small model was first fitted to the task (unfitted it solved 1 % of one environment and 30 % of the
  other, S5b-24); its price is the plain model's, taken "as a reasonable estimate". No token counts per run are given.
  [account]
- In the kit: the record's group 6, point 1 (b) (model strength), with group 4, point 1. A rule the kit could follow:
  for a kind of place the tier is the cheapest one whose selected result, several variants and a selector, reaches
  what one attempt of the next tier reaches.
- Law carried: at equal spend, the cheaper tier makes (the tiers' weight ratio) times the variants. The cheap tier
  with selection stands in for the dear tier alone where 1 - (1 - q_cheap)^M is at least q_dear (with a check), or
  where the cheap tier's ceiling under a vote is at least q_dear (without one). What becomes what: dollars, the meter's
  weight per token and model (Q3; this repository reports tokens, not money).
- Condition carried: broken: the field's cheap worker was trained on the task; the kit's cheaper tier is not, and the
  field's own unfitted figures are 1 % and 30 %. The record's premise for 1 (b), that a stronger model can do a
  weaker one's work and not the reverse, is narrowed by this field: with selection the weaker one did the stronger
  one's single-attempt work on one kind of task and not on the other. Not known: q by tier and kind of place (Q8), and
  the weights (Q3).
- Size carried: field: 106 to 1 a run [mine]; "100x" and "3x". Kit: none computable before Q3 and Q8.
- Group: 6 (point 1 b); also 4.
- Competes with, depends on: the record's group 6 (1 b is "assumed, not shown"); S2-31 (the cheap class by default,
  raised at a retry); S5b-31 (a dearer resource pays only above its price ratio); S5b-34 (strong planners, fast
  workers).
- Opened: account only.

### S5b-38. The platform's own fan-out: results kept outside the window, a held start so that helpers read one cached prefix, a restart that keeps what was changed; a shared task list claimed by file lock
- From: the leads `ACC-P12` P12-45, P12-47 and P12-94, from their sources opened here: `B\cc-docs\workflows.md` (515
  lines; lines 25, 340, 354, 365 to 368, 427 to 433), `B\cc-docs\agent-teams.md` (525 lines; lines 60, 208 to 217),
  `B\cc-docs\prompt-caching.md` (384 lines; lines 17, 29, 101, 114), by search. No account of this round reads these
  three pages (searched by file name); S4b carries `sub-agents.md` and `costs.md`. The vendor's documentation: read,
  not exercised.
- In the field: [opened] workflows: "The workflow runtime executes the script in an isolated environment, separate
  from your conversation. Intermediate results stay in script variables instead of landing in Claude's context."
  "When a fan-out starts several matching agents at once, Claude Code holds all but the first until the first agent's
  response begins, then releases the held agents together so their first requests read the shared prefix instead of
  each processing it uncached. Claude Code caps the hold at [a setting] milliseconds, `5000` by default." Limits: "Up
  to 16 concurrent agents by default, fewer when Claude Code has fewer CPUs available ... set ... to a value from 1 to
  256"; "Up to 4,096 items in a single `parallel()` or `pipeline()` call"; "1,000 agents total per run". A stalled
  agent "starts over from the same prompt"; "The new attempt starts without the stalled attempt's transcript. Files
  the stalled attempt already changed stay changed, and the tokens it spent stay in the run's total"; a message reads
  "agent stalled on all 6 attempts". Agent teams: "Tasks have three states: pending, in progress, and completed. A
  task can also depend on other tasks and shows as blocked"; "after finishing a task, a teammate picks up the next
  unassigned, unblocked task on its own"; "Task claiming uses file locking to prevent race conditions"; teammates are
  not started in non-interactive sessions. The cache: "The API caches by matching the start of each request, called
  the prefix ... The match is exact, so a change anywhere in the prefix recomputes everything after it. There is no
  per-file or per-segment caching"; "A change to the system prompt invalidates everything"; tool definitions "sit in
  the system prompt layer"; on one model, before one version, a change of effort also invalidated the cache. Not among
  the lines opened, and so left as the lead has them: replay "by prompt text and start order"; "5-6 tasks per
  teammate"; "about 7 times the tokens"; what makes two helpers "matching".
- In the kit: Q1, Q4 and Q5 of the record's table. A rule the kit could follow: the helpers of one fan-out are made
  to match so that the platform's hold applies, and a script outside the conversation keeps the intermediate results.
- Law carried: the hold is the platform's own statement that a request reads a prefix another request wrote once the
  first's response has begun. That is the record's Q5 ("assumed yes"; "the switch hangs on it"), here stated by the
  documentation for workflow agents and still not exercised. The hold's price: up to 5 s on the start of all but the
  first. Width: 16 by default, 1 to 256 by a setting (the record's Q1 has these). A stalled restart pays its tokens
  twice and leaves its file changes in place: where helpers write files themselves, a restart is not a clean second
  try.
- Condition carried: the exact match (line 17) is the record's group 6 condition. Not known: whether the hold applies
  to helpers started otherwise than by a workflow script; how the tokens of a held start weigh (Q3); what "matching"
  requires.
- Size carried: 5,000 ms; 16 (1 to 256); 4,096 items a call; 1,000 agents a run; 6 attempts.
- Group: 6 (point 1 a: text already paid for); also 2 (starts prepared).
- Competes with, depends on: the record's section 6, item 2 (v2's test step 1), which this sharpens: the mechanism is
  documented for one way of starting helpers. S5b-5; S5b-23; S5b-34 and S5b-35 (a file as the lock: it failed at 20
  equal agents and served at 16 with whole tasks); S4a's and S4b's blocks on the platform.
- Opened: the three files at the lines named, by search.

---

### S6b-1. The least outside supply found by a cascade over levels, before any design exists
- From: FIELD-CHEMISTRY: A2-001, A2-002, A2-007, A2-008, A2-011 (K1 items 1 to 4 and 6; pinch lines 109 to 163, 208 to
  248, 291 to 293, 475 to 477, 826 to 859), A3-071, A3-072 (K1 added, items 4 and 5; nptel lines 206 to 235, 329 to 370).
- In the field: the temperature scale is cut into intervals at every stream's inlet and outlet. Law, as printed:
  the deficit of interval i is D_i = (T_i - T_i+1) x (sum of the cold streams' heat-capacity rates minus the hot
  streams'), "Di < 0 need for cooling, Di > 0 need for heating" (pinch 221 to 228); the balance of a block is
  Q_i,i+1 = Q_i-1,i - D_i, started from Q_0,1 = 0 (229 to 233). A negative running value "would mean that heat is
  moving from a lower temperature to a higher temperature", so "the highest negative value ... must now be added"
  to every value (234 to 241). Three numbers are then read: the least outside heating (the value at the top), the
  least outside cooling (the value at the bottom), and the place where the flow is zero, the pinch (245 to 248).
  Sizes: the worked case needs 14,570 kW of heating and 13,140 kW of cooling with no recovery (111 to 112) and
  1,710 kW and 280 kW at the target, at a least approach of 10 degrees (240 to 249): 88 % and 98 % less [mine].
  Conditions: steady state, constant heat capacities (109 to 110); one conserved quantity that moves one way along
  one scale; every stream's duty known before design [account]. It cannot: design the network ("There is not any
  clear method in designing the HEN and therefore the designer shall try different networks", 475 to 476); handle
  streams forbidden to exchange (291 to 293). Carried in its own field to other resources by one algorithm: a
  level or quality, a flow, a load, a high-level resource and a low-level one, for heat, mass, water, hydrogen and
  carbon (nptel 329 to 370). Reported savings: fuel "of upto 25%", energy 10 to 35 %, water 25 to 40 %, hydrogen
  up to 20 % (nptel 208 to 212, 231 to 235); their conditions are not given.
- In the kit: a quantity of the kit can be given this target only if it is used up when used and moves one way
  along a scale of quality. Tokens by tier have that form: a stronger tier can do a weaker tier's place and not the
  reverse (assumed, `TRANSFER.md` lines 759 to 760), and a token spent is gone. A rule the kit could follow: before
  a job runs, list per tier the supply of tokens the window gives it and the demand of the places whose least
  passing tier it is, cascade from the strongest tier down, and state the result as the job's floor.
- Law carried [mine]: with tiers k = 1 (strongest) to K, supply S_k and demand D_k in tokens, R_k = R_k-1 + S_k - D_k
  from R_0 = 0. The most negative R_k is the shortfall of strong-tier tokens that no assignment can avoid; after it
  is added to every R_k, the last value is the weak-tier supply no assignment can use, and the tier where the
  value is zero is the pinch. For illustration: supplies (2, 6, 20) M and demands (3, 4, 10) M give R = (-1, 1,
  11); 1 M of the strongest tier is short whatever is done, 12 M of the weakest stays unused, and the pinch lies
  under the strongest tier. No counterpart: the interval's width (every token of a tier counts alike).
- Condition carried. Met: duties can be listed before the round once the cut is made (group 1). Broken for the
  other quantity the record names, text already paid for (`TRANSFER.md` lines 715 to 724): a cached prefix is not
  used up by being read, so no deficit passes downward and there is no pinch; what carries there is only the
  statement of a floor (the union of distinct text, each token fresh once), which is a count and not a cascade.
  Cannot be known yet: whether tiers have separate supplies. If the plan meters every model on one meter by
  weights (Q3), there is one supply and no pinch between tiers: the floor is then each place done by the tier
  whose weighted tokens per landed place are least. That a stronger tier passes every place a weaker one passes is
  assumed.
- Size carried: the field's 88 % and 98 % belong to its five streams. For the kit: D_k needs the pass share per tier
  and kind of place (Q8) and tokens per place (Q7); S_k needs Q2 and Q3. None is measured.
- Group: 6.
- Competes with, depends on: depends on group 1's cut (duties known first) and on Q3; S6b-2, S6b-3 and S6b-4 rest
  on it. Competes with a routing rule fixed by kind of job (CLAUDE.md rule 5) for the same place.
- Opened: pinch 105 to 165, 205 to 320; nptel 204 to 258, 319 to 372.

### S6b-2. What follows from the pinch: no transfer across it, two systems designed apart from the pinch outward, and where a change or a converter helps
- From: FIELD-CHEMISTRY: A2-003, A2-004, A2-009 (K1 items 1 and 5; pinch lines 273 to 289, 468 to 496, 716 to 825).
- In the field: three rules: no outside cooler above the pinch, no outside heater below it, and no exchanger across
  it "because otherwise all heat flows must be increased with this heat transferred" (273 to 278); breaking one
  "results in higher energy requirements than the minimum" (279 to 280). "The pinch point divides the process
  into two separate systems" that are "designed separately" (281 to 283). The design begins at the pinch, "the
  most constrained part of the problem", and continues outward (468 to 469, 478 to 479); next to the pinch a
  match must obey an inequality on heat-capacity rates (286 to 289; the signs are lost in the copy; hot not above
  cold just above the pinch and the reverse below [account]) and a stream is split when the count of streams or
  the inequality cannot be met (483 to 496). A heat engine is rightly placed wholly above or wholly below the
  pinch and never across it (742 to 755); a heat pump only across it: on one side it lowers a demand by W "in
  expense of an equal input power" (784 to 800). The plus-minus principle: the hot utility target falls with any
  increase in hot-stream duty or decrease in cold-stream duty above the pinch; shifting a hot stream from below to
  above the pinch, or a cold one from above to below, lowers it (812 to 823).
- In the kit, where S6b-1's pinch exists, rules the kit could follow: (i) no strong-tier token goes to a place
  below the pinch tier; (ii) the assignment is made in two parts, above and below, starting with the places at
  the pinch tier; (iii) a change to a place lowers the job's floor only on the right side: making a place
  passable by a weaker tier (a smaller piece, a fuller margin, a check that selects) lowers the strong-tier
  shortfall only if the place sits above the pinch; (iv) a converter that turns weak-tier work into strong-tier
  quality at a cost of extra work (several weak attempts and a selecting check, group 4) lowers the shortfall only
  when it draws from the surplus side and delivers on the short side.
- Law carried: each token moved across the pinch raises the shortfall above and the surplus below by one token
  (the field's "all heat flows must be increased with this heat"). A converter wholly on one side gives back at
  most the work put into it. No counterpart: the inequality on capacity rates next to the pinch (it comes from
  temperature differences along an exchanger).
- Condition carried: those of S6b-1; with one weighted meter none of this holds, because there is no pinch.
- Size carried: one for one, as the law says. Where the pinch lies cannot be computed before Q3 and Q8.
- Group: 6 (touches 4: excess as a converter).
- Competes with, depends on: depends on S6b-1. Rule (iv) bounds group 4's use of weak-tier variants where tiers
  have separate supplies.
- Opened: pinch 205 to 320, 466 to 500, 714 to 830.

### S6b-3. The least number of matches: parties less one, on each side
- From: FIELD-CHEMISTRY: A2-005 (K1 item 1, the law of the count; pinch lines 596 to 612).
- In the field: "a realistic target for the minimum number of units" is (hot streams + cold streams + utilities - 1),
  taken above and below the pinch separately and added, "(Euler's theory)" (603 to 606). Worked: below the pinch
  2 streams and 1 utility give 2; above, 5 streams and 1 utility give 5 (607 to 610). The copy is not consistent
  with itself here: it names a heater below and a cooler above the pinch, against its own rules at 273 to 276, and
  line 611 gives "cooling (1710 kW) and heating (280 kW)", the reverse of lines 246 to 247.
- In the kit: a match is a route, one tier serving one kind of place. A rule the kit could follow: a routing table
  needs no more routes than (tiers + kinds of place - 1) on each side of the pinch to reach S6b-1's floor.
- Law carried [mine]: it is the property of a least-cost transport plan that at most (sources + sinks - 1) routes
  carry anything. With T tiers and K kinds of place on one side, at most T - 1 kinds are split between two tiers;
  every other kind has one tier. For illustration, 3 tiers and 8 kinds: at most 10 routes, at most 2 kinds split.
- Condition carried: S6b-1's. With one weighted meter there is one supply and no kind need be split, except one
  at the budget's edge.
- Size carried: as computed; the field's 2 and 5 are its case's.
- Group: 6.
- Competes with, depends on: depends on S6b-1.
- Opened: pinch 594 to 630.

### S6b-4. One free parameter, the least approach, as a trade with an optimum between
- From: FIELD-CHEMISTRY: A2-006 (K1 item 2; pinch lines 294 to 316, 647 to 657).
- In the field: the driving force sets the equipment: "Q = UA(delta T)", so "a heat exchanger with [an approach
  of] 10 C is about 90% smaller than" one at 1 C (295 to 299); a larger approach raises the cost of outside energy
  and lowers capital, and "a balance between capital cost (heat transfer area) and energy cost ... decides the
  optimum" (299 to 302). Capital "may have the form of a x Area^b + c", energy cost is about linear in the two
  outside duties (303 to 305). An increase of the approach changes the differences most "close to the pinch point"
  and marginally away from it (313 to 316). Typical values: 3 to 5 C for low-temperature processes, 10 to 20 C
  chemical and petrochemical, 20 to 40 C refining, large where exchangers foul and small where refrigeration power
  is dear (647 to 657).
- In the kit: the counterpart is the margin by which the tier given to a place exceeds the least tier that passes
  it, set as a floor q_min on the pass share at which a tier is given a kind of place. A rule the kit could
  follow: one setting q_min per job, chosen where the strong-tier tokens it costs equal the attempts and checks it
  saves.
- Law carried [mine]: attempts per landed place are 1/q, as area is 1/(approach): a tier used at q = 0.1 needs
  ten times the attempts of one at q = 1. A higher q_min moves places to stronger tiers (more strong tokens,
  fewer attempts, a check that carries 1/(1 - f) less). No counterpart: two currencies. In the kit both sides
  are tokens and time, so the trade is between tokens and elapsed time, not between capital and running cost.
- Condition carried: the trade is steepest for the places at the pinch tier, as in the field; elsewhere the
  setting matters little. Not known: q per tier and kind of place (Q8).
- Size carried: the field's values by sector are its own. For the kit nothing can be computed before Q8 and Q13.
- Group: 6 (touches 4 and 7).
- Competes with, depends on: competes with group 4's rule that sets the number of variants from q (a low q can
  be met by more variants of a weak tier or by a stronger tier); depends on S6b-1.
- Opened: pinch 205 to 320, 645 to 660.

### S6b-5. The order of design from the core outward, targets set ahead of design, and a cheap model before a dear one
- From: FIELD-CHEMISTRY: A2-010 (K1 item 6; pinch lines 623 to 628, 673 to 677), A3-068, A3-069 (K1 added, items 1
  and 2; nptel lines 107 to 114, 243 to 258, 321 to 323), A2-069, A2-070, A2-071, A2-072 (K10; biegler lines 47 to
  62, 74 to 90, 93 to 143, 171 to 173).
- In the field: "The design of a process starts with the reactors (in the 'core' of the onion ...)"; once feeds,
  products and recycles are known the separators are designed, then from the heat those two need the heat
  exchange network, and "The remaining heating and cooling duties are handled by the utility system" (nptel 244
  to 251). The analysis can point back at "appropriate changes in the core process conditions", and "targets for
  energy saving can be set prior to the design" of the network (254 to 258); the "key strategy is to set targets
  prior to design" (322 to 323). Against the traditional order, in which recovery is designed afterwards and
  utilities take the rest, recovery is "considered together with process designing" (pinch 624 to 628), and
  targets are set "ahead of design" (673 to 676). Alternatives are first cut by "insight, heuristics and
  thermodynamics, and it then becomes feasible to address the remaining problem ... with optimization" (nptel 111
  to 114). A flowsheet is evaluated first with "shortcut models and linear mass balances ==> flowsheet
  interactions", then with detailed simulation "==> what additional information is gained" (biegler 54 to 57).
  Sizes: design by optimisation takes "1 hr vs. up to 2 weeks of case studies to get same design" (80 to 81);
  simulation gained "4-6 orders of magnitude speedup in 20 years", "About three orders of magnitude due to
  solution algorithms" (74 to 76). "Lower level decisions ... handled by optimizer", higher ones by the engineer,
  "but can easily be misused" (88 to 90). The best heat-integrated flowsheet "Cannot be obtained with insights
  and graphical methods" (173). Three sub-problems each have a picture that shows its trade (biegler 93 to 131)
  [account]. The book behind the deck was not had.
- In the kit, as rules it could follow: (i) the order of `TRANSFER.md` group 6, point 3: how one place is written
  (the unit and its request), then what separates right from wrong (the checks), then recovery (the shared
  prefix), then outside supply (fresh tokens, the meter); (ii) the floors of the outer layers (S6b-1; the union
  of text) are stated before the inner layers are fixed, and an outer layer may send a change back to the core;
  (iii) a design is first run through a balance on paper (R1 to R3 with the job's counts), and a real run is
  made only for what the balance cannot say, the test of a run being "what additional information is gained".
- Law carried: none numeric; an order and a two-stage evaluation. No counterpart: the pictures of the three
  sub-problems.
- Condition carried: the order holds where the inner layer fixes the duties of the outer one. Met: the form of a
  request fixes what a check sees and what text can be shared. The lecture and the deck name methods and derive
  none.
- Size carried: the field's 1 hour against up to 2 weeks is for its tools. In the kit a balance on paper costs
  no tokens and a real run costs a job's tokens (Q7, not known).
- Group: 6 (touches new: how the kit's sizes are computed).
- Competes with, depends on: S6b-35 (a coarse screen before an exact method) is the same two-stage form for
  another place; competes with tuning by repeated runs.
- Opened: nptel 85 to 114, 204 to 258, 319 to 372; pinch 594 to 630, 670 to 680; biegler 45 to 95, 130 to 145, 168 to
  175.

### S6b-6. Steps run with nothing isolated between them are one design: joined they do better or worse than apart
- From: FIELD-CHEMISTRY: A2-062, A2-063, A2-064, A2-065, A2-066, A2-067, A2-068 (K9; lovei lines 63 to 71, 115 to
  141), A3-070 (K1 added, item 3; nptel lines 85 to 105).
- In the field: "As the intermediates are not purified and isolated at the end of each step, all reaction steps
  have to be designed to be compatible with the whole sequence" (lovei 117 to 119). One medium for every step is
  sought first; the last step "specifically required" one, which "motivated us to switch the solvent of [an
  earlier] step in order to simplify the whole sequence" (68 to 71). What an earlier step leaves in the stream is
  taken out before the step it would disturb, by "a buffer vessel"; others "tended to avoid the problem" by
  putting that step last (137 to 141). Joined can be better: intermediates that decomposed during purification
  were passed straight on and "the outcome of the multistep system was better than the overall yield of the
  single steps" (120 to 124). Joined can be worse: fed from the previous step's stream a step gave "poorer
  results ... compared to the same reaction conducted as an isolated step", because something that happened "in
  the storage flask in the single step procedure" no longer happened; an element was added, which "increased the
  number of steps (which contributes to complexity adversely), [but] was advantageous in context of the whole
  process" (126 to 134). Steps are optimised apart first and then connected (137). Transient solids "cannot be
  explored beforehand"; the system is "carefully monitored" (65 to 68). Size: three steps; no rates. The trend to
  let several phenomena take place "within the same piece of equipment" has given savings in investment and
  operating cost, "based on trial and error" so far (nptel 95 to 102). Hold points as practised at production
  scale are not in the text.
- In the kit: a line of requests with no check and no stored state between them (a chain in one hand; several
  steps inside one worker) is one design. Rules it could follow: (i) one form for what passes along the line (the
  proposal's format, the record's schema), fixed by the step that is hardest to please, earlier steps changed to
  it; (ii) what an earlier step leaves that would disturb a later one (the writer's reasoning, tool output,
  half-made edits) is taken out between them by a program, or the disturbing step is put last; (iii) when a wait
  is removed, what used to happen during the wait is listed and an element is added for it (`TRANSFER.md` group 6,
  point 4); (iv) steps are tuned apart first, and the joins are what is then debugged.
- Law carried: none numeric. The field's two directions carry as predictions: joining gains where something
  decays while it waits (a cached prefix past its lapse, a base that moves); joining loses where the wait did work.
- Condition carried: met wherever requests are chained without a check between. Not known: which waits of a
  long session did work that a one-request worker loses.
- Size carried: none in the field. To be measured: faults per place for a joined line against the same steps
  with a check between (the record's measurement 13).
- Group: 6 (point 4); touches 8.
- Competes with, depends on: competes with group 3's rule that every step has its own look (a look between two
  steps is an isolation); S6b-45 (interstage removal) is the same device in another text.
- Opened: lovei 60 to 71, 115 to 141; nptel 85 to 114.

### S7-10. Group-to-group work: summaries passed up, exchanged at each level, passed down
- From: `ACC-P14`: P14-4, P14-6, P14-7, P14-8, P14-9, P14-10. `ACC-P16`: P16-20, P16-21, P16-31, P16-37, P16-38,
  P16-43, P16-46, P16-47. `ACC-P17`: P17-8, P17-11, P17-14, P17-15, P17-16, P17-18, P17-19, P17-46, P17-57,
  P17-58, P17-59, P17-60, P17-61, P17-63, P17-68, P17-76, P17-83.
- In the field: work between a body and a node scales as N log N "because all particles were 'accessed' at every
  level" (P17-16, line 1400); work between nodes as N: "The methods which allow nodes to interact have a scaling
  behavior of O(N) ... Generally, node-node interactions are extremely complex" (P14-9) [account]. **The
  mechanism, in five steps** (P17-61) [account]: summaries of the leaves; parents' from their children's, finer to
  coarser; each box takes in, as one incoming summary, the outgoing summaries of its interaction list, which is
  the boxes of its own level that do not touch it and whose parents touch its parent; coarser to finer, each
  child adds its parent's incoming summary, moved to its own centre; at the leaf the incoming summary is
  evaluated and the near neighbours are done directly. "The trick is to organize the computation so that each
  conversion happens at its appropriate length-scale" (P17-59). The far field of a leaf is "the union of the
  interaction lists of the box and of all its ancestors" (P17-61). One conversion "replaces many" body-to-node
  uses "because it accounts for all sink positions within the sink cell", and the approach "is beneficial only if
  the forces for a large fraction of the sinks within a cell are to be computed simultaneously" (P16-20)
  [account]. **Sizes:** the list is 27 boxes in two dimensions and 189 in three, or 875 with 125 near when
  second neighbours count as near (P17-11, P17-18, P17-19; P14-6). One level alone: best with N^(2/3) boxes,
  giving N^(4/3) (P17-58). The occupancy of a leaf balances the terms: the count is N p + 29 (N/s) p^2 + N p +
  9 N s in two dimensions, and "Choosing s = p, this yields 40 N p"; in three, 189 (N/s) p^4 + 2 N p^2 + 27 N s,
  about 150 N p^2 at s = 2 p^2 (P17-16, P17-19; both formulas are garbled in the plain copy and the readings are
  fixed by their stated sums [mine]); "about 100 points per box is often reasonable" (P17-60) [account]. The
  adaptive form is one walk over pairs from the root with itself, splitting "the larger of the two" (P16-21,
  P16-43); taken mutually, both nodes are "sink and source simultaneously" and the third law holds "by
  construction" (P16-37) [account]. **Measured:** force time "very well fit by the power-law propto
  N^(0.929 +- 0.001)" (`dehnen2002.utf8.txt` line 657) [opened]; N^0.87 at relative errors of 10^-7, with the
  conversions taking 11.4 of about 13 s at N = 10^7 (P16-31); ten times and more faster than a tree code (P16-47)
  [account]. **Against it, in the field's own record:** "The asymptotic rates, O(N log N) vs. O(N), do not tell
  the whole story. Based on Greengard's estimate of 1752 N pair interactions per time-step, and our empirical
  observation that the BH algorithm with theta = 0.8 requires approximately 15-35 N log2 N ..., the asymptotic
  regime in which Greengard's algorithm is expected to be superior is near N ~ 10^15 ... the exact value of the
  crossover point depends exponentially on the precise constants ... The turnover point can be changed by many
  orders of magnitude by relatively small adjustments in parameters or algorithms" (Salmon, lines 1149 to 1155)
  [opened]. Eleven years on, "the FMM in its traditional form cannot compete with the tree code" in this use,
  and a form with an adjustable angle and mutual pairs did (`dehnen2002.utf8.txt` line 19) [opened]. A review of
  2008: the O(N) claim "seems implementation dependent and has been debated" (P17-46). The tree code's "firm
  distinction between the force calculation and the tree construction phase makes effective parallelization much
  easier", and the node-to-node methods "require considerably more bookkeeping" with load balance "considerably
  harder" (Salmon, lines 1146 to 1148) [opened]. **Catches:** the conversion needs more terms than the plain
  far-field use for the same accuracy, (3/4)^p against (sqrt(3)/3)^p (P17-19); "it is another matter entirely to
  write a code that actually achieves high practical performance" (P17-68); a variant that moves whole clumps
  gives no tides between two of them unless both are divided (P14-7) [account].
- In the kit: the tree of prefixes of the record's group 6, point 1 (a) ("what all need at the root, what an area
  needs below it, the place last"). This mechanism is the rule for what stands at which level: at an area's level
  of the prefix stand the summaries of its interaction list, the nodes that are far for this area and were near
  for its parent; everything farther already stands in the parent's level; the full text of direct neighbours
  stands at the leaf.
- Law carried: the tokens of all prefixes together go as N and not as N log N, because a far summary is held
  once, at the highest level whose whole area may use it unopened, and is inherited below. The list at a level is
  counted from the map (S7-3). The size of a leaf: with s items in a leaf the cost has the field's form
  A N/s + B N s, least at s = sqrt(A/B) [mine], A and B the kit's token costs of the list part and of the near
  part per item.
- Condition carried: "a large fraction of the sinks within a cell ... computed simultaneously" becomes: many
  places of an area in work in one round. Met in a wide job; broken in a job of a handful of places, where the
  walk per place of S7-2 to S7-4 is the field's form. The shared levels must be the same text for every area
  below them (Q4, Q5), which holds only if summaries stay fixed through the round (S7-11, S7-19). The constants:
  the field's own lesson is that they decide, by many orders, and nobody has them for the kit.
- Size carried: the field's: N^0.87 to N^0.93; 27 and 189; about 100 to a leaf. In the kit: none can be computed.
- Group: 6 (point 1 (a)) and 9 (a).
- Competes with, depends on: competes with a walk per place and with S7-6's one list per area without levels.
  Depends on S7-7.
- Opened: Salmon 1140 to 1155; `dehnen2002.utf8.txt` lines 19 and 657. The rest account only.

### S7-24. Choosing a plan under estimated cost
- From: `FIELD-TREE-database.md`: A9-001, A9-002, A9-003, A9-004, A9-005, A9-006, A9-007, A9-008, A9-009.
- In the field: three parts decide a plan: the rewrites, the search and the model of cost. Rewrites keep the
  result and look at no data: filter early, the most selective first, project early; they are applied until none
  matches. Rules that look at no data do for simple requests, and it "is nearly impossible to produce good plans
  for complex queries with inter-dependent" operators that way (N15 line 121) [opened]. The search keeps the
  cheapest plan for each intermediate result, or works down from the goal and drops any branch already dearer
  than the best whole plan; it stops on a limit of time, a threshold of cost, exhaustion or a count (A9-002,
  A9-003) [account]. The cost only has to rank plans. Estimates come from summaries kept in a catalogue and
  renewed on thresholds (A9-006) [account]. **The assumption:** "the selectivity of a conjunction of predicates
  is the product of their individual selectivities ... Since this product shrinks quickly as predicates are
  added, some systems diminish the weight of each additional predicate to reduce underestimation" (N16 lines 229
  to 235) [opened]. **Law of the error:** "the estimates get worse as the number of joins increases, and they are
  usually underestimates that can be off by several orders of magnitude" (N16 lines 280 to 281) [opened]. The
  old account's counter-example (ten makes, a hundred models) was not opened.
- In the kit: group 6's target, and any plan the kit works out from estimated pass shares and sizes.
- Law carried: (1) orderings that are right whatever the data need no estimate: the cheapest look that rejects
  most goes first (group 3's order of looks). (2) An estimate made by multiplying shares taken as independent
  errs low, and lower at each level. For the kit: a job's chance of coming back clean worked out as a product
  over places (group 3's point 1 uses e^(-eN)) understates joint passing where faults go together, and the catch
  of several looks worked out as a product of their misses overstates it where the misses go together (Q9, Q10).
  (3) A search for a plan stops on a budget.
- Condition carried: whether places' faults go together is not known for the kit; S7-16 records that the field
  next door found its errors going together at several levels.
- Size carried: the field's: several orders of magnitude at many joins. In the kit: none.
- Group: 6 (point 5); 3.
- Competes with, depends on: competes with a cut that needs no estimate (group 1).
- Opened: N15 line 121; N16 lines 91 to 93, 222 to 236, 254, 280 to 281. The rest account only.

### S7-30. Finding the same thing again by its content; filters that cannot miss; clearing by a number
- From: `ACC-P19`: P19-49, P19-51, P19-54.
- In the field ([account]): a hash table finds a key in O(1) on average and O(n) at worst, with "no sequential
  access with respect to other keys" (P19-49): exact matches and nothing near. A filter before a chain "allows
  false positives but never false negatives" (P19-54). A removed entry leaves a tombstone so that later look-ups
  go on scanning; with a version number on the table and on each slot, raising the table's number empties every
  slot at once (P19-51).
- In the kit: the record's group 6, point 6 (keys made from content).
- Law carried: a key made from content finds exact repeats only; what is nearly the same is not found by it and
  needs the other path (9 (c)). A filter that cannot miss, set before a dear look. One generation number that
  makes every derived entry stale at once.
- Condition carried: met; a program's work, no tokens.
- Size carried: none.
- Group: 6 (point 6); 9 (c).
- Competes with, depends on: none found.
- Opened: account only.

---

### S8a-2. Exchange only at invariant end units, each with a bounded reach; a few wide conduits carry over distance
- From: `ACC-P35`: P35-27 (lines 67 to 94), P35-28 (lines 96 to 106), P35-30 (lines 113 to 139), P35-47 (lines 360
  to 390), P35-49 (lines 427 to 439, 492 to 499).
- In the field: oxygen reaches cells only by diffusion over a short distance, so an end unit must lie within that
  distance of every cell. **Law of the reach:** "dt=(2DαP/M0)^1/2", giving "∼20–200 μm" for the values quoted
  (P35-27) [account]. **Law of the carrying cost:** for N parallel tubes "E=QΔP=128μ/(Nπd⁴)·LQ²"; at a fixed total
  volume the pumping power goes "in proportion to 1/d²", so many narrow tubes are a costly way to carry, a few wide
  ones carry over distance, and "a hierarchical structure of branching vessels with widely varying diameters is then
  needed" (P35-28) [account; the 1/d^2 follows from N = 4V/(pi d^2 L): mine]. **Law of cover:** the service volumes
  of each level sum to the whole tissue, "NN vN = NN−1 vN−1 = … = N0 v0" (P35-47). **End units:** the capillary is
  the same in a shrew and a whale and is the only exchange surface, so "B = Ncap Bcap" (P35-49). A mesh gives short,
  even reach and high resistance; a symmetric tree gives low resistance and exchange only in a narrow band; a real
  network needs both, "a vast number of segments (>10⁹)"; the large vessels are "individually preprogrammed", the
  small ones not (P35-30) [account]. Conditions: a one-dimensional analysis for the reach; Poiseuille flow in equal
  tubes for the cost; the cover law "becomes less realistic ... near the heart".
- In the kit: the leaf request as the only unit that changes code, of a size that does not grow with the job (a
  choice the record makes: one request per place); the shared prefix as the wide conduit. As rules: the job's rate
  of landed places is the leaves at once times one leaf's rate; at every level the units together serve the whole
  set of places once.
- Law carried: B = Ncap Bcap carries as it stands. The cover law carries as a partition: N_k s_k = S at every level,
  s_k the places one unit of level k serves and S the job's places. The reach bounds the leaves from below: L is at
  least S over what one request can serve beside its prefix. The square root of the reach law has no counterpart (it
  comes from diffusion against even use). The 1/d^2 law has none either; the kit's own law for the same choice is:
  a text of P tokens carried to n leaves costs n P fresh when each leaf reads it alone and P (w + n r) as one shared
  prefix [mine, from R1].
- Condition carried: the partition is a choice of the kit (the record's group 1). That the leaf stays the same size
  as the job grows is a choice too; where a place does not fit one request it breaks.
- Size carried: for illustration with r = 0.1 and w = 1.25 (not measured) and n = 20, the shared prefix costs
  (1.25 + 2)/20 = 0.16 of the separate reads [mine]. The field's 20 to 200 micrometres and 10^9 units are its own.
- Group: 6 (touches 1).
- Competes with, depends on: the record's group 6, point 1 (a) (the tree of prefixes), group 1 (the cut) and R1;
  S8a-3 (what the levels above the leaf hold); S8a-7 (the leaf level as a mesh with more than one feeder).
- Opened: account only.

### S8b-7. Modules: fixed relations inside, free shifts between, and a fresh code for every setting
- From: A10-025 (G1), A10-027 (G3, G4, G5), A10-037 (G15), P22-15 (`burak-fiete-2009` lines 689 to 709), P22-31
  (`moser-2015` lines 250 to 278), P22-32 (lines 276 to 287), P22-33 (lines 289 to 305), P22-34 (lines 307 to 313),
  P22-36 (`moser-moser-2014-network-mechanisms-of-grid-cells` lines 63 to 75), P22-42 (lines 181 to 207), P22-45
  (lines 228 to 241), P22-60 (`touretzky-cmu15883-hc-gridcells` lines 177 to 196).
- In the field: the cells fall into a few modules. Inside one, every cell has the same scale and direction and
  the cells keep their offsets to each other in every surrounding: "absolute parameter values ... are set uniquely
  for each environment ... but within local cell clusters, relative differences between cells tend to be
  preserved"; this gives "a representation of distances, directions and geometric relationships that can be read
  out similarly in all environments" (P22-36). Between modules nothing is fixed: squeezing the box left the
  smallest module as it was and rescaled the larger ones (P22-33, P22-45). The code downstream draws on several
  modules, so independent shifts give it an unrelated pattern for each setting: **law** the settings that can be
  told apart are the product of the modules' states, "10,000 combinations ... with only four modules of 10
  possible values each"; "independent realignment in four or fewer modules is sufficient to generate complete or
  global remapping" (P22-34). In the downstream store the overlap of the active sets in two settings "is not
  larger than expected by chance" (P22-31). Resetting only some modules gives a partly changed code (P22-60).
  **Why discrete:** the match between movement and the shift of the pattern "can probably only be maintained if
  the grid network has a common grid scale and grid orientation" (P22-42). **Sizes:** four modules found in most
  animals, "probably less than 10"; 10^3 to 10^4 cells a network, "and correspondingly few different grids",
  against what capacity alone would favour (P22-15) [all account]. Condition: the modules shift independently;
  that the downstream change needs this "is only a hypothesis" (P22-34).
- In the kit: text and keys that serve many jobs on one code. As a rule: what is the same in every job (the
  relations inside an area: who uses what) is made once, kept as it is and read alike by every job; what differs
  by job is a small separate part; the key of (item, job) is made from independent parts so that two jobs never
  share a key by accident. For a cached prefix this is the order of the record's group 6, 1 (a): the part that
  does not change with the job first, the job's part after it.
- Law carried: distinct settings = the product of the parts' values; reuse across settings holds for exactly what
  is invariant across them. Capacity has no weight in the kit: one hash made by a program already names more
  settings than exist (the record's 9 (e)). What carries is the split into fixed relations and a per-setting part.
- Condition carried: independent parts: met by construction. An invariant part exists: met within a job for the
  base text; across jobs only while the code under it has not changed (*invalidation and reuse*) and, for a
  cached prefix, only inside the cache's life (Q4: five minutes, or an hour).
- Size carried: none to compute; the field's "four parts are enough" answers a limit the kit does not have.
- Group: 6 (touches 9 (e))
- Competes with, depends on: S8b-13 and S8b-14 (the dentate's separate key for each stored item: the same end,
  uncorrelated codes, reached by widening and thinning); group 6, point 6.
- Opened: account only.

