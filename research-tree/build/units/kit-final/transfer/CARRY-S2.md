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

## Group 8. State outside the worker: short runs composed through a kept record

### S2-33. State saved at every step boundary, in one declared context; anything else is lost
- From: ACC-P37: P37-9; ACC-P38: P38-28; ACC-P41: P41-54, P41-56; ACC-C37: C37-29, C37-36, C37-38; ACC-O2: O2-7,
  O2-10; FIELD-KIT-labsched: A7-012, A7-027.
- In the field: a long job is a chain of steps, and between steps its state is written where any worker can read
  it. AiiDA: data passes between steps only through a context "persisted between step transitions"; "in between
  each step of a work chain, the engine automatically saves the progress to allow a restart from the last
  checkpoint"; a plain function "cannot be saved ... all the work it performed up to that point will be lost"; it
  depends on "all step-to-step data put in ctx (anything else is lost at a restart)" and on "steps short enough
  that a lost step is cheap" (account; X-237 113-116); each runner has a persister that writes the process to the
  database (370-374). Ray rebuilds lost objects by running their lineage again, and an actor by replaying its calls
  from its last checkpoint: "checkpointing enables only 500 methods to be re-executed, versus 10k re-executions
  without checkpointing" (`ray\text.txt` line 511 [opened]); 400 of 2,000 actors were rebuilt in about 70 s
  (account). Pegasus keeps a rescue log inside the allocation and a rescue DAG outside (X-253 328-337, 815-820;
  X-254 208-222). Toil's job store holds intermediate files and checkpoints, and "workflows can be resumed after any
  combination of leader and worker failures" (X-258 381-410). After a crash of HyperQueue's server "the last few
  seconds of progress may be lost" (account). Spark keeps at least 100 batches recoverable, writes received data to
  a log ahead of use, and checkpoints every so many iterations "to avoid stackOverflowError due to long lineage
  chains" (X-261 5038, 5447-5455, 5570-5576). Parsl saves "whenever a task completes" and nothing inside a task
  (account).
- In the kit: `TRANSFER.md` group 8 point 1 (the record must be sufficient), and the shipped rule that the state of
  the work is kept with the work.
- Law carried: the work lost at a failure ≤ the step under way; without a checkpoint the replay is every step since
  the start (the field: 20 to 1). What a successor may use = the recorded context and nothing else: the field holds
  sufficiency as a rule of the engine.
- Condition carried: for a worker of one request the step is the request, and nothing inside it is saved (Parsl's
  case): the loss is one request. For a chain held in one session the steps are the session's requests, and the
  rule needs the session to write its context at each boundary, which a program outside the session cannot force.
  Steps "short enough that a lost step is cheap" is a choice (S2-32).
- Size carried: 500 against 10,000. In the kit one loss costs one request's tokens: its prefix read at the cached
  weight and its output so far.
- Group: 8.
- Competes with, depends on: S2-10 (the resident worker); `TRANSFER.md` group 7 point 3 (the end of a pass). Depends
  on S2-36.
- Opened: `ray\text.txt` line 511.

### S2-34. A lost worker's task returns to the queue and any worker takes it
- From: ACC-P38: P38-49, P38-62, P38-79; ACC-O2: O2-10, O2-11; FIELD-KIT-labsched: A7-014, A7-048.
- In the field: a task stays in a queue outside every worker until a worker says it is finished; a worker that
  falls silent loses it to another. AiiDA: "each task is only sent to exactly one runner at a time and will
  eventually be executed. A task is kept in the queue until it is explicitly acknowledged as completed by the runner
  that received it" (X-237 377-379); heartbeats, "to which the worker must respond in a timely manner, otherwise,
  upon missing two consecutive responses, RabbitMQ assumes the worker to be dead and triggers the rescheduling
  mechanism. It is for this reason that kiwiPy runs a separate thread so that, even when AiiDA processes are under a
  heavy and blocking workload, it is able to respond" (`aiida-engine\text.txt` lines 912-914 [opened]); the interval
  is not given. The worker that takes the task continues "from the last clean state"; the step under way is run
  again (account). HyperQueue: the task "will begin executing from the beginning" on another worker, under an
  instance id that rises with each execution so that the program can tell a restart from a first run (account).
  Spark: a heartbeat every 10 s against a time-out of 120 s, the first to be "significantly less than" the second
  (X-261 2184-2199); a client connection is pinged after 60 s idle and is dead with no answer in 20 s (3250-3409).
  TaskVine: keep-alive every 300 s, time-out 30 s (account). The centre itself is restarted: a daemon relaunches
  crashed runners; a driver is restarted on a non-zero exit (X-237 370-374; X-261 482-498).
- In the kit: the shipped claims, leases and generations, and group 8.
- Law carried: time to notice a dead worker = k × the interval (k = 2; or a time-out of 12 intervals); a task issued
  again carries a rising attempt number; only an acknowledged result closes a task.
