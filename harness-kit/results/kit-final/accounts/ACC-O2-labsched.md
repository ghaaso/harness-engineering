# Account O2: the job-running software of laboratories, with scheduling (step 2, the parts never read)

Reader O2, 10 December 2026. Field account beside it: `research-tree/build/units/kit-redo/FIELD-KIT-labsched.md`
(holds A9 "AiiDA's workflow engine", a different paper, arXiv 2007.10312; no entry for A10, A19 or A21). In the
field's own terms; no judgment, no design. Places are line ranges of the plain copies under
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\A\<folder>\text.txt`.

| id | key | text | lines in plain copy | lines read | entries |
|---|---|---|---|---|---|
| X-237 | A10 | AiiDA 1.0 (Huber et al., arXiv 2003.12476v1, 2020), `aiida-1.0` | 943 | 1-943 (whole; the row's unread part 1-944) | O2-1 to O2-17 |
| X-246 | A19 | Snakemake documentation, "Rules" page, `smk-rules` | 2370 | 1-1836 and 2207-2370 (the row's unread part; 2200-2206 for context) | O2-18 to O2-45 |
| X-248 | A21 | Decima (learned scheduling), `decima` | 1354 | 597-843 (the row's unread part, s.7) | O2-46 to O2-53 |

---

# X-237 (A10). AiiDA 1.0, a scalable computational infrastructure for automated reproducible workflows and data provenance

Read whole, lines 1-943 (main paper 1-643, supplementary 644-943). Two-column extraction: the table and figure numbers
of the Performance section are interleaved with prose (lines 386-526, 536-606).

## O2-1. Calculations create data, workflows only orchestrate and return it (X-237 A10)
- What it is: every entity the engine runs is a "process", of two kinds. "calculations are defined as processes that
  create new data as output, given certain data as input"; "workflows in AiiDA are solely tasked with the orchestration
  of subprocesses ... Consequently, workflows are not allowed to generate new data, but can only return existing data".
  Effect: the graph part showing "exactly how data was generated (the data provenance)" is separable from "the logical
  provenance that captures the why of the data creation, i.e., which workflows drove the execution".
- Law: the rule as quoted (line 103).
- Sizes: none stated.
- Conditions: none stated beyond the rule.
- Cannot do: none stated.
- Depends on: O2-2 (link types enforce it).
- Place: "The engine", "Processes in AiiDA", line 103.

## O2-2. The provenance graph: typed nodes, typed links, cardinality and label rules (X-237 A10)
- What it is: the engine records every process run, with inputs and outputs, as nodes of a directed graph joined by
  links. Node classes form a hierarchy (Node > Data, ProcessNode; ProcessNode > CalculationNode (CalcJobNode,
  CalcFunctionNode), WorkflowNode (WorkChainNode, WorkFunctionNode)); querying an intermediate class matches all its
  subclasses. Each link has a type and a label. Link types: INPUT_CALC, INPUT_WORK (input), CREATE (calculation output),
  RETURN (workflow output), CALL_CALC, CALL_WORK (a workflow called a process). Every node carries creating user,
  creation and modification times, optional computer, label and description.
- Law: "a data node can be created by at most one calculation, while it can be returned by multiple workflows; a
  process can be called by at most one workflow, while a workflow can call an arbitrary number of subprocesses"; "the
  link labels of input nodes to a given process must be unique ... The same applies to the output nodes of a process";
  "a link type requires specific node types at its two endpoints" (line 267). Fig. 4 cardinalities: 0..1 at most one
  node on that end, 0..* any number; a dagger marks unique labels (line 263-264).
- Sizes: none stated (the Fibonacci example, Fig. S2, N = 5, shows each of the four additions as its own node with
  its intermediate result, lines 741-742, 874-937).
- Conditions: holds for every process run by the engine with decorated functions, CalcJobs or WorkChains.
- Cannot do: none stated here (see O2-5 on what reproducibility depends on).
- Depends on: O2-1.
- Place: "The provenance model", "Node types", "Link types", lines 119-267; Figs. 2-4; supplementary C, lines 733-937.

## O2-3. Data provenance is acyclic, logical provenance is not; ancestors and descendants (X-237 A10)
- What it is: the subgraph of data and calculation nodes "forms a Directed Acyclic Graph (DAG)", because calculations
  have outgoing links only to data they created, which "because of the causality principle, cannot also simultaneously
  be part of the inputs of the process itself or of any parent process". On the DAG an ancestor is any node reached
  following links backward, a descendant any node reached forward. The subgraph of data and workflow nodes (with
  CALL_WORK links) is the logical provenance, "not acyclic": "return links are not bound by the causality principle";
  "a workflow selecting one of its inputs based on some criteria will have a return link to that input, which
  introduces a cycle". The two layers share data nodes and are joined by CALL_CALC links, which lets the user choose
  the granularity of inspection (Fig. 2 b, c).
- Law: as quoted (line 268).
- Sizes: none stated.
- Conditions: acyclicity holds only for the data-provenance subgraph.
- Cannot do: the logical layer gives no acyclicity guarantee.
- Depends on: O2-1, O2-2.
- Place: "Logical and data provenance", lines 268-271; Fig. 2, lines 193-198.

## O2-4. Immutable attributes and files, mutable extras; database for what is queried, repository for what is large (X-237 A10)
- What it is: node properties go to two stores: the relational database (attributes, "fully and efficiently
  queryable", any JSON-serialisable key-value pair) and a file repository (properties "that do not require querying
  and/or are very large in size, such as large arrays or raw files ... so as not to overburden the database").
  "Attributes and the files in the repository are immutable once the node is stored, since together they define the
  'content' of the node and allowing them to be changed would invalidate the provenance of descendants." Extras are
  key-value pairs in the database that "can be added and/or modified at any time", e.g. tags for selective querying.
- Law: immutability on storing, as quoted (line 272).
- Sizes: none stated.
- Conditions: immutability starts when the node is stored.
- Cannot do: none stated.
- Depends on: O2-2.
- Place: "Node properties", line 272.

## O2-5. Reproducibility from the recorded graph, and what it depends on (X-237 A10)
- What it is: by recording every transformation with all inputs consumed, "the produced graph is in principle fully
  reproducible". "The actual source code of process functions is stored by AiiDA in the repository; for all other
  processes the code is referenced indirectly by storing both the version of AiiDA and of the relevant plugin in the
  attributes of the process node."
- Law: none stated.
- Sizes: none stated.
- Conditions: "This of course depends on all relevant inputs being stored as well as the code that was ran by the
  process" (line 273). The authors' framing: "a posteriori reconstruction of provenance has become an intractable
  task. Instead ... a priori provenance should be effortlessly enforced" (line 14).
- Cannot do: for processes other than process functions the code itself is not stored, only versions.
- Depends on: O2-2, O2-4.
- Place: "Reproducibility and efficiency", line 273; Introduction, line 14.

## O2-6. Caching by hash of a node and of its inputs (X-237 A10)
- What it is: before launching a calculation the engine computes its hash and searches the database for a node with
  the same hash; "If an identical calculation is found and caching is enabled, the engine simply clones the output
  nodes of the existing calculation and links them to the new calculation", which "results in the same provenance
  graph as if the calculation had actually been run". Extra properties mark which calculation was the cache source
  ("mostly for debugging purposes"). Caching can be switched on for all calculation types or only for named ones. A
  failed workflow, once fixed, "can be fixed and simply rerun from scratch: thanks to the caching mechanism, it will
  effectively continue from where it previously failed without repeating successful calculations".
- Law: hash = BLAKE2b over "the immutable node attributes and the file repository contents. In addition, for a
  calculation node the hashes of all its inputs are also included, such that looking for calculations with identical
  inputs can be done merely by looking at the hash of the calculation itself"; the hash is computed "As soon as a node
  is stored and it becomes immutable" and stored as a queryable property (line 616). "any two nodes with the same hash
  can be assumed to be identical" (collisions "overwhelmingly unlikely").
- Sizes: none stated (no hit rate, no time saved).
- Conditions: caching must be enabled; equality is by content hash of immutable parts (O2-4).
- Cannot do: none stated.
- Depends on: O2-2, O2-4.
- Place: "Reproducibility and efficiency", lines 273-275; Methods "Caching", lines 616-619.

## O2-7. Process functions, calculation jobs and work chains (same mechanism as A9 mechanism 1; what this text adds) (X-237 A10)
- What it is: a decorator (`@calcfunction`, `@workfunction`) turns any Python function taking and returning AiiDA
  data types into a recorded process; calls of one process function by another are recorded as links. Their limit:
  "it is not possible to interrupt the execution of a Python function and resume it later, the local machine cannot be
  shut down, rebooted or disconnected from the network until the process is finished", and the code must be Python.
  Calculation jobs (CalcJob) run external codes through job schedulers, optionally remote; plugins define how raw input
  files are built from inputs and how retrieved files are parsed into data types; the engine uploads, submits, queries
  the job state, waits, retrieves, parses. Work chains declare steps with while and if/else in their specification;
  "the engine ... gets back control between steps, executing the next one only when all subprocesses have finished.
  Most importantly, between steps the engine persists the workflow state to the database"; on restart it continues
  "from the last persisted step (or the engine will keep waiting for running subprocesses, if any)". Inputs, outputs,
  types and required/optional are declared in the specification, which is machine-readable ("self-documenting",
  rendered to documentation by a Sphinx extension).
- Law: none stated beyond the rules quoted.
- Sizes: workflows "that can last for days (e.g., in the case of molecular-dynamics simulations)" (line 107).
- Conditions: work functions are "atomic and blocking"; "if the process is interrupted ... all progress is lost"
  (line 113).
- Cannot do: process functions cannot be paused or resumed; see A9 mechanism 1 for resumption inside a step.
- Depends on: O2-10 (persister), O2-11 (queue).
- Place: "Process functions", lines 105-107; "Running on external computers: calculation jobs", lines 108-110;
  "Interruptible workflows: work chains", lines 113-116; supplementary C, Fig. S2, lines 733-937.

## O2-8. Lower-level and wrapping work chains (X-237 A10)
- What it is: lower-level work chains solve specific, often code-dependent tasks ("error handling, restarting or
  automatic tuning of parameters"); higher-level work chains wrap them, "directly exposing all inputs of the
  lower-level workflows or only a few, with the others being determined by the workflow logic", and focus on
  "scientific quantities of interest". The result is "fully automated turn-key solutions that require only minimal
  inputs".
- Law: none stated.
- Sizes: the registry, March 2020: 47 plugin packages, over 90 simulation codes, around 80 workflows (line 364).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O2-7.
- Place: "Interruptible workflows: work chains", line 117.

## O2-9. Workflows written in the host language, not a markup language (X-237 A10)
- What it is: the authors' stated choice and its reason: markup languages for "static workflow logic" keep syntax
  simple but "it tends to come at the cost of sacrificing the flexibility needed to dynamically change the execution
  path taken depending on the intermediate results (or errors) encountered". Writing workflows in Python means "there
  is no translation between what the user implements and what the engine executes", so the full language and standard
  debugging tools apply.
- Law: none stated.
- Sizes: the text's survey of other Python workflow managers: "Parsl aims for many (> 10 000) short (< 100 seconds)
  concurrent tasks, while Atomate and GC3Pie focus on fewer but computationally more demanding tasks, with Signac
  somewhere in between" (line 48).
- Conditions: stated as needed "in the field of computational materials science" (lines 40-46).
- Cannot do: none stated.
- Depends on: none.
- Place: Introduction, lines 20-48; "The engine", line 118.

## O2-10. Runners with an event loop and a persister; the daemon (X-237 A10)
- What it is: a launched process is assigned to a runner, which "runs it to completion". "Each runner has an internal
  event loop, which allows it to run multiple AiiDA processes concurrently in a single thread using coroutines". Each
  runner has a persister that serialises the process instance "to YAML format and storing it in the database as an
  attribute of the corresponding node", so that interrupted processes restart "eliminating the need to re-execute code
  that was already run even if the runner is completely stopped". A local runner runs in the current interpreter and
  blocks it ("does not scale well for large numbers of processes"); daemon runners are the same but each in its own
  system process, "fully independent from the others", with care taken "to allow to run multiple runners in parallel
  without concurrency issues when accessing the database". One main daemonised process (circus) spawns, monitors and
  relaunches runners; `verdi` starts, stops, inspects and increases or reduces their number.
- Law: none stated.
- Sizes: none stated here (see O2-13).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O2-11.
- Place: Methods "Process runners and the AiiDA daemon", lines 370-374; "The engine", line 100.

## O2-11. The persisted task queue, exactly one runner per task, heartbeats (same mechanism as A9 mechanism 3; what this text adds) (X-237 A10)
- What it is: each daemon runner subscribes to one task queue on RabbitMQ to which new processes are added as tasks.
  "The contents of the task queue are persisted to disk by the broker, so that even after an interruption ...
  uncompleted tasks can be reloaded and resent". "The combination of queue persistence, together with the automatic
  checkpointing ... ensures that interrupted processes can continue from the last checkpoint, reducing the loss of
  computational time to the minimum." A dead runner's tasks are redistributed. All broker communication runs on a
  separate thread so heartbeats are not missed under load; "In order to avoid race conditions in database updates, the
  communication thread has no access to the database but only schedules callbacks on the event loop of the main thread,
  and forwards broadcasts to the broker."
- Law: "each task is only sent to exactly one runner at a time and will eventually be executed. A task is kept in the
  queue until it is explicitly acknowledged as completed by the runner that received it"; "If the runner fails to
  respond within a certain interval twice consecutively, the runner is considered unreachable and tasks assigned to it
  are redistributed" (lines 377-379).
- Sizes: two consecutive missed heartbeats; the interval is not given.
- Conditions: as quoted.
- Cannot do: none stated.
- Depends on: O2-10.
- Place: Methods "Process communication via the RabbitMQ message broker", lines 375-379.

## O2-12. Per-process channels and broadcasts instead of polling (same mechanism as A9 mechanism 2; what this text adds) (X-237 A10)
- What it is: a runner that receives a task "subscribes to a dedicated channel for that specific process", over which
  remote procedure calls pause, restart or kill it; processes broadcast state changes to subscribed listeners ("e.g., a
  parent workflow waiting for all of its subworkflows to finish"). The model replies "almost instantaneously to events,
  without the need to periodically poll and check the process states, which would be much more CPU-intensive and less
  reactive". "The key change to achieve this goal has been the redesign of the engine from a polling-based to an
  event-based paradigm" (line 366).
- Law: none stated.
- Sizes: see O2-13.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O2-11.
- Place: Methods, line 380; Conclusions, line 366; supplementary A, line 650.

## O2-13. Event-based engine against the polling engine: the measurement (X-237 A10)
- What it is: a work chain that submits one CalcJob (a Bash script summing two integers) and then one calcfunction
  addition, i.e. three processes per work chain; 400 work chains submitted to the daemon, submission and completion
  recorded over time. In the old engine "even though the workflow only runs two subprocesses, the internal logic
  consists of multiple steps, where only one is processed per polling interval"; its completions come "in a few
  discontinuous jumps" and "processes being finalised in batches". The new engine's curves are "smooth and closely
  packed together". The old engine submits "slightly faster ... because the procedure was significantly simpler with no
  communication with remote daemon workers".
- Law: none stated.
- Sizes: machine Intel Xeon E5-2623 v3, 64 GB RAM (line 532); 400 work chains x 3 processes; new engine optimised: 12
  workers, no connection delay; new engine constrained: 4 workers ("roughly comparable with the old engine, with four
  independent tasks for submitting, checking queued jobs, retrieving files, and processing work chain steps") and a
  minimal interval between connections of 5 s, matching the old default polling time of 5 s (line 610); the optimised
  new engine completes all processes "three times faster than the old one" (line 611) and "in half the time required by
  the constrained one" (line 615); effective throughput "roughly 35 000 processes per hour" "on a modest work station"
  (line 615); time axis of Fig. 8 up to about 350 s (lines 597-599). Abstract and conclusions: "tens of thousands
  processes/hour" (lines 12, 366). Before the redesign the engine "showed its first scalability limits ... when trying to
  manage hundreds of jobs concurrently on different computational resources" (line 50).
- Conditions: all calculation jobs run on the local host, "where an interval of zero is optimal" (line 610); "the
  efficiency improvements of the new engine are even larger in real high-throughput situations, since the daemon is
  never idle between polling intervals" (lines 613-615, stated, not measured); "this rate can be easily increased by
  running more daemon runners on a more powerful machine" (stated, not measured).
- Cannot do: none stated.
- Depends on: O2-10, O2-11, O2-12, O2-14.
- Place: Methods "Event versus polling-based engine", lines 532, 601-615; Fig. 8, lines 585-606.

## O2-14. Retries with back-off and pause; one connection pool and a cached job list per computer (same mechanisms as A9 mechanisms 4 and 5; what this text adds) (X-237 A10)
- What it is: failed tasks are rescheduled "through an exponential-backoff mechanism, recovering from common transient
  errors such as connection issues. If the task fails multiple times consecutively (for example because the remote
  machine went offline), the process is automatically paused"; the user resumes it and "the calculation resumes from
  where it was paused". Connection pooling: "Connections to the same computer are grouped and new requests are funnelled
  within existing open connections, if available. If no connection is open and a new one needs to be created, AiiDA
  guarantees that a configurable minimal time interval between them is respected." "AiiDA caches the list of jobs in the
  scheduler queue and respects a minimum (configurable) timeout when refreshing their state." The reason given: "to
  avoid overloading remote machines with connections, rendering them potentially unresponsive also to other users".
- Law: none stated beyond the quotations.
- Sizes: the interval of 5 s used to imitate polling in O2-13 (line 610); otherwise none.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O2-7.
- Place: "Running on external computers: calculation jobs", lines 111-112; supplementary A, line 651.

## O2-15. Attribute storage: entity-attribute-value table replaced by a native JSON binary column (X-237 A10)
- What it is: node attributes have no fixed schema, "in direct conflict with the modus operandi of relational
  databases". The earlier extended EAV table stored nested attributes "with an increased storage cost and significant
  overhead in the (de)serialisation of data". JSONB stores them in one column: "the data itself is stored more compactly
  as it is reduced from an entire table to a single column and (b) database indexes can be removed while still providing
  a superior query efficiency"; speed comes from "less transferred data" and "a reduced cost of deserialising the raw
  query result into Python objects".
- Law: none stated.
- Sizes: storage of 10 000 crystal structures (PostgreSQL 9.6.8): "The JSONB schema reduces the required space by a
  factor of 1.5 compared to the raw file size and a factor of 25 compared to the EAV-based schema" (Fig. 6a caption,
  line 523; the main text says "almost two orders of magnitude", line 487; the bar labels are 18373, 718, 435 MB,
  lines 499-503). Queries (PostgreSQL 10.10) on a database of 7 318 371 nodes (line 489), on a subset of 300 000
  crystal structures, machine Intel i7-5960X with 64 GB RAM, cold database (caches emptied before each query) (lines
  392-397, 524). Table I, rows and MB returned, EAV against JSONB: Cell 255,671 rows 71 MB against 19,667 rows 8 MB;
  Kinds 537,303 / 150 against 19,667 / 11; Sites 15,352,241 / 4412 against 19,667 / 201 (lines 400-424). Sites query:
  total time "75 times smaller" for JSONB, SQL time "roughly 6.5 times smaller" (lines 454-474, 525-526). Fig. 6b bar
  labels in seconds: Cell 14.64, 9.41, 5.49, 4.86; Kinds 18.00, 9.49, 6.01, 4.97; Sites 1637.76, 32.21, 21.77, 4.99
  (lines 506-521; the order of the four series is EAV total, EAV SQL, JSONB total, JSONB SQL per line 501, but the
  extraction does not show which label belongs to which bar).
- Conditions: PostgreSQL JSON from v9.2, JSONB from v9.4 (lines 446-456).
- Cannot do: none stated.
- Depends on: O2-4.
- Place: Methods "PERFORMANCE", "EAV replaced by JSONB", lines 381-489; Table I; Fig. 6, lines 495-526.

## O2-16. Transitive closure computed on the fly instead of stored (X-237 A10)
- What it is: early versions stored the transitive closure (TC), "the list of all available paths between any pair of
  nodes", in an indexed table, giving ancestor and descendant queries "with time complexity O(1) independent of the
  graph topology and the number of hops"; the table grew large and slowed every new link, since "the TC is updated with
  automatic triggers at each update of the links table" and its indexes too. AiiDA 1.0 computes it "lazily, or
  on-the-fly (OTF), whenever ancestors or descendants of a node are queried for", via SQL common table expressions that
  recursively traverse the DAG: no disk space for the TC, faster link storage, "albeit at the cost of slightly slower
  queries".
- Law: none stated beyond O(1) for the stored table.
- Sizes: a subset of one million nodes of the database of Ref. [12] "has 226 million rows in the TC table,
  corresponding to 200GB on disk" (line 491). Benchmark: graphs of N binary trees, depth and breadth 2 or 4; total time
  to query all descendants of 50 top-level nodes; number of trees up to 10000 on Fig. 7c (lines 572-579); "the number
  of trees does not affect the query efficiency"; TC-TAB time grows with depth and breadth, TC-OTF "little impact";
  "the TC-TAB is faster than the TC-OTF, albeit by just a factor of two" (lines 529-531). Topology of one million nodes:
  "the vast majority of nodes only have a handful of ancestors and descendants and these can be reached in a relatively
  small number of hops" (line 528; Fig. 7a, b axes to 300 ancestors/descendants and 100 hops, lines 542-568).
- Conditions: the impact is minimal "since the typical graph topology is relatively shallow and often composed of
  (almost) disjoint components"; "this holds for these particular topologies, which match that of typical AiiDA
  provenance graphs, but is not necessarily the case for more complex graph topologies" (lines 528-531).
- Cannot do: the stated limit on topologies, as quoted.
- Depends on: O2-3 (the DAG).
- Place: Methods "On-the-fly transitive closure", lines 491, 528-531; Fig. 7, lines 536-583; Conclusions, line 368.

## O2-17. The query builder, the REST API, plugins by entry points, migrations and tests (X-237 A10)
- What it is: (a) Query builder: a query is a small graph H of node types, link directions and types, with filters on
  properties and on edges and "projections" naming which properties to return; it is translated to SQL and returns
  every subgraph of the provenance graph G that matches, "the problem of subgraph isomorphism" (line 279); results come
  back as Python objects; the query is independent of the ORM backend (Django or SQLAlchemy) (lines 276-283; worked
  example lines 724-731). (b) REST API: nodes identified by UUID "to ensure that resources are uniquely identifiable even
  if data is shared and then made available by a different server"; requests become query-builder queries; "Results are
  paginated to facilitate downloads of large amounts of data without overloading the server" (lines 337-345).
  (c) Plugins: registered through setuptools entry points in named groups so they "become automatically discoverable";
  entry points namespaced by package name "to avoid overlap"; a central registry built by continuous deployment from
  each package's JSON file (lines 346-351); earlier versions required plugin code inside AiiDA's source tree (line
  657). (d) Data longevity: automatic schema and data migrations across versions, each "verified by automated
  individual unit tests"; separate migrations for export archives because they do not follow the database schema (lines
  356-358). (e) Every commit runs the unit and integration tests through continuous integration; changes go through
  pull requests reviewed by peers (line 355).
- Law: none stated.
- Sizes: ten entry-point groups (line 347); 42 migrations per backend in v1.0 (line 356); "over 1000 unit and
  integration tests" per commit (line 355); 14 tutorials, schools and workshops over 2017-2019 (line 361); 47 plugin
  packages, over 90 codes, around 80 workflows as of March 2020 (line 364); 0.x series: 9 major releases, 20 in total,
  first public release Feb 2015 (line 649); Python 2 supported 6 months past January 2020 (line 359); "very large
  provenance graphs containing millions of nodes or more are easily generated" (line 277).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O2-2, O2-16 (ancestor queries).
- Place: as given per part.

---

# X-246 (A19). Snakemake 9.27.2 documentation, "Snakefiles and Rules"

Read: lines 1-1836 and 2207-2370 (the row's unread part), whole, plus 2200-2206 for the context of the entry at
2207. Lines 1837-2206 were read in the earlier round (the checkpoint section); the page's own table of contents (lines
2362-2368) shows that this earlier part also holds "Rule inheritance", "Accessing auxiliary source files", "Template
rendering integration", "Setting default flags", "MPI support" and the head of "Continuously updated input"; they are
not in this packet. No headings with numbers; places are line ranges.

## O2-18. Rules matched backward from a requested file through wildcards (X-246 A19)
- What it is: a rule has a name, input files, output files and a command. A wildcard in an output pattern is replaced
  by the regular expression `.+`; "If the rule's output matches a requested file, the substrings matched by the
  wildcards are propagated to the input files and to the variable wildcards". Example: a request for
  `101/file.A.txt` sets dataset=101, group=A and requests `101/inputfile`, which "might have to be generated by another
  rule with different wildcards". By default Snakemake "always wants to execute the first rule in the snakefile", so a
  first pseudo-rule (`rule all`) lists the targets; `default_target: True` names another. The execution order "is
  solely guided by the names of input and output files" (line 1491).
- Law: "the wildcard names in input and output must be named identically"; wildcards may stand in the output alone,
  not the input (line 42).
- Sizes: none stated.
- Conditions: see O2-19 for ambiguity.
- Cannot do: none stated.
- Depends on: none.
- Place: opening and "Wildcards", lines 6-42; "Target rules", lines 559-574.

## O2-19. Ambiguity: of wildcards, by regular-expression constraints; of rules, by rule order (X-246 A19)
- What it is: (a) "Multiple wildcards in one filename can cause ambiguity": `{dataset}.{group}.txt` against
  `101.B.normal.txt` could be dataset=101.B or dataset=101; wildcards are constrained by a regular expression in three
  ways: inside the pattern (`{dataset,\d+}`), per rule (`wildcard_constraints:`), globally for all rules (lines 43-69).
  (b) "When two rules can produce the same output file, snakemake cannot decide which one to use without additional
  guidance. Hence an AmbiguousRuleException is thrown." `ruleorder: rule1 > rule2 > rule3` decides: "Only if rule1 and
  rule2 cannot be applied (e.g. due to missing input files), rule3 is used". Referring to another rule's output
  (`rules.a.output`, or a named subset `rules.a.output.a`) also resolves it; this requires rule a to be defined above
  rule b. `--allow-ambiguity`: "similar to GNU Make always the first matching rule is used", with a warning.
- Law: "ruleorder is not intended to bring rules in the correct execution order ... it only helps snakemake to decide
  which rule to use when multiple ones can create the same output file" (line 1491).
- Sizes: none stated.
- Conditions: as quoted.
- Cannot do: ruleorder does not order execution.
- Depends on: O2-18.
- Place: "Wildcards", lines 43-69; "Rule dependencies", lines 1468-1488; "Handling Ambiguous Rules", lines 1489-1499.

## O2-20. Input functions and helpers evaluated late, once a job's wildcards are known (X-246 A19)
- What it is: an input may be a function of the job's wildcards returning one file or a list, so "rules can have
  entirely different input files (both in form and number) depending on the inferred wildcards"; `unpack()` takes a
  returned dict as named inputs. Functions may also take `groupid` (O2-36). Functions given to `params` may take input,
  output, threads and resources besides wildcards (wildcards first). Helpers build such functions: `expand`/`collect`
  return a function "the evaluation of which is deferred to the point in time when the wildcards of the respective job
  are known" when given functions; `lookup` (in a mapping, a pandas dataframe or series; a query with wildcards returns
  an input function; no match gives the default, else LookupError for dpath or an empty list for a query; `is_nrows`
  tests a row count); `branch(condition, then, otherwise, cases)` (a missing case raises KeyError unless `otherwise` is
  given); `evaluate("{sample} == '100'")`; `exists(path)` (honours remote storage, checked "before the workflow is
  executed"); `parse_input`, `extract_checksum`, `prepend_param`, `subpath`, `flatten`, `choose_file`/`choose_folder`/
  `choose_tmp` (first path meeting all conditions), `as_py_module`; global `input`, `output`, `resources`, `threads`
  objects stand for deferred accessors of the same rule.
- Law: "Input functions can themselves return input functions again ... Such nested evaluation is allowed for a depth
  up to 10. Afterwards, an exception will be thrown" (lines 96-97). "input files should not be combined with very
  general rules that can be applied to create almost any file: Snakemake will try to apply the rule, and will report
  the exceptions of your input function as errors" (line 100).
- Sizes: nesting depth 10; `lookup` positional form from 9.25.
- Conditions: the function must "properly handle all possible wildcard values your rule can have" (line 99).
- Cannot do: none stated.
- Depends on: O2-18.
- Place: "Aggregation", "Input functions", "unpack()", lines 70-131; "Helpers for defining rules" to "as_py_module",
  lines 132-558; "Non-file parameters for rules", lines 843-870.

## O2-21. Aggregation by expand: product by default, zip on request (X-246 A19)
- What it is: `expand("{dataset}/a.{ext}", dataset=DATASETS, ext=FORMATS)` produces the list of paths; "dataset is NOT
  a wildcard here because it is resolved by Snakemake due to the expand statement". Doubled braces keep a wildcard in
  the result. `multiext` gives files differing only in extension and "is the only way to use between workflow caching
  for rules with multiple output files".
- Law: "Per default, expand uses the python itertools function product that yields all combinations of the provided
  wildcard values. However by inserting a second positional argument this can be replaced by any combinatoric function,
  e.g. zip" (line 160).
- Sizes: example with two patterns, two datasets, two formats: product gives 8 paths, zip gives 4 (lines 157-163).
- Conditions: multiext extensions all named or all unnamed.
- Cannot do: none stated.
- Depends on: O2-20.
- Place: "The expand function", "The multiext function", lines 137-197.

## O2-22. Path variables with five levels of precedence (X-246 A19)
- What it is: placeholders in angle brackets (`<results>`) for path components used across rules; "Pathvars are
  resolved when the rule is parsed (before wildcard resolution and DAG construction)" and may themselves contain
  wildcards. Defaults: results, stats, reports, temp, resources, logs, benchmarks, each set to its own name.
- Law: precedence, highest first: per rule (`pathvars` keyword); module config passed to a module (recursive); the
  module directive (recursive); the config file or `--config`; top level of the Snakefile; "if two definitions share
  the same precedence, the last one wins" (lines 220-226). Config-file definition is "rare, discouraged"; authors can
  forbid modifying pathvars through config schemas.
- Sizes: five levels; seven defaults.
- Conditions: none stated.
- Cannot do: "only allow predefined placeholders" (line 203).
- Depends on: none.
- Place: "Path variables", lines 198-250.

## O2-23. Threads as a maximum, cut to the cores given (X-246 A19)
- What it is: a rule declares threads; the value passed to the command is the effective one.
- Law: "the specified threads have to be seen as a maximum. When Snakemake is executed with fewer cores, the number of
  threads will be adjusted, i.e. threads = min(threads, cores)" (line 619). "On a cluster node, Snakemake uses as many
  cores as available on that node. Hence, the number of threads used by a rule never exceeds the number of physically
  available cores on the node" (lines 615-616; `--local-cores` applies only to the main node). Threads derived from
  `workflow.cores` are rounded down "while enforcing a minimum of 1 thread" (line 633). Environment variables
  OMP_NUM_THREADS, GOTO_NUM_THREADS, OPENBLAS_NUM_THREADS, MKL_NUM_THREADS, VECLIB_MAXIMUM_THREADS, NUMEXPR_NUM_THREADS
  are set to the rule's threads, default 1, "to avoid unexpected and unlimited core-grabbing" (line 624).
- Sizes: example `workflow.cores * 0.75` (75% of cores); `set-threads: b: 16` in a profile; callables from 3.7.
- Conditions: a fixed maximum "is useful when a certain tool has a natural maximum beyond which parallelization won't
  help to further speed it up" (line 620).
- Cannot do: none stated.
- Depends on: none.
- Place: "Threads", lines 607-639.

## O2-24. Resources are names the scheduler adds up, not measured use (X-246 A19)
- What it is: a rule may declare any resources (`mem_mb=100`); with limits given (`--resources mem_mb=200`) "the
  scheduler will ensure that the given resources are not exceeded by running jobs". "resources are just names to the
  Snakemake scheduler, i.e., Snakemake does not check on the resource consumption of jobs in real time. Instead,
  resources are used to determine which jobs can be executed at the same time without exceeding the limits". An
  artificial resource can limit a class of jobs (e.g. IO-heavy ones).
- Law: "Resources are always meant to be specified as total per job, not by thread" (line 652). "If no limits are given,
  the resources are ignored in local execution" (line 657). Values int or str; None means unset.
- Sizes: example 100 MB per job against a limit of 200 MB.
- Conditions: as quoted.
- Cannot do: no check of actual consumption in real time (line 654).
- Depends on: none.
- Place: "Resources", lines 640-659.

## O2-25. Standard and default resources with their formulas (X-246 A19)
- What it is: standard names with meanings: mem, disk (with units B to PiB, translated to mem_mb, disk_mb), runtime
  (string with unit or integer minutes), tmpdir (sets $TMPDIR; in cluster or cloud "its evaluation is delayed until the
  actual execution of the job"), gpu, gpu_manufacturer, gpu_model. `--default-resources` sets defaults; a rule's own
  definitions override them; "If those resource definitions are mandatory for a certain execution mode, Snakemake will
  fail with a hint if they are missing."
- Law: with no arguments, `mem_mb=min(max(2*input.size_mb, 1000), 8000)`, `disk_mb=max(2*input.size_mb, 1000) if
  input else 50000`, `tmpdir=system_tmpdir` (line 688). Reasons: disk, "if there are input files, we assume the rule
  will use at most twice their size during execution. If there are no input files, we cannot know what the rule will
  need, hence we assume a conservative default of 50GB"; memory scales with input size "conservatively assuming that
  they are loaded entirely into memory ... we stop at 8GB, in order to avoid artificially high requests. Tools that read
  very large files rather tend to stream them" (lines 690-693). Omitted defaults still apply; `mem_mb=None` unsets.
- Sizes: 1000 MB floor, 8000 MB cap for memory; 1000 MB floor and 50000 MB without inputs for disk; factor 2.
- Conditions: as quoted.
- Cannot do: none stated.
- Depends on: O2-24.
- Place: "Standard Resources", "Default Resources", lines 660-696.

## O2-26. Resources computed per job just before it runs, and raised with each retry (X-246 A19)
- What it is: a resource may be a callable `(wildcards [, input] [, threads] [, attempt])`; "Such callables are
  evaluated immediately before the job is executed (or printed during a dry-run)". A FileNotFoundError in a dry run is
  shown as `<TBD>`. "The parameter attempt allows us to adjust resources based on how often the job has been
  restarted"; useful where jobs "fail because of too limited resources", so larger nodes are tried automatically.
  `choose_tmp` evaluates a list of temporary folders "on each job submission" and takes the first valid one, else the
  system default.
- Law: "When Snakemake is executed with --retries 3, it will try to restart a failed job 3 times before it gives up.
  Thereby, the parameter attempt will contain the current attempt number (starting from 1)" (lines 714-715).
- Sizes: examples `max(2.5 * input.size_mb, 300)` MB; `attempt * 100` MB (100 MB, then 200 MB, ...); `threads * 150` MB
  with 8 threads; profile `set-threads b: 3`, `set-resources b: mem_mb: 1000`.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O2-24, O2-33 (retries).
- Place: "Dynamic Resources", lines 697-753.

## O2-27. Local and global resource scopes on a cluster (X-246 A19)
- What it is: (from 7.11) a resource is either "a global constraint across all submissions (e.g. number of API calls
  per second), or a constraint local to each specific job sumbmission (e.g. the amount of memory available on a node)".
- Law: "By default, mem_mb, disk_mb, and threads are all considered 'local' resources ... All other resources are
  considered 'global', meaning they are tracked across all jobs across all submissions" (lines 757-759). Scopes are
  changed in the Snakefile (`resource_scopes:`) or by `--set-resource-scopes`; "The CLI parameter takes priority".
- Sizes: `--resources mem_mb=16000` gives each group job 16G; `api_calls` limited to 5 with 1 per job: "only 5 jobs
  would be scheduled at a time, even if more job submissions were available" (line 760).
- Conditions: cluster or cloud execution.
- Cannot do: none stated.
- Depends on: O2-24.
- Place: "Resources and Remote Execution", lines 754-770.

## O2-28. What a group job requests: sum within a parallel layer, maximum over layers, runtime summed (X-246 A19)
- What it is: (from 7.11) for a group job "Snakemake calculates how many resources to request by first determining which
  component jobs can be run in parallel, and which must be run in series".
- Law: "For most resources, such as mem_mb or threads, a sum will be taken across each parallel layer. The layer
  requiring the most resource (i.e. max()) will determine the final amount requested. The only exception is runtime.
  For it, max() will be used within each layer, then the total amount of time across all layers will be summed"
  (lines 774-777). Under `--resources` or `--cores` limits "Jobs that could otherwise be run in parallel will be run in
  series to prevent the violation of resource constraints" (line 779).
- Sizes: none stated.
- Conditions: cluster submission of group jobs.
- Cannot do: none stated.
- Depends on: O2-35.
- Place: "Resources and Group Jobs", lines 771-779.

## O2-29. Priorities among ready jobs (X-246 A19)
- What it is: a rule may carry a numeric or callable priority; a callable gets wildcards and optionally input, attempt
  and rule name, e.g. `priority: lambda wildcards, input: input.size_mb` "so that larger jobs start first". `--prioritize`
  / `-P` on a file or rule gives "the specified target and all its dependencies highest priority, such that the target is
  finished as soon as possible". `--dry-run` shows the scheduling plan with the priorities.
- Law: "Per default, each rule has a priority of 0. Any rule that specifies a higher priority, will be preferred by the
  scheduler over all rules that are ready to execute at the same time without having at least the same priority"
  (line 808). Callable result integer or float, rounded.
- Sizes: example priority 50.
- Conditions: applies among jobs ready at the same time.
- Cannot do: none stated.
- Depends on: none.
- Place: "Priorities", lines 801-820.

## O2-30. When a job is run again: timestamps, checksums for small inputs, ancient inputs, code changes (X-246 A19)
- What it is: "Snakemake checks whether the file modification date (i.e. the timestamp) of any input file of the same
  job is newer than the timestamp of the output file." An input marked `ancient` "is ignored and always assumed to be
  older than any of the output files"; "any flag that forces re-creation of files still also applies". Snakemake
  "tracks the code that was used to create your files"; `--summary` or `--list-code-changes` show files whose
  implementation changed; `snakemake -R \`snakemake --list-code-changes\`` reruns them. For a directory output a hidden
  `.snakemake_timestamp` file gives the time, since a directory's time changes when e.g. `.DS_Store` or `thumbs.db` are
  added.
