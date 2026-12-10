# Account P41: the job-running software of laboratories, with scheduling (kit final, step 2)

Reader P41 (Opus), 10 December 2026. Brief: `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`. The field's existing
account is `research-tree/build/units/kit-redo/FIELD-KIT-labsched.md`; none of the eight texts below has an entry in it
(searched for Colmena, DeepDriveMD, Toil, Galaxy, Spark, characterisation, common components, roadmap, A11, A12, A22,
A25, A26: no hit except the word "Spark" inside A6 line 410). Where a mechanism here has the name of one there, it says
so. In the field's own terms only; no judgment, nothing carried over.

Paths of the plain copies (P = `C:\Users\User\Documents\projects\research-runs\`):
X-249 `P\kit-arch-2026-12-01\A\wms-characterization\text.txt`; X-238 `...\A\colmena\text.txt`; X-252
`...\A\community-roadmap\text.txt`; X-239 `...\A\deepdrivemd\text.txt`; X-251 `...\A\common-components\text.txt`;
X-260 `P\kit-redo-2026-12-07\kit\A-labsched\galaxy-2022\index.txt`; X-258 `...\A-labsched\toil\index.txt`; X-262
`...\A-labsched\spark\job-scheduling.txt`.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-249 | A22 (wms-characterization) | 890 | 1-890 | 12 (P41-1 to P41-12) |
| X-238 | A11 (Colmena) | 533 | 1-533 | 10 (P41-13 to P41-22) |
| X-252 | A22 (community-roadmap) | 387 | 1-387 | 8 (P41-23 to P41-30) |
| X-239 | A12 (DeepDriveMD) | 418 | 1-418 | 7 (P41-31 to P41-37) |
| X-251 | A22 (common-components) | 448 | 1-448 | 6 (P41-38 to P41-43) |
| X-260 | A25 (Galaxy 2022) | 520 | 1-520 | 9 (P41-44 to P41-52) |
| X-258 | A25 (Toil) | 696 | 1-696 | 5 (P41-53 to P41-57) |
| X-262 | A26 (Spark job scheduling) | 311 | 1-311 | 5 (P41-58 to P41-62) |

---

# X-249. Ferreira da Silva, Filgueira, Pietri, Jiang, Sakellariou, Deelman, "A Characterization of Workflow Management Systems for Extreme-Scale Applications" (preprint for Future Generation Computer Systems; LLNL-JRNL-706700)

A survey: 15 systems classified by three properties. Table 1 (the classification itself, lines 178-654) lost its check
marks in the plain copy; a `pdftotext -layout` of page 7 (`accounts\plain\X-249-table1-layout.txt`) also has the row
names only. Which system has which feature cannot be read from the copies; the per-system prose (lines 165-176,
656-663) is what is written below.

## P41-1. Five execution models of two tasks under one manager, acyclic and cyclic (X-249, A22 wms-characterization)
- What it is: the interaction of two tasks T1, T2 managed by a central WMS, classified in two groups: "acyclic"
  (available in today's systems) and "cyclic" ("cycles in the model, either in the interaction of the two tasks or,
  more importantly, in the interaction with the WMS"; "will be important on the road to extreme-scale, but are not
  often found in today's WMSs"). Sequential: "The WMS starts T1, which processes its data, completes, and then the WMS
  starts T2." Concurrent: "T1 and T2 execute at the same time, T1 produces data consumed by T2" (the term preferred to
  "pipeline" for "two tasks ... executed during overlapping time periods"). Iterative: as sequential, "The results of
  T2 decide whether there is another iteration of the sequence" (UQ, parameter-space exploration). Tightly coupled: "T1
  sends partial results to T2, and vice versa" (two simulations progressing together in time; multi-physics).
  External steering: as concurrent, "but the results of T2 are inspected by a user or system, who may decide to affect
  the execution of T1 or take some other action".
- Law: the five definitions above, quoted. Figure 2: "acyclic is what is mostly provided by today's WMSs; and cyclic
  execution models will be needed".
- Sizes: five models, two groups. Scale named for a workflow today: "terabyte-scale data sets, be composed of a million
  individual tasks" (line 12).
- Conditions: tasks of any type (single core, code fragment, parallel application, MapReduce); data via files, memory,
  object store, databases (line 84).
- Cannot do: none stated.
- Depends on: none.
- Place: section 4.1 and Figure 2, lines 83-143.

## P41-2. Where the manager sits relative to the execution system (X-249, A22 wms-characterization)
- What it is: at extreme scale the WMS "or some portion of it, may need to be co-located with the computations it is
  managing within an HPC system" to coordinate scheduling of simulation and visualization and the flow of data through
  memory layers; "This type of coordination cannot be done externally to the system (via the HPC scheduler for
  example), but rather within the system." Three features: co-location ("compiled" to run in one environment, "cannot
  have two different environments within the same workflow"); external location ("compiled" and managed to run across
  different execution environments); in situ ("orchestrating the execution of tasks from within the HPC system").
- Law: none stated beyond the three definitions.
- Sizes: none stated.
- Conditions: cross-resource orchestration is needed because input data must be cleaned, calibrated or retrieved from an
  instrument, or post-processed on another resource (lines 145-147).
- Cannot do: a co-located workflow cannot span two environments (line 149).
- Depends on: P41-3.
- Place: section 4.2, lines 144-151.

## P41-3. Data access methods the manager must place data for (X-249, A22 wms-characterization)
- What it is: tasks may need data "in memory, on a disk local to a previous task, an object store, or some other
  external storage"; the WMS is assumed to place data where the task needs it ("if a task assumes local access to a
  file that is in an object store, the WMS will retrieve that file and place it in a local disk or shared filesystem").
  Six methods: memory (RAM, one or many processes on shared memory); messages (a communication channel; streams, MPI);
  local disk (POSIX); shared file system (remote server via network protocol, e.g. NFS); object store (e.g. Amazon S3);
  other remote storage (e.g. iRODS, needing GridFTP or XRootD).
- Law: none stated.
- Sizes: six methods.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: section 4.3, lines 152-162.

## P41-4. In situ and in transit analysis: process data at simulation time instead of storing it (X-249, A22 wms-characterization)
- What it is: because "data movement through the system has significant power and performance costs" and "at
  extremescale, it will not be feasible to move the entire volume of raw data to global storage", visualisation and
  analysis are done at simulation time "to minimize data storage and transfer cost". Two forms: integrate the analysis
  routines with the simulation so they "operate on in-memory simulation data" (VisIt Libsim, ParaView coprocessing);
  or run them on dedicated cores or dedicated nodes; decoupling I/O "by staging data to a secondary memory location" is
  "in transit" (ADIOS, DataSpaces, Glean), aiming at "fast and asynchronous data movement off simulation nodes".
- Law: none stated; the cause named is "the mismatch in bandwidth between compute and storage" (line 51).
- Sizes: none stated.
- Conditions: existing engines "coordinate tasks within the HPC environment through the scheduler and remote
  connections" and "do little to help orchestrate tasks that must run concurrently and share memory-based data
  objects" (line 53).
- Cannot do: open questions named: provenance capture sufficient for re-analysis; "tradeoffs between data
  re-computation and data retrieval, taking into account time to solution and energy consumption" (line 53).
- Depends on: P41-1 (concurrent, tightly coupled), P41-3 (memory).
- Place: section 3.1, lines 49-53.

## P41-5. Hybrid workflows: simulation, learning and distributed parts in one workflow, each on its own infrastructure (X-249, A22 wms-characterization)
- What it is: three kinds joined: in situ workflows ("optimize data flows for coupled applications within a single HPC
  system"), big data workflows ("for machine learning and analytics"), distributed workflows ("computations and data
  transfers across the wide area"). Distributed workflows "typically consist of a set of serial, loosely-coupled
  tasks"; in situ ones "are typically concurrent ... in a more tightly-coupled fashion"; big data ones use MapReduce.
  "Each phase of the workflow can then be executed on the most appropriate infrastructure for the task", with the WMS
  planning, scheduling, provisioning, deploying and optimising "for performance, cost, and other metrics". For learning
  steered simulation: initial models from "running machine learning on many small simulation outputs", then "it must run
  along with the simulation to dynamically adjust the workflow accordingly". Figure 1: workflow management and simulation
  run at the top level; a "Feature Aggregator" turns "massive simulation data into learning features"; machine learning
  produces classifiers used by an inference algorithm; a human in the loop.
- Law: none stated.
- Sizes: three kinds of workflow; three levels in Figure 1.
- Conditions: needs interfacing "with different schedulers and storage systems across wide area networks" (line 77).
- Cannot do: none stated.
- Depends on: P41-2, P41-4.
- Place: section 3.2 and Figure 1, lines 57-80.

## P41-6. Pipelines: a dependent task starts as soon as its first data set exists (X-249, A22 wms-characterization)
- What it is: "Tasks with data dependencies may run simultaneously operating on different data sets, following the
  concurrent execution model. A task can start its execution as soon as the first data set required as input has been
  generated." Askalon and Kepler connect input and output ports; "Each task can read from its ports when a sequence of
  data becomes available to it." VisTrails keeps "an action-based provenance model to capture the evolution of
  dataflow pipelines". Three kinds of parallelism must be supported "in an integrated manner": concurrent execution of
  dependent tasks on different data sets, "concurrent processing of data sets by task replicas", and concurrent
  execution of independent tasks.
- Law: the start rule quoted above.
- Sizes: three kinds of parallelism.
- Conditions: data arriving as a stream (telescope data, line 671).
- Cannot do: none stated.
- Depends on: P41-1 (concurrent).
- Place: section 6.1, lines 666-672.

## P41-7. Semi-automated workflows and external steering by a person (X-249, A22 wms-characterization)
- What it is: steps "partially automated and depend on human inputs or actions" (tuning, convergence checks, adjusting
  instrument settings). Requirement: "an interface for user interaction and external steering so that the system can
  notify the user for the execution progress, present intermediate results, and receive user input to steer the
  analysis." Moteur "is the only system that provides native steering--it can be achieved in other systems via manual
  hacks" (line 176). BPEL from business workflows named as possibly applicable.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: "incorporating the human in the loop as part of the simulation workflow is still a major challenge";
  open: "how to handle user inputs, determine workflow adjustments, and execute changes in computation" (line 711).
- Depends on: P41-1 (external steering).
- Place: section 6.2, lines 673-675; line 176; section 7, line 711.

## P41-8. Service integration: workflows of remote web services with a catalogue and type checking (X-249, A22 wms-characterization)
- What it is: processing "performed remotely at service providers, without requiring the installation of tools and
  storing of data on local infrastructures". Requires "a service catalog to register the available services, as well
  as data type checking and conversion to ensure compatibility between services". Triana: "runtime type checking and
  data type conversion". Galaxy: "rerun workflows using different data".
- Law: none stated.
- Sizes: none stated.
- Conditions: fails at scale: "the number of service requests may downgrade the performance of such systems" (line 681).
- Cannot do: as in Conditions.
- Depends on: none.
- Place: section 6.3, lines 676-681.

## P41-9. Parameter sweeps and data farming, with provenance over the parameter range (X-249, A22 wms-characterization)
- What it is: variations of one workflow over input parameter values, run in parallel ("may significantly speed up the
  execution"); "data farming" runs simulations many times on HPC. Because it "may involve lots of iterations, data
  provenance capturing for the parameter range is a key feature". Nimrod: "a single computation is performed many
  times"; Nimrod/K joins Kepler's workflows with sweeps over distributed resources; Scalarm covers experiment phase to
  analysis, integrated with Pegasus. SNS: molecular dynamics and neutron scattering sweeps to fit parameters
  (temperature, hydrogen charge).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P41-1 (iterative).
- Place: section 6.4, lines 682-689.

## P41-10. Workflow ensembles run master/worker, with later runs chosen from earlier results (X-249, A22 wms-characterization)
- What it is: "multiple inter-related workflows grouped into ensembles", similar structure, differing in input data,
  parameters or number of tasks; "several workflows may be executed first to analyze the results and determine the next
  set of workflows to run". Executed "using the master/worker pattern with the master orchestrating the workflow based
  on some application specific logic and/or user-specified policies". UQ by Monte Carlo: "each run comprising a
  different workflow". Work Queue lets "the user to scale the number of workers as needed"; DAKOTA integrates UQ
  methods with existing codes; Nimrod/O runs concurrent evaluations with search algorithms. WMSs "need to support
  parameter tuning so that researchers can run multiple optimizations with different starting points".
- Law: none stated.
- Sizes: none stated.
- Conditions: "With the large volume of data generated from the different iterations, support for in situ analysis
  ... may become crucial" (line 693).
- Cannot do: none stated.
- Depends on: P41-9.
- Place: section 6.5, lines 690-693.

## P41-11. Streaming between stages instead of write-then-read (X-249, A22 wms-characterization)
- What it is: data-streaming interconnections between workflow stages "avoid a write out to disk followed by reading
  in, or double that I/O load if files have to be moved". Two-stage handling in environmental sciences: "establish
  initial collection with quality monitoring, then explore the data and simulation models". Examples: seismic noise
  cross-correlation, internal extinction of galaxies, both in dispel4py.
- Law: none stated; cause named: growing data volumes and "the areal storage density doubling annually (Kryder's Law),
  severely stress the available disk I/O" (line 698).
- Sizes: "doubling annually" (line 698); one write plus one read avoided, or twice that if files are moved.
- Conditions: needs "data-aware workflow scheduling that enables co-location of in situ analysis and simulation" at
  extreme scale (line 699).
- Cannot do: none stated.
- Depends on: P41-1 (concurrent), P41-3 (messages).
- Place: section 6.6, lines 694-699.

## P41-12. The research gaps the survey names: data-aware and data-driven scheduling, fault handling, provenance triage, modularity (X-249, A22 wms-characterization)
- What it is: (a) data sharing in situ: distributed workflows communicate "via named files", in situ "via memory"; data
  naming strategies needed, "taking into account the fact that data is replicated". (b) Data-aware scheduling: "The
  better co-located analytics and visualization are with the simulation, the better overall time to solution". (c)
  Data-driven management: "Today, workflows are primarily task-driven: when a task completes, the dependent tasks are
  ready to run. However, in more data-aware hybrid workflows, data becomes the primary entity", with implications for
  triggering, parallelism and failure handling. (d) Faults: "failures will increase in number and in complexity"; the
  WMS "has a global view of the workload and can make decisions about replication of computations or data,
  re-scheduling tasks to different resources" but "cannot do it alone, it needs well-defined interfaces to other system
  components". (e) Dynamic provenance: saving all provenance "is not a feasible approach today"; "an online triage of
  provenance information", or "collect provenance at a coarse level initially, but capture more detailed information
  when problems are observed". (f) Conclusion: "As many WMSs have been built in a monolithic way", it "may be beneficial
  to develop more modular WMSs, where environment-tailored execution engines can be invoked as needed".
- Law: the task-driven rule quoted in (c).
- Sizes: none stated.
- Conditions: stated as future work; none built or measured in the text.
- Cannot do: (d) the WMS alone cannot handle faults; (e) full provenance capture not feasible.
- Depends on: P41-4, P41-5.
- Place: section 7, lines 700-711; section 8, line 713.

---

# X-238. Ward, Sivaraman, Pauloski, Babuji, Chard, Dandu, Redfern, Assary, Chard, Curtiss, Thakur, Foster, "Colmena: Scalable Machine-Learning-Based Steering of Ensemble Simulations for High Performance Computing" (arXiv 2110.02827v1, 2021; Argonne)

The plain copy lost the mathematical symbols (element-of, sum, less-or-equal) and superscripts; "105 molecules" at
lines 52 and 226 is 10^5 in the original by the QM9 reference (134 kilo molecules, line 506); "10�" and "100�" are
"10x" and "100x". The laws below are written with the lost symbols restored from their context and marked so.

## P41-13. Steering as an experiment-design problem: entities, assays, a record, a score and a budget (X-238, A11 Colmena)
- What it is: a set of entities e in E with properties p in P; assays a in A, each estimating a property P(a) of an
  entity, "multiple assays may exist for the same property, each with different cost and accuracy characteristics"; a
  scoring function S returning a number or "inadequate". A record D of tests d = (e, a, p, v). When |E| is large or
  assays are expensive, "it becomes impractical to evaluate every possible entity-property combination", and "The
  order in which tests are performed then matters". Static assays (fixed behaviour, a simulation code) are told from
  learned assays ("can be improved as more data are added to the record", an ML proxy). Training is a further kind of
  task: a' = retrain(a, D). A generator G produces new candidate entities from the record when E is innumerable. At
  each step the next action is one of: generate entities e = G(D); run a task a(e); (re)train a learned assay.
- Law: score of a record "V(D) = max over x in E of S({d : d in D and d.e = x})" (the single highest-scoring entity);
  cost "C(D) = sum over d in D of c(d)"; the problem: find D within all possible tests such that "max V(D) : C(D) <= B",
  B a resource bound (symbols restored; lines 31-40). A second dimension: "whether to perform assays designed to
  increase training data diversity or to characterize promising entities" (line 43).
- Sizes: none in the formulation.
- Conditions: the formulation is sequential ("planning and simulation tasks are performed serially"); the system runs it
  in parallel (P41-14).
- Cannot do: none stated.
- Depends on: none.
- Place: section II-A, lines 29-46.

## P41-14. Thinker, Task Server, Workers: the decision process separated from execution, joined by queues (X-238, A11 Colmena)
- What it is: three kinds of independent process. The user-supplied Thinker "implements the decision-making policy used
  to generate new tasks, record assay results (D), and update ML models"; it "makes decisions in response to results
  being communicated or other events (e.g., availability of compute resources)". The Task Server "matches each task
  request to the corresponding task definition ... and dispatches the resulting task to an appropriate Worker"; it holds
  the assay definitions, the available resources and "which assays can run on what resources"; "Task requests are
  received from the Thinker and can be executed in any order." Workers execute {task input, task definition} pairs and
  return results. Thinker and Task Server talk over Redis queues, "distinct request/result queue pairs for different task
  types"; requests and results are JSON carrying inputs, outputs "and a variety of profiling data (e.g., task runtime,
  time inputs received by Task Server)". The Task Server is a multi-threaded process: an intake thread reads requests and
  launches Parsl tasks; output threads write completed tasks to result queues; Parsl distributes to Workers over ZeroMQ
  in "a hierarchical communication model". Each assay "can be mapped to different computational resources". Parsl can
  start and stop resources through job schedulers and cloud interfaces, "reducing the simulation resources while ML
  models are retraining".
- Law: none stated beyond the roles.
- Sizes: none here (see P41-18).
- Conditions: why parallel at all: "no single action can scale efficiently to use all of a large parallel computer",
  and "different actions vary greatly in their computational demands; thus, strict sequencing would reduce parallel
  efficiency"; competing needs named: efficient execution, dynamic resource reallocation, "timeliness of information"
  (line 56).
- Cannot do: "Colmena is designed to make use of workflow tools and not to make any new contributions in the design of
  workflow systems" (line 465).
- Depends on: P41-15.
- Place: section III intro, III-A, III-B1 to III-B3, Figure 1; lines 55-82, 159-215.

## P41-15. The Thinker as cooperating agents, each woken by one kind of event (X-238, A11 Colmena)
- What it is: a Thinker "is composed of multiple Agents, implemented as threads"; "separating the decision process into
  multiple cooperative agents simplifies expressing resource allocation and task selection strategies". Each agent
  "typically responds to a different kind of event (e.g., resources becoming available, completion of a certain type of
  assay)"; agents talk to the Task Server through Redis and to each other through threading tools. A "result processor"
  agent runs each time a result completes. Listing 1 policy: "run 10 tasks in total, three at a time, generating a new
  task based on results obtained so far as each task completes": a planner sends three initial requests, then
  "continually computes the best-possible next task"; a consumer stores each result and submits the next task. In the
  application (Figure 2), three agent pairs over a molecule queue ordered by ML score and a results record: Trainer and
  Updater (retrain, then update weights); ML-Scorer and ML-Recorder (re-score "every entity in the molecule list" after
  each model update, compute UCB, reorder the list); QC-Scorer and QC-Recorder (take the front molecule, run the QC
  assay, store results "if they pass validation"). Shared: the list, the record, a resource counter, a library of models.
- Law: Listing 1 policy quoted above.
- Sizes: Listing 1: PARALLEL_TASKS = 3, TOTAL_TASKS = 10 (line 194); three agent pairs plus an Allocator.
- Conditions: all agents are centralised on one node "so that they can communicate with shared memory" (line 455).
- Cannot do: none stated.
- Depends on: P41-14, P41-16.
- Place: section III-B1, Listing 1, section IV-A, Figure 2; lines 101-139, 193-207, 226-239, 250-278.

## P41-16. Resource pools and an Allocator that moves nodes between task types (X-238, A11 Colmena)
- What it is: a ResourceTracker "stores a fixed count of resources that are available to a Thinker class and how they
  are assigned into different pools"; agents may "query the availability of resources in each pool, acquire or release
  them, and change the levels of allocation between different pools" (built on locks and semaphores). The application's
  Allocator, after initial ML assay results from a pretrained model, "(a) retrains the ML model each time that the
  results record increases in size by an amount n retrain, (b) reruns the ML assay on all entries in the molecule list
  whenever the ML model is updated, and (c) reallocates resources between retrain, ML-assay, and QC-assay tasks as
  needed to ensure that retrain and ML-assay tasks are run as fast as possible when generated, with resources otherwise
  being used for QC-assay tasks." Reallocation is done "by controlling the amount of requests sent to the Task Server,
  which generates requests to the Parsl backend to stop or start Workers". Trade-off stated: more to QC "leads to
  relatively more QC assays", more to retrain and ML "increases the timeliness of the ML-based scores".
- Law: the policy (a)-(c) quoted; "Resources allocated to different purposes thus change in increments of the largest
  number of nodes needed for a single task" (line 238).
- Sizes: increment four nodes (the QC task); n retrain = 8 in the "update-8" run (Figure 4 caption, lines 382-384).
- Conditions: changing allocation between node-parallel and single-node tasks has latency "dominated by the time to
  start a Python interpreter (100 s)" (line 324).
- Cannot do: the authors name an open question: "optimal strategies for partitioning resources between simulation and
  learning tasks that are aware of the overhead for re-tasking nodes" (line 392); a possible improvement: "maintain a
  smaller number of nodes dedicated to the ML-Assay tasks, so as to leverage the benefits of 'warmed' nodes" (line 325).
- Depends on: P41-15.
- Place: section III-B1 (lines 143-157), IV-A (lines 235-239), IV-C1 (lines 324-325), line 392.

## P41-17. Value Server: large values passed by reference outside the task queue, fetched lazily and in the background (X-238, A11 Colmena)
- What it is: for tasks with large inputs or results, values pass "directly from the Thinker to the Worker--bypassing
  the Task Server", through a Redis key-value store. A value v is placed in the store and replaced by a proxy p holding
  its key; p "behave[s] as the wrapped object" (isinstance(p, type(v)) == True), is "cheap (in terms of serialization and
  communication costs)" to send, and is resolved when first used. Values "larger than a user-defined threshold" are
  proxied automatically; a Worker-level cache serves tasks that reuse inputs (e.g. the model for inference). Colmena
  "starts asynchronously resolving all proxies in a task's input prior to the task being executed", so retrieval
  overlaps the task's initialisation.
- Law: crossover: "for small inputs (<10 KB), the additional cost of communicating with the Value Server is larger than
  the cost of passing the input data through the Task Server--but ... as the input size increases, the cost of passing
  input data through the Task Server increases rapidly" (line 405); Figure 6: benefit "when task inputs are larger than
  around 0.1 MB" (line 401).
- Sizes: test {T=200, D=0, I=1 MB, O=0, N=8} (line 404); I varied 1 KB to 10 MB (line 405); optimisation aimed at
  "large (> 10 MB) result transfers" (line 394); result transfer from more than 100 nodes up to 100 s without, constant
  with (line 446); at 1024 nodes 100 ms with versus 100 s without; "ideal scaling up to at least 1024 nodes and
  reasonable performance at 2048 nodes" (line 447).
- Conditions: "if input values were all identical, this cost would be largely eliminated due to caching" (line 404).
- Cannot do: below about 10 KB it costs more than it saves (line 405).
- Depends on: P41-14.
- Place: section III-B3 (lines 216-220), IV-D1 and IV-D2 (lines 393-447), Figures 5-8.

## P41-18. Where the time between a decision and its result goes, measured per task (X-238, A11 Colmena)
- What it is: each task request has "two pairs of serialization/deserialization steps and four data transfer steps";
  serialisation times are recorded and carried with the task; communication times are measured "by the difference in
  time between when an object is written to and read from a Redis queue"; both are compared with the assay's run time and
  "can also be used proactively by Thinker applications when planning tasks".
- Law: none stated.
- Sizes: QC task launch median 1015 ms = 620 ms (result to Thinker) + 35 ms (submit to Task Server) + 360 ms (launch on
  a Worker), 0.03% of the median simulation run time 3275 s; failed tasks' result communication "often 10x shorter",
  failed tasks sending 0.5 KB against a median 4.3 MB for successful ones (line 281). Inference request 500 ms, 0.6% of
  median execution, "can be hidden by prefetching work to the Workers" (line 283). Training: 30 s to send the "> 50 MB
  updated ML model", 3% of median 850 s (lines 283, 323). New task after a simulation completes "<1s", "several seconds
  for tasks with large inputs (e.g., entire deep learning models)" (line 324).
- Conditions: communication time tracks the amount of data transferred (lines 281, 283).
- Cannot do: none stated.
- Depends on: P41-14, P41-17.
- Place: section III-C (line 222), IV-C1 (lines 281-283, 323-324).

## P41-19. Utilisation and its two losses: worker start-up and tasks still running at the end (X-238, A11 Colmena)
- What it is: performance is "the fraction of the time worker processes spend performing the computational tasks
  requested by the thinker ... and not communicating work"; "100% indicates perfect performance". Losses: (1) start-up of
  inference Workers, reducible "by unpacking Python libraries to node-local memory before launching Parsl Workers"; (2)
  "simulation tasks that do not complete within the timescale of the job", counted as unused although running,
  mitigable "by periodically checkpointing simulation tasks or by splitting simulation tasks into smaller steps", the
  latter letting "the Thinker ... use intermediate results to decide whether the computation should be continued (e.g.,
  by deciding if it is likely to complete before the end of an allocation)". Figure 3: "The large decrease in
  utilization at later times is a result of trailing tasks".
- Law: none stated.
- Sizes: near 100% for most of a 1024-node run; total 85% for the run, "the largest source of underutilization
  resulting from the trailing tasks" (line 324); inference Worker start-up median 3 minutes (line 246), 175 s from first
  task sent to work begun (line 282); TensorFlow compile: first task median 100 s, second 80 s (line 282); Python
  interpreter start 100 s (line 324).
- Conditions: run of about 6 h on 1024 Theta nodes (Figure 3, lines 285-321).
- Cannot do: none stated.
- Depends on: P41-16.
- Place: section IV-C1, lines 245-246, 280-283, 321-325.

## P41-20. Results-guided ordering with periodic retraining, against random choice (X-238, A11 Colmena)
- What it is: each candidate is scored by the Upper Confidence Bound over an ensemble of 16 message-passing networks
  (mean and spread); "UCB defines the highest scoring molecules as those with large means and large confidence
  intervals", likely both good and informative; "Molecules are evaluated in order of descending scores"; completed
  simulations retrain the models. Three Thinkers compared on 256 nodes: random, no-retrain (model trained once),
  update-8 (retrained "after 8 QC simulations complete successfully").
- Law: none stated beyond the ordering rule.
- Sizes: over 100x more molecules with ionization potential above 10 V than random; success rate 0.5% random, 78% with
  retraining, 64% without; with retraining "10% more molecules with large ionization potentials even though it spends 5%
  less time on simulations"; last-hour mean IP 10.5 V versus 9.8 V; model MAE 0.395 V initially, 0.389 V by the second
  retraining, 0.382 V by the last, on 185 randomly chosen molecules (lines 331-332). Response time: average 57 minutes
  from a simulation's completion to the list being updated, during which 63 new simulations are submitted, "15% of the
  537 submitted during the entire run" (line 333). Initial models: 16 MPNNs on 2563 computed oxidation potentials;
  retraining capped at 15 minutes on one node; ML assay 3 x 10^-6 node-hours per molecule, "100 molecules per
  node-second"; QC assay about six node-hours per molecule on four nodes; inference batched in 4096 (lines 53-54, 242).
- Conditions: "Dedicating fewer nodes to the retraining or inference task would slow how quickly the application
  responds to new data, to the detriment of the active learning process" (line 333). Fixed search space, so no generator
  (line 231).
- Cannot do: the gain from retraining is called "subtle" in model error (line 332).
- Depends on: P41-13, P41-16.
- Place: section IV-A (lines 226-239), IV-C2 (lines 330-392), Figure 4.

## P41-21. Performance envelope: utilisation as a function of task length, data size and worker count (X-238, A11 Colmena)
- What it is: SynApp, a Thinker plus N workers, one per node, generates T identical tasks of duration D, unique input of
  size I and result of size O; it submits one task per worker and then a new one per result received, until T are
  submitted. Utilisation measured across {T, D, I, O, N}.
- Law: "either reducing the amount of data being transmitted or the degree of parallelism can lead to better
  utilization for shorter tasks" (line 448).
- Sizes: "100 s tasks that consume and produce 1 MB of data run with 90% utilization on 512 workers" (line 448); Figure
  9 curves s = 0.01 MB, N = 512; s = 1.0 MB, N = 64; s = 1.0 MB, N = 512; task duration axis 10^-1 to 10^2 s (lines
  414-444).
- Conditions: Theta, Cray XC40 (line 444).
- Cannot do: none stated.
- Depends on: P41-17.
- Place: section IV-D1 (lines 395-403), IV-D3 (line 448), Figure 9.

## P41-22. How other steering systems couple deciding with running (X-238, A11 Colmena)
- What it is: DeepHyper: "a centralized planning process to select tasks and distributes a single type of assay" through
  a workflow engine it submits to and queries; Supervisor: centralised, "a single node for communicating with ... Swift/T
  ... via a queue"; libEnsemble: generator workers produce tasks run by simulation workers whose results feed back,
  steering "either centralized (single task generator) or decentralized (multiple task generators)", a manager routing
  data; Ray: "many types of interacting agents ... with complex coordination policies"; Rocketsled: the steering task is
  "a step within a Fireworks workflow that can add new nodes to the workflow graph"; Colmena differs in that "planning
  tasks need not be triggered by workflow events" and planning is separated "from the task execution engine"; SmartSim:
  "multiple planning scripts to independently launch jobs ... and coordinate among each other using Redis". Reinforcement
  learning is named as the same pattern: simulate environments, decide, retrain the policy, "all occur asynchronously".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: Proxima "does not optimize for use of HPC" (line 453).
- Depends on: none.
- Place: section V, lines 449-466; section I, line 18.

---

# X-252. Ferreira da Silva, Casanova, Chard, Altintas, Badia, Balis, Coleman, Coppens, Di Natale, Enders, Fahringer, Filgueira, Fursin, Garijo, Goble, Howell, Jha, Katz, Laney, Leser, Malawski, Mehta, Pottier, Ozik, Peterson, Ramakrishnan, Soiland-Reyes, Thain, Wolf, "A Community Roadmap for Scientific Workflows Research and Development" (arXiv 2110.02168v2, 2021)

A report of two virtual summits (January and April 2021), "over 70 participants" (line 75), six themes (Table I,
lines 21-72), three technical thrusts and 12 milestones (Table II, lines 85-102; section VIII). Most of it is
community activity (working groups, training, a guild); the entries below are the parts that state a cause and an
effect about how workflow work is organised, run or checked. The community-building and education themes (lines
153-177) hold proposals for outreach, curricula and a "Workflow Guild"; one entry (P41-30) keeps their stated cause.

## P41-23. Layered model of a workflow system decides what can be exchanged (X-252, A22 community-roadmap)
- What it is: "typical systems have a layered model that abstractly underlies it": "(i) if the models are the same for
  two systems, they are compatible to some extent, and if they implement the same layers, they can be interchanged
  (modulo some translation effort); (ii) if the models are the same for two systems, but they are implemented by
  components at different layers, they can be complementary, and may have common elements that could be shared; (iii)
  if the models are distinct, workflows or system components are likely not exchangeable or interoperable." "It may be
  possible to translate between systems that use the same underlying abstractions; however, the contrary is not
  feasible." Systems "may differ by design": "DAG-structured vs. recursive, imperative vs. declarative, data flow vs.
  control (and data) flow", so "full interoperability may simply not be possible"; but layers such as "workflow
  specifications, task descriptions, data passing methods, file handling, task execution engines" may be
  interchangeable, and interoperability "may occur via shim layers or intermediate representations, in a similar
  manner to compiling to a high level language".
- Law: rules (i) to (iii) quoted above (line 19).
- Sizes: "hundreds of independent workflow systems", "tens of seemingly comparable, yet usually mutually incompatible"
  ones (line 18); porting across systems "may require days up to weeks of development effort" (line 194).
- Conditions: interoperability "at some layers is likely to be more impactful than others", e.g. running the same
  specification on different infrastructures (line 143).
- Cannot do: distinct models cannot be made interoperable (rule iii).
- Depends on: P41-24.
- Place: section I (lines 18-19); section V-A (line 143); section VIII-B (line 194).

## P41-24. Separation of the workflow graph's orchestration from its execution, and common component interfaces (X-252, A22 community-roadmap)
- What it is: "There is a tendency to tie the workflow with its execution model and data structures (e.g, the
  intertwine between the abstract workflow and its execution)." "Understanding which component in the workflow system
  architecture accounts for which functionality, is then paramount. Thus, separation of concerns is key for
  interoperability at many levels, e.g. separation of orchestration of the workflow graph from its execution." Past
  approaches built "complete vertical solutions"; "there is no attempt to develop an approach from a perspective of
  making interoperable components. Interoperable components require standardized APIs, which are still an open
  challenge." Milestones: M6, a "requirements" document per abstraction layer to "capture the commonalities between
  components" and "perform a separation of concerns to identify interoperability gaps"; M9, "common APIs that represent a
  set of workflow library components ... including APIs for defining inputs, storing intermediate results, and output
  data". Differences between systems located in: language, control mechanisms (fault tolerance, loops), data management,
  execution backends, reproducibility, provenance and FAIR metadata (line 193).
- Law: none stated beyond the quoted rule.
- Sizes: milestones M5-M10 (lines 197-204).
- Conditions: "A particularly pressing problem ... is the need for a common submission model that is compatible to
  heterogeneous platforms" (line 147).
- Cannot do: standards made "by a subset of the community" may force others to conform, "thus resulting in low
  adoption"; "overly generic interfaces ... inhibit usability and lead to hidden incompatibilities" (lines 144-146).
- Depends on: P41-23.
- Place: section V-A (lines 143-147); section VIII-B (lines 192-204).

## P41-25. Why systems multiply: a gentle development curve and sunk cost (X-252, A22 community-roadmap)
- What it is: divergence comes from "(i) use cases require different workflow structures, (ii) organizations have very
  different optimization goals, (iii) predefined execution systems provide fundamentally different capabilities, or
  (iv) availability and scarcity of different types of resources"; also "it is relatively easy to start building a
  workflow system for a specific narrow focus (i.e., these systems have a gentle software development curve)", leading
  to "large numbers of packages that provide some basic functionality, and developers who are subject to the sunk cost
  fallacy". "Workflow systems often grow organically: developers start by solving a concrete data analysis problem and
  they end up with a new workflow tool." Effect: missed interoperability; hard to port workflows, interchange
  components, capture provenance alike, or use different engines, schedulers or monitors.
- Law: none stated.
- Sizes: none stated.
- Conditions: funding and recognition "often implicitly work against standardization by constantly requiring innovative
  ideas even in areas where outreach, uptake, and maintenance ... seems to be the most pressing problem" (line 151).
- Cannot do: none stated.
- Depends on: none.
- Place: section V intro and V-A, V-B (lines 141-143, 151).

## P41-26. AI workflows: many small, mixed and iterative tasks whose graph changes while it runs (X-252, A22 community-roadmap)
- What it is: these workflows "couple various types of tasks such as short ML inference, multi-node simulations,
  long-running ML model training"; they are "iterative and dynamic, with learning systems deciding in real time how to
  modify the workflow, e.g. by adding new simulations". Traditional workflows "take little input data and produce large
  outputs"; training "requires the input of a large quantity of data ... and produces a small number of trained models";
  inference behaves "like very lightweight applications that produce small quantities of output data". "There exists an
  inherent tension between traditional HPC, which evolved around executing large capacity-style codes and AI-HPC, which
  requires the coordinated execution of many smaller capability-scale applications". Feedback loop: "Data are created,
  the model is retrained, and its accuracy evaluated"; in active learning "the model is used to decide which new
  simulations to run". "At runtime, the workflow execution graph can potentially evolve based on internal metrics
  (accuracy), which may reshape the graph or trigger task preemption. Workflow systems should thus support dynamic
  branching (e.g., conditionals, criteria) and partial workflow re-execution on-demand." Data: "fine-grained data
  management and versioning features, as well as adequate data provenance"; "During inference, it may be best to couple
  the (lightweight) model as close to the data it is processing as possible." Training and inference may run on
  different hardware or a separate federated system.
- Law: none stated.
- Sizes: none stated.
- Conditions: ML frameworks "do not follow the classic HPC model: C/C++/Fortran, MPI, and OpenMP, and submission to an
  HPC batch scheduler" (line 119).
- Cannot do: "there is a clear disconnect between HPC motivations, needs, and requirements, and AI/ML current
  practices" (line 119); Table I: "Lack of capabilities for enabling workflow steering and dynamic workflows" (line 40).
- Depends on: none.
- Place: section III, lines 112-125; Table I lines 37-43.

## P41-27. The batch "job" abstraction does not fit workflows (X-252, A22 community-roadmap)
- What it is: "HPC resource allocation policies and schedulers designs typically do not consider workflow applications:
  they provide a mere 'job' abstraction instead of workflow-aware abstractions." Effect: "it is difficult to control
  low-level behavior critical to workflows (i.e., precise mapping of tasks to specific compute resources on a compute
  node)"; "a clear lack of support for elasticity (i.e., scaling up/down the number of nodes)". Wanted: "programmable,
  fine-grain application-level resource allocation and scheduling". Elastic jobs exist in Slurm, "however, experience
  shows that system admins may not be keen on enabling this capability, as they deem long static allocations
  preferable". Resource descriptions for hybrid architectures are part of the job abstraction, but "it is often not clear
  how a workflow system can discover and use them". Fault tolerance: "workflow-specific solutions are typically not
  readily available or deployed".
- Law: none stated.
- Sizes: exascale systems "likely to contain millions of independent computing elements that can be concurrently
  scheduled across more than 10,000 nodes, millions of cores, and tens of thousands of accelerators" (line 127).
- Conditions: "it is currently not possible to support both workflow and non-workflow users harmoniously and/or
  efficiently on the same system" (line 130). Proposed: workflow requirements in machine procurement, "preconditioned on
  the availability of miniapps and/or benchmark specifications, as well as API/scheduler specifications" (line 138).
- Cannot do: workflows are built on smaller platforms; at exascale "what is a 'local' exascale workflow?" (line 134).
- Depends on: none.
- Place: section IV, lines 126-138; Table I lines 45-51.

## P41-28. Patterns and benchmarks: small, configurable in size, with outputs given for functional testing (X-252, A22 community-roadmap)
- What it is: patterns as starting points, each linked to implementations per workflow system, "downloaded and easily
  modified". Two choices to set: the level of abstraction ("completely abstract with no connection to any real-world
  application" to "completely use-case-driven"), and the level of platform detail: "Under-specifying execution platforms
  and logistics may render the pattern not useful, but over-specifying them could render the pattern too niche."
  Benchmarks should let developers implement them "or to determine that their system cannot implement these
  specifications"; packaged to run "out of the box"; "the input data of these workflows should be configurable in size to
  enable both weak and strong scaling experiments. For all configurations, also the output of the workflow must be
  provided to allow functional testing." Training patterns: "'hello world' one-task workflows, chain workflows,
  fork-join workflows, simple dynamic workflows", each with a few data handling ways and target platforms (lines
  161-163). Training data sets "small enough to be used for training purposes but large enough to be meaningful" (line
  157). Bake-offs compare systems on a benchmark set "with defined input data and outputs" (line 149).
- Law: the under/over-specification rule quoted above (line 184).
- Sizes: M1 "small sets (between 5 and 10) of workflow patterns and of workflow benchmark deliverables" (line 187); M1-M4.
- Conditions: whether bake-offs should be domain-specific is open: "greater opportunity for standardization within
  domains", but domain standards "would only partly solve the interoperability problem" (line 149).
- Cannot do: "there is still some uncertainty regarding the scope of previously developed patterns (e.g., for
  representing patterns in dynamic workflows)" (line 150).
- Depends on: none.
- Place: section VIII-A (lines 182-191); V-B (lines 149-150); VI (lines 157, 161-163).

## P41-29. FAIR workflows: provenance captured automatically so execution is FAIR by default; a site described in machine-readable form (X-252, A22 community-roadmap)
- What it is: workflows have "two properties that FAIRness fundamentally must address: abstraction and composition": a
  specification "abstracted from its execution", and "modular building blocks ... expected to be remixed"; FAIR applies
  "all the way down" to the whole workflow and each component. Reuse needs to "capture and then move workflow components,
  dependencies, and application environments in such a way as not to affect the resulting execution". "FAIR principles
  are more likely to be followed if the process for capturing these metrics is automated and embedded in workflow
  systems. In this case, a workflow execution will become FAIR by default, or perhaps with minimal user curation." A
  metadata framework (schema.org, RO-Crate, CWL) named as a starting point. Separately: "Workflow systems require a
  standard method for querying a site on how to use that site, for example, information about the batch system, file
  system configuration, data transfer methods, and machine capabilities"; M11: "a machine-readable description of the
  essential properties of popular sites, e.g., define a JSON schema". Remote execution relies on "fragile SSH
  connections"; sites move to two-factor and OAuth.
- Law: none stated.
- Sizes: M11, M12 (lines 210-211).
- Conditions: which information "could be made available programmatically and what would need to be manually curated"
  is still to be found (line 207).
- Cannot do: metrics for FAIR "need to be revised for workflows" (line 104).
- Depends on: P41-24.
- Place: section II (lines 77-111); section VIII-C (lines 205-211).

## P41-30. Adoption timing and the home-grown system (X-252, A22 community-roadmap)
- What it is: users with basic skills "evolve their simple approaches in ad-hoc ways, thus developing/maintaining a
  working but imperfect homegrown system", risking "technological or labor-intensiveness roadblocks"; "when 'graduating'
  to such a system, there will likely be constraints that prevent users from reproducing the functionality of their
  homegrown system. The benefits of using the workflow system should thus largely outweigh the drawback of these
  constraints." "Reach out too early and users will not view using a particular workflow system as compelling. Reach out
  too late, and users are already locked into their homegrown system". Some note the need to "ship a developer along with
  the workflow tool" (line 156).
- Law: none stated.
- Sizes: none stated.
- Conditions: "fear of being locked into a tool that at some point in the near future will no longer be supported"
  (line 158).
- Cannot do: none stated.
- Depends on: none.
- Place: section VI-A, lines 155-159.

---

# X-239. Brace, Yakushin, Ma, Trifan, Munson, Foster, Ramanathan, Lee, Turilli, Jha, "Coupling streaming AI and HPC ensembles to achieve 100-1000x faster biomolecular simulations" (DeepDriveMD; arXiv 2104.04797v5, 2022)

The plain copy lost Greek letters and some symbols ("BBA" fold written without its letters, "�" for x, plus-minus,
micro and Angstrom); exponents such as "O(107 - 108)" are O(10^7 - 10^8). Molecular procedure (force fields, solvation
models) is not written, by rule 6; only how the work is organised and checked, with its sizes.

## P41-31. Four-stage continual-learning loop: simulate, aggregate, train, infer to choose restarts and stop runs (X-239, A12 DeepDriveMD)
- What it is: MD ensembles run; an aggregation stage pre-processes their output (filtering atoms, computing a progress
  coordinate, or collecting conformations "as they are running"); ML models are trained on the aggregated data; in
  inference the trained models "decide which simulations to run next, and/or to terminate less productive MD
  simulations". "The resulting continual learning loop drives successive iterations". The motivation is the human
  expert who sees one run exploring, a second "stuck in an uninteresting local minimum" and a third "mirroring the
  trajectory of the first" and restarts the latter two: "an inherent trade-off between exploration ... versus
  exploitation". Simulations may be replaced by generative or surrogate models. The aim stated is "to link simulation,
  ML training, and ML inference tasks so as to maximize both parallel efficiency and the timeliness of ML guidance".
- Law: none stated beyond the loop (Figure 1: Simulation, Aggregation, Training, Inference, "Select N simulation restart
  points").
- Sizes: up to 1020 nodes, "approximately one quarter of the Summit supercomputer, 1020 of the 4608 full nodes" (line
  47); systems from 505 atoms (28 residues) to O(10^7 - 10^8) atoms (lines 47, 57); a range "from a handful to thousands
  of nodes" (line 66).
- Conditions: of three costly phases (generate data, train, use the model to guide), "The cost of the first dominates in
  the use cases that we consider" (line 54).
- Cannot do: none stated.
- Depends on: P41-32, P41-34.
- Place: section I (lines 13-25), Figure 1 (lines 27-45), section IV-A (lines 64-70).

## P41-32. Sequential stages against concurrent streaming stages, each with its own loop (X-239, A12 DeepDriveMD)
- What it is: two implementations on one programming model. DeepDriveMD-F "executes the four stages ... in sequence, with
  each completing before the next begins" (file-based; "good for debugging"); DeepDriveMD-S "runs them continuously and
  asynchronously, constrained only by data flow synchronization" ("typically more efficient"). In S: N simulation tasks
  stream to M aggregation tasks ("invariably, N > M and each simulation task is linked to one Aggregation task"); each
  aggregator streams its subset to Training; Training "receives any pending data", retrains "in an online fashion with
  the latest data" and sends weights to Inference; Inference decides "whether to continue or terminate a running
  simulation" and assigns starting configurations for new simulation tasks. "Each component thus has its own
  independent runtime loop, and is terminated only when runtime is exhausted." In F, while 120 simulations run on 120
  GPUs, the training task uses one GPU, "thus leaving 119 GPUs idle during that stage". S also lets "the analysis of
  partial simulation data ... proceed while simulations are executing".
- Law: none stated; the rule of S is "constrained only by data flow synchronization" (line 104).
- Sizes (UC1 on Lassen, Table II, lines 284-321; text lines 244-250): F on 30 nodes, S on 33; both 120 Simulation tasks of
  10 ns, 1 CPU and 1 GPU each. Simulation: F 591 s, 3.9 iterations per hour; S 576 s, 5.9 per hour. Aggregation: S 3.2 s,
  1091 per hour, 10 tasks on one node; F none. Training: F 282 s, 2.0 per hour, 24K and 48K samples per iteration, 15
  and 20 epochs; S 216 s, 16.7 per hour, 20K samples, 50 epochs. Inference: F 111 s, 3.7 per hour; S 13 s, 277 per hour;
  outliers F 500-700, S 1000-5000. S "1.5X more MD data per hour and running 8.4X and 74.9X more training and inference
  iterations per hour" (line 244). F runs training after every other iteration (Figure 7). Seven-hour timeline (Figure 7).
- Conditions: S's ordering of results "might affect the sampling efficiency but not the total number of executed
  simulations, due to the loose coupling of tasks" (line 251).
- Cannot do: F "not being able to accommodate larger simulation systems as a consequence of the I/O overheads" (line
  247).
- Depends on: P41-33.
- Place: section IV-B (line 104); section VI-A (lines 243-251), Figure 7, Table II.

## P41-33. Streaming between stages with a fixed buffer that makes producers wait (X-239, A12 DeepDriveMD)
- What it is: ADIOS "enables interprocess communication via file or network without changing the application code";
  over the network the SST protocol "supports blocking and non-blocking communication. In this work, we used blocking
  communication with a fixed size buffer to force producers to wait for consumers to read data before writing more."
  UC1 and UC2: network between simulation and aggregation, files from aggregation to training and inference; UC3: network
  between all components. Binary-packed files kept "to backup simulation data for post analysis". In F each simulation
  writes two files (trajectory, pre-processed data), "creating pressure on the network file system which increases with
  the number of concurrent simulation tasks". For UC3, two changes: files turned into network streams ("just a change to
  the ADIOS XML configuration file"), and compression of contact maps turned off; "it is the second, eliminating
  compression, that delivers the largest time reduction".
- Law: the blocking rule quoted above (line 105).
- Sizes: UC1 S "avoids writing 50GB to disk" (line 250); ADIOS I/O 0.8% of total task wall time, 0.3% in simulations,
  "most of this time is hidden ... due to the fact that the components run concurrently" (line 251). UC3: 3375 residues
  (about 2 million atoms, line 61); lossless compression factor 16, but its cost "inordinately high" (line 366); read
  time per iteration Training 1464 +/- 78 s before, 9 +/- 4 s after; Inference 2239 +/- 20 s before, 12 +/- 2 s after
  (Table IV, lines 357-363). UC1 28 residues, UC2 309 residues (line 366).
- Conditions: for UC3, communication time between aggregation and training/inference became "prohibitively large, in
  some cases even exceeding computation time" (line 366); "data from large simulations across 100 nodes would create an
  I/O bottleneck without this streaming capability" (line 250).
- Cannot do: "We leave further optimization and analysis of UC3 to future work" (line 367).
- Depends on: P41-32.
- Place: section IV-B (line 105); VI-A (lines 247-251); VI-C (lines 365-367), Table IV.

## P41-34. Choosing restarts by outliers in a learned low-dimensional space, refined by a known progress measure (X-239, A12 DeepDriveMD)
- What it is: a reaction coordinate tracking progress is "generally system specific and not always known a priori"; so
  conformations are embedded by a convolutional variational autoencoder into a latent space "in which similar energetic
  and structural states cluster together"; DBSCAN finds "outlier points away from the main clusters", "potentially rare
  conformations which, if sampled with more MD simulation, could advance the search space"; then "any known biophysical
  reaction coordinates" refine the selection, "combining the data-driven choice with expert knowledge" (UC1: RMSD to the
  native state; UC2: Local Outlier Factor "to pick the most distant outliers returned from DBSCAN"). Three strategies
  compared: (a) ML only, outliers without RMSD; (b) no ML, "the 120 conformations with the smallest RMSD among the last
  20,000 conformations"; (c) ML + RMSD, DBSCAN outliers then "a greedy selection of the best outliers by RMSD".
- Law: none stated beyond the selection rules quoted.
- Sizes: model: latent space 10 dimensions; one linear layer of 128 neurons, dropout 0.4; four convolutional layers;
  RMSprop learning rate 0.001 (line 116); contact cut-off 8 Angstrom; contact maps 28x28 and 309x309. Trials: 10 per
  strategy, 120 parallel simulations, 12 hours (line 128). Best RMSD in 10 trials: (b) mean 2.37 +/- 0.30, min 1.85, max
  2.93 Angstrom; (c) mean 1.81 +/- 0.21, min 1.55, max 2.20 (Table I, lines 148-154). Native-state band 1.3 +/- 0.5
  Angstrom (line 122). The model's "space and time complexity is quadratic in the number of amino-acid residues", the
  3dAAE variant "linear" (line 191).
- Conditions: (a) alone "is not effective" (Figure 3 caption, line 143); (b) "quickly filters out the high RMSD states,
  but its subsequent sampling is stagnant", "trapping in some intermediate states", and is "eventually overtaken" by (c)
  (lines 218, 239).
- Cannot do: (b) "without the access to underlying conformational information about sampled states, cannot filter out
  the local minima" (line 218).
- Depends on: P41-31.
- Place: section IV-D, IV-E (lines 114-123); V-A (lines 126-156), Figures 3 and 6, Table I.

## P41-35. Measuring coverage against a long reference run: share of reference states visited over time (X-239, A12 DeepDriveMD)
- What it is: "We measure the sampling effectiveness as the fraction of the total population explored ... as a function
  of time": conformers of O(100 microsecond) Anton-1 reference simulations are embedded in the 10-dimensional latent
  space and clustered with MiniBatchKmeans, k = 500; "the ratio of sampled states in a simulation at a time T is defined
  as the number of clusters that the simulation has traversed by that time, divided by the total number of clusters
  (500)".
- Law: ratio(T) = clusters traversed by T / 500 (line 213).
- Sizes: ML-driven ensemble about 10 ns aggregate simulated time over 120 simulations to cover 80% of 500 states; Anton
  "at least 100 microseconds to cover a somewhat lower fraction"; "more than 1000x" (line 196, Figure 5 caption line
  217). A single MD run on the same GPU for 12 hours samples "less than 20%"; an MD ensemble on 120 GPUs without selection
  "close to 50%" (line 196). Conclusions: "between 10-1000x improvement in time-to-solution" (line 369); abstract
  "100-1000x" (line 11); "80% of the BBA folding landscape four orders of magnitude more efficiently" (line 47).
- Conditions: needs a reference long-timescale run; UC2 has none, so only "a qualitative evaluation" (line 158).
- Cannot do: "A potential limitation of this approach is the constrained total number of states considered"; k reflects
  "a tradeoff between aggregating too many states ... versus breaking up larger ones" (lines 195, 213).
- Depends on: P41-34.
- Place: section V-C (lines 193-239), Figures 5 and 6.

## P41-36. Pruning and re-widening the candidate set across iterations (X-239, A12 DeepDriveMD)
- What it is: in UC2 all ligand simulations run in one run and train "a single ML model as a shared representation of
  the entire ligand search space"; outlier detection (DBSCAN with LOF) ranks points "farthest from the mean interaction
  profile"; new simulations spawn there; candidates with weak interactions are pruned; in later iterations the system
  "automatically reevaluates and extends the search space by suggesting restart points from the previously ignored
  ligands" ("brings back more candidates once the current samples are sufficiently examined").
- Law: none stated.
- Sizes: 120 starting ligands pruned to the top 40 within two iterations, then back to about 60 (line 191; Figure 4
  caption says "to approximately 60", line 184); in the subset of ligands 5-15, 8 of 10 sampled after iteration 1, two
  (7, 9) at iteration 2, two remaining after iteration 10 (lines 184, 191); the PLPro system 132K atoms, 309 residues
  (line 58).
- Conditions: no baseline exists for UC2; "only a qualitative evaluation" (line 158).
- Cannot do: as in Conditions.
- Depends on: P41-34.
- Place: section III UC2 (line 58); V-B (lines 157-191), Figure 4.

## P41-37. Overhead of the sequential form is constant in ligands, tasks, time and platform (X-239, A12 DeepDriveMD)
- What it is: overhead is "all time spent not executing any workflow task when resources are available", including the
  time to "resolve task dependencies, prepare the execution environment, and submit tasks". Execution uses
  RADICAL-Cybertools' Ensemble Toolkit: "Tasks may be grouped into stages and stages into pipelines, and EnTK executes
  tasks concurrently or sequentially, depending on their priority relations", with a pilot-job mechanism that acquires
  resources and runs the workload on them (lines 100-101).
- Law: "overhead is relatively independent of the number of ligands analyzed"; "invariant of the time taken by all
  workflow tasks"; "comparable between Summit and Lassen, suggesting that they are not platform-dependent" (lines 325,
  353).
- Sizes: Table III (lines 327-351): PLC-1 1 ligand, 120 GPUs, 250 tasks, Summit, 334.2 s; PLC-2 1, 120, 250, Lassen,
  302.3 s; PLC-3 8, 960, 2000, Summit, 265.1 s; PLC-4 8, 960, 960, Lassen, 314.8 s; PLC-5 51, 6120 GPUs (1020 nodes),
  6120 tasks, Summit, 254.0 s; PLC-1e 120 ligands, 120 GPUs, 120 tasks, 325.8 s; PLC-4e 960, 960, 960, 376.0 s; average
  310 s, "insignificant relative to the 12 hours runtime" (line 353).
- Conditions: measured for the sequential form F; "these overheads all but vanish for DeepDriveMD-S, since once its tasks
  are launched they execute continuously" (line 353).
- Cannot do: none stated.
- Depends on: P41-32.
- Place: section IV-B (lines 100-104); VI-B (lines 323-353), Table III.

---

# X-251. Billings and Jha, "Toward Common Components for Open Workflow Systems" (arXiv 1710.06774v1, OpenSuCo 2017; Oak Ridge, Brookhaven, Rutgers)

A position paper, no measurements ("motivated by the widely shared perception, if not strong empirical evidence",
line 233). The plain copy of the first page interleaves two columns and the copyright notice line by line (lines
13-149); the abstract and the introduction are read from the interleaved halves. The building-block idea is the same
family as the field account's A6 ("Middleware building blocks", Turilli et al. 2019, Mechanism 1); the entries below
give what this earlier text adds or states differently.

## P41-38. Building blocks: common functions of workflow systems made into uniformly addressable services (X-251, A22 common-components)
- What it is: "a building block is a collection of functionality commonly identified across existing workflow systems
  that behaves like a logically and uniformly addressable service". Six common kinds (Table 1, lines 247-299): data and
  metadata management; workflow execution engine ("The primary actor that manages the execution of the activities as
  provided by the workflow description"); resource management and acquisition ("whether computing or instrumentation");
  task management ("managing individual activities, tasks or 'subworkflow' using resources provided ... sometimes, but
  neither often nor exclusively, part of the workflow execution engine"); provenance engine ("execution history, sources,
  and destinations of ingested and generated artifacts, execution metadata including status, general logging, and
  provenance-based inference tools"); the API ("A non-functional element"). Others named: "programming interfaces to
  queuing systems, programmable pilot systems for scheduling jobs, workload balancers, and ensemble execution tools".
  Effect claimed: "To the extent that projects are willing to use common building blocks, proliferation would be fully
  decoupled from interoperability"; a facility would support "a set of common building blocks" as it supports common
  libraries, not every system. Different from a stack (all software with dependencies) or a framework (common APIs
  around which a product is built): a block "will also offer a complete set of functionality that can be used directly
  in an application" and "may also be offered on a different system with a different implementation ... but neither its
  functionality nor service interface would change". It also separates "the work required to construct the building
  blocks from the effort to define workflows" (line 149). Origin: the "Lego-style" proposal of Jha and Turilli 2016
  (line 223).
- Law: the definition quoted above (line 224).
- Sizes: six kinds of functionality, limited "for pedagogical reasons" (line 224).
- Conditions: existing systems need not be abandoned: blocks may be built "based on components of the most
  sophisticated workflow management systems already in existence" (line 227).
- Cannot do: untested: "An important and critical test will be to devise a validation (or negation) test for the
  hypothesis that a building blocks approach ... is in fact more scalable, sustainable and better practice than
  monolithic workflow systems. We do not harbor illusions that it will be easy, or that it is necessarily even
  possible" (line 237). The text does not discuss "the challenges inherent in expressing workflows effectively" (line
  234).
- Depends on: P41-39.
- Place: section 5 (lines 217-231), Table 1, section 6 (lines 232-237).

## P41-39. Monolithic systems accrete and stop scaling; functions move down the stack (X-251, A22 common-components)
- What it is: systems "have accreted workflow management capabilities over time that have effectively resulted in the
  creation of large, monolithic software stacks that cannot communicate between each other, require a very large amount
  of expertise to use, often put very high demands on back-end systems ... and are often too specialized to jump between
  workflow execution for data analysis and modeling and simulation" (lines 129-142). "Software complexity, in particular,
  often makes it impossible for development on large systems to scale to the required level because the accretion of
  new capabilities means managing larger pools of people and a larger software development effort" (line 149). "The
  traditional approach for building workflow systems has been to build as much of the required capability as possible
  into the system itself"; "history has shown that important high-level functionality slowly moves down the software
  stack and into kernels, kernel services, and system libraries" (line 218). Workflows themselves have become "more
  pervasive, short-lived, and wide-ranging", "unlikely that one model will be universally applicable" (line 219).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: section 1 (lines 105-149), section 5 (lines 217-222).

## P41-40. Four kinds of interoperability, and why delegating a DAG has not worked (X-251, A22 common-components)
- What it is: "(1) Workflow interoperability--Sharing workflows across different science problems"; "(2) Execution
  delegation--Delegating the execution of a workflow to a more capable or appropriate workflow management system";
  "(3) Workflow system interoperability--Executing the same workflow(s) by different workflow management systems"; "(4)
  Interchangeable workflow system components--Components that can be exchanged or used concurrently across one or more
  systems", "the least articulated" but "the most critical and core form". Delegation of a complete DAG specification
  "has proven to be less successful in practice for at least two primary reasons: (i) directed acyclic graphs are a
  common, but not universal, formal specification of some workflows, and (ii) many specific consideration and
  assumptions beyond those associated with a directed acyclic graph need to be factored when executing workflows", these
  being "often due to inadequate infrastructure abstraction and separation of concerns". Two limited successes both
  delegated execution and both used Ptolemy-derived frameworks (Triquetrum, Kepler) (line 216). Two linked problems:
  "proliferation" of tools "delineated along domain, as opposed to technological, boundaries", and lack of
  interoperability, preventing "hybrid combined workflows, multifacility workflow campaigns, or heterogeneous hardware
  without significant reimplementation" (lines 207-209).
- Law: the two reasons quoted (line 212).
- Sizes: four kinds.
- Conditions: "Tooling proliferation might not be a problem, given sufficient resources, in the absence of calls for
  interoperability between systems, and interoperability might not be an issue if there were not so many existing
  systems" (line 209).
- Cannot do: none stated.
- Depends on: P41-38.
- Place: section 4 (lines 197-216), section 3.2 (lines 191-196).

## P41-41. What a workflow system is for, and what it is not for: coordination without loss of performance (X-251, A22 common-components)
- What it is: "workflow systems are rarely developed to extract (enhance) performance. They are more about coordinating
  different functionality without loss of performance. High-performance and scalability is not often a first order
  concern of general workflow systems; it may however, be a first order concern of specialized workflow systems or
  specific components (e.g, a pilot-system that is responsible for scalable and efficient task launching and
  management)." Needs of applications: lower development burden, extensibility, moving a workflow to another resource,
  platform or system, a basis to choose tools; needs of builders: fewer components to develop, knowing which to reuse,
  "minimal perturbation and refactoring when extending", "constant performance across different use-case scenarios and
  scales". A workflow management system is told from a point solution by extensibility "through a public application
  programming interface (API) or other method" without "the intervention of the original author" (line 163); some prefer
  "rapidly creating new or modifying old workflows", others "executing well-defined, very stable workflows" (line 166).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: "conceptual workflows" with human and computer tasks "may be impossible to automate" in a workflow system
  (line 167).
- Depends on: none.
- Place: section 4 (lines 200-205); section 2 (lines 163-167).

## P41-42. Kinds of scientific workflow by what is coordinated (X-251, A22 common-components)
- What it is: business definition (Workflow Management Coalition): "documents, information or tasks are passed from one
  participant (a resource; human or machine) to another for action, according a set of procedural rules"; grid
  definition (Yu and Buyya): "a collection of tasks that are processed on distributed resources in a well-defined order",
  in which the human is missing, so "the involvement of humans results not in a single workflow, but multiple workflows
  spanned by a human"; grid workflows are often "launched automatically when data 'comes off' of instruments". Modeling
  and simulation workflows orchestrate activities and "tend to require human interaction". Ensemble workflows (UQ,
  verification and validation, risk assessment) and testing workflows "are all running a very large set of coordinated
  jobs that only provide value when run together. However, they differ because testing workflows typically run each test
  as an independent task, whereas the other workflows may or may not change the tasks that are executed based on the
  intermediate state of the entire ensemble." HTC workflows start from experimental data moved to compute facilities.
  Four challenges of execution (Liew et al.): complexity and diversity of applications, diversity of analysis goals,
  heterogeneity of platforms, volume and distribution of data (line 181).
- Law: the definitions quoted.
- Sizes: Yu and Buyya's taxonomy covers 13 grid systems (line 170).
- Conditions: none stated.
- Cannot do: the text criticises the characterisation of X-249 for conflating classification and taxonomy and for
  "discussing workflows and workflow management systems without linking workflow properties to the successful design"
  (line 185).
- Depends on: none.
- Place: section 2 and 2.1, lines 153-185.

## P41-43. A facility's answer to proliferation: consolidate common functionality, not every system (X-251, A22 common-components)
- What it is: at a leadership computing facility "the current proliferation of workflow systems in response to perceived
  domain-specific needs ... makes it difficult to choose a site-wide operational workflow manager"; fragmentation is
  worst "if a facility attempts to develop, deploy, and operate each and every workflow solution requested". OLCF's
  observation: "the problem of proliferation can be solved by consolidation of common functionality". At SOS20 presenters
  "widely agreed that no single workflow management system could satisfy all the needs of those present". Practical
  effect of no interoperability: "workflows at one facility can not be run at another without significant work to install
  one or more additional workflow management systems"; a "large-scale science campaign" spans several workflows, systems
  and facilities. Barker and Hemert quoted: "If software development and tool support terminates on one proprietary
  framework, workflows will need to be re-implemented from scratch."
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P41-38.
- Place: section 3 (lines 186-196); line 176.

---

# X-260. The Galaxy Community, "The Galaxy platform for accessible, reproducible and collaborative biomedical analyses: 2022 update" (Nucleic Acids Research 50(W1):W345-W351, 2022; PMC9252830)

A project update (web copy of the PMC page; page furniture lines 1-95 and 412-520, author list and affiliations
lines 219-320, references 326-411). The figures' data (usage, tool categories) are images and absent from the copy.
Training network, foundation, special interest groups and publication counts (lines 184-199) are community facts;
they are kept only where they carry a size of how the work is run.

## P41-44. All data manipulation through tools, so the analysis is reproducible (X-260, A25 Galaxy 2022)
- What it is: "because all data manipulations are performed via tools (as opposed to ad-hoc scripts or manual editing),
  reproducibility is ensured". An "interactive workflow manager ... that makes efficient use of compute infrastructure",
  preloaded with "terabytes of reference data".
- Law: the rule quoted (line 108).
- Sizes: "More than 8000 popular analysis software packages have been integrated" (line 108); project started 2005
  (line 112).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: Introduction, lines 106-112.

## P41-45. Collections: one operation applied to a set of datasets, structured by saved rules (X-260, A25 Galaxy 2022)
- What it is: "Dataset collections allow the same operations, such as executing a tool or workflow, to be performed on a
  set of datasets"; now datatype conversion "for all items in a collection as a batch operation". The rule builder
  structures data imported into a collection "based on defined rules (e.g. create a collection of dataset pairs from a
  list of accessions)" and "retains memory of the most recent rules that it ran, allowing users to re-run this saved
  rules list on a new collection".
- Law: none stated.
- Sizes: "a thousand-fold client speedup when handling dataset collections with 100 000 elements" (with the changes of
  P41-46; line 139); the editor builds "multi-step pipelines for analyzing thousands of samples" (line 142).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P41-46.
- Place: "Initial support for batch operations", lines 132-134; line 139.

## P41-46. Long operations moved out of the request-response cycle onto a task queue (X-260, A25 Galaxy 2022)
- What it is: "As the number of datasets that Galaxy must support continues to grow, it has become untenable to perform
  even trivial processing of such datasets in the web request-response cycle itself." Celery tasks allow "long-running
  operations to be offloaded from the server request"; deleting datasets and exporting histories moved to "this
  background processing model with more planned". Also: the server moved from WSGI to FastAPI served as ASGI (asyncio,
  type annotations, data validation, generated OpenAPI documentation), giving "more robust parsing of parameters, better
  error handling and the ability to handle more user requests with fewer server resources"; "the API schema is
  automatically up-to-date and correct, and can be used to generate client libraries".
- Law: none stated.
- Sizes: "substantially increased job throughput and provided a thousand-fold client speedup when handling dataset
  collections with 100 000 elements" (line 139).
- Conditions: none stated.
- Cannot do: none stated; how much each change contributed is not separated ("These and other optimizations").
- Depends on: none.
- Place: "Modernizing the framework", lines 135-139.

## P41-47. Workflow editor checks against best practice; invocation view; reports from a template (X-260, A25 Galaxy 2022)
- What it is: the editor gives "automated advice for adhering to workflow development best practices": upgrading legacy
  inputs, "warnings about disconnected inputs, missing metadata for inputs, missing outputs, and missing license and
  creator metadata". An invocation component shows "historic and currently executing workflow runs", with parameters,
  input datasets and collections, outputs, "all workflow steps, jobs and subworkflows"; invocations and history changes
  are reflected both ways, "a powerful way to manage the complexity of large workflows that output many thousands of
  datasets". Reports "Based on a reusable template ... summarize a workflow run in a structured document".
- Law: none stated.
- Sizes: "many thousands of datasets" (line 142).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: "Workflow best practices, invocations, and reports", lines 140-148.

## P41-48. A federation of public servers under common standards, with reserved priority capacity for training (X-260, A25 Galaxy 2022)
- What it is: "Usegalaxy.* is a federation of free, public Galaxy servers that adhere to a set of common standards",
  maintained by community members, the three largest on national compute infrastructure (with GPUs and high-memory
  machines). Training Infrastructure as a Service: instructors "reserve dedicated infrastructure for a workshop through a
  web request form, with participants having their jobs prioritized for execution on that infrastructure"; users keep
  their data and histories afterwards. "This ensures that training events are unperturbed by unpredictable server load
  from other users."
- Law: none stated beyond the reservation rule.
- Sizes: ">285 events", "over 12 000 students", "Nearly 130 000 compute hours" (line 161). A 5-day 24/7 virtual event
  with 60 instructors and 1,200 registrants from 78 countries (line 196). GTN: over 220 contributors, over 230
  tutorials, 16 scientific and 6 technical topics (line 196).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: "Towards unification of public Galaxy servers", lines 159-161; line 196.

## P41-49. Workflows in a community repository: peer review, continuous conformance checks and tests at each release (X-260, A25 Galaxy 2022)
- What it is: the Intergalactic Workflow Commission "develops, collects, and improves Galaxy workflows", kept "in an open
  repository as reusable components". "Anyone can contribute a workflow, which is then peer reviewed by the IWC according
  to pre-set guidelines. Once accepted, each workflow is continuously checked for best-practice conformance and tested
  during each new Galaxy release." Workflows are published automatically to Dockstore and WorkflowHub "and optionally
  synchronized to a list of Galaxy servers". The project uses its own software ("'Eat your own dog food'") "as a method of
  ensuring that the software and services built by the project truly solve real-world analysis needs" (line 167).
- Law: none stated beyond the review-then-test rule.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P41-47.
- Place: "A community-curated repository of high-quality workflows", lines 169-171; line 167.

## P41-50. Data-local computing: store an identifier, fetch the data when a step needs it (X-260, A25 Galaxy 2022)
- What it is: "Galaxy manages the datasets that users analyze by storing a local copy of each dataset. Storing copies is
  becoming untenable as biomedical datasets grow and are distributed across local and cloud repositories." Planned:
  "Galaxy will only store a universally unique identifier (UUID) for a dataset and the data for a given analysis step
  will be fetched as required." Already: remote repositories shown "as a UI-browsable filesystem"; a new source needs only
  a client library implementing the PyFilesystem2 interface (lines 129-131). The protected-data service lets users
  "securely access Galaxy alongside patient records and >300 000 genomes, eliminating the need to download, store, and
  protect that data locally" (line 164).
- Law: none stated.
- Sizes: ">300 000 genomes" (line 164).
- Conditions: stated as work in progress ("We are now working on", line 209).
- Cannot do: not yet built.
- Depends on: none.
- Place: "Data-local computing", lines 207-209; "Ability to browse external data repositories", lines 129-131;
  "Galaxy service for protected and private data", line 164.

## P41-51. The linear history view stops scaling; a graph view is planned (X-260, A25 Galaxy 2022)
- What it is: the history panel "displays the progression of a user's analysis in a linear succession of datasets" and
  "has remained relatively unchanged since 2006"; "This linear view becomes limiting as the number of datasets and
  analysis complexity continues to grow." A new interface is designed "to scale and gracefully handle 10 000 datasets"
  with "graph and 'minimap' style modes of interaction".
- Law: none stated.
- Sizes: 10 000 datasets (line 212).
- Conditions: planned.
- Cannot do: not yet built.
- Depends on: none.
- Place: "Novel user interfaces", lines 210-212.

## P41-52. Governance scaled by splitting roles: steering committee, working groups, executive board (X-260, A25 Galaxy 2022)
- What it is: "The continuous growth and diversity of needs in the communities meant a more scalable governance model
  was needed." A Steering Committee collects "the high-level views, interests, and needs"; Working Groups are
  "assemblies of contributors that focus on realizing set agendas"; the Executive Board oversees procedures and creates
  "the community roadmap involving all stakeholders"; "anyone [may] join a working group". Administration grew into a
  profession with its own tools (SQL queries for statistics, automation of tool installation and users, the whole API as
  composable command-line tools; lines 149-151); a Helm chart packages deployment with "versioned configuration, zero
  downtime upgrades, application scaling" and "several hundred vetted tools" (line 154).
- Law: none stated.
- Sizes: citing publications surpassed 10 000 in 2020; 59% cite Galaxy in their methods; managed services 20% (15% in
  2015), local servers 9% (12% in 2015) (line 193).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: "Transparent project governance", lines 200-202; lines 149-154, 193.

---

# X-258. Vivian, Rao, Nothaft, ... Haussler, Paten, "Toil enables reproducible, open source, big biomedical data analyses" (Nat Biotechnol 35(4):314-316, 2017; author manuscript PMC5546205)

A correspondence of three pages (web copy; page furniture and author list lines 1-320 and 487-697). The
Supplementary Notes it cites for the design (Notes 2, 4, 5, 8, 9) are in a separate PDF not in this copy; what the
letter itself states is below.

## P41-53. Jobs that define further jobs while running; services inside a workflow (X-258, A25 Toil)
- What it is: "A workflow comprises a set of tasks, or 'jobs', that are orchestrated by specification of a set of
  dependencies that map the inputs and outputs between jobs." Besides CWL and draft WDL, a Python API "allows workflows
  to be declared statically, or generated dynamically, so that jobs can define further jobs during execution and
  therefore as needed". Jobs may be Docker containers, sharing a program "without requiring individual tool installation
  or configuration". "Toil supports services, such as databases or servers, that are defined and managed within a
  workflow", by which it starts containerised Spark clusters.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: WDL support is "draft" (line 365).
- Depends on: none.
- Place: lines 364-379.

## P41-54. Pluggable back ends and a job store holding intermediate files and checkpoints (X-258, A25 Toil)
- What it is: portability "stems from pluggable backend APIs for machine provisioning, job scheduling and file
  management"; implementing them extends Toil to a new environment. "Toil manages intermediate files and checkpointing
  through a 'job store', which can be an object store like AWS's S3 or a network file-system"; "a single script [can] be
  run on any supported compute environment, paired with any job store, without requiring any modifications to the source
  code". Runs on AWS, Azure, Google Cloud, OpenStack, GridEngine, Slurm, Mesos, or a single machine "to allow for
  interactive development". Intermediate data to and from the job store can be encrypted in transit and on node drives.
- Law: none stated.
- Sizes: three back-end APIs (provisioning, scheduling, file management).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P41-55.
- Place: lines 381-393, 431-440.

## P41-55. Leader and workers, with workers running the next jobs themselves to spare the leader (X-258, A25 Toil)
- What it is: "Toil implements a leader/worker pattern for job scheduling, in which the leader delegates jobs to
  workers. To reduce pressure on the leader, workers can decide whether they are capable of running jobs immediately
  downstream to their assigned task (in terms of resource requirements and workflow dependencies)." "Where possible,
  successive jobs that share files are scheduled on a single node, and caching prevents the need for repeated transfers
  from the job store"; file caching and data streaming against I/O-bound sequencing work. "Toil also supports
  fine-grained resource requirements, enabling each job to specify its core, memory and local storage needs for
  scheduling efficiency."
- Law: the worker's rule quoted: run a downstream job if resources and dependencies allow (lines 397-400).
- Sizes: none for this mechanism alone.
- Conditions: "Frequently, next-generation sequencing workflows are I/O bound, owing to the large volume of data
  analyzed" (line 401).
- Cannot do: none stated.
- Depends on: P41-54.
- Place: lines 395-412.

## P41-56. Resumable after any failure of leader or workers, which allows cheap pre-emptable machines (X-258, A25 Toil)
- What it is: "Toil is robust to job failure because workflows can be resumed after any combination of leader and worker
  failures. This robustness enables workflows to use low-cost machines that can be terminated by the provider at short
  notice". Figure 2b: "two red circles indicate where all worker nodes were terminated and subsequently restarted shortly
  thereafter".
- Law: resumption "after any combination of leader and worker failures" (line 406).
- Sizes: pre-emptable machines on AWS "lowered the cost of our RNA-seq compute job 2.5-fold, despite encountering over
  2,000 premature terminations" (lines 408-410). Run: 19,952 samples, 108 terabytes, about 32,000 cores on AWS, 90 h wall
  time, 368,000 jobs, 1,325,936 core hours, $1.30 per sample, "an estimated 30-fold reduction in cost, and a similar
  reduction in time" against the earlier best-practice workflow; 98% gene-level concordance with the previous pipeline;
  $0.19 per sample estimated with one quantifier alone; ~$800,000 for the original pipeline one sample per node against
  $26,071 (lines 442-482). Abstract-level: ">20,000 RNA-seq samples", "99% ... analyzed in under 4 days using a commercial
  cloud cluster of 32,000 preemptable cores" (lines 344-348). Concordance check: 10,000 random sample/gene pairs, repeated
  five times "with no change in Pearson correlation" (lines 359-362). Portability check: 156 samples on a private HPC
  cluster, "similar per sample performance" (line 459).
- Conditions: cost per sample rose slightly at 32,000 cores because "aggressive instance provisioning directly affected
  the spot price" and because files were saved per sample (lines 425-428).
- Cannot do: none stated.
- Depends on: P41-54.
- Place: lines 405-410, 414-430, 442-482.

## P41-57. Moving computation to the data's region (X-258, A25 Toil)
- What it is: data sets "are often siloed ... because they are physically difficult to transfer between systems, owing
  to bandwidth limitations" (line 330); Toil "enables researchers to move their computation according to cost, time and
  data location": "the sample data were intentionally co-located in the same region as the compute servers in order to
  provide optimal bandwidth when scaling to thousands of simultaneous jobs".
- Law: none stated.
- Sizes: "thousands of simultaneous jobs" (line 475).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P41-54.
- Place: lines 323-334, 468-476.

---

# X-262. Apache Spark documentation, "Job Scheduling" (Spark 4.3.0)

Fetched for "backup copies of slow tasks"; the page does not describe speculative (backup) execution: the word does not
occur, and stragglers appear only as a cause of lost shuffle files (P41-60). The page holds the mechanisms below.

## P41-58. Static partitioning across applications (X-262, A26 Spark job scheduling)
- What it is: each application "gets an independent set of executor JVMs that only run tasks and store data for that
  application". The simplest sharing: "each application is given a maximum amount of resources it can use and holds onto
  them for its whole duration". Standalone mode: applications run "in FIFO (first-in-first-out) order, and each
  application will try to use all available nodes", unless capped (spark.cores.max, spark.deploy.defaultCores,
  spark.executor.memory); YARN and K8s: number of executors and cores and memory per executor.
- Law: the FIFO and cap rules quoted (lines 49-60).
- Sizes: none stated.
- Conditions: standalone, YARN and K8s modes.
- Cannot do: "none of the modes currently provide memory sharing across applications"; to share data, "a single server
  application that can serve multiple requests by querying the same RDDs" (lines 73-75).
- Depends on: none.
- Place: "Scheduling Across Applications", lines 43-75.

## P41-59. Dynamic allocation: request executors in exponentially growing rounds while tasks wait; release them after idleness (X-262, A26 Spark job scheduling)
- What it is: an application "may give resources back to the cluster if they are no longer used and request them again
  later when there is demand"; "Since there is no definitive way to predict whether an executor that is about to be
  removed will run a task in the near future, or whether a new executor that is about to be added will actually be idle,
  we need a set of heuristics". Request: when tasks are pending, which "necessarily implies that the existing set of
  executors is insufficient to simultaneously saturate all tasks that have been submitted but not yet finished". Remove:
  when an executor "has been idle for more than spark.dynamicAllocation.executorIdleTimeout seconds"; "under most
  circumstances, this condition is mutually exclusive with the request condition".
- Law: "The actual request is triggered when there have been pending tasks for
  spark.dynamicAllocation.schedulerBacklogTimeout seconds, and then triggered again every
  spark.dynamicAllocation.sustainedSchedulerBacklogTimeout seconds thereafter if the queue of pending tasks persists.
  Additionally, the number of executors requested in each round increases exponentially from the previous round"
  (lines 133-136). Reason: request "cautiously in the beginning in case it turns out that only a few additional executors
  is sufficient. This echoes the justification for TCP slow start", and "ramp up ... in a timely manner in case it turns
  out that many executors are actually needed" (lines 140-144).
- Sizes: rounds of 1, 2, 4, 8 executors and so on (line 137). Timeout values not given on this page.
- Conditions: off by default; needs one of: an external shuffle service on each worker, shuffle tracking, decommissioning
  with shuffle-block migration, or a shuffle storage plugin with reliable storage (lines 89-98), all "to allow executors
  to be removed without deleting shuffle files written by them".
- Cannot do: standalone without spark.executor.cores set: each executor takes all cores of a worker and "spark will
  possibly acquire much more executors than expected" (SPARK-30299, line 114); K8s cannot use the external shuffle service
  (line 116).
- Depends on: P41-60.
- Place: "Dynamic Resource Allocation" to "Remove Policy", lines 77-151.

## P41-60. Keeping a removed worker's outputs: an external service that outlives it; executors with cached data kept (X-262, A26 Spark job scheduling)
- What it is: with dynamic allocation "the application is still running when an executor is explicitly removed. If the
  application attempts to access state stored in or written by the executor, it will have to perform a recompute".
  During a shuffle an executor writes map outputs locally and serves them; "In the event of stragglers, which are tasks
  that run for much longer than their peers, dynamic allocation may remove an executor before the shuffle completes, in
  which case the shuffle files written by that executor must be recomputed unnecessarily." The external shuffle service is
  "a long-running process that runs on each node ... independently of your Spark applications and their executors";
  executors fetch shuffle files from it, so "any shuffle state written by an executor may continue to be served beyond the
  executor's lifetime". Cached data: "by default executors containing cached data are never removed"
  (cachedExecutorIdleTimeout); with RDD fetch through the service on, executors holding only disk-persisted blocks count
  as idle after the idle timeout.
- Law: the rules quoted.
- Sizes: none stated.
- Conditions: none beyond those quoted.
- Cannot do: in-memory cached data of a removed executor "will no longer be accessible"; its preservation "may" come in
  future releases (lines 175-182).
- Depends on: P41-59.
- Place: "Graceful Decommission of Executors", lines 153-182.

## P41-61. Within one application: FIFO by default, or fair round-robin sharing among jobs (X-262, A26 Spark job scheduling)
- What it is: jobs (a Spark action and its tasks) submitted from separate threads run in parallel; the scheduler is
  thread-safe. FIFO: "Each job is divided into 'stages' (e.g. map and reduce phases), and the first job gets priority on
  all available resources while its stages have tasks to launch, then the second job"; "if the jobs at the head of the
  queue are large, then later jobs may be delayed significantly". Fair sharing: "Spark assigns tasks between jobs in a
  'round robin' fashion, so that all jobs get a roughly equal share of cluster resources. This means that short jobs
  submitted while a long job is running can start receiving resources right away and still get good response times".
- Law: the FIFO and round-robin rules quoted (lines 192-201).
- Sizes: none stated.
- Conditions: fair mode "best for multi-user settings"; off by default (spark.scheduler.mode = FAIR).
- Cannot do: PySpark threads are not tied to JVM threads by default, so a job group cannot be set per thread "which also
  disallows to cancel the job via sc.cancelJobGroup"; InheritableThread recommended (lines 303-310).
- Depends on: none.
- Place: "Scheduling Within an Application", lines 184-212; "Concurrent Jobs in PySpark", lines 301-310.

## P41-62. Pools with weight and a guaranteed minimum share (X-262, A26 Spark job scheduling)
- What it is: jobs are grouped into pools with their own options, "modeled after the Hadoop Fair Scheduler"; e.g. a
  "high-priority" pool, or one pool per user "to give users equal shares regardless of how many concurrent jobs they
  have". A job's pool is a per-thread local property. "By default, each pool gets an equal share of the cluster ... but
  inside each pool, jobs run in FIFO order", so "each user's queries will run in order instead of later queries taking
  resources from that user's earlier ones". Per pool: schedulingMode (FIFO or FAIR), weight, minShare.
- Law: "The fair scheduler always attempts to meet all active pools' minimum shares before redistributing extra resources
  according to the weights" (lines 258-259). Weight: a pool of weight 2 "will get 2x more resources as other active
  pools"; "Setting a high weight such as 1000 also makes it possible to implement priority between pools--in essence, the
  weight-1000 pool will always get to launch tasks first whenever it has jobs active" (lines 251-255).
- Sizes: defaults FIFO, weight 1, minShare 0 (line 292); examples minShare 10 cores (line 261), pools "production" FAIR
  weight 1 minShare 2 and "test" FIFO weight 2 minShare 3 (lines 276-288).
- Conditions: pools not in the allocation file get defaults; a JDBC session can set its pool (line 299).
- Cannot do: none stated.
- Depends on: P41-61.
- Place: "Fair Scheduler Pools" to "Scheduling using JDBC Connections", lines 214-299.