- Condition carried: a heartbeat needs a worker that can answer while it works. A request does not answer; what the
  centre sees is whether it has returned (and, if the platform streams, tokens arriving: not stated in any text
  read here). So the kit's rule for a dead worker is a time-out per kind of place, a multiple of Q13: the lap of
  S2-11 with another consequence. "Exactly one runner at a time" breaks at the time-out, since the silent worker
  may still return (S2-39's dilemma).
- Size carried: k = 2; 10 s against 120 s; 300 s and 30 s. For the kit a multiple of Q13, which is not known.
- Group: 8.
- Competes with, depends on: S2-11 (replace against add); S2-39. Depends on S2-33, Q13.
- Opened: `aiida-engine\text.txt` lines 912-914.

### S2-35. Capacity that can be taken away: a task starts only where it fits what is left
- From: ACC-C37: P37-29, P37-33; ACC-P38: P38-50, P38-53; ACC-P41: P41-56, P41-60; ACC-O2: O2-33;
  FIELD-KIT-labsched: A7-047.
- In the field: HyperQueue's workers "are designed to be volatile": each knows its remaining lifetime; a task's time
  request is "the minimal remaining lifetime that a worker must have in order to start executing the task"; a
  separate time limit ends it as failed and "has no impact on scheduling". Its worked case: most tasks take 10
  minutes and some up to 30, which ones unknown: limit 35, request 10, since a start on a worker that ends sooner
  "would only cause unnecessary lost computational resources"; a worker in a one-hour allocation starts with "59m
  58s", so a request of one hour never fits (account; the wording was searched for at the source and not found
  within the search's limit). A drained worker finishes what runs and returns what has not started (account). WDL
  tells a task its `end_time`: 0, no limit; None, unknown; a positive value is "a guarantee that the task will be
  preempted at the specified time, but is *not* a guarantee that the task won't be preempted earlier" (X-257
  6715-6732); a `short_task` may be put on "preemptible" machines (6434-6436). Toil: such machines "lowered the cost
  of our RNA-seq compute job 2.5-fold, despite encountering over 2,000 premature terminations" (X-258 408-410; this
  is the C5 of `TRANSFER.md`, there on the account only); the cost per sample rose slightly at 32,000 cores because
  provisioning "directly affected the spot price" (425-428). Snakemake counts restarts of a machine per rule (X-246
  780-791). What makes it safe: outputs kept outside the worker ("any shuffle state written by an executor may
  continue to be served beyond the executor's lifetime", X-262 153-182) or moved off before it goes; with nowhere to
  move them "shuffle blocks will be lost" (X-261 2287-2339, 1153-1196).
- In the kit: `TRANSFER.md` 4.5, the particular of A3 ("a place is not started in a slice of the token window too
  short for it"), and group 8 point 5.
- Law carried: start(place) iff what is left of the window, in budget and in time, ≥ the place's request; the
  request is the usual need of its kind, and a separate cap ends the rare long one. The window's end is the known
  `end_time`; the meter's late reading makes it "may be preempted earlier".
- Condition carried: the task can be run again from its start (S2-6: met); results live outside the worker (met). A
  cheaper class of capacity that can be withdrawn: Q14, not known.
- Size carried: the request at the usual time and the cap at 3.5 times it (10 and 35 minutes). The 2.5-fold and
  18-fold are prices of machines and do not carry.
- Group: 8 (point 5) and 5.
- Competes with, depends on: `TRANSFER.md` group 5 point 4 (the back-off from the window's limit: the same margin by
  another rule). Depends on S2-20, Q2, Q14.
- Opened: account only.

### S2-36. The record: ids made from content, links that never point forward, one creator for each item, explicit states
- From: ACC-P39: P39-7, P39-20, P39-21, P39-22, P39-23, P39-24, P39-25, P39-76, P39-82; ACC-P41: P41-12, P41-29,
  P41-44; ACC-O2: O2-1, O2-2, O2-3, O2-4, O2-5; ACC-O2b: O2b-14, O2b-45; FIELD-KIT-labsched: A7-017, A7-021, A7-025.
- In the field: everything run and everything made is a record with an identity, a state and links. AiiDA:
  calculations "create new data"; "workflows are not allowed to generate new data, but can only return existing
  data"; "a data node can be created by at most one calculation"; the graph of data and calculations is acyclic
  "because of the causality principle", while the graph of who called whom is not; attributes and files "are
  immutable once the node is stored, since ... allowing them to be changed would invalidate the provenance of
  descendants"; "a posteriori reconstruction of provenance has become an intractable task. Instead ... a priori
  provenance should be effortlessly enforced" (X-237 lines 14, 103, 267-273). Nextflow's lineage: ids "are unique
  and content-addressable"; a run's id is its task hash; "the identity of a run is determined only by the code and
  inputs, not the outputs", so outputs are records apart and "an upstream record cannot depend on a downstream
  record"; an observer writes at four events; `check` tells "whether an output file has been modified since it was
  produced"; `diff` of two records explains a cache miss; records name files by path, so "If the work directory
  were moved, the corresponding lineage records would be invalidated"; labels are per run or per output, "not
  per-sample or per-file", and an index file is the fine form, "more robust than encoding this information into
  file paths" (X-245 lin:47-192; wf:234-290). Building blocks: each entity has "a set of states, events and
  errors"; "The order of the state is guaranteed by the implementation ... while events are unordered but always
  contained within two defined states. Errors are always associated to an entity, state and event"; coordination
  "cannot be assumed to happen implicitly but has to be codified on the base of an explicit model of the entities'
  states" (account). AiiDA's process is a state machine of six states with declared exit codes (account). Ray holds
  all control state in one store so that every other component is stateless and restarts by reading it; the store's
  memory "grows linearly with the number of tasks tracked" and stalled at 50 million without flushing (account). A
  Dask future has five states, one of them "lost" (X-241 2359-2369). "all data manipulations are performed via tools
  (as opposed to ad-hoc scripts or manual editing)", which is what makes the record whole (X-260 line 108); a
  report is built from what was tracked for each job (X-247 425-427). A tag on an input is carried through every
  step (X-259 L324). For large runs: "collect provenance at a coarse level initially, but capture more detailed
  information when problems are observed" (X-249 700-711); capture "automated and embedded", so that a run is
  recorded "by default" (X-252 77-111). Sizes: a database of 7,318,371 nodes; stored reachability for one million
  nodes took 226 million rows and 200 GB and was replaced by computing it on demand, about twice as slow per query
  on shallow graphs (X-237 489-531).
- In the kit: the ledger of `TRANSFER.md` group 8.
- Law carried: a record's id = a hash of what was asked and from what; a result is a record apart, made by exactly
  one attempt; links run only from later to earlier; a stored record is never changed, and a new fact is a new
  record; states come in a fixed order and an error is tied to a state; only programs write the record, and every
  change to the work goes through a program that writes it.
- Condition carried: "workflows ... can only return existing data" is CLAUDE.md rule 5's "the coordinating session
  only coordinates" [record] in the field's words; it is met where workers propose and a program applies.
  Immutability: met by a file that is only added to. Detail coarse at first and fine after a fault differs from
  `TRANSFER.md`'s "finest at the borders" in when detail is taken, not in where.
- Size carried [mine]: one record for each change of state: at about one decision a second (S2-19), under 100,000 a
  day, far below the field's millions.
- Group: 8.
- Competes with, depends on: S2-19 (a transaction for each record is the centre's ceiling); S2-7. Depends on S2-39.
- Opened: account only.

### S2-37. Lifetimes declared for what is kept; removal when the last consumer is done
- From: ACC-P37: P37-11; ACC-P38: P38-36, P38-57, P38-60; ACC-C37: C37-1, C37-14, C37-37, C37-47; ACC-O2b: O2b-17,
  O2b-40; FIELD-KIT-labsched: A7-002, A7-028.
- In the field: Pegasus: staged inputs "can be safely deleted once the jobs that require this data have successfully
  completed", outputs once they are staged back; cleaning only at the end fails where "the peak storage used during
  the workflow may exceed the space available". Its first version gave each compute job a cleanup job, and so "the
  number of jobs that needed to be executed doubled"; cleanup jobs are now grouped, 2 for each level (X-253
  658-713). Sizes: the peak footprint of one workflow from 3 TB to 1.8 TB (X-254 350-352); a scratch space of 15 TB
  against a peak of about 50 TB (X-253 705-711). TaskVine gives each file a lifetime: task, workflow (the default),
  worker, or forever ("use with care") (account). Dask: "Dask will only compute and hold onto results for which
  there are active futures ... When a future is garbage collected by your local Python session, Dask will feel free
  to delete that data or stop ongoing computations" (`dask-futures\text.txt` lines 121-125 [opened]). Snakemake:
  temporary files are deleted once no rule needs them (X-247 593). Spark: cleanup tied to garbage collection "may
  happen very occasionally or not at all", hence a forced collection every 30 minutes (X-261 2090-2130); kept
  history is bounded by counts (1,000 jobs; 100 batches; 200 sessions) (1576-1598, 5150-5160, 5494-5499); caches
  have a size and a time to live (4189-4193, 5341-5345); received data is dropped from memory by default
  (5457-5474). Removing early has a price: "this cleanup may cause stage retries and regenerate shuffle files if the
  same dataframe reference is executed again" (3709-3713). Small data kept on the centre for a task is "cleaned up
  when the task is forgotten" (X-241 2005-2032).
- In the kit: what the kit holds while a job runs: copies of the work on disk, kept variants (`TRANSFER.md` group 4
  point 6), results that wait for the whole check, entries of the record; and warm prefixes, whose lifetime the
  platform sets (Q4).
- Law carried: removable(x) = every consumer of x has finished and been accepted. Removed earlier, x may have to be
  made again (tokens). Removed later, the peak of what is held is higher. Housekeeping done for each item doubles
  the number of steps; done for each level it does not.
- Condition carried: the consumers are known from the graph (S2-3: met for a fixed graph; for a kept spare the
  consumer is the whole check at that place). The peak binds on this machine as in the field's case: its disk stood
  at 13 GB free during this round [record, a commit message of this repository, e3b27eaa].
- Size carried: a peak 40 % lower in the field's case. The kit's peak = copies × the size of the work + the kept
  variants of each open place: not counted.
- Group: 8 (and 9 b).
- Competes with, depends on: `TRANSFER.md` group 4 point 6 (spares kept) and group 9 (b). Depends on S2-3, S2-36.
- Opened: `dask-futures\text.txt` lines 121-125.

## Group 9. What a worker is given to see

### S2-38. Instructions and tools disclosed on demand; large results passed as a handle
- From: ACC-P39: P39-14, P39-15, P39-17; ACC-C37: C37-13.
- In the field: a model worker is shown names and short descriptions first and opens the rest by its own call. "The
  model sees each skill's name and description up front, reads the body through activate_skill, and bundled files
  through read_skill_resource. Skills do not execute code" (X-245 ag:281, 304); skills count in the task's key up
  to "64 files / 256 KB" (ag:490). "An agent only receives the tools it declares"; it "cannot invent a tool outside
  the declared set. Enforced by the language, not by prompt discipline" (ag:219; ap:132). A tool result larger than
  32 KB is not put into the conversation: "bigger ones become path handles" (ag:385). Outside models the same cap by
  a placeholder: fields beyond 25 are "dropped and replaced by a '... N more fields' placeholder"; plan strings are
  cut "if plan strings are taking up too much memory" (X-261 3757-3761, 4333-4343).
- In the kit: `TRANSFER.md` group 9 (a), where a summary stands for what is not opened. There a program's rule opens
  a node before the request is sent; here the worker opens it during its own loop.
- Law carried: shown at the start = the names and a line each; opened = at the worker's call; anything over a set
  size enters as a handle. Tokens taken in = the names + what was opened, in place of everything.
- Condition carried: opening on demand needs a worker of more than one request (a tool loop), and every later
  request of that loop reads again what was opened (Q6): the saving is real against loading everything, and it is
  paid for in requests. For a worker of one request the opening has to be decided before sending, which is group 9
  (a)'s rule. The rule of declared tools is met wherever a program builds the request.
- Size carried [mine, at four characters a token]: 32 KB is about 8 K tokens, 256 KB about 64 K; 20 iterations by
  default (S2-9).
- Group: 9.
- Competes with, depends on: `TRANSFER.md` group 9 (a) (a program's opening rule); R1 (the worker of one request);
  S2-7.
- Opened: account only.

## Group 10. Several writers on text that is not independent

### S2-39. One writer for each item, settled before the run
- From: ACC-P38: P38-64; ACC-P39: P39-10; ACC-C37: C37-16, C37-32, C37-53; ACC-O2: O2-2, O2-19, O2-31; ACC-O2b:
  O2b-46; FIELD-KIT-labsched: A7-031.
- In the field: that two tasks never make the same thing is settled before anything runs. Snakemake: "When two rules
  can produce the same output file, snakemake cannot decide which one to use without additional guidance. Hence an
  AmbiguousRuleException is thrown"; a stated order between the rules resolves it, and that order "is not intended
  to bring rules in the correct execution order" (X-246 1489-1499). AiiDA: "a data node can be created by at most
  one calculation" (X-237 267). WDL: a name declared in a nested scope is reserved "in all of the higher-level
  scopes so that it cannot be reused" (X-257 13807). At run time: "all outputs are deleted before a job is
  executed"; an output marked for update is restored "if the job fails" (X-246 1308, 2233-2267). Spark checks that
  an output directory does not already exist, replaces matching rows "atomically", overwrites only the partitions
  written to, and on finding a second run of one query "will stop the old streaming query run to start the new one"
  (X-261 2266-2276, 4273-4283, 4886-4890, 5096-5106). Nextflow's local cache admits "one reader/writer at a time"
  (X-245 cr:54). Where exclusion is left to run time the field states the price. Dask's lock rests on leases with a
  time-out: "if a lease is timing out, two or more instances could acquire the lock at the same time"; with no
  time-out "the Lock may deadlock in case of cluster downscaling or worker failures"; of a variable shared through
  the scheduler: "Race conditions can occur" (X-241 2443-2649). Such objects "are rarely necessary for common use"
  (account).
- In the kit: `TRANSFER.md` group 10 and the shipped rule "never two writers on one text".
- Law carried: before a round a program shows that no two places write the same text, and refuses the plan
  otherwise (the field's exception); what cannot be separated is given an order or put into one piece. A lease's
  time-out trades two holders against a stuck job: no value excludes both.
- Condition carried: outputs that can be named before the run: met where a place is a fixed span of text; broken
  where a worker may write outside what it was given. The lease dilemma is met on purpose at S2-34's time-out and at
  S2-11's second start: two results for one place are certain there, and what keeps one writer is that neither
  writes: both propose (S2-6) and a program lands one.
- Size carried: none in the field. The sizes `TRANSFER.md` has for sessions stay as they are (its group 10).
- Group: 10.
- Competes with, depends on: S2-11 and S2-34 (they make second holders). Depends on S2-6, S2-36.
- Opened: account only.

## New group A. The job's description kept apart from its running

### S2-40. What is to be done is written with no word about where or how it runs; a program maps one onto the other
- From: ACC-P37: P37-1, P37-2, P37-14; ACC-C37: P37-27, P37-32, P37-33, C37-28, C37-49, C37-50; ACC-P38: P38-22,
  P38-25, P38-30, P38-31, P38-37, P38-42, P38-45; ACC-P39: P39-2, P39-3, P39-34, P39-60, P39-62, P39-63, P39-64,
  P39-65, P39-71; ACC-P41: P41-23, P41-24, P41-38, P41-40, P41-54; ACC-O2: O2-22; ACC-O2b: O2b-15;
  FIELD-KIT-labsched: A7-021, A7-022, A7-023, A7-046.
- In the field: Pegasus: the workflow is "abstract in that it uses logical names for transformations (tasks) and for
  files", "devoid of resources information"; a mapper with three catalogues (sites, programs, data) makes the
  executable form through fixed steps of refinement: reuse, site choice, clustering, replica choice, transfers,
  cleanup, engine, code; deciding which files move when is kept apart from how they are moved (X-253 453-557; X-254
  79-137). The survey's three levels: abstract; concrete, by planning; physical, by scheduling (X-250 L23).
  Nextflow: the process says what and the executor how (X-245 ov:77). Snakemake: "Scaling a workflow to a specific
  platform should only entail the modification of command line parameters. The workflow itself can remain
  untouched", with one platform to a run (X-247 432-434). CWL: two standards, one for a tool and one for a
  workflow, for "a separation of concerns between the description and execution"; the join between components is
  the command line, "an array of string arguments"; the runtime is explicit, so that "no changes to the CWL
  tool-description are needed" for distributed execution (X-256 L95-98, L290-322). Requirements against hints: a
  requirement is met or the engine "explicitly declare[s] [its] inability to execute"; a hint may be ignored (X-256
  L367-383); "A task execution never fails due to the inability of the execution engine to recognize or satisfy a
  hint"; "A hint must never be required for successful task execution"; defaults "directly defined by the WDL
  specification to encourage portability"; values given at run time "always supersede values supplied directly in
  the WDL"; inputs and outputs in one standard form under fully qualified names; a call's input may be set from
  outside only where the workflow allows it (X-257 5713-5717, 6317, 6561-6568, 7301-7305, 12468-12565). Settings
  resolve by a stated precedence, the nearest winning (X-261 176-181, 5240-5246; X-246 220-226; X-243 92-94).
  Layers: workflow, workload, task run-time, access to resources, each with its own entity; systems not designed for
  each other were joined through the one entity they share, the task, with "no refactoring" inside them (account).
  Systems with the same model at the same layers "can be interchanged", and with distinct models "are likely not
  exchangeable" (X-252 line 19); "separation of orchestration of the workflow graph from its execution" (143);
  handing a whole graph from one system to another "has proven to be less successful in practice" (X-251 line 212);
  common functions as building blocks with one service interface (224); back ends for provisioning, scheduling and
  files behind three interfaces (X-258 381-393); without a common layer "porting m workflows to n environments
  amounts to an m x n effort" (Flux, account). Sizes: the same descriptions kept "over the past 20 years" of
  machines; 23,405 workflows of 60,000 tasks each moved to other sites "all without LIGO having to change its
  workflows"; 1.5 million workflows and 1.2 billion jobs since 2013 (X-254 109-116, 305-353). A stated cost: "the
  workflow being executed looks different to the user than the workflow the user submitted", hence monitoring that
  joins the two (X-253 69-76). CWL: descriptions "contain enough information for advanced optimization without
  additional input from workflow authors" (X-256 L59-61).
- In the kit: the job's description (its places, their inputs and margins, the joins, the checks, what done means)
  against its running (which model, one request or a session, how many places to a request, the width, the number
  of attempts).
- Law carried: nothing in the description names a model, a width or a kind of worker; a mapper program adds these at
  run time from measured quantities; each item of the description is a requirement (met, or the job is refused) or
  a hint (may be ignored, never needed for success); a setting is taken from the nearest level that gives one
  (place, kind, area, job, default).
- Condition carried: a description complete enough to run anywhere. For code this is the cut with its margins and
  checks (group 1), and how far a program can write it is the question of group S1's field. The field's portability
  is across machines; the kit's counterpart is across widths, models and versions of the kit on one job, so that
  one description could be run by each.
- Size carried: none carries.
- Group: new: the job's description kept apart from its running.
- Competes with, depends on: a planner that settles borders and workers in one turn (section 5 row 11). Depends on
  S2-13, S2-28.
- Opened: account only.

## New group B. When the plan is made

### S2-41. A plan made by levels, each level when the run reaches it
- From: ACC-P37: P37-6, P37-7; ACC-C37: P37-31; ACC-P38: P38-11, P38-12, P38-14, P38-23, P38-38, P38-43; ACC-P39:
  P39-4, P39-26, P39-27, P39-28, P39-29, P39-30; ACC-O2: O2-8; ACC-O2b: O2b-7, O2b-8.
- In the field: a large job is a job of jobs, and an inner job is planned only when the outer run reaches it.
  Pegasus: "many of the optimizations that Pegasus applies requires the whole graph in memory", so for large
  workflows the mapper "can be inefficient and consumed large amounts of memory"; "The higher-level DAX has a
  smaller workflow to map. The lower-level DAX is managed by another instance of Pegasus at runtime" (X-253
  126-143). The inner plan is made "only when the sub workflow nodes are executed", because "by the time a component
  finishes execution, the data locations may have changed as well as the availability of the resources. Choices made
  ahead of time even if still feasible may be poor" (758-797); partitions are mapped and run "in order of their
  dependencies" (X-254 228-253). Expansion "ends when a DAX with only compute jobs is encountered"; "The majority of
  workflows we see, use a single level of expansion"; each level costs one more engine process and depth is "limited
  by the system resources consumed" (X-243 1194-1200). Between levels the child is told where the parent's outputs
  of this run are and prefers them "over all other locations" (1020-1048). Sizes: a description of about 1 GB with
  about 830,000 tasks (X-253 132-134); a study of 1,144 top-level workflows and about 470 million tasks whose
  second phase was "split up into multiple workflows, to reduce the memory requirements of planning" (977-1045); 336
  workflows over 38 days (X-254 324-327); 900 tiles from 18 million files (369-375). The interface of an inner job:
  a called workflow with no output section "must not have outputs", so that callers "find out exactly what outputs
  the call is creating" and a name is not "liable to change if the underlying implementation ... changes" (X-257
  7278-7282); in Nextflow a workflow is called at most once under one name and each call gets a qualified name
  (X-245 wf:551-664); a pipeline included in another shares "same session, same DAG, same work dir" and hands each
  item on "as soon as it is emitted", where one run after another means "Each pipeline must complete before the next
  pipeline can start"; the included one's own settings are not loaded, and a parameter the caller overrides is
  "ignored without any notice to the user" (pc:40-60, 129-176, 243-249, 381-443). Wrapping chains expose "all inputs
  of the lower-level workflows or only a few" (X-237 117); modules are used with named overrides and rule sets are
  included by name (X-247 402-404).
- In the kit: the shipped planners by levels, and the moment at which each level's plan is made.
- Law carried: the plan of level k+1 is made when level k's run reaches it, from the facts as they then are;
  planning ends at a level that holds only places; an inner job shows the outer one a declared set of outputs and
  nothing else; the child is given the list of what the parent has landed.
- Condition carried: the field's first reason is the planner's memory (a description of 1 GB). For a planner that is
  a model the counterpart is its window, which binds far sooner (hundreds of K tokens against 830,000 tasks)
  [mine]; for a planner that is a program it does not bind at the kit's sizes (S2-3: about 12 KB a job). The second
  reason (facts change during the run) holds for code: the base text of a later piece is what earlier pieces
  landed.
- Size carried: one level in most of the field's use. The levels a job of N places needs, if one planning turn holds
  b places, are about log_b N [mine]; b is not measured.
- Group: new: when the plan is made.
- Competes with, depends on: `TRANSFER.md` group 2 point 5 (preparation closed during a round) and section 5 row 3;
  group 1 point 2 (one cut by a program before the work); group 6 point 5 (estimates stacked over levels). Depends
  on S2-40.
- Opened: account only.

### S2-42. Structure that changes only at points declared beforehand
- From: ACC-P37: P37-20; ACC-P38: P38-12, P38-39; ACC-P39: P39-6, P39-69, P39-73; ACC-P41: P41-26, P41-53; ACC-O2:
  O2-9, O2-20, O2-44; ACC-O2b: O2b-19, O2b-20, O2b-21; FIELD-KIT-labsched: A7-034, A7-051.
- In the field: between a graph fixed before the run and a graph that any task may grow there is a middle form: the
  graph may change only at points named beforehand. Snakemake fixes "the entire DAG of jobs upfront"; a rule
  declared a checkpoint is the exception: the input function of its dependants "is re-evaluated after the checkpoint
  has been executed (and its output files are present)" (X-247 1131). An input fed from a queue stays open until a
  sentinel: "It is required to define a finish sentinel"; then "all remaining dependent jobs" finish (X-246
  2200-2232). CWL lets a step be skipped on a condition, which "allows workflow engines to calculate data
  dependencies before the workflow starts, and thus retains the predictability of the data flow paradigm"; it rules
  out "dynamically adding or removing new steps during workflow execution" and cycles (X-256 L409-415, L434-466).
  WDL: a name from a branch not taken is None; optionals go one level deep only (X-257 8059-8249). Loops carry a
  bound, a count or a condition, and need "matching inputs and outputs" (X-245 wf:724-763); an iteration count can
  be a wildcard (X-247 1127). Functions are evaluated for each job once its values are known, nested at most 10 deep
  (X-246 96-97; X-247 1126). A job may write the description of a sub-job that is planned when reached: 1,001 of
  them after a discovery step of 45 minutes (X-243 849-915; X-253 788-837). At the open end: tasks that make tasks,
  where "the execution of tasks may start as soon as the first task is identified" (Parsl, account); "jobs can
  define further jobs during execution" (X-258 364-379); an open job that takes tasks "as long as it is open" and
  is complete only "when all tasks have been completed and the job is closed" (HyperQueue, account). The stated
  price of the fixed form: it sacrifices "the flexibility needed to dynamically change the execution path taken
  depending on the intermediate results (or errors) encountered" (X-237 20-48). Of the open form: "we must make
  scheduling decisions without full knowledge of the computation graph" (Ray, account). Of work driven by learning:
  "the workflow execution graph can potentially evolve based on internal metrics" (X-252 112-125).
- In the kit: work found while working (`TRANSFER.md` section 5 row 3), where the record has two forms: added at
  once, or held for the next round.
- Law carried: the set of places is fixed except at declared points; each point names the result it waits for and
  the rule a program runs again when that result exists; an open set has an explicit close, and complete = all done
  ∧ closed; a loop carries a bound.
- Condition carried: the points can be named before the run: yes where a job's later shape hangs on an earlier
  result that can be named (the spanning piece's result; a discovery step); no where any place may find work (the
  problem's, as `TRANSFER.md` says). With declared points the width of S2-2 and the floors of group 6 are computable
  for each segment, not for the job.
- Size carried: no text measures the difference between the three forms. To be measured: the share of places found
  during a round and at how many distinct points (`TRANSFER.md`'s test step 3).
- Group: new: when the plan is made.
- Competes with, depends on: both sides of section 5 row 3; `TRANSFER.md` group 2 point 5; S2-41; S2-8. Depends on
  S2-3.
- Opened: account only.

---

# The five lists

## (a) Entries not carried

67 entries, in seven groups, each with its reason. An entry listed here appears in no "From" line above.

1. **Coupling between running tasks and placement inside one machine** (analysis beside a running simulation,
   channels through memory, tasks that must start in step). The kit has no talk between running workers
   (`TRANSFER.md` group 10) and no layers of one machine to place a manager in. Six: P38-9 (a sub-graph run in situ
   over MPI), P38-76 (barrier stages), P41-2 (where the manager sits relative to the machine), P41-3 (the methods
   of data access a manager must place data for), P41-4 (in situ and in transit analysis), P41-5 (hybrid workflows
   on unlike infrastructures).
2. **Faults, settings and hardware of one system with no counterpart on the kit's side.** Fourteen: P38-13
   (inheritance of catalogues), P38-15 (a transfer end-point's failure case), P38-21 (slot partitioning and CPU
   affinity), P38-47 (a container's memory overhead), P38-58 (regions of the heap), P38-59 (re-replication of cached
   blocks), P38-69 (resource profiles meeting in one stage), P38-78 (sizes of thread pools), C37-39 (custom hardware
   resources assigned by address), C37-45 (memory caps for Python at the driver), O2b-37 (replication of data by a
   tree copy), O2b-38 (rebalancing of memory), O2b-39 (named data sets shared between clients), O2b-41 (restarting
   and retiring workers).
3. **Query planning inside one engine** (join strategies, pushdown, statistics, stream semantics). The field is that
   of the database engines (group S7); the laws and sizes stay in the account. Fifteen: C37-17, C37-18, C37-19,
   C37-20, C37-23, C37-24, C37-25, C37-26, C37-27, C37-31, C37-34, C37-41, C37-43, C37-48, P39-51. For the join
   with S7, three of them hold rules of its kind: C37-17 and C37-19 (an approximate filter decides what is read,
   and the exact test is always kept after it); C37-26 (a better estimate costs one more scan).
4. **The storage engine of a record.** Three: O2-15 (a table of attributes against one JSON column), O2-16
   (reachability stored against computed on demand), O2-17 (query builder, programming interface, plug-ins,
   migrations, tests). O2-16's sizes are in table (b) and are used in S2-36; they bear on `TRANSFER.md` section 9
   question 4 (what reachability over the map costs).
5. **Surveys of products, and statements with no law or size of a mechanism.** Thirteen: P38-44 (other systems named
   in related work), P39-57 (portals of the life sciences), P39-61 (what a workflow abstraction gives), P39-77 (the
   principles of a standards project), P41-7 (steering by a person: "still a major challenge"), P41-8 (service
   catalogues), P41-25 (why systems multiply), P41-30 (the timing of adoption), P41-39 (monoliths accrete), P41-41
   (what a workflow system is for), P41-42 (kinds of workflow), P41-43 (a facility's answer to proliferation), O2b-1
   (the authors' frame of properties).
6. **Updates of one platform and facts about its community.** Ten: P39-74 (versions of a standard), P39-78 (job
   destinations; the rules are not given), P39-79 (the layout of one public server), P39-80 (workflows scheduled in
   the background), P39-84 (versioned tool profiles), P39-85 (exploratory work turned into a workflow), P39-87
   (scale of use), P41-48 (a federation of servers and reserved capacity), P41-51 (a linear history view), P41-52
   (governance).
7. **Written for human readers and authors; the authors' own hypotheses, not measured.** Six: O2b-5 (statements
   classed by the knowledge a reader needs), O2b-6 (technical parts moved behind a name), O2b-9 (scripts and
   notebooks), O2b-13 (containers made at publication), O2-42 (handlers at start, success and error), O2-45 (the
   languages of rule bodies).

## (b) Plain facts and limits that are not mechanisms

All [account] unless marked. A default is a configured value, not a measurement.

| fact | value | place |
|---|---|---|
| fixed overhead of a grid job; least job length advised | 60 s or more; 10 minutes | X-243 lines 26-33 |
| overhead of the manager per task | HyperQueue about 0.1 ms [opened]; Dask about 1 ms [opened]; Parsl 3.47, 6.87, 9.83 ms by executor [opened], two other systems 11.72 and 16.19 ms | `hyperqueue\faq.md` 49; `dask-futures\text.txt` 72; `parsl\text.txt` 206 |
| throughput of one scheduler | Flux depth 1: 10 jobs/s [opened]; central schedulers "capped at tens of jobs/sec"; a system on a database 4 tasks/s; AiiDA about 35,000 processes an hour | `flux\text.txt` 145; old account A8, A7; X-237 line 615 |
| largest counts of workers on one manager | Parsl 65,536 on 2,048 nodes and 262,144 on 8,192 (bounded by the allocation); a central-scheduler system 8,192; a database system 1,024; Work Queue's status example 4,873 | old account A7, A2 |
| connections a database allows | 100 by default, which bounds AiiDA's workers | old account A9 |
| a machine's own launcher | 1,000 concurrent applications per batch job, about 100 in effect for short tasks; 8 units a node by ssh; one launch process per task fails above 16,000 | old account A5 |
| a machine of 1.6 million cores | failures at about 1,500 small jobs at once; 3 to 5 thousand after tuning | old account A8 |
| HTCondor per remote resource | 10 job managers; 1,000 submitted jobs (as of 8.3.5) | X-243 1306-1339 |
| cap on results collected at Spark's driver | 1 g; the job is aborted above it | X-261 220-230 |
| bounded queues | Spark listener 10,000 events (dropped when full); epoch backlog 10,000 (the stream stops) | X-261 2659-2713, 5006-5010 |
| pool of connections of a Dask client | 512 | X-241 800-872 |
| files listed in a Snakemake job script | at most 100, else none | X-246 1421 |
| nesting of Snakemake input functions | 10 | X-246 96-97 |
| bounds of a Nextflow agent | 20 iterations; 120 s a request; 32 KB of tool output inline; 1 h for its connection; skills 64 files or 256 KB in the key | X-245 ag:381-413, 490 |
| Ray's control store | stalled at 50 million tracked tasks without flushing | old account A13 |
| idle time before a worker leaves | Work Queue and TaskVine workers 15 minutes; their factory 300 s; HyperQueue 5 minutes; Spark executor 60 s | old account A1, A2, A3; X-261 3093-3213 |
| heartbeats and time-outs | Spark 10 s and 120 s; TaskVine 300 s and 30 s; AiiDA two missed in a row [opened], interval not given; Spark Connect 60 s and 20 s | X-261 2184-2199, 3250-3409; old account A1; `aiida-engine\text.txt` 912-914 |
| waits | Spark locality 3 s; backlog before more executors 1 s; forced garbage collection 30 minutes; exclusion of a failing executor 1 h | X-261 2588-2621, 3093-3213, 2090-2130, 2759-2871 |
| counts of retries by default | Spark task 4 in a row, stage 4, flow 2; HyperQueue crashes 5 [opened]; WDL, Dask, Parsl 0; TaskVine without limit | X-261 2983-3049, 4675-4679; `hyperqueue\jobs_jobs.md` 431-436; X-257 6163-6167; old account |
| speculation defaults in Spark | off; multiplier 3; fraction 0.9; interval 100 ms; least run time 100 ms | X-261 2873-2956 |
| Cromwell's example settings | cached results older than 90 days filtered; block lists live 1 to 2 hours | old account A15 |
| checksum in place of a time stamp in Snakemake | for inputs up to 1 MB | X-246 1326-1328 |
| building Snakemake's graph | 0.2 s and 2.88 MB for 11 jobs; 60 s and 1.1 GB for 90,000 | X-247 1170-1171 |
| Colmena's delays | launch 1,015 ms; interpreter start 100 s; inference worker ready after a median 3 minutes | X-238 246, 281-283, 324 |
| DeepDriveMD's overhead in the staged form | 254 to 376 s a run, 310 s on average | X-239 327-353 |
| Decima | under 15 ms a decision; about 5 s a training iteration | X-248 842-843 |
| Toil's run | 19,952 samples; about 32,000 cores; 90 h; 368,000 jobs; 1.30 dollars a sample; 2.5-fold cheaper on machines that can be taken away, with over 2,000 terminations | X-258 408-482 |
| Ray, resources declared per task | cost down 4.5 times; 18 times with machines that can be taken away | old account A13 |
| variability of shared cloud machines | response times by factors of 4 and 2; network 1.7; I/O 2.7 | X-250 L626 |
| AiiDA's record store | 7,318,371 nodes; a JSON column 25 times smaller than the attribute table and 1.5 times smaller than the raw files; one query 75 times faster in total; stored reachability 226 million rows and 200 GB for one million nodes, on demand about twice as slow | X-237 487-531 |
| Pegasus in use | about 1.5 million workflows and 1.2 billion jobs since January 2013 | X-254 348-353 |
| one study of CyberShake, as printed | the text: 1,144 locations, 739 hours, about 22,000 jobs; its Table 1: 1,132 sites, 716 hours, 21,912 jobs (they differ as printed) | X-253 1031-1045, 1087-1109 |
| Galaxy's main server (2018) | 245,000 jobs a month by 20,000 users | X-259 L354 |
| releases | Pegasus about every 9 months; Galaxy every four months | X-254 281-283; X-259 L360 |
| growth of genomic data | doubling every nine months | X-250 L86 |

**Gaps in the texts themselves** (for the join's list of what was never read): X-244 (the Pegasus reliability page)
is a saved "Page not found" and holds nothing. X-254 lacks printed page 5 (sections 4.1 and 4.2 and the start of 4.3,
on clustering). X-249's Table 1 lost its marks, so which system has which feature cannot be read. Of X-248 only
section 7 is in the accounts (sections 1 to 6, 8 and the appendices are not). Of X-246, lines 1837 to 2206 (the
checkpoint section, rule inheritance, MPI support and others) were read in an earlier round and are not in these
accounts. Toil's supplementary notes, which hold its design, are not on disk. The formula of Spark's back-pressure
controller and the capacity formulas of Work Queue and TaskVine are not in the texts read. O2-15's bar labels and
O2-50's panel order are as the extraction gives them and were not opened.

## (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

| # | `TRANSFER.md` lines | what it says | what the accounts add | here |
|---|---|---|---|---|
| 1 | 639-642, 645-650 | one scheduler about 10 jobs a second; nested ones "23.5 and 48 times more"; "A program makes thousands a second" | The 10 a second is Flux on a real ensemble, where nesting gains "an order of magnitude" [opened]. The 23.5 and 48 times are from another test, with jobs that exit at once (370 and 760 a second, over a base of about 16 [mine]). The ceiling depends on the cost of one decision: 4 a second for a centre on a database and about 10 for AiiDA's engine, against 10^3 to 10^6 in memory | S2-19 |
| 2 | 658-660, 1226-1228 | "hungry while waiting tasks are fewer than the larger of 10 and twice the workers"; outliers "cut off and retried ... a lap rule" | The source gives two tuning values (a minimum of 10; a factor of 2 times the workers) and not how they combine [opened]. The cut-off is a multiplier of the average task time, 2 in the example, and it is off by default [opened] | S2-23, S2-11 |
| 3 | 390-404 | the lap "is a multiple of the measured time of that kind of place"; "No figure can be derived" | One system's rule in full: 3 times the median, only after 0.9 of the kind have finished, with a floor, and a fixed threshold for kinds with few tasks. A figure still needs the spread of times | S2-11 |
| 4 | 395-396, 1294 (row 3) | found work added at once, or held for the next round with preparation closed | A third form: change only at points declared beforehand, with an explicit close for an open set. And a size for what a barrier costs in the field (up to 1.8 times) | S2-42, S2-8 |
| 5 | 741-743 | a place equal to one already done is not run; "Needs keys made from content" | The contents of the key for a model step; reuse needs key, result still present and valid exit, all three; one system does not notice a changed output [opened]; equal calls made together all run; a replay is not a reproduction, so reuse and variants want the same place | S2-28 |
| 6 | 845-847 | "2.5-fold, despite over 2,000 terminations (C5) [account]" | The same figure with its place (X-258 lines 408-410) and its condition (the cost per sample rose at the largest size) | S2-35 |
| 7 | 1245-1248 | Parsl: "three executors, each for a range of task length and machine size"; "use up 23.6 % for a 9.9 % longer run" | Opened: 68.15 % to 84.28 %, and 301 s (the 331 s on the account). The guide's inequality signs are lost in the copy. The cache key differs between the paper (name, body hash, arguments) and the current guide (name and arguments) [both opened] | S2-22, S2-5, S2-28 |
| 8 | 1230-1233 | "waiting is by event" (A9, a particular) | Measured in AiiDA 1.0: three times faster than polling on 400 work chains | S2-27 |
| 9 | 1253-1255 | "a place is not started in a slice of the token window too short for it" | The field's rule has two numbers: a request at the usual time and a cap at the longest (10 and 35 minutes in its worked case) | S2-35 |
| 10 | 1298 (row 7) | what one request carries: one place, or a collection | The field's law for it: overhead at most a tenth of the work (60 s against 10 minutes), cluster size against the cost of recovery; gains stated in two texts of one system ("over 90%", "as much as 97%") | S2-4 |
| 11 | 216, 311-320 | Q14 unknown; width p from the meter | The pilot pattern says what Q14 decides: whether the kit can be its own inner launcher or stays in the field's case of a job per task | S2-12 |
| 12 | 667-668 | a map of control measured per kind of job | The field's forms: each component alone and then together; overhead as idle time with free capacity; utilisation; and the observer's own cost and bound | S2-26 |
| 13 | 1302 (row 11) | who draws the borders: a planner, or a program by rule | A third way: a model writes the rule that cuts and a program applies it ("synthesizing the decomposition function") | S2-9 |
| 14 | 576-579 | passing losers kept and put in "one swap at a time" | A swap changes what consumers read unless the interface part is equal; the field runs every consumer again on a mismatch | S2-16 |
| 15 | 1241-1242 | "a place sent to a worker without the prefix pays the read" | In the kit the "node" is an exact text that no worker owns, so the field's queue at a node has no counterpart; what remains is the first write and the lapse after 5 minutes | S2-29 |
| 16 | 673 | nesting of dispatchers is not needed | Holds at the kit's sizes for a centre in memory; the margin shrinks to one order for a ledger written as a database row at every change of state | S2-19, S2-36 |
| 17 | 1221-1255 | section 4.5, the laboratory software | By the map, 19 of the 50 mechanisms of the old account were absent from the transfer record or a pointer only: A7-007, A7-008, A7-009, A7-010, A7-016, A7-017, A7-022, A7-023, A7-031, A7-037, A7-038, A7-040, A7-041, A7-042, A7-045, A7-046, A7-050, A7-051, A7-052 (the rows the command of the brief prints). All 50 are in From lines here | all |

## (d) New places where two mechanisms compete

| # | the place | the mechanisms | what would settle it |
|---|---|---|---|
| N1 | a request that is slow | a second start at a lap (S2-11) / declared dead at a time-out and issued again (S2-34) | whether a sent request can be stopped and what a stopped one has cost; the spread of times per kind of place |
| N2 | a place that failed | the ladder of counted retries with growing waits (S2-30) / the class raised at the retry (S2-31) / one or two tries and then discard (`TRANSFER.md` group 3 point 4) | the split of failures into transport and failed check; faults found later by the number of tries and by class (Q8) |
| N3 | the end of a round | a barrier, with preparation closed (`TRANSFER.md` group 2 point 5) / no barrier, the next starts as each ends (S2-8) / change only at declared points (S2-42) | the spread of place times; the share of places found during a round and at how many points |
| N4 | what one request carries | a cluster sized by the overhead (S2-4) / pieces re-cut from measured sizes (S2-32) / one place a request (groups 3 and 4) | Q3; whether places written in one request fail together |
| N5 | opening what a worker needs | by a program's rule before the request (`TRANSFER.md` group 9 a) / by the worker's own call during a loop (S2-38) | tokens per landed place for workers of one request on a wider prefix against loop workers on a narrow one (Q6, Q7); the share of misses |
| N6 | reuse and variety | a stored answer for an equal key (S2-28) / several unlike attempts at one place (`TRANSFER.md` group 4) | whether the key carries the variant's number; the hit share on real jobs |
| N7 | a kept spare put in later | the swap (`TRANSFER.md` group 4 point 6) / every consumer run again when what it read has changed (S2-16) | the share of second attempts that change the interface part |
| N8 | shares between the owner's jobs | by T^α with α near -1 (S2-24) / first come first served (the field's default) | whether a job's token total can be estimated before it runs (Q7) |
| N9 | the binding of a place to a model | fixed before the job from estimates (`TRANSFER.md` group 6 point 1 b) / from pass shares measured during the job (S2-25) / weak first and raised (S2-31) | Q8 per model and kind; how many places of one kind a job has |
| N10 | where and when the plan is made | one cut by a program before the work (`TRANSFER.md` group 1 point 2) / by levels, each when reached (S2-41) / a model writes the cutting rule and a program applies it (S2-9) | the share of changes that span borders and whether a program can find them (group S1) |
| N11 | the ledger | a record written at every change of state (S2-36) / a centre fast enough for the starts (S2-19) | timed writes of the ledger against W / Q13 |
| N12 | which side holds the buffer | ready work held ahead of the workers (S2-23) / results held ahead of the check, bounded (S2-21) | which stage is the bottleneck of a job (`TRANSFER.md` group 5 point 3) |
| N13 | a warm prefix | wait for it (S2-29) / start cold / keep it alive (S2-10, S2-22) | Q3, Q4, Q5; whether first requests sent together share one write |
| N14 | the worker for a chain of small steps | one request a step on a cached prefix (the task) / one held session (the actor) (S2-10, S2-33) | the weight of a cached read (Q3) against Q6 for coding workers |

## (e) What would have to be measured, cheapest first

None was tried. Each needs the owner's word before it is tried.

1. **To be read, with no run** (the product's pages, which `TRANSFER.md` Q14 also needs): whether the platform
   reports tokens by kind for each request to a program; whether a sent request can be stopped and what a stopped
   one has cost; whether output arrives as a stream, so that progress can be seen. Sizes S2-11, S2-26, S2-34.
2. **A few timed requests**, with `TRANSFER.md` section 6 item 2: whether a second request sent before the first has
   finished reads the first's cache write. Sizes S2-10, S2-29.
3. **`TRANSFER.md` section 6 item 1 (Q3)**: here it sizes S2-4, S2-5, S2-10, S2-27, S2-29 and S2-31.
4. **Timed writes of the ledger** by a program, no tokens: records a second, against W / Q13. Sizes S2-19, S2-36.
5. **From transcripts already on disk**, no new run: the split of failed requests into transport and failed check;
   the token total of a job against any property known before it ran. Sizes S2-30, S2-24.
6. **Q13 and the spread of times for each kind of place** (`TRANSFER.md` items 5 and 12): the lap, the time-out and
   the price of a barrier. Sizes S2-11, S2-34, S2-8.
7. **Q8 by model, by kind of place and by number of tries.** Sizes S2-25, S2-30, S2-31.
8. **Whether places written in one request fail together; the share of second attempts that change the interface
   part.** Sizes S2-4, S2-16.
9. **The share of places found during a round and at how many distinct points; the share of items that must be
   considered jointly.** Sizes S2-42, S2-1.
10. **The hit share of content keys on jobs that are run again.** Sizes S2-28.
11. **The tokens of one run of a standing test set.** Sizes S2-15.