- Law: "for small input files (of by default up to 1 MB, controlled by --max-checksum-file-size), Snakemake instead
  records and compares file checksums and only reruns the rule if the input file checksum has changed, even if the
  timestamp of the input file is newer than the output file(s)" (lines 1326-1328).
- Sizes: 1 MB checksum threshold (default).
- Conditions: as quoted.
- Cannot do: none stated.
- Depends on: O2-18.
- Place: "Ignoring timestamps", lines 1324-1339; "Code Tracking", lines 1439-1443; "Directories as outputs", lines
  1310-1313.

## O2-31. Outputs deleted before a job, logs kept after failure, updated outputs restored (X-246 A19)
- What it is: "all outputs are deleted before a job is executed" (line 1308); directory outputs must be marked
  `directory()` (from 5.2.0) "primarily for safety reasons", and other jobs "should not create output files within that
  directory, as these may be inadvertently deleted". Log files "are not deleted upon error" ("necessary in order to
  discover causes of errors"); the log directive "merely prevents Snakemake from deleting the log file upon rule
  failure" and does not redirect output; logs use the same wildcards as outputs and may be inputs of other rules. From
  8.7 an output marked `update()` is not deleted before the job, and "Snakemake will restore the previous version of the
  file/directory if the job fails"; an input marked `before_update` is taken as it is on disk without searching for a
  producing job, and "this way it is even possible to break a cyclic dependency". `protected()` outputs are
  write-protected after the producing rule completes.
