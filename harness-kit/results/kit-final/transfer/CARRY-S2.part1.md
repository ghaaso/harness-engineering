# Carrying S2: the job-running software of laboratories, with scheduling (step 3 of the kit's final-design round)

Session S2 (Fable), 10 December 2026, on the brief `research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. His words
(`research-tree/build/KIT-FINAL-DESIGN-STATE.md` lines 7 to 21; `research-tree/build/KIT-REDO-STATE.md`, "His words for
this round") outrank this file.

**Standing. Nothing here was run, built, tried or fetched.** It is a reading and a set of derivations. It designs
nothing and judges no design. Every size given for the kit is a derivation from a field's law and is marked [mine];
none is a result.

**Marks** (those of `TRANSFER.md`): [opened] I opened the text at the place named, in this session. [account] taken
from an account; I did not open the place. [record] a file of this repository. [mine] my own step, which no text
states. A quotation with a place and no mark is [account].

**Counts.** Entries in the group's accounts: 467 (the old account 50; the seven new accounts 417). Carried: 400. Not
carried: 67 (list (a), part 5). The map gives the old account 52 rows; two of them (A7-032, A7-033) are its "not read"
rows and hold no mechanism. Both have since been read: the Dask class reference by `ACC-O2b`, the rest of the field by
the seven new accounts.

**How far rule 3 was met.** The group's accounts alone fill most of the brief's window line, so one batch of source
openings was made and everything else is written from the accounts. Of the 50 old mechanisms, 24 had a law or a size
opened at its source; 26 are carried on the account only. Each quotation says which. Three doubtful places of the new
accounts were opened (the garbled share formula of X-248, the laws of X-238 whose symbols are lost, the totals of
X-250's worked example). The hand-back lists what was not opened.

**Entry ids.** Old account `FIELD-KIT-labsched.md`: the map's ids A7-001 to A7-052 (A15 Cromwell 001; A1 TaskVine 002
to 006; A2 Work Queue 007 to 011; A9 AiiDA engine 012 to 017; A5 RADICAL-Pilot 018 to 020; A6 building blocks 021 to
023; A13 Ray 024 to 027; A14 Dask 028 to 031; A7 Parsl paper 034 to 037; A4 Parsl guide 038 to 042; A8 Flux 043 to
046; A3 HyperQueue 047 to 052). New accounts: the entries' own ids. The entries P37-21 to P37-34 stand in
`ACC-C37-labsched.md`, not in `ACC-P37-labsched.md`. The place of every entry is in its account under "Place"; here
every copied law and size carries its place.

| text | what it is | entries |
|---|---|---|
| X-254 | Pegasus, the 2019 history paper (printed page 5 is missing from the copy) | P37-1 to P37-15 |
| X-257 | WDL specification 1.3.0 | P37-16 to P37-34, C37-49 to C37-55 |
| X-243 | Pegasus 5.1.3 manual, chapter 12 | P38-1 to P38-21 |
| X-253 | Pegasus, the 2015 paper | P38-22 to P38-44 |
| X-261 | Apache Spark 4.3.0, configuration page | P38-45 to P38-80, C37-1 to C37-48 |
| X-245 | Nextflow documentation and three design records | P39-1 to P39-33 |
| X-250 | Bux and Leser, survey of parallel workflow systems (2013) | P39-34 to P39-59 |
| X-256 | CWL, "Methods Included" (2021) | P39-60 to P39-77 |
| X-259, X-260 | Galaxy updates of 2018 and 2022 | P39-78 to P39-87, P41-44 to P41-52 |
| X-249 | characterisation of workflow systems for extreme scale | P41-1 to P41-12 |
| X-238 | Colmena | P41-13 to P41-22 |
| X-252 | community roadmap (2021) | P41-23 to P41-30 |
| X-239 | DeepDriveMD | P41-31 to P41-37 |
| X-251 | common components for workflow systems (2017) | P41-38 to P41-43 |
| X-258 | Toil | P41-53 to P41-57 |
| X-262 | Apache Spark, job scheduling page | P41-58 to P41-62 |
| X-237 | AiiDA 1.0 | O2-1 to O2-17 |
| X-246 | Snakemake 9.27.2, rules page | O2-18 to O2-45 |
| X-248 | Decima, section 7 | O2-46 to O2-53 |
| X-247 | Snakemake, the 2021 article | O2b-1 to O2b-25 |
| X-241 | Dask, "Futures", class reference | O2b-26 to O2b-46 |

**The kit's side** is that of `TRANSFER.md` section 2: Q1 to Q14 and R1 to R3. Words used below: a place (one unit of
code to change), a piece or cluster (several places in one request), the prefix (the text a request begins with, read
from the cache when another request wrote it), a margin (a neighbour's side given as fixed text), the spanning piece,
a round, the meter, W (requests at once), P (tokens of a prefix), p (tokens of one place's text and output), q (the
share of attempts at a place that pass its checks).

**Parts.** 1: this head and S2-1 to S2-9 (group 1). 2: S2-10 to S2-21 (groups 2, 3, 4 and the first of 5). 3: S2-22
to S2-32 (groups 5, 6, 7). 4: S2-33 to S2-42 (groups 8, 9, 10 and two new groups). 5: the five lists.

---

## Group 1. Width from independence that is made before the work starts

### S2-1. Scatter over independent items by a rule; an implicit gather that keeps the input's order; the number of pieces a setting
- From: ACC-P37: P37-13, P37-19; ACC-C37: P37-30, C37-53; ACC-P39: P39-37, P39-52, P39-55, P39-68, P39-72, P39-81;
  ACC-P41: P41-45; ACC-O2: O2-21, O2-38, O2-43; ACC-O2b: O2b-18, O2b-23, O2b-35; FIELD-KIT-labsched: A7-051.
- In the field: a body is run once per element of an array, possibly in parallel, and the outputs are collected with
  no step written for it: for an output T inside the body an Array[T] is available outside, and "The ordering of an
  exported array is guaranteed to match the ordering of the input array" (X-257 line 7857); nested scatters give
  nested arrays (7927); the scatter variable is not exported (13774-13778). The cutting helpers have length laws:
  chunk(array, n) gives consecutive, non-overlapping pieces of n, the last of length(array) % n; zip needs equal
  lengths or raises an error; cross gives M*N (11183-11475). The number of pieces is a setting outside the
  description: `scattergather: split=8`, overridden by `--set-scatter split=2`, "to adapt parallelization according to
  the needs of the underlying computing platform" (X-246 lines 1574-1615; X-247 line 1124 shows 8 in the workflow and
  16 on the command line). One system sets it by rule: "four times as many chunks as the size of the thread pool"
  (X-250 L954). Aggregation is a product by default and a zip on request: two patterns, two datasets and two formats
  give 8 paths or 4 (X-246 157-163). A gather either raises on a failed piece or skips it; the default is to raise
  (X-241 1174-1204). Condition, as stated: "only feasible if data can be split into independent chunks"; read
  alignment can, variant calling cannot, "since all reads overlapping a position in the reference have to be
  considered jointly" (X-250 L356-357). Sizes in use: "an 8,000-wide step" and 25,000 container executions in one
  workflow, 5,000 genomes in one execution (reports, X-256 L421-425); "approximately 3 million tasks" of independent
  simulations and then a merge (X-254 356-360); 64,000 transcripts giving 11,872 items (X-259 L283); a thousand-fold
  speed-up of the client at collections of 100,000 elements (X-260 line 139).
- In the kit: group 1's cut. The list of places is an array made by a program; one request (or one cluster, S2-4) per
  element; the gather is by index and is done by a program, with no model turn to merge. As a rule the kit could
  follow: the number of pieces K is a setting of the run, not of the job's description (S2-40).
- Law carried: the order of gathered results is the order of the cut (the index is the join key); pieces =
  ceil(N / n) for N places at n a piece; a cut inside a cut (area, then place) gives nested lists of results.
  "Four times the pool" stands beside `TRANSFER.md`'s "twice the number of cores" (C1): pieces = c × slots with c
  from 2 to 4. No counterpart: the field's slots are a fixed pool; the kit's are a rate (R3), so "slots" is the width
  W the meter allows at that moment.
- Condition carried: independent chunks: met only for places that group 1 has made independent (inputs fixed, margins
  given); broken for a fault that belongs to two places, which is the field's "considered jointly" and goes to one
  piece (`TRANSFER.md`'s spanning piece). The default "raise" is met if a missing piece stops the landing; "skip"
  would be a silent loss.
- Size carried: the field's widths (8,000; 3 million) are far above any width R3 allows; its limit is
  "hardware-related" (X-256 L425-430), the kit's is the meter. With c of 2 to 4 and W of 4 to some tens [mine, from
  R3's illustration], K is 8 to about 100 pieces. To be measured first: Q12, and the share of places that must be
  considered jointly.
- Group: 1.
- Competes with, depends on: S2-4 (how many places one request carries), S2-32 (pieces re-cut during the run),
  `TRANSFER.md` section 5 rows 7 and 11. Depends on S2-6.
- Opened: account only.

### S2-2. The kinds of width a graph allows; the blocker; the width computed before the run
- From: ACC-P39: P39-35, P39-36, P39-37, P39-38, P39-39, P39-53, P39-54, P39-56, P39-59; ACC-P41: P41-1, P41-6.
- In the field: the degree of parallelism is "the number of concurrently running machines or threads at any given
  time" (X-250 L159). Three kinds. Task parallelism: only "tasks located on parallel branches"; "The maximum number of
  parallel tasks can be computed easily in advance by analyzing the workflow structure"; "fairly limited for
  workflows which are mostly comprised of sequential tasks" (L162-163). Data parallelism (S2-1). Pipeline
  parallelism: sequential steps run at once on different parts of the data, "similar to workers on an assembly line"
  (L360). A pipeline blocker "requires input data to be present as a whole before it is able to start execution"
  (sorting; variant calling after alignment): a point of synchronisation (L535, L421). One node per task "certainly
  isn't the optimal assignment if the tasks vary strongly in their computational cost"; "Additional resources could be
  assigned to slower tasks" (L421, L536). A dependent task "can start its execution as soon as the first data set
  required as input has been generated" (X-249 666-672); "as soon as at least one input record is available at each
  input port" (X-250 L920). Five ways two tasks run under one manager: sequential, concurrent, iterative, tightly
  coupled, steered from outside; the cyclic ones "are not often found in today's WMSs" (X-249 83-143). With constant
  rates of production and consumption the firing order is computed before the run ("pre-calculated firing rules,
  fastest execution"); with variable rates, during it (X-250 L957-984). Of the six systems the survey tabulates, the
  three that do data or pipeline parallelism run on one machine (L849-866). No sizes beyond the examples.
- In the kit: Q12 and the width a job allows. A job's graph of places gives its width before the run; the whole check
  and the spanning piece are blockers; writing, checking and landing form a pipeline in which a check may start on
  the first finished place.
- Law carried: greatest width = the largest set of places none of which waits for another, computable by a program
  before the start; the job's least elapsed time = its longest chain (`TRANSFER.md` group 6 point 2); a blocker waits
  for the slowest of its inputs. Pipeline rule: a check starts when its first input exists. No counterpart for
  "tightly coupled" (two tasks exchanging partial results): the kit has no talk between running workers
  (`TRANSFER.md` group 10).
- Condition carried: computable in advance only for a graph fixed before the run; under S2-42 it is computable per
  segment. The static firing order has no counterpart: the time of a place varies.
- Size carried: none in the field. To be measured: Q12; the number and position of blockers in a job.
- Group: 1.
- Competes with, depends on: S2-8 (barriers); `TRANSFER.md` group 2 point 5 (a closed round is itself a blocker);
  section 5 row 5 (starting on what is not yet checked).
- Opened: account only.

### S2-3. Release by inputs: the graph of who uses what is the only order, and it has no ring
- From: ACC-P37: P37-18; ACC-P38: P38-24; ACC-P39: P39-1, P39-5, P39-46, P39-48, P39-66, P39-67; ACC-C37: C37-54,
  C37-55; ACC-O2: O2-18, O2-40; ACC-O2b: O2b-2, O2b-3, O2b-24; FIELD-KIT-labsched: A7-034, A7-037, A7-041.
- In the field: the order of steps is not written; it follows from who uses whose output. "The execution engine may
  execute a call as soon as all its inputs are available ... as soon as - but not before" (X-257 7579); evaluation
  "depends on the availability of their dependencies, not on the linear orderering of the statements" (13961); "When
  jobs are ready to run (their parent jobs have completed) DAGMan releases jobs" (X-253 220-224); "Parallel execution
  of steps is permitted and encouraged whenever multiple steps have all of their inputs satisfied" (X-256 L399-404);
  one task for each input value received (X-245 ov:69-71). Snakemake works backward from the file that is wanted: a
  rule whose output pattern matches is applied and its inputs become wanted, "until all input files of all jobs are
  either generated by another job or already present" (X-247 381-382); the whole graph is built "upfront, before the
  first job is executed" (1131). An order that carries no data is stated apart: `after` (X-257 7581), or an empty
  flag file touched on success (X-246 1411-1418). In Parsl "Futures are the only synchronization primitive" and a
  graph of n tasks and e edges is executed in O(n + e); a transfer is one more task of the graph; a failed dependency
  fails its dependents (account). Law: "It must be possible to organize all of the statements within a scope into a
  directed acyclic graph" (X-257 2679); a ring "would result in a deadlock" (13872); the cure given is two separate
  scatters over the same input (13926). Size: building the graph is linear in the jobs: 0.2 s and 2.88 MB for 11
  jobs, 60 s and 1.1 GB for 90,000 jobs, on one core of a 1.6 GHz processor (X-247 1170-1171).
- In the kit: the dispatcher's release rule, and group 1 point 1 ("all of whose inputs are fixed before it starts"). A
  place is released when every text it reads is fixed: the base text, its margins, the spanning piece's result. No
  model turn orders the places.
- Law carried: ready(place) = all its inputs exist and are fixed; the order is the partial order of the graph and
  nothing else; an order without data is an edge written as such. Cost of planning by a program [mine, from the
  field's figure]: about 0.7 ms and 12 KB a job, so a job of 1,000 places is ordered in under a second and for no
  tokens. A failed place holds its dependents without running them.
- Condition carried: no ring: met if places that read each other in a ring are one piece (`TRANSFER.md` section 9,
  question 5); how often that happens cannot be known before the structure of code is read (group S1). The whole
  graph before the start: broken where work is found while working (S2-42).
- Size carried: as above. The field gives no time saved by it. To be measured: the share of edges a program can find
  (`TRANSFER.md` section 9, question 1).
- Group: 1.
- Competes with, depends on: a planner that names the order (section 5 row 11); S2-42; S2-25 (a plan fixed before the
  run).
- Opened: Parsl paper `parsl\text.txt` line 147 (the cache key only); the rest account only.

### S2-4. Small tasks clustered into one submission: the fixed overhead paid once, against what a failure then costs
- From: ACC-P37: P37-5; ACC-C37: P37-33; ACC-P38: P38-1, P38-2, P38-3, P38-4, P38-5, P38-6, P38-7, P38-10, P38-26,
  P38-34, P38-43; ACC-P39: P39-49, P39-58; ACC-O2: O2-28, O2-35; ACC-O2b: O2b-16.
- In the field: every submitted job pays a fixed overhead (scheduling, transfers, notifications, book-keeping): "The
  overhead of running any job on the grid is usually 60 seconds or more"; "your jobs should run at least 10 minutes,
  to make the various delays worthwhile" (X-243 lines 26-33). So small tasks are merged, at planning time, into one
  job that pays it once. Forms: per level of the graph and per kind of task, by a number of tasks per cluster or a
  number of clusters, the second winning (74-263); by run time: sorted by decreasing run time and packed into bins up
  to a maximum, or spread over a fixed number of clusters, always adding to the one with the shortest summed run
  time (287-320), because with unlike run times "the benefits of job clustering may be lost if all smaller jobs get
  clustered together" (271-274); by a label, any sub-graph, run in topological order (414-456). A cluster's tasks
  run one at a time (stated advantages: "more efficient execution of short running tasks", fewer transfers "if the
  tasks it manages have common input", X-253 313-341) or under a master with workers. Snakemake: "a connected
  subgraph with the same group id" is one job (X-246 1648); its request is the sum over each parallel layer, the
  maximum over the layers, and for run time the sum of the layers' maxima (774-777); the number of subgraphs per
  submission is a setting (X-247 602-618). The counter-law: "As the size of the task cluster grew, so did the cost of
  fault recovery"; cluster size was "dynamically adjusted ... based on the observed failures" (X-254 220-226). Sizes:
  "improved by over 90%" with appropriate clustering (X-254 215-219); "as much as 97% of the workflow completion
  time" (X-253 557-558); about 470 million tasks submitted as about 22,000 jobs (X-253 1031-1045; its Table 1 prints
  21,912). A hint `short_task` permits an engine to "batch together multiple short_tasks" (X-257 6434-6436).
- In the kit: what one request carries (`TRANSFER.md` section 5 row 7; group 1 point 4). The fixed overhead of a
  request is the read of its prefix (R1) and the request's own latency; a cluster is several places of one area
  written by one request over one prefix.
- Law carried [mine]: the overhead share of a request carrying n places = P·w / (P·w + n·p), w the weight of a
  cached read on the meter (Q3). The field's rule (overhead at most a tenth of the work: 60 s against 10 minutes)
  gives n ≥ 10·P·w / p. Balanced clusters: by expected tokens per place, largest first, each into the lightest
  cluster. What recovery costs: if one faulty place voids its request, a request of n places is lost with chance
  1 − q^n.
- Condition carried: the tasks of a cluster are "of same type" and independent (met inside one area by group 1);
  "appropriate" clustering only. Whether a failed place voids the others of its request is a choice of the kit's
  side (each place has its own check); whether places written in one request fail together is not known
  (`TRANSFER.md` row 7 asks it).
- Size carried [mine, a derivation]: with `TRANSFER.md`'s illustration (P = 20 K, p = 2 K), n ≥ 100·w: 100 places a
  request if a cached token weighs like a fresh one, 10 at w = 0.1, 1 at w = 0. At q = 0.9 a request of 10 places is
  wholly clean 35 % of the time. Q3 sizes one side and Q8 the other; neither is measured.
- Group: 1 (point 4) and 7 (the size of a piece).
- Competes with, depends on: groups 3 and 4 (selection and discard per place want one place a request); S2-32;
  S2-11 (one slow place holds its cluster). Depends on Q3.
- Opened: account only.

### S2-5. The threshold below which work is not spread
- From: ACC-C37: C37-4, C37-5, C37-21; ACC-O2: O2-39; and, for its sizes, entries carried elsewhere: ACC-P38: P38-1;
  ACC-P41: P41-21; ACC-C37: C37-3; FIELD-KIT-labsched: A7-008, A7-035.
- In the field: below a size the work is done in one place. Spark lists files at the driver itself up to 32 paths
  and above that "with another Spark distributed job" (X-261 4874-4878); a small single-partition fragment "can run
  in a single task, skipping the shuffle ... This avoids the scheduling overhead of an unnecessary shuffle for small,
  low-latency queries" (4489-4493; off by default); a sort with a limit stays in memory under a threshold
  (4009-4013). Snakemake runs named rules "on the host node" and does not submit them (X-246 1500-1520). The measured
  edge of spreading: "100 s tasks that consume and produce 1 MB of data run with 90% utilization on 512 workers";
  "either reducing the amount of data being transmitted or the degree of parallelism can lead to better utilization
  for shorter tasks" (X-238 line 448). Parsl's guide to its executors: "task-duration / # nodes [sign lost] 0.01:
  e.g., on 10 nodes, tasks [sign lost] 0.1 s"; above 1,000 nodes, task durations of a minute (`parsl\text.txt` lines
  322-325 [opened]; the signs are lost in the copy and by the example read "at least"). A fresh interpreter per
  call: "overheads may dominate the execution for short running tasks (e.g. less than 30s)" (Work Queue manual,
  account). Growing a pool to full width "with small tasks ... can waste a lot of resources due to executor
  allocation overhead" (X-261 3164-3166).
- In the kit: the gate between a job done in one hand and a job that is cut and spread (group 1's limit: "a job of a
  handful of places has nothing to balance").
- Law carried: work is spread only where (work per unit) / (overhead per unit) is above a set ratio, and the ratio
  needed rises with the width. Parsl's form reads [mine] as seconds per piece ≥ 0.01 × W; `TRANSFER.md`'s rule from
  C12 (concurrency at or below the seconds per task) is the same law with the constant 1. In tokens it is S2-4's
  n ≥ 10·P·w / p: an area with fewer places than that gains nothing from a prefix of its own.
- Condition carried: the field's overheads are a task's start and its transfers. The kit's are the prefix read, the
  setting up of copies and checks by programs, and any planning turn. The dispatcher's own cost per task
  (milliseconds, S2-19) does not bind.
- Size carried [mine]: with a place of 30 s, the C12 form allows W up to 30 and Parsl's up to 3,000; the two rules of
  the field differ by two orders because one of them counts a store on a database (S2-19). The meter (R3) binds
  below both. The threshold in tokens is the one that binds, and it hangs on Q3.
- Group: 1 (its limit).
- Competes with, depends on: S2-4, S2-22. Depends on S2-19, Q3, Q13.
- Opened: `parsl\text.txt` lines 322-325.

### S2-6. The unit sees only declared, unchanging inputs, and works in a place of its own
- From: ACC-P37: P37-17; ACC-C37: P37-22, P37-24, P37-25, P37-26, P37-34, C37-42; ACC-P39: P39-19, P39-63, P39-64;
  ACC-O2: O2-34; ACC-O2b: O2b-12; FIELD-KIT-labsched: A7-024, A7-034, A7-038.
- In the field: a task sees what is declared to it and nothing else. "Parsl Apps must be pure functions, acting only
  on their input arguments"; global variables cannot carry information: "a price paid to allow for easy movement of
  tasks among execution resources"; an app "is executed in a distinct environment that only has access to local
  variables" (account). Remote functions "operate on immutable objects ... their outputs are determined solely by
  their inputs. This implies idempotence, which simplifies fault tolerance through function re-execution" (Ray,
  account). "In WDL *all* types represent immutable values ... a File represents a logical 'snapshot' of the file at
  the time when the value was created. It is impossible for a task to change an upstream value" (X-257 570). Inputs
  are localised "prior to evaluating any expressions"; equal resources once; names kept; read-only (a must from WDL
  2.0) (4593-4633). "Each tool invocation uses a separate working directory, populated according to the CWL tool
  description" (X-256 L284-289); each rule may carry its own software environment, "isolated and independent"
  (X-247 418-423). Shadow directories: each execution in a temporary directory of its own; "Once the rule
  successfully executes, the output file will be moved ... to the real path" (X-246 1373-1395). Written files get "a
  random file name in a temporary directory so as not to conflict with any other task output" (X-257 8873). One
  file-system context per invocation: "moving an evaluation must not change the resource denoted by a File value"
  (6992). Only declared outputs are visible to the caller (4894, 7635). Text from outside is kept out of the
  command: with `env` the engine escapes it, `single_quote(escape(...))`, because "A bad actor could construct a
  string to pass into a task ... this can happen even if only validated workflows are allowed" (5028-5059); a class
  name "taken from the data being read" can load an arbitrary class unless an allow list is set (X-261 5198-5208).
  "Credentials never enter the task environment" (X-245 ag:511). No sizes.
- In the kit: group 1 point 1, and the shipped rule that workers propose and never write. A request's whole input is
  the text a program assembled for it; its output is a proposal in a place of its own, applied by a program on
  success.
- Law carried: output = f(declared inputs) only; inputs are snapshots fixed when the request is built; a second run
  from the same snapshot is always allowed, which is what makes S2-30's retries and S2-11's second copies safe; text
  taken from the repository or from the request enters a prompt as quoted data, never as instruction.
- Condition carried: purity is broken in one respect: a model's output is not determined by its inputs (it differs
  from run to run; the platform's). What holds is "no input other than the declared". Read-only inputs: met if the
  worker has no tool that writes (a choice); broken for a held session with tools. Escaping "mitigates this problem
  almost entirely" (5056), not wholly; the same is true of quoted text in a prompt, and no text read measures it.
- Size carried: none. To be measured: registered reads of what was not given (`TRANSFER.md` measurement 14).
- Group: 1 (point 1).
- Competes with, depends on: S2-38 (opening on demand needs a worker with tools), S2-10 (a resident worker holds
  state between calls). Depended on by S2-11, S2-28, S2-30, S2-35.
- Opened: account only.

### S2-7. The central channel carries references, not values
- From: ACC-P38: P38-43, P38-46; ACC-P41: P41-17, P41-50; ACC-C37: C37-3; ACC-O2: O2-4, O2-39; ACC-O2b: O2b-26,
  O2b-36, O2b-46; FIELD-KIT-labsched: A7-025, A7-031, A7-045, A7-051.
- In the field: what passes through the one central process is kept small; large things go beside it and a reference
  goes through. Dask: "Queues are mediated by the central scheduler ... everything you send will be routed through a
  central point", so the data is scattered and its future is sent (account); "it is wise not to send large objects"
  (X-241 2393-2485); a client may talk "directly to the workers" (800-872). Colmena: a value above a threshold is put
  in a store and replaced by a proxy, resolved at first use and fetched in the background before the task starts;
  "for small inputs (<10 KB), the additional cost ... is larger than the cost of passing the input data through the
  Task Server"; a benefit above about 0.1 MB; results from more than 100 nodes took up to 100 s without it and a
  constant time with it; at 1,024 nodes 100 ms against 100 s (X-238 401-447). Ray keeps object locations in its
  store and not in the scheduler, "because involving the scheduler in each object transfer is prohibitively
  expensive" (account). Spark caps what is collected at the driver: "Jobs will be aborted if the total size is above
  this limit", 1 g (X-261 220-230); small local data stays at the driver under 48 MB (3823-3827). Status travels as
  events in a key-value store in place of "millions of job status files" (Flux, account); all outputs are streamed
  into one file (HyperQueue, account); a job script lists at most 100 files (X-246 1421); forwarding cut output files
  "by a factor of 60" (X-253 1031-1045). Planned: "only store a universally unique identifier ... the data for a
  given analysis step will be fetched as required" (X-260 207-209). AiiDA: what is queried in the database, what is
  large in a file repository (X-237 272).
- In the kit: the coordinating window and the ledger (`TRANSFER.md` section 0 point 2; CLAUDE.md rule 5, "keep a
  coordinator's window small" [record]). What a worker returns to the centre is a handle and a few facts; the text
  goes to a store that programs read.
- Law carried [mine]: cost at the centre grows with (what is routed through it) × (the later turns that re-read it).
  A token placed in a window of many requests is paid Q6 times (13 to 39), so the crossover is lower than the
  field's: a value is passed by handle when its tokens times the re-reads it would get exceed the tokens of the
  handle and of one fetch. The field's cap with abort has a direct counterpart: a cap on what a worker returns to
  the centre.
- Condition carried: a store that workers and the centre both reach (met: files). A proxy "resolved when first used"
  needs a worker that can fetch (a tool call, S2-38) or a program that puts the value into the request before it is
  sent (met for a worker of one request).
- Size carried [mine]: the field's crossover of 10 KB is about 2.5 K tokens at four characters a token; weighed at
  Q6 = 13 the same crossover falls near 200 tokens. The characters per token are not measured here.
- Group: 1 (what stays shared) and 9.
- Competes with, depends on: S2-38; `TRANSFER.md` group 8 point 1 (the record must be sufficient: a record of handles
  alone is coarse). Depends on S2-36.
- Opened: account only.

### S2-8. No barrier between waves: the next task starts as each one finishes
- From: ACC-P41: P41-19, P41-32; FIELD-KIT-labsched: A7-020, A7-024.
- In the field: when tasks run in groups one after another, "We call this group of tasks a 'generation'"; the least
  time is generations × task duration (128 one-core tasks of 10 minutes on 64 cores: 2 generations)
  (`radical-pilot\text.txt` line 185 [opened]); overhead and idling were "inversely proportional to the number of
  generations ... when tasks of one generation terminate, those of the following generation immediately starts
  executing. This eliminates the idling of cores for all generations but the last one" (line 430 [opened]). Ray:
  rounds closed by a global barrier against tasks gathered as they finish: 22.6K against 22.3K steps a second on 1
  CPU, 208K against 290K on 16, 2.16M against 4.03M on 256, "up to 1.8x"; `wait` returns the first k results or a
  time-out (account). Colmena: utilisation near 100 % for most of a run on 1,024 nodes and 85 % for the whole run,
  "the largest source of underutilization resulting from the trailing tasks"; cures named: checkpoint, or split
  tasks into smaller steps so that the decider can use "intermediate results to decide whether the computation
  should be continued" (X-238 321-325). DeepDriveMD: with stages one after another, 119 of 120 GPUs stand idle
  while the model trains; with every stage running continuously, 1.5 times the data an hour and 8.4 and 74.9 times
  the training and inference iterations an hour (X-239 243-251).
- In the kit: the round. `TRANSFER.md` group 2 point 5 closes the set of places for a round; this is what the end of
  a round costs.
- Law carried: with a barrier a round of W places lasts as long as its slowest place, and the slots are busy for a
  share E[T] / E[the largest of W times], which falls as W and the spread of times grow (Ray: no loss at 1, a factor
  1.4 at 16 and 1.87 at 256). Without a barrier a slot takes the next ready place at once and only the job's last
  places trail.
- Condition carried: the field's loss is idle machines. In the kit an idle slot spends no tokens: the loss is
  elapsed time, and tokens only where the wait outlasts the cache, since a prefix lapses 5 minutes after its last
  hit (Q4) [mine]. "Immediately starts" needs ready work at hand (S2-23).
- Size carried: Ray's ratios belong to its simulators' spread of times. For places the spread is not measured
  (`TRANSFER.md` measurement 12).
- Group: 1 and 5.
- Competes with, depends on: `TRANSFER.md` group 2 point 5 (preparation closed during a round) and section 5 row 3;
  S2-11 (a second start shortens the slowest); S2-42.
- Opened: `radical-pilot\text.txt` lines 185, 430.

### S2-9. A model step as an ordinary task of the graph; "agentic map-reduce"
- From: ACC-P39: P39-13, P39-14, P39-16, P39-17, P39-31, P39-32, P39-33.
- In the field (a design record and preview documentation of one workflow engine, 2026; nothing in it is measured):
  a model step is made "a process-like primitive" that "declares inputs and outputs, renders a prompt, calls a
  language model, and emits a result. Every agent run is an ordinary Nextflow task, so it receives work directory
  isolation, parallelism, retries, caching, and lineage" (X-245 ag:14); "one invocation per input record, executed
  as a TaskRun, so parallelism, caching, resume, retry, lineage and reporting are inherited rather than rebuilt"
  (ap:81). "A single agent with one long context does not survive a real workload; the pattern the field is settling
  on is agentic map-reduce: plan, shard deterministically, map agents in parallel over bounded shards, then reduce.
  It gives coverage by construction and keeps cost proportional to the relevant work rather than to the size of the
  input" (ap:20). "Put agents where reasoning is required -- synthesizing the decomposition function, inspecting the
  shards, and the reduction. Everything else is deterministic" (ap:22). Tools are declared and "An agent only
  receives the tools it declares"; a tool call is run by the engine as a task, and "If the ... task fails, the agent
  run also fails" (ag:219, 267). The answer is typed: "provided to the agent as a JSON schema, and the agent's
  response is validated against the schema" (ag:191). Bounds: 20 iterations, 120 s a request, tool output over 32 KB
  passed as a path (ag:381-393). A test of whether a step needs a model at all: it "fails to qualify as agentic if,
  given identical input with a perturbed intermediate result, it does not alter its execution strategy" (ap:127).
  Left out on purpose: memory across invocations, agents calling agents, "Cost tracking, token budgets", partial
  output (ap:89-96).
- In the kit: the kit's own form, stated from the field's side: a model request as a node of a graph that a program
  runs. The "decomposition function" is a third way beside the two of `TRANSFER.md` section 5 row 11: a model writes
  the rule that cuts, and a program applies it to every shard.
- Law carried: one record in and one result out for each invocation; cost in proportion to the relevant work, by the
  construction of the shards; coverage = the union of the shards, by construction. The perturbation test as a rule: a
  step whose course does not change when an intermediate result is perturbed is a program (`TRANSFER.md` 4.3, the
  particular of A3).
- Condition carried: bounded shards (group 1's cut); a schema for every answer (met by choice); the inherited
  guarantees rest on S2-6 and S2-28. The record holds no token budget: R3, the quantity that binds the kit, has no
  counterpart in it.
- Size carried: none measured; the bounds are defaults. 32 KB is about 8 K tokens [mine].
- Group: 1 (and 10: composition "is via channels", never agent to agent).
- Competes with, depends on: section 5 row 11; R1's worker of one request against a tool loop of up to 20 requests
  (inside the loop Q6 applies). Depends on S2-14, S2-28, S2-36.
- Opened: account only.