- Law: as quoted.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O2-18.
- Place: "Log-Files", lines 821-842; "Protected and Temporary Files", lines 1270-1279; "Directories as outputs", lines
  1305-1323; "Updating existing output files", lines 2233-2267.

## O2-32. Checks on outputs before a job counts as successful (X-246 A19)
- What it is: `ensure()` on an output: "Snakemake will check such annotated files before considering a job to be
  successful". `non_empty=True`: an empty output makes "the job ... fail with an error listing the unexpected empty
  file". `sha256=`, `md5=` or `sha1=` compare a checksum, given as a string or a function of the wildcards.
- Law: as quoted (line 1343).
- Sizes: none stated.
- Conditions: "it is a good idea to combine ensure annotations with retry definitions, e.g. for retrying upon invalid
  checksums or empty files" (lines 1372, 1406).
- Cannot do: none stated.
- Depends on: O2-33.
- Place: "Ensuring output file properties", lines 1340-1372.

## O2-33. Retries per rule and per run; preemptible machines (X-246 A19)
- What it is: `retries: 3` on a rule restarts failed jobs of that rule; `--retries` sets it globally; "The local
  definition of the rule thereby overwrites the global definition". Preemptible virtual machines (Google Life Sciences
  only): `--preemption-default 10` for all rules, `--preemptible-rules map_reads=3 call_variants=0` per rule, counting
  "restarts of the instance if it stops unexpectedly".
- Law: "the retries directive is meant to be used for defining platform independent behavior (like adding robustness
  to above download command). For dealing with unreliable cluster or cloud systems, you should use the --retries command
  line option" (lines 1409-1410).
- Sizes: 3 retries (example); preemption 10, 3, 0.
- Conditions: preemptible: "currently implemented for the Google Life Sciences API"; rules in a group are expected to
  be set homogeneously preemptible (line 1653).
- Cannot do: none stated.
- Depends on: O2-26 (attempt).
- Place: "Defining retries for fallible rules", lines 1396-1410; "Preemptible Jobs", lines 780-791.

## O2-34. Shadow directories: each run of a rule isolated (X-246 A19)
- What it is: "Shadow rules result in each execution of the rule to be run in isolated temporary directories" holding
  symlinks to the working directory, for programs that "generate lots of unused files" or to avoid needing unique names
  for all outputs. Modes: `shallow` (top-level entries symlinked), `full` (whole subdirectory structure), `minimal` (only
  inputs symlinked), `copy-minimal` (inputs copied). "Once the rule successfully executes, the output file will be moved
  if necessary to the real path". Shadow directories live one per rule execution in `.snakemake/shadow/`, cleared on
  success; `--keep-incomplete` keeps those of failed jobs; `--cleanup-shadow` removes leftovers of aborted jobs.
- Law: none stated.
- Sizes: four modes.
- Conditions: a rule needs change only "if you reference parent directories relative to your workdir".
- Cannot do: none stated.
- Depends on: none.
- Place: "Shadow rules", lines 1373-1395.

## O2-35. Group jobs: a connected subgraph with one group id is submitted at once to one node (X-246 A19)
- What it is: (from 5.0) rules assigned to a group "will be executed together in cluster or cloud mode, as a so-called
  group job, i.e., all jobs of a particular group will be submitted at once, to the same computing node". "This way,
  queueing and execution time can be saved, in particular if one or several short-running rules are involved."
  Groups may also be given on the command line, which allows "to almost arbitrarily partition the DAG, e.g. in order to
  save network traffic". Temp files marked `group_jobs=True` (from 9.0) group their producer and consumers on the same
  physical node so intermediates can sit on node-local storage. Temp files are "deleted after all rules that use it as
  an input are completed".
- Law: "Snakemake always determines a connected subgraph with the same group id to be a group job" (line 1648); with 5
  samples and rules a, b in the group, the jobs for sample 1 form one group and those for sample 2 another; adding the
  group to the aggregating rule c puts all jobs in one group "because c connects all the other jobs" (lines 1649-1650).
  "When executing locally, group definitions are ignored."
- Sizes: example of 5 samples.
- Conditions: cluster or cloud execution.
- Cannot do: none stated.
- Depends on: O2-28.
- Place: "Defining groups for execution", lines 1616-1653; "Protected and Temporary Files", "Auto-grouping via temp
  files", lines 1280-1304.

## O2-36. Group-local jobs and group-local services (X-246 A19)
- What it is: (from 7.0) an input function that takes `groupid` receives "a UUID that uniquely identifies the group job";
  requesting `foo.{groupid}.txt` makes the producing rule run once in every group job. A service rule's output marked
  `service()` is "a resource that shall be kept available until all consuming jobs are finished" (a socket, shared
  memory, a ramdisk, a dummy file); service jobs "are expected to not exit after creating that resource, but instead
  wait until Snakemake terminates them (e.g. via SIGTERM)"; Snakemake "will schedule the service with all consumers to
  the same physical node" and, when all consumers finish, terminates it and removes its output. Because a group job
  spans at least one connected component, one service "will automatically connect all consumers into one big group",
  which "can become too big for efficient execution"; a group-local service (`service("foo.{groupid}.socket")`) gives
  each group job its own instance.
- Law: as quoted (lines 1680-1682, 1710-1713, 1735-1743).
- Sizes: none stated.
- Conditions: local execution: "DAG partitioning has no effect" (line 1741).
- Cannot do: none stated.
- Depends on: O2-35, O2-20.
- Place: "Group-local jobs", lines 1654-1683; "Service rules/jobs", lines 1708-1736; "Group-local service jobs", lines
  1737-1766.

## O2-37. Pipes: producer and consumer run at the same time (X-246 A19)
- What it is: (from 5.0) an output marked `pipe()`: "Snakemake will first create a named pipe with the given name and
  then execute the creating job simultaneously with the consuming job, inside a group job". Works locally, on cluster
  and cloud. Pipe jobs "can live within, or (automatically) extend existing groups"; resources of the group are
  computed as for other groups.
- Law: "a pipe output may only have a single consumer"; "the two jobs connected by a pipe may not exist in conflicting
  groups" (lines 1703-1706).
- Sizes: none stated.
- Conditions: as quoted.
- Cannot do: more than one consumer.
- Depends on: O2-35, O2-28.
- Place: "Piped output", lines 1684-1707.

## O2-38. Scatter-gather with a configurable number of pieces (X-246 A19)
- What it is: `scattergather: split=8` names a process and its default number of scatter items; `scatter.split(...)`
  yields n paths, `gather.split(...)` requests the intermediate rule for every item; "The default number of scatter items
  can be overwritten via the command line interface", "This allows to adapt parallelization according to the needs of
  the underlying computing platform and the analysis at hand". Several processes may be defined.
- Law: none stated.
- Sizes: split=8 default in the example; `--set-scatter split=2`; split_a=8, split_b=3. The text writes the scatter
  paths as "split/1-of-n.txt" and the gather paths as "split/0.post.txt", "split/1.post.txt" (lines 1604-1605), as given.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O2-21.
- Place: "Defining scatter-gather processes", lines 1574-1615.

## O2-39. Local rules on the submitting host; job properties written into the job script (X-246 A19)
- What it is: `localrules:` (union of all declarations) or `localrule: True` marks rules "not submitted to the cluster
  and instead executed on the host node" (e.g. downloads, `rule all`). For cluster execution "Snakemake creates a job
  script for each job" and "stores the job properties (e.g. rule name, threads, input files, params etc.) as JSON inside
  the job script", readable by a submission wrapper (`read_job_properties`).
- Law: "If there are more than 100 input and/or output files for a job, None will be used instead of listing all
  values. This is to prevent the jobscript from becoming larger than Slurm jobscript size limits" (line 1421).
- Sizes: 100 files.
- Conditions: cluster execution.
- Cannot do: none stated.
- Depends on: none.
- Place: "Local Rules", lines 1500-1520; "Job Properties", lines 1419-1438.

## O2-40. Order without file dependencies: flag files (X-246 A19)
- What it is: "Sometimes it is necessary to enforce some rule execution order without real file dependencies. This can
  be achieved by 'touching' empty files that denote that a certain task was completed"; `touch("mytask.done")` is
  created or updated "after mycommand has finished successfully".
- Law: as quoted.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O2-18.
- Place: "Flag files", lines 1411-1418.

## O2-41. Benchmark records per job (X-246 A19)
- What it is: `benchmark:` stores for a job: s, h:m:s, max_rss, max_vms, max_uss, max_pss (MB), io_in, io_out (bytes),
  mean_load (cpu_usage divided by wall clock time), cpu_time; `--benchmark-extended` (from 8.11.0) adds jobid, rule
  name, wildcards, params, threads, cpu_usage, resources, input_size_mb. `repeat(path, 3)` runs each job three times.
  The file is TSV (or JSONL by extension) and may be input to other rules.
- Law: "benchmarking is only possible in a reliable fashion for subprocesses (thus for tasks run through the shell,
  script, and wrapper directive)"; in a `run` block with `bench_record`, "the maximum of all measurements of all shell()
  calls will be used but the running time of the rule execution including any Python code" (lines 1571-1573).
- Sizes: default one run per job; repeat 3 in the example.
- Conditions: as quoted.
- Cannot do: reliable figures for in-process Python code.
- Depends on: none.
- Place: "Benchmark Rules", lines 1521-1573.

## O2-42. Handlers at start, success and error (X-246 A19)
- What it is: `onstart` (from 3.6.0) runs before the workflow; `onsuccess` "if the workflow finished without error.
  Otherwise, the onerror handler is executed"; both see `log`, the path to the complete Snakemake output.
- Law: "dry-runs do not trigger any of the handlers"; with modules, "only the onstart, onsuccess and onerror handlers of
  the top-level Snakefile are executed", module handlers called explicitly (lines 1455-1457).
- Sizes: none stated.
- Conditions: as quoted.
- Cannot do: none stated.
- Depends on: none.
- Place: "Onstart, onsuccess and onerror handlers", lines 1444-1467.

## O2-43. Parameter spaces as wildcard patterns (X-246 A19)
- What it is: (from 5.31) `Paramspace(dataframe)` turns each column into a wildcard (`alpha~{alpha}/beta~{beta}/...`)
  and translates wildcard values back to a dict of parameters (`paramspace.instance`); `instance_patterns` lists all
  rows for aggregation; sub-spaces by pandas methods; `single_wildcard` encodes the instance in one named wildcard.
- Law: none stated.
- Sizes: example of 2 rows, 3 columns giving 2 simulate and 2 plot jobs plus `all` (lines 1802-1832).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O2-18, O2-21.
- Place: "Parameter space exploration", lines 1767-1836.

## O2-44. Continuously updated input from a queue, ended by a sentinel (X-246 A19)
- What it is: the part of this entry in the packet (lines 2207-2232) is the toy example; its prose begins in the
  earlier-read part (lines 2200-2204, read for context): for each new item the input list of the rule is updated, "The
  DAG of jobs is updated, potentially generating new dependencies for the rule", dependent rules are created and run;
  "Once the finish sentinel is encountered, Snakemake will allow all remaining dependent jobs to finish". Example: a
  thread puts `test0.txt` to `test9.txt` into a queue one per second, then the sentinel; `rule all` takes
  `from_queue(all_results, finish_sentinel=finish_sentinel)`.
- Law: "It is required to define a finish sentinel, which is a special value that signals the end of the queue" (line
  2203).
- Sizes: 10 items, 1 s apart (lines 2214-2216).
- Conditions: none stated in the part read.
- Cannot do: none stated.
- Depends on: O2-18.
- Place: "Continuously updated input", lines 2200-2232.

## O2-45. Rule bodies: shell in strict mode, inline Python, external scripts, notebooks; procedural rules (X-246 A19)
- What it is: shell commands run in bash "strict mode" by default; placeholders like `{input}` "are always evaluated and
  replaced when the corresponding job is executed, even if they are occurring inside a comment" (doubled braces mask
  them); `:q` quotes elements with whitespace (from 3.8.0); `shell.prefix`/`suffix` are "not recommended for production
  workflows ... because it might hamper reproducibility"; the shell may be set per rule by the `shell_exec` resource
  (e.g. a container without bash). `run:` holds inline Python ("highly advisable to limit such code to a few lines");
  `script:` points to Python, Xonsh, Hy, R, R Markdown, Julia, Rust or Bash scripts that receive a `snakemake` object
  (input, output, params, wildcards, log, threads, resources, config); the script path is relative to the Snakefile,
  scripts run in `.snakemake/scripts`. `notebook:` runs Jupyter notebooks headlessly (Papermill, else nbconvert, which
  writes no notebook on error); `--edit-notebook` runs all dependencies, then opens the notebook for editing; on a
  cluster `--until test.txt` builds the dependencies first. Rules may be defined in a loop, with an optional or computed
  name.
- Law: none stated.
- Sizes: rust-script at least 0.35.0; Bash 4.0 or greater for associative arrays; dict params are not passed to Bash
  ("${snakemake_params[data]} actually only returns 'foo'").
- Conditions: notebook edit mode "requires local execution".
- Cannot do: Bash scripts cannot receive nested structures; an R Markdown rule has "only a single output (html) file";
  data-URI embedding "only works for small files".
- Depends on: none.
- Place: lines 17-26; "Shell settings", "Shell behavior", lines 575-606; "Plain python rules" to "Jupyter notebook
  integration", lines 871-1269; "Procedural rule definition", lines 2268-2284.

---

# X-248 (A21). Decima: Learning Scheduling Algorithms for Data Processing Clusters (Mao et al., SIGCOMM '19)

Read: lines 597-843, section 7 "Evaluation" (7.1 to 7.4), whole: the row's unread part. Sections 1-6 (lines 1-596)
are taken as read by the row; lines 844-1354 (section 8 "Discussion", references and the appendices, among them H
optimality by exhaustive search, I robustness to changing environments, J incomplete information, named at line 736)
are outside the row's unread part and were not read here. Figure labels are garbled in the extraction (lines 701-719,
799-821); figures are cited by their captions. JCT is job completion time.

## O2-46. The seven baseline schedulers and their rules (X-248 A21)
- What it is: the heuristics Decima is measured against: (1) Spark's FIFO, jobs in arrival order, "as many executors to
  each job as the user requested"; (2) shortest-job-first critical-path (SJF-CP), "prioritizes jobs based on their total
  work, and within each job runs tasks from the next stage on its critical path"; (3) simple fair: "each job an equal
  fair share of the executors and round-robins over tasks from runnable stages to drain all branches concurrently";
  (4) naive weighted fair: executors "proportional to their total work"; (5) tuned weighted fair; (6) Tetris multi-
  resource packing: "greedily schedules the stage that maximizes the dot product of the requested resource vector and
  the available resource vector"; (7) Graphene adapted to discrete executor classes: detects and groups "troublesome"
  nodes and schedules them together with tuned parallelism as in (5), hyperparameters by grid search.
- Law: (5) "gives each job T/ i iTi of total executors, where Ti is the total work of each job i and  is a tuning
  factor. Notice that  = 0 reduces to the simple fair scheme, and  = 1 to the naive weighted fair one" (lines
  638-647; the extraction drops the exponent symbol; from the two limits stated, the share is T_i raised to the tuning
  factor, divided by the sum over jobs of T_i raised to it).
- Sizes: tuning factor swept over {-2, -1.9, ..., 2} (line 649).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: s.7.1, lines 610-667.

## O2-47. Batched arrivals on a real Spark cluster: sizes and the ordering of policies (X-248 A21)
- What it is: jobs start together and run to completion; average JCT measured. Fair policies beat SJF-CP "since they
  work on multiple jobs, while SJF-CP focuses all executors exclusively on the shortest job". Unweighted fair beats
  naive weighted fair because weighting "grants small jobs fewer executors than their fair share, slowing them down".
  The tuned weighted fair heuristic, with factor near -1, "sets the number of executors inversely proportional to job
  size", "focuses on small jobs early on, and later shifts to running large jobs in parallel". Decima's gain is stated
  as coming from prioritising jobs, efficient executor shares and use of the job DAG structure.
- Law: none stated.
- Sizes: Spark v2.2 on OpenStack (Chameleon Cloud); 25 worker VMs, each two executors on m1.xlarge (8 CPUs, 16 GB
  RAM); master on m1.xxxlarge (16 CPUs, 32 GB RAM) (lines 669, 688). Jobs from six input sizes (2, 5, 10, 20, 50, 100
  GB) and all 22 TPC-H queries; "23% of the jobs contain 82% of the total work"; 20 random jobs per batch, unseen in
  training; 100 experiments (lines 689-690). SJF-CP and fair beat FIFO "by 1.6x and 2.5x on average"; tuned weighted
  fair beats fair "by 11%"; optimal factor "usually around -1"; Decima "improves the average JCT by 21% over the closest
  heuristic" (lines 690-692). Figure 9 caption: "21%-3.1x lower average job completion time than baseline algorithms
  for batch and continuous arrivals" (line 604).
- Conditions: the best baselines "required careful tuning" (line 692).
- Cannot do: none stated.
- Depends on: O2-46.
- Place: s.7.2, lines 669-692; Fig. 9, lines 600-604.

## O2-48. Continuous arrivals under high load: where the gain comes from (X-248 A21)
- What it is: with jobs arriving continuously at high load, "jobs arrive faster than most heuristic-based scheduling
  policies can complete them". Decima keeps a lower count of concurrent jobs and finishes small jobs faster by giving
  them more executors; "indiscriminately giving small jobs more executors would use cluster resources inefficiently".
  SJF-CP "strictly gives all available executors to the smallest job, but this inefficient use of executors inflates
  total work, and SJF-CP therefore accumulates a growing backlog of jobs". Decima's total work per job stays close to
  the tuned heuristic's: "Decima only increases the parallelism limit when extra executors are still efficient".
- Law: none stated.
- Sizes: 1,000 TPC-H jobs of six sizes, Poisson arrivals with mean interarrival time 45 s; "cluster load is about 85%"
  (line 693). Decima's average JCT 29% lower than tuned weighted fair, "the only baseline algorithm that can keep up";
  in the busy hours 7-9 Decima completes jobs "about 2x faster" (line 721; Fig. 10 caption, line 687: "runs jobs 2x
  faster during hour 8").
- Conditions: "Decima shines during busy, high-load periods, where scheduling decisions have a much larger impact than
  when cluster resources are abundant" (line 721).
- Cannot do: none stated.
- Depends on: O2-46.
- Place: s.7.2 "Continuous arrivals", lines 693, 721-722; Fig. 10, line 687.

## O2-49. Packing tasks with several resource dimensions: a trade of fragmentation against queue clearing (X-248 A21)
- What it is: tasks need a minimum CPU and memory and run in an executor of equal or larger size; Decima chooses a
  stage, a parallelism level and an executor class. It "learns to use 'oversized' executors when they can help finish
  nearly-completed small jobs when insufficiently many right-sized executors are available", i.e. "trades off memory
  fragmentation against clearing the job queue more quickly", because small jobs "(i) contribute more to the average
  JCT objective, and (ii) only fragment resources for a short time". Tetris "greedily packs tasks into the best-fitting
  executor class and achieves the lowest memory fragmentation"; Graphene balances factors "via additive score functions
  and extensive tuning".
- Law: none stated.
- Sizes: Alibaba production trace of "about 20,000 jobs"; "59% have four or more stages, and some have hundreds";
  simulator with up to 30,000 executors (set by the maximum number of concurrent tasks in the trace); first half for
  training, rest for testing (line 727). Four executor classes, 1 CPU core each, normalized memory 0.25, 0.5, 0.75, 1,
  each 25% of executors (line 728). Decima 32% lower average JCT than Graphene (line 729); 39% more executors of the
  largest class on the jobs with the smallest 20% of total work; fragmentation "within 4%-13% of Tetris's", average JCT
  52% lower than Tetris (line 730). TPC-H variant: 200 executors, memory requests sampled from (0,1]; 43% over Graphene
  (lines 731-734).
- Conditions: the larger TPC-H margin is attributed to the work-inflation measurements for different parallelism
  levels, which "the industrial trace lacks" (line 734). Experiments in simulation.
- Cannot do: none stated.
- Depends on: O2-46.
- Place: s.7.3, lines 725-734; Figs. 11-12, lines 695-719.

## O2-50. The policy learned depends on the objective and on the cost of moving executors (X-248 A21)
- What it is: under the average-JCT objective Decima shares executors to finish small jobs and keeps executors on tasks
  of the same job "to avoid the overhead of moving executors". "if moving executors between jobs is free -- as is
  effectively the case for long tasks, or for systems without JVM spawn overhead -- Decima learns a policy that eagerly
  moves executors among jobs". Under the makespan objective "Decima no longer works to finish jobs early. Instead, many
  jobs complete together at the end of the batched workload, which gives the scheduler more choices of jobs throughout
  the execution, increasing cluster utilization".
- Law: none stated.
- Sizes: Fig. 13 panel figures, in the order the extraction gives them (lines 745-747): average JCT 67.3 s, makespan
  119.6 s; average JCT 61.4 s, makespan 114.3 s; average JCT 74.5 s, makespan 102.1 s; the panels are (a) average-JCT
  objective, (b) average JCT with zero-cost executor motion, (c) minimal-makespan objective (lines 791-797). Time axes
  0-120 s.
- Conditions: as quoted.
- Cannot do: none stated.
- Depends on: none.
- Place: s.7.4 "Learned policies", line 737; Fig. 13, lines 745-797.

## O2-51. Each component removed: parallelism control, graph embedding, variance reduction, training arrivals (X-248 A21)
- What it is: five variants trained at each load. "removing any one component from Decima results in worse average
  JCTs than the tuned weighted-fair heuristic at a high cluster load". (1) "parallelism control has the greatest impact":
  without it Decima "assigns all available executors to a single stage at every scheduling event", giving "an unstable
  policy that cannot keep up with the arrival rate". (2) Without the graph embedding (raw node features straight into the
  score functions) Decima cannot "estimate remaining work in a job and ... account for other jobs", has "no notion of
  small jobs or cluster load", and becomes unstable as load rises. (3) Unfixed job sequences across training episodes
  raise reward variance, more so at higher load. (4) Trained only on batched arrivals, Decima "learns to systematically
  defer large jobs", which with continuous arrivals "starves large jobs indefinitely as the cluster load increases".
- Law: none stated.
- Sizes: 1,000 continuous TPC-H arrivals in simulation, cluster loads 35%, 45%, 55%, 65%, 75%, 85% (Fig. 14 axis,
  lines 807-819); without parallelism control unstable "Even at a moderate cluster load (e.g., 55%)"; "At cluster load
  larger than 75%, reducing this variance via synchronized termination improves average JCT by 2x"; batched-trained
  Decima "underperforms the tuned weighted-fair heuristic at loads above 65%" (lines 739, 830).
- Conditions: as quoted, per load.
- Cannot do: generalise from batched to continuous arrivals (line 830).
- Depends on: none in this part (the components are defined in s.5, lines before 597).
- Place: s.7.4 "Impact of learning architecture", lines 738-739, 830; Fig. 14, lines 799-821.

## O2-52. Generalisation to a shifted workload (X-248 A21)
- What it is: models trained at other interarrival times are tested at 45 s. "As Decima learns workload-specific
  policies, we expect its effectiveness to depend on whether broad test workload characteristics, such as interarrival
  time and job size distributions, match the training workload." Trained on an "anti-skewed" workload it "generalizes
  poorly and underperforms the optimized weighted fair policy ... because Decima incorporates the learned interarrival
  time distribution in its policy". A mixed training set "fits less strongly to a specific interarrival time
  distribution and therefore becomes more robust"; with the interarrival time as an input feature it "learns an adaptive
  policy".
- Law: none stated.
- Sizes: training interarrival times between 42 and 75 s, test 45 s (line 831). Table 2, average JCT in seconds: tuned
  weighted fair 91.2 +/- 23.5; Decima trained on the test workload (45 s) 65.4 +/- 28.7; trained on anti-skewed (75 s)
  104.8 +/- 37.6; trained on mixed workloads 82.3 +/- 31.2; mixed with interarrival-time hints 76.6 +/- 33.4 (lines
  823-826). Caption: 10% better than the best heuristic with mixed training, 16% with the interarrival time known (line
  828).
- Conditions: only interarrival-time shifts are tested; the Discussion (line 848, outside the part) names "more drastic
  workload changes" as not covered.
- Cannot do: a model trained on a mismatched workload underperforms the heuristic (Table 2).
- Depends on: none.
- Place: s.7.4 "Generalizing to different workloads", lines 831-841; Table 2, lines 823-828.

## O2-53. Training time and decision latency (X-248 A21)
- What it is: snapshots of the model are tested on unseen arrival sequences during training. Omitting the parallelism
  limit values from the input "forces Decima to use separate score functions for different limits, significantly
  increasing the number of parameters"; parallelism control on each node "slows down training as it increases the space
  of algorithms Decima must explore". Decision latency is small against the interval between scheduling events, so
  "Decima's scheduling delay imposes no measurable overhead on task runtimes".
- Law: none stated.
- Sizes: snapshot every 100 iterations; "Each training iteration takes about 5 seconds" (line 842). Average scheduling
  delay "less than 15ms", interval between events "typically in the scale of seconds"; "In less than 5% of the cases,
  the scheduling interval is shorter than the scheduling delay" (line 843); Fig. 15 caption: latency "about 50x smaller
  than the interval between scheduling events" (line 839).
- Conditions: the short-interval cases occur "when the cluster requests for multiple scheduling actions in a single
  scheduling event" (line 843).
- Cannot do: none stated.
- Depends on: none.
- Place: s.7.4 "Training and inference performance", lines 842-843; Fig. 15, lines 835-839.

