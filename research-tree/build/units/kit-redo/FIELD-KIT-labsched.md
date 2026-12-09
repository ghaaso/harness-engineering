# Field account: The job-running software of laboratories, with scheduling (kit redo, fetch stage)

Written by the fetch session 1bf6598b and its successors. In the field's own terms only: what each mechanism does
and measures, as its own text states it; nothing judged for the kit or carried over to it (brief
`KIT-REDO-FETCH.md` s.3). Each entry: (1) what it does, step by step, and the law it follows; (2) its sizes as the
text gives them, with their conditions; (3) what it depends on; (4) what it cannot do, with the case; (5) the exact
place. Texts and their files: `SOURCES-INDEX-KIT.md`. Items owed: `LOST-INVENTORY-KIT.md` section A.

**State: twelve entries (A15; A1, A2, A9 by successor c0d9c864; A5, A6, A13, A14, A7, A4, A8, A3 by the second
reading successor, 8 December, in that order below).** Group 1 of the reading order (workers that keep state) is
complete. The rest of field A (group 5) is not read. The reading order is in `FETCH-KIT-STATE.md`.

## A15. Cromwell call caching (a workflow engine of genomics laboratories; its own feature documentation)

Text: `kit-arch-2026-12-01\A\cromwell-cache\text.txt` (12,326 bytes). Level: system documentation. Read: whole.

**Mechanism: reuse of a finished job keyed on its exact command, inputs and a few runtime attributes.**
1. Steps and law. For every call, the engine searches its cache (kept in its database) for a previous job with "the
   exact same command and exact same inputs"; on a hit it copies or references the earlier outputs instead of running;
   on a miss it runs the job and, once finished, adds it to the cache. Besides inputs and command, three runtime
   attributes are part of the key (continue-on-return-code, the container image, fail-on-stderr); memory, CPU and disk
   are not, so they may change without losing a hit. A container named by a mutable tag is resolved once per workflow
   to its immutable digest, and "all floating tags within a given workflow will resolve to the same digest value even
   if Cromwell is restarted"; if the digest cannot be looked up, the job runs with the tag. Hits whose copy failed are
   recorded in a block list and not used again; path prefixes that failed for permission (403) are blocked so later
   candidates fail fast "without doing any potentially expensive I/O"; block lists can be shared by a group of
   workflows with the same authorisation. A workflow may restrict hits to named storage prefixes. When a copy fails,
   the engine tries the next candidate; "when no candidates are left Cromwell will run the job".
2. Sizes (configuration values given as the example, not measurements): block-list caches with concurrency 10,000,
   time to live 1 to 2 hours, sizes 1,000 (groupings, buckets) and 20,000 (hits); cached results older than 90 days
   filtered out (max-result-age-days = 90); only the first three failure reasons logged per shard of each job.
   No hit rate or time saved is given.
3. Depends on: a persistent shared database (the default in-memory one serves one run: "it is best to configure
   Cromwell to point to a MySQL database"); outputs of earlier jobs left unchanged; immutable identifiers for the
   environment (image digests); call caching switched on (off by default).
4. Cannot: detect that an earlier job's output directory was changed ("Cromwell currently does not check that the
   contents of the output directory changed"), so a hit may copy modified data; a removed file makes the hit fail; in
   a multi-user setting a hit may point at outputs the user cannot read (hence the block lists).
5. Place: the sections "Call Caching", "Configuring Call Caching", "Call cache blacklisting", "Call cache
   whitelisting", "Call cache failure logging", "Docker Tags", "Runtime Attributes".

## A1. TaskVine (Notre Dame's third-generation workflow system; its user manual and the factory man page)

Text: new `A-labsched\taskvine\index.txt` (102,841 bytes), `man_vine_factory.txt` (6,858), `about.txt`,
`example-functional.txt`. Level: system documentation. Read: all four whole. Successor session (group 1).

**Mechanism 1: one manager, many workers that keep data between tasks ("grows like a vine").**
1. Steps and law. The application declares file objects and tasks that consume and produce them; the manager sends
   small tasks to workers. "As tasks access external data sources and produce their own outputs, more and more data is
   pulled into local storage on cluster nodes. This data is used to accelerate future tasks and avoid re-computing
   existing results." Each file gets "a unique cache name that is computed from its contents and metadata", so a
   changed source is never served from an old copy. Cache lifetime is declared per file: `task` (deleted once consumed),
   `workflow` (default; kept while the workflow runs), `worker` (until the worker ends), `forever` (kept on the node
   across workflows, "even when workers terminate, thus use with care"). Files used by many tasks are copied worker to
   worker (peer transfers, on by default); a file that must not leave its machine is marked no-share. Many tasks
   needing one URL: the manager "is careful to limit the number of concurrent transfers" and duplicates the file
   inside the cluster rather than load the source. Dispatch prefers "workers that already have more of the required
   input files" (Dask integration, `scheduling_mode` "files").
2. Sizes: "Applications regularly consist of millions of tasks running on thousands of workers"; idle workers exit
   after fifteen minutes by default (`-t`); a failed peer is avoided as a source for 15 s (transient-error-interval);
   assumed bandwidth 1 MB/s until measured; standard output capped at 1 GB. No speed-up from caching is given.
3. Depends on: every file declared to the manager and attached to the task under a name; tasks see only their
   sandbox ("should not assume access to a general shared filesystem"); content-derived cache names.
4. Cannot: a temp file lost with a crashed worker is recovered only by re-running the task that made it
   (temp-replica-count default 0; `immediate-recovery` 0 means recovery tasks are made only when a later task needs
   the file); `forever` files outlive the workflow and must be managed by hand; unlink-when-done must never be used on
   files the application did not create ("you run the risk of removing irreplaceable input files").
5. Place: "Overview", "Declaring Files", "Caching and Sharing", "MiniTasks", tuning table.

**Mechanism 2: library tasks that hold state, and function calls into them (stateful serverless).**
1. Steps and law. A LibraryTask packages named functions and is installed on workers, "where it remains running";
   FunctionCall tasks then invoke a function in it by name. Shared setup (loading modules, building a model, loading it
   into a GPU) is run once in the library through `library_context_info` and read by each call with
   `load_variable_from_library`: "the cost of setting up states doesn't have to be paid for every invocation, but
   instead is paid once and shared many times." Modules common to all functions may be imported once
   (`hoisting_modules`). Concurrency per library is set by function slots (default one per core).
2. Sizes: meant for functions "that have a relatively short execution time (10s or less) and have substantial startup
   time". No measured saving given.
3. Depends on: the library staying resident on the worker; function calls consuming worker resources like tasks;
   a startup handshake (the library sends name, task id and execution mode as JSON; the worker checks them before
   marking it ready; "Appendix for Developers").
4. Cannot: the text gives no hand-over of a library's state to another worker; a call that needs a library is
   bound to workers where it was installed; the state is per worker, rebuilt on each.
5. Place: "Serverless Computing", "Stateful Serverless Computing", "Appendix for Developers".

**Mechanism 3: packing tasks into workers by declared or learned resources.**
1. Steps and law. A task undeclared gets a whole worker. Otherwise the worker's cores, memory and disk are divided "by
   the maximum proportion of specified task requirements over worker resources", rounded up "so that only whole
   number of tasks could fit" (worked case: 1 core of 4 gives 25 % of memory and disk; 1 core and 6 of 12 GB gives
   50 % of all; 1 core, 6 GB, 27 of 36 GB disk gives the whole worker). Categories group tasks with one resource
   description; in "max throughput" mode the manager first runs some tasks on whole workers to measure, then gives
   smaller allocations "if such a change would increase throughput"; a task that exhausts its allocation is retried
   with the category maximum or a whole worker. `sandbox-grow-factor` 2 for disk.
2. Sizes: category-steady-n-tasks 25 (successful tasks before a new maximum is used as a sample); "we have found that
   using proportions ... leads to very few resource exhaustion failures" (no figure). Only whole cores, so no worker
   runs more tasks than its cores.
3. Depends on: monitoring switched on (off by default; resources are only hints until then); repeatable tasks in a
   category.
4. Cannot: a task with resources set directly is never resized; values below `set_category_resources_min` never used.
5. Place: "Managing Resources", "Task Resources", "Grouping Tasks", "Automatic Resource Management".

**Mechanism 4: failure handling, stragglers and the feed of work.**
1. Steps and law. A task lost with a worker or out of resources is retried, without limit by default (`set_retries`).
   Slow-worker cut-off: "statistics are kept on tasks execution times and statistical outliers are terminated. If two
   different tasks are canceled in the same worker, then the worker is disconnected and blacklisted"; each retry may
   run longer. Transfers slower than ten times the average are ended (transfer-outlier-factor 10). Pipelined
   submission: keep a constant number of tasks in the manager; `hungry()` says when to add (hungry if waiting tasks <
   max(10, 2 x workers)). Task result cache: identical tasks (fingerprint of function and arguments) are answered from
   a cache that "persists across manager restarts via the transaction log". Cancellation by id or tag for tasks
   "that become obsolete as other tasks finish".
2. Sizes: keepalive every 300 s, timeout 30 s; attempt-schedule-depth 100; Dask integration retries 5.
3. Depends on: tasks that can be re-run anywhere (private sandbox, declared inputs).
4. Cannot: a slow-worker cut-off needs many short tasks to form statistics ("If you have a large number of small
   tasks"); with no retry limit a task that always fails is retried for ever.
5. Place: "Maximum Retries", "Pipelined Submission", "Task Result Caching", "Disconnect slow workers", tuning table.

**Mechanism 5: the worker factory (pool sizing).**
1. Steps and law. `vine_factory` keeps workers for one or several managers: by default "as many workers as the
   indicated managers have tasks ready to run" (two managers with 10 tasks each: 20 workers), between a minimum and a
   maximum; "reconsidered once per minute"; when need drops it does not remove workers but "waits to them to exit on
   their own" when idle. With `-c` it caps workers at the manager's reported capacity, "the estimated number of
   workers that the manager thinks it can handle, based on the task execution and data transfer times currently
   observed at the manager".
2. Sizes: defaults min 5, max 100, at most 5 new workers per 30 s, idle timeout 300 s.
3. Depends on: a batch system that runs the workers; the manager's observed timings for capacity.
4. Cannot: shrink the pool at once; the capacity formula itself is not given in the text.
5. Place: man page `vine_factory(1)`, DESCRIPTION and "Concurrent control options"; manual "Managing Workers with the
   TaskVine Factory".

## A2. Work Queue (TaskVine's predecessor from the same laboratory; its user manual)

Text: new `A-labsched\workqueue\manual.txt` (77,352 bytes). Level: system documentation. Read: whole. The factory
man page beside it (`man_work_queue_factory.txt`, 6,819 bytes) was read whole by the second reading successor: the
same rule and defaults as TaskVine's factory (A1, mechanism 5: as many workers as tasks ready, minimum 5, maximum
100, 5 new per 30 s, idle exit after 300 s, reconsidered once a minute), plus its stated known bug: "The capacity
measurement currently assumes single-core tasks running on single-core workers, and behaves unexpectedly with
multi-core tasks or multi-core workers."
Most mechanisms are the same as TaskVine's (A1): packing by proportional resources with the same worked cases,
categories and "max throughput" mode, retries without limit by default, pipelined submission with `hungry()`
(minimum 10, factor 2), cancellation by id or tag, worker block list, idle workers exit after fifteen minutes. Below
only what differs or what this text adds.

**Mechanism 1: manager and workers with per-worker caching of unchanged inputs.**
1. Steps and law. "The manager receives results in the order that they complete, and may submit further tasks as
   needed. Commonly used files are cached at each worker." Inputs "that will remain unchanged through the course of the
   application should be marked as cacheable", so the worker keeps one copy shared by all tasks; a URL input is
   "downloaded once per worker and then shared among all tasks that require it"; an input can be made at the worker by
   a shell command and cached. Unlike TaskVine there are no worker-to-worker transfers and no temp files kept in the
   cluster: every output returns to the manager.
2. Sizes: "not unusual to write programs that distribute millions of tasks to thousands of remote workers"; the status
   example shows 4,873 workers on one manager. A PythonTask starts a fresh interpreter for each call, so "overheads
   may dominate the execution for short running tasks (e.g. less than 30s)".
3. Depends on: inputs and outputs "accurately stated" ("It is not enough to simply state the command line").
4. Cannot: URL and command inputs do not support output data.
5. Place: "Principle of Operation", "Creating Standard Tasks", "Managing Python Tasks", "Fetching Input Data via URL",
   "... via Command".

**Mechanism 2: resident co-processes for serverless calls (RemoteTask).**
1. Steps and law. A worker started with `--coprocess` spawns a named co-process holding Python functions that "exist
   for the lifetime of the worker and can be executed repeatedly"; a RemoteTask sends only the function name and
   arguments, so "the coprocess (e.g. a python interpreter and its modules) is only initialized once, rather than
   every time per function". Execution in the co-process directly, in a thread or in a forked child. Result is JSON
   with a status code 200 or 500.
2. Sizes: `--num_coprocesses 4` example; co-process resources are split equally (4 co-processes, 4 cores: 1 each);
   offending co-processes are terminated by monitoring.
3. Depends on: a worker started with the matching co-process ("They also can not run on workers without the
   prerequisite coprocess").
4. Cannot: run on a worker without that co-process; no state is moved between workers.
5. Place: "Managing Remote Tasks", "Creating workers with serverless coprocesses".

**Mechanism 3: Fast Abort of stragglers.** Same rule as TaskVine's slow-worker cut-off: statistics on task times,
outliers aborted (example multiplier 2) and retried elsewhere, "Each retry allows the task to run for longer and
longer times until a completion is reached". Place: "Fast Abort".

**Mechanism 4: the manager's own load and capacity as measured quantities.**
1. Steps and law. The statistics log keeps time series of worker states (connected, init, idle, busy, able), task
   states and the manager's time split: sending, receiving, status messages, internal processing, polling ("manager
   idle waiting for a worker message"), and time in the application outside `wait`. From these it reports capacity:
   `capacity_tasks` ("the estimated number of tasks that this manager can effectively support"), cores, memory and
   disk capacity, `capacity_instantaneous` ("considering only the most recently completed task") and
   `capacity_weighted` ("placing greater weight on the most recently completed task"). `manager_load` in [0,1]: "If
   close to 1, then the manager is at full load and spends most of its time sending and receiving taks, and thus
   cannot accept connections from new workers." Transactions log records every task's states with requested,
   allocated and measured resources and the reason it ended (SUCCESS, SIGNAL, END_TIME, FORSAKEN, MAX_RETRIES,
   MAX_WALLTIME, RESOURCE_EXHAUSTION).
2. Sizes: timestamps in microseconds; example task 1 waited about 36 s, ran 123 s. The capacity formula is not given.
3. Depends on: logs switched on; measured send, receive and execute times.
4. Cannot: `wait-retrieve-many` "may exceed the capacity of the manager to receive results".
5. Place: "Statistics Log", "Transactions Log", the statistics table, "Specialized and Experimental Settings".

## A9. AiiDA's workflow engine (Uhrin, Huber, Yu, Marzari, Pizzi, arXiv 2007.10312v2, 2020; materials science)

Text: old `A\aiida-engine\text.txt` (73,316 bytes; two-column extraction, listings interleaved with prose). Level:
builders' paper. Read: whole, references included. Audit A's "worked answer" to the change of worker is here
(mechanism 3).

**Mechanism 1: a work chain whose state is saved at every step, so work survives any stop.**
1. Steps and law. A WorkChain declares an outline (steps, `while_`, `if_`/`elif_`/`else_`, return); each step is a
   method taking only `self`. Data passes between steps only through a context dictionary (`ctx`) that "is persisted
   between step transitions"; "in between each step of a work chain, the engine automatically saves the progress to
   allow a restart from the last checkpoint in the case of execution failure", and the step boundary also yields the
   interpreter to other processes. Contrast given by the authors: a plain decorated function (`workfunction`) "will
   necessary block the interpreter" and "intermediate progress cannot be saved ... when a function is interrupted at
   any point, all the work it performed up to that point will be lost". Outputs emitted with `out` are held in
   memory and committed to the database only at the end of the step, validated against the output ports then and again
   at termination (a missing required output marks the chain failed).
2. Sizes: jobs from "fractions of a second to weeks"; "up to thousands of processes simultaneously active in a single
   instance". No measured overhead of checkpointing given.
3. Depends on: a database (PostgreSQL) that holds checkpoints; all step-to-step data put in `ctx` (anything else is
   lost at a restart); steps short enough that a lost step is cheap.
4. Cannot: resume inside a step; work done in a step that had not finished is redone; process functions (the simple
   form) cannot be resumed at all.
5. Place: s.II B 2 "Work functions" (last two paragraphs), s.II B 3 a to e, s.III B 1 "Persistence", Fig. 7.

**Mechanism 2: children launched as awaitables; the parent waits by events, not polling.**
1. Steps and law. A step submits child processes (`self.submit`) and returns `ToContext(child=...)` or calls
   `to_context`; "the engine [halts] execution of the work chain until all subprocesses are completed", then puts each
   child's node in the context under its key (`append_` collects many into a list). Independent children may be
   submitted from one step and run in parallel; there is no limit on their number. The parent registers as listener to
   the child's broadcasts "and yield[s] until it receives the child 'terminated' message". Polling is rejected as
   "often leading to unnecessary loads on the database and to poor responsiveness".
2. Sizes: none measured.
3. Depends on: the message broker's broadcasts; unique keys for children.
4. Cannot: the text names no time-out for a child that never ends.
5. Place: s.II B 3 d, s.III A, s.III C c "Broadcast".

**Mechanism 3: a lost worker's task is re-queued and picked up by another (the change of worker).**
1. Steps and law. New processes are scheduled as task messages in RabbitMQ. "AiiDA uses persistent messages, which are
   persisted to disk such that they survive intentional or unintentional restarts of the machine. As such, a job is
   guaranteed to never be lost once delivered from the client to the broker." "RabbitMQ expects acknowledgements for
   tasks that have been completed. If it loses connection with the worker, it automatically requeues the task again,
   until completion is acknowledged." Liveness is by heartbeats: "upon missing two consecutive responses, RabbitMQ
   assumes the worker to be dead and triggers the rescheduling mechanism"; the messaging runs on its own thread so a
   busy worker still answers heartbeats. The worker that takes the re-queued task continues the process "from the last
   clean state" (mechanism 1's checkpoint). A daemon (Circus) restarts crashed runners and can add runners.
2. Sizes: two missed heartbeats declare death (the interval is not given); PostgreSQL's default of 100 connections
   bounds the number of workers ("The hard limit is reached when the number of workers equals the maximum number of
   database connections"); total concurrent processes = workers x slots per worker (Fig. 5).
3. Depends on: persistence of both the queue message (broker) and the process state (database); acknowledgement only on
   completion; a process that can be rebuilt from its checkpoint by any worker.
4. Cannot: the step under way when the worker died is run again; the guarantee covers a message once it reached the
   broker, not before.
5. Place: s.III C a "Task queues"; s.III A 1 "The daemon"; s.III B 1.

**Mechanism 4: retries with exponential back-off, then pause for a person, never a cascade of failures.**
1. Steps and law. Each remote ("transport") task of a calculation job (upload, submit, update, retrieve; parse is
   local) is wrapped in an "exponential-back-off-retry" co-routine: on any exception it reschedules the same operation,
   "each time doubling the initial waiting interval", up to a maximum count, "after which the parent process ... is
   paused". A paused process can be resumed after the outside cause is fixed or killed if the fault is its own.
   Reason given: without it, a lost network would make "all of the calculation jobs ... except and, in a big cascade,
   all their parent processes too, resulting in a substantial loss of work".
2. Sizes: initial interval and maximum retries are configurable per kind of transport task; values not given.
   "In our experience, many problems are automatically resolved" (no figure).
3. Depends on: faults that are mostly temporary; a person who looks at paused processes.
4. Cannot: tell a temporary from a permanent fault before the retries run out.
5. Place: s.II B 4 a "Error handling and robustness", Fig. 3.

**Mechanism 5: one connection and one status query shared by many jobs (transport queue, bundled updates).**
1. Steps and law. Remote machines limit connections per client ("Exceeding said limit can lead the client to be banned
   entirely"). Each worker keeps one transport queue: jobs request a transport; the worker "opens a single connection
   ... and distributes the transport to the processes that requested it", at most once per safe-interval. Status
   queries are bundled the same way: jobs register with the worker's job manager, which "issues a single scheduler
   update for the job identifiers that have registered".
2. Sizes: safe-interval configurable, not given. 
3. Depends on: many jobs on one remote resource per worker.
4. Cannot: "each worker maintains its own transport queue and there is no communication between those queues", so
   the interval holds per worker only; across workers it is kept only on average by setting it from the number of
   workers.
5. Place: s.II B 4 b "Transport queue", c "Bundling scheduler update requests".

**Mechanism 6: declared ports, exit codes and the extended state machine.** Each process declares typed input and
output ports (validators, defaults, required) and its known failure modes as exit codes (integer, label, message);
zero is success. A process is a finite-state machine (Created, Running, Waiting, Finished, Excepted, Killed) with hooks
on entering, entered and exiting each state, used to save the checkpoint and broadcast the change; an exception
reaching the process level moves it to Excepted with its stack trace. Wrapping chains copy a child's ports
(`expose_inputs`). Provenance is guaranteed only for database-storable inputs; a `non_db` port deliberately breaks it.
Place: s.II A 1 to 3, s.II B 3 f, g, s.III B, Figs. 6, 7.

## A5. RADICAL-Pilot (Merzky, Turilli, Maldonado, Santcroos, Jha, arXiv 1512.08194v4, 2018; a pilot system on Cray supercomputers)

Text: old `A\radical-pilot\text.txt` (56,999 bytes; figure axes interleaved with prose). Level: builders' paper with
measurements. Read: whole, references included (second reading successor, session redo-read-kit-2, Fable).

**Mechanism 1: the pilot, a placeholder job that binds tasks late (multi-level scheduling).**
1. Steps and law. The system submits a placeholder job (a pilot) to the machine's own batch scheduler; "once active,
   each pilot accepts and executes tasks directly submitted to it by the application". So the machine's scheduler
   decides once, for the pilot, and the application schedules its tasks itself on the cores the pilot holds: "pilot
   systems decouple workload specification, resource selection, and task execution via job placeholders and
   late-binding". The UnitManager "can perform early binding (schedule to any known pilot) or late binding (delay
   scheduling until pilots become active)"; either way the active pilot's Agent pulls its units from a queue held in
   a database. A pilot has 4 states (NEW, PM_LAUNCH, P_ACTIVE, DONE); a unit has 9, spread over the UnitManager, the
   database and the Agent (scheduling to an Agent, staging in, scheduling on cores, executing, staging out). "The
   state transitions ... are sequential, and every transition can fail or be canceled."
2. Sizes: abstract: "capable of spawning more than 100 tasks/second and supports the steady-state execution of up
   to 16K concurrent tasks"; the largest runs, with the ORTE launch method on Titan: "16384 multi-core units on more
   than 130000 cores". The native launcher (ALPS) allows 1,000 concurrent applications per batch job by default and
   short tasks strain it, "effectively limiting the throughput of concurrent executions to around 100 applications",
   one task per node; the ssh-based mode allows no more than 8 concurrent units per node.
3. Depends on: a launch method that starts many tasks inside one batch job without going back to the machine's
   launcher (a persistent ORTE virtual machine: "a single ALPS interaction, after which all the tasks are executed
   independent of ALPS"); a database reachable from the user's workstation and from the machine (ssh tunnels).
4. Cannot: the text gives no recovery of a failed unit; applications linked against the Cray MPI libraries could not
   be run; one launch process per task (ORTE-CLI) met "network socket race conditions and system resource limits above
   16000 concurrent tasks".
5. Place: s.1, s.3.1 to 3.3, s.4.1 to 4.3, Figs. 1, 4.

**Mechanism 2: the Agent as a pipeline of components, each measured alone and then together.**
1. Steps and law. Every unit passes input staging, scheduling, execution and output staging; Stager and Executer
   components may have several instances, placed on service or compute nodes and joined by message bridges; there is
   "exactly one Scheduler component per Agent". Two kinds of measurement. A microbenchmark clones one unit 10,000
   times as it enters the component under test, so the component runs under real load with no other component
   competing: it "measures the performance upper bound of a component implementation". An integrated run adds
   "the performance cost of communication among components", competition for shared resources (the file system) and
   limits outside the Agent. Metrics per component: throughput (units handled per second) and concurrency (units
   handled at one time); for the whole: time to execution (TTX) and resource utilisation (share of core-time spent on
   the workload, on the system's own code, or idle). The component with the lowest upper bound is "the
   rate-determining factor".
2. Sizes (Blue Waters). Scheduler, allocating only: throughput depends on pilot size and "declines as more units
   are scheduled", because "the fewer free cores remain, the more work needs to be done by the scheduling algorithm
   to find a suitable set of cores"; 8,192 units scheduled in about 90 s, starting at 150 units/s and settling at
   about 50 units/s. Scheduler in steady state (allocating and freeing): both operations "contend the lock on the
   Scheduler data structure", which "considerably reduces the performance". Executer with the library launch method,
   one instance: mean (std. dev.) 48.2 (10.2), 42.6 (7.1), 39.1 (9.8) units/s for growing pilots, "around 33 units/s
   for larger pilots"; it scales "with up to 4 instances per node. Adding more instances does not increase the
   performance further". With the command-line launch method throughput grows only with one Executer per dedicated
   node ("an upper-bound due to interaction with the OS"). The profiler's own cost: 144.7 ± 19.2 s with profiling,
   157.1 ± 8.3 s without, "statistically insignificant".
3. Depends on: each state transition recorded as a time-stamped event; the task's own code being irrelevant to the
   measurement ("While the unit is executing, the Executer ... will not interact with the unit").
4. Cannot: a microbenchmark cannot show the cost of communication between components or of shared resources.
5. Place: s.3.4, s.5 (opening), s.5.1, s.5.4, Figs. 6 to 8.

**Mechanism 3: generations, and what limits utilisation as the pilot grows.**
1. Steps and law. When the pilot has fewer cores than the workload needs, tasks run in groups, one after another:
   "generations". Theoretical minimum TTX = generations x task duration at 100 % utilisation (128 one-core tasks of
   10 minutes on 64 cores: 2 generations, 20 minutes). Idle cores arise where one generation ends and the next
   starts and in the last generation: in the strong-scaling runs overhead and idling were "inversely proportional to
   the number of generations: the more generations, the less overhead and idling", because "when tasks of one
   generation terminate, those of the following generation immediately starts executing".
2. Sizes. Integrated runs, 2,048 to 16,384 cores, 3 generations of one-core units of 64, 128 and 256 s: the first
   generation reaches full concurrency (8,192 units started in about 100 s); "once the first generation of units
   begins to finish execution, the scheduler enters a different mode of operation where scheduling and unscheduling
   threads compete", and the Agent "is no longer able to maintain full concurrency", "independent of pilot size and
   number of units". Weak scaling on Titan (32-core tasks of 15 minutes, 32 tasks on 1,056 cores up to 4,096 on
   131,104): utilisation about constant from 1,024 to 4,096 cores and falling above 8,192: "RP Agent does not weak
   scale with pilot larger than 8192 cores", attributed to the Scheduler. Strong scaling: 16,384 units on 65,568,
   32,800 and 16,416 cores. About 25 million core-hours for both experiments. Against the theoretical optimum, the
   ORTE methods stay near it while the native launchers' TTX grows "somewhat linearly after around 50 nodes" (3 to
   768 one-node units, pilots of 1 to 256 nodes).
3. The repair measured: a special-purpose scheduler for homogeneous tasks. At the first unit it "divides the total
   set of cores into partitions which are all of the same size as the number of cores required by the first unit", so
   "partition lookup and assignment can be performed in constant time", with no search (Fig. 12: the standard
   scheduler's time grows to several hundred seconds over 4,000 tasks; the special one stays far below). Lock
   contention falls because the lock is held for less time.
4. Depends on: for the repair, all tasks the same size. Cannot: the general scheduler keeps a large pilot full; even
   the special one is still limited "when the scheduling and unscheduling processes compete". Planned, not built:
   lock-free specialised schedulers; "partition the pilot resources and operate multiple agents in parallel on these
   partitions"; "aggregate units depending on their application provenance and duration".
5. Place: s.5 (the paragraph on generations), s.5.2, s.5.3, s.5.4, s.6, Figs. 9 to 12.

## A6. Middleware building blocks for workflow systems (Turilli, Balasubramanian, Merzky, Paraskevakos, Jha, arXiv 1903.10057v2, 2019)

Text: old `A\rp-blocks\text.txt` (52,594 bytes). Level: builders' paper (a design position, no measurements). Read:
whole, references included.

**Mechanism 1: a system built as a block: named entities, with explicit state, event and error models.**
1. Steps and law. "Each building block has a set of entities, a set of functionalities that operate on these
   entities, and a set of states, events and errors for each entity." Required of a block: a stable input and output
   interface that separates computing from composing; conversion layers between representations of one kind of
   entity; modules that work on the entities. Four principles: self-sufficiency (functions limited "exclusively to
   its entities"), interoperability (several encodings of one entity accepted), composability (blocks "communicate
   information about the states, events and errors of their entities, enabling the coordination of their
   functionalities"; coordination "cannot be assumed to happen implicitly but has to be codified on the base of an
   explicit model of the entities' states"), extensibility. "The order of the state is guaranteed by the
   implementation (e.g., a task cannot be executed before being scheduled and scheduled before being bound to a
   resource) while events are unordered but always contained within two defined states. Errors are always associated
   to an entity, state and event. Communication is decoupled from coordination."
2. Sizes: none; the paper is "without a quantitative analysis of its benefits". One count: a public list of "in
   excess of 230 purported workflow systems".
3. Depends on: entities general enough that every instance reduces "to a unique abstract representation"; semantic
   agreement on the shared entity between the systems joined (the task, in every case study).
4. Cannot, as the authors state: it "increases design and implementation effort, making unfeasible an unstructured
   but rapid development approach"; joining independently built systems means "sharing responsibility of software
   reliability across multiple stakeholders"; no account of where it beats other approaches, nor of "the design,
   granularity and provision of building blocks".
5. Place: s.III, s.VI.

**Mechanism 2: four layers, each with its own entity.**
1. Steps and law. L4 workflow and application description (entity: the workflow); L3 workload management: "a set
   of tasks that can be executed concurrently", with (i) choice of resources, (ii) partition of the workload over
   them, (iii) binding of tasks to resources; L2 task execution runtime: "a passive recipient of tasks from L3" that
   acquires the resources, schedules and executes; L1 resource access (entity: the job). In the ensemble toolkit a
   workflow is a set of pipelines, a pipeline a sequence of stages, a stage a set of tasks: "the tasks of a stage
   execute concurrently, tasks of different stages of the same pipeline execute sequentially, and pipelines execute
   concurrently"; pipelines and tasks may change at run time. The runtime gives "full task isolation" and is
   "agnostic of the operations performed by each executable".
2. Sizes: none.
3. Depends on: a task that is a self-contained executable with declared arguments, kind of parallelism, processing
   units, memory and data staging.
4. Cannot: no block for data storage, provenance or archiving; the pilot system still needs one particular access
   layer ("composability is partially designed and implemented").
5. Place: s.IV, Figs. 1, 2.

**Mechanism 3: joining systems that were not designed to be joined, through the shared entity.** Four cases, each
needing "translation layers and glue interfaces" and "no refactoring ... within the systems": a workflow language's
runtime streams task descriptions to the pilot system through files on a local file system, and a workload manager
"derives the size and duration of the pilots from the task requirements"; late binding of tasks to pilots and of
pilots to machines let the time to completion follow "the shortest queue time among all the target resources"; a
high-energy-physics job broker uses the pilot system through a REST interface where the pilot "behaves like a
resource queue"; the pilot starts, runs and shuts down a Hadoop or Spark cluster inside its allocation; four
domain-specific systems (simulation-analysis loops, replica exchange, free-energy pipelines, image analysis) sit on
the ensemble toolkit. Process facts the authors report: written use cases and requirement specifications, a shared
issue tracker and weekly meetings of the lead developers were needed. No sizes. Place: s.V A to D, s.VI, Figs. 3 to 5.

## A13. Ray (Moritz, Nishihara, Wang, Tumanov, Liaw, Liang, Elibol, Yang, Paul, Jordan, Stoica, arXiv 1712.05889v2, OSDI 2018)

Text: old `A\ray\text.txt` (82,616 bytes). Level: builders' paper with measurements. Read: whole, references included.

**Mechanism 1: stateless tasks and stateful actors in one dynamic task graph.**
1. Steps and law. A task is "the execution of a remote function on a stateless worker"; calling it returns a future at
   once, and futures "can be ... passed as arguments into other remote functions without waiting for their result".
   "Remote functions operate on immutable objects and are expected to be stateless and side-effect free: their
   outputs are determined solely by their inputs. This implies idempotence, which simplifies fault tolerance through
   function re-execution on failure." An actor is "a stateful computation" whose methods "are executed serially",
   each depending "on the state resulting from the previous method execution"; its handle can be passed on. The graph
   has data objects and tasks as nodes and three kinds of edge: data edges, control edges (a task that invokes
   another), and stateful edges ("If method Mj is called right after method Mi on the same actor, then we add a
   stateful edge from Mi to Mj"), so an actor's calls form a chain. The authors' table of the trade: tasks give
   "fine-grained load balancing", "support for object locality", "high overhead for small updates", "efficient
   failure handling"; actors give "coarse-grained load balancing", "poor locality support", "low overhead for small
   updates", "overhead from checkpointing". Three additions: `wait` (the first k results or a time-out, for tasks
   of unlike duration), declared resource needs per task, and nested remote functions. The actor was added "to
   accommodate third-party simulators and amortize the overhead of expensive initializations".
2. Sizes. Tasks placed without regard to where their data is (as actor methods are) "suffer 1-2 orders of magnitude
   latency increase at 10-100MB input data sizes" (1,000 tasks, two nodes). Simulation steps per second, rounds with
   a global barrier (3n runs on n cores in 3 rounds) against asynchronous tasks gathered as they finish: 22.6K
   against 22.3K on 1 CPU, 208K against 290K on 16, 2.16M against 4.03M on 256: "up to 1.8x throughput". One
   learning algorithm scaled to 8,192 cores, "doubling the cores available yields an average completion time
   speedup of 1.6x"; the special-purpose system "fails to complete at 2048 cores, where the work in the system
   exceeds the processing capacity of the application driver", which Ray avoided with "an aggregation tree of
   actors" (median 3.7 minutes against the best published 10). Declaring resources per task let CPU-only tasks run
   on cheaper machines: cost down "by a factor of 4.5", and 18 times with pre-emptible machines made usable by
   fault tolerance.
3. Depends on: functions that are deterministic on immutable inputs; every actor method call logged.
4. Cannot: "Actors, once placed, are unable to move their computation to large remote objects"; the system lacks
   "straggler mitigation, query optimization"; "we must make scheduling decisions without full knowledge of the
   computation graph".
5. Place: s.3.1 (Table 2), s.3.2 (Fig. 4), s.5.1 (Fig. 8a), s.5.2.3 (Table 4), s.5.3, s.7.

**Mechanism 2: all control state in one replicated store; every other component stateless.**
1. Steps and law. The global control store is "a key-value store with pub-sub functionality", sharded for scale,
   each shard chain-replicated. It holds the object table, the task table (the lineage), the function table and event
   logs. "It enables every component in the system to be stateless ... on failure, components simply restart and read
   the lineage from the GCS." Object locations and sizes are kept there and not in the scheduler, "fully decoupling
   task dispatch from task scheduling", because "involving the scheduler in each object transfer is prohibitively
   expensive". A waiting reader registers a callback on a table entry and is notified when it appears.
2. Sizes: a chain member killed and replaced: "maximum client-observed latency is under 30ms" (keys 25 bytes, values
   512 bytes). The store's memory "grows linearly with the number of tasks tracked": with 50 million empty tasks and no
   flushing the system stalled; with periodic flushing to disk the footprint is capped.
3. Depends on: more shards or scheduler replicas added when one becomes the bottleneck; single-key operations.
4. Cannot: "storing lineage for each task requires the implementation of garbage collection policies to bound storage
   costs", still being built.
5. Place: s.4.2.1, s.4.2.4, s.5.1 (Fig. 10), s.7.

**Mechanism 3: the bottom-up scheduler (local first, global only on overflow).**
1. Steps and law. A task is submitted to its own node's local scheduler, which runs it locally "unless the node is
   overloaded (i.e., its local task queue exceeds a predefined threshold), or it cannot satisfy a task's
   requirements"; only then is it forwarded to a global scheduler. The global scheduler takes the nodes with enough
   of the requested resources and picks the one with the lowest estimated waiting time = (queue length at the node x
   average task execution time) + (total size of the task's remote inputs / average transfer bandwidth); queue
   lengths and free resources come by heartbeat, input locations and sizes from the control store, the two averages
   by "simple exponential averaging". Global schedulers can be replicated; all share the store.
2. Sizes: with empty tasks, "near-perfect linearity": over 1 million tasks per second at 60 nodes, "beyond 1.8
   million tasks per second at 100 nodes", 100 million tasks in 54 s. The need computed by the authors: 5 ms one-core
   tasks on 200 nodes of 32 cores = 1.28 million tasks per second. Centralised schedulers decide "at latencies in the
   tens of ms". A ring all-reduce over 16 nodes took 200 ms for 100 MB and 1,200 ms for 1 GB; adding "just a few ms
   of extra latency" per task made it "nearly 2x" slower; its task count "scales quadratically with the number of
   participants". Cited for comparison: a central scheduler at 3k tasks per second on 512 cores.
3. Depends on: most tasks being schedulable where they are created.
4. Cannot, as stated: "many realistic workloads may exhibit more limited scalability due to object dependencies and
   inherent limits to application parallelism".
5. Place: s.4.2.2 (Fig. 6), s.5.1 (Figs. 8b, 12), s.6 "Dynamic task graphs".

**Mechanism 4: lost results rebuilt by replaying lineage; actors replayed from a checkpoint.**
1. Steps and law. Objects are immutable and kept in memory in a per-node shared store (inputs are copied to the
   local store before a task runs; least recently used objects go to disk). "In the case of node failure, Ray
   recovers any needed objects through lineage re-execution." For an actor the stateful edges are the lineage: the
   chain of method calls is replayed; "user-defined checkpoint functions ... bound the reconstruction time".
   Semantics claimed: "transparent fault tolerance and exactly-once semantics, as each method call is logged in the
   GCS and both arguments and results are immutable".
2. Sizes: chains of 100 ms tasks with nodes removed at 25, 50 and 100 s: "per-node throughput remains stable". Two
   of 10 nodes killed: 400 of 2,000 actors rebuilt on the rest in about 70 s; with checkpoints "only 500 methods"
   were re-executed "versus 10k re-executions without checkpointing". Object store: over 15 GB/s write throughput
   for large objects, 18K operations per second for small ones (one client, 16 cores).
3. Depends on: deterministic replay; arguments and results never changed in place.
4. Cannot: an object must fit on one node; an actor's replay costs every call since its last checkpoint (future
   work: "allowing users to annotate methods that do not mutate state").
5. Place: s.4.2.3, s.5.1 "Recovering from task failures", "Recovering from actor failures" (Fig. 11), s.6 "Actor
   systems", s.7 "Fault tolerance".

## A14. Dask futures and actors (the Dask documentation page "Futures")

Text: old `A\dask-futures\text.txt` (106,890 bytes, 2,651 lines). Level: system documentation. Read: lines 1 to 800
(all the prose and the function reference); the class reference of `Client` and `Future` from line 800 on not read.

**Mechanism 1: futures held by reference; work exists only while someone holds its future.**
1. Steps and law. `submit` returns a future at once; futures can be inputs of later calls, and "once all input
   futures have completed, they will be moved onto a single worker (if necessary), and then the computation that
   depends on them will be started". A result "stays in the remote thread/process/worker until you ask for it back
   explicitly". "Dask will only compute and hold onto results for which there are active futures. In this way, your
   local variables define what is active in Dask. When a future is garbage collected ... Dask will feel free to
   delete that data or stop ongoing computations that were trying to produce it." `fire_and_forget` asks for a task
   to "run at least once, even if we release the futures" (useful only for side effects: the result is not kept).
   Failure travels down the graph: "All futures that depend on an erred future also err with the same exception."
   `as_completed` yields futures in completion order, in batches if asked, and accepts new futures while it is
   being iterated.
2. Sizes: "each task comes with about 1ms of overhead".
3. Depends on: a client that tracks state (the second-generation distributed scheduler).
4. Cannot: keep a result nobody references.
5. Place: "Submit Tasks", "References, Cancellation, and Exceptions", "Waiting on Futures", "Fire and Forget".

**Mechanism 2: tasks that start tasks, and leaving the worker's thread pool while waiting.**
1. Steps and law. A task gets its own client and submits more tasks. "Each running task takes up a single thread,
   and so if you launch many tasks that launch other tasks, then it is possible to deadlock the system." `secede`
   moves the waiting task out of the pool, which "opens up a new scheduling slot and a new thread for a new task";
   `rejoin` "will block until a new slot opens up in the executor. The next thread to finish a task will leave the
   pool to allow this one to join", which "stops too many threads from being active at once".
2. Sizes: none. 3. Depends on: a fixed pool of slots per worker. 4. Cannot: without `secede`, nested waiting can
   deadlock. 5. Place: "Submit Tasks from Tasks", the entries `secede`, `rejoin`.

**Mechanism 3: actors: state held on one worker, called without the scheduler.**
1. Steps and law. "Actors allow workers to manage rapidly changing state without coordinating with the central
   scheduler." An actor is a class instance submitted to a worker; method calls return actor futures that "interact
   only with the worker holding the Actor".
2. Sizes: "worker-to-worker roundtrip latency is around 1ms".
3. Depends on: the worker that holds it staying alive.
4. Cannot, as stated: "The scheduler is unaware of actors and so they don't benefit from diagnostics, load
   balancing, or resilience. Once an actor is running on a worker it is forever tied to that worker. If that worker
   becomes overburdened or dies, then there is no opportunity to recover the workload." "High-performing, but not
   resilient."
5. Place: "Actors".

**Mechanism 4: coordination objects mediated by the central scheduler.** Queue, global Variable (one value), Lock
(by name or passed), Event (any client sets or clears; every waiter is notified), Semaphore with a number of leases.
"Queues are mediated by the central scheduler, and so they are not ideal for sending large amounts of data
(everything you send will be routed through a central point)": the rule given is to scatter the data and send its
future. "These features are rarely necessary for common use." Place: "Coordination Primitives".

## A7. Parsl (Babuji, Woodard, Li, Katz, Clifford, Kumar, Lacinski, Chard, Wozniak, Foster, Wilde, Chard, arXiv 1905.02158v2, HPDC 2019)

Text: old `A\parsl\text.txt` (70,739 bytes). Level: builders' paper with measurements. Read: whole, references
included. Its user guide pages (A4) follow below.

**Mechanism 1: pure functions marked as apps, joined by futures into a graph that grows while it runs.**
1. Steps and law. A decorated function ("app"), when called, registers a task and returns a future. "To guarantee
   safety in a concurrent setting, Parsl Apps must be pure functions, acting only on their input arguments"; inputs
   "should be treated as immutable"; global variables cannot carry information: "a price paid to allow for easy
   movement of tasks among execution resources". "Futures are the only synchronization primitive." Passing futures
   as arguments states the dependencies. The kernel that holds the graph encodes each edge as a callback on the
   future, so it is event-driven: "the execution time complexity of a task graph with n tasks and e edges is
   O(n + e)". Two advantages given for a dynamic graph: "the execution of tasks may start as soon as the first task
   is identified", and tasks may create tasks. A failed or timed-out task is resubmitted up to the retry count. With
   memoisation or checkpointing on, the key is "the function name, body hash, and arguments"; state is checkpointed
   "whenever a task completes".
2. Sizes: launching a task and triggering an edge each cost "a small fixed cost" (no figure).
3. Depends on: purity and explicit inputs and outputs; serialisable arguments.
4. Cannot: "Parsl provides fault-tolerance at the level of programs rather than Apps" (nothing inside a task is
   saved); with ordinary code around the apps, "reasoning about the program as a whole can be harder (affecting the
   correctness of checkpointing and retries, for example)"; memoisation "is rarely useful for non-deterministic apps".
5. Place: s.2.2, s.3.1 to 3.4, s.3.7, s.4.1, s.4.6.

**Mechanism 2: three executors, each for one range of task length and machine size.**
1. Steps and law. High-throughput executor (a pilot-job model): one manager per node starts the workers, "advertises
   available capacity, and receives batches of tasks from the interchange", sending results back in batches; "uses
   configurable batching and prefetching of tasks to minimize communication overheads"; the interchange matches
   tasks to managers with capacity "using a randomized selection method"; heartbeats both ways: a manager that loses
   the interchange exits at once "to avoid resource wastage"; on a lost manager with outstanding tasks an exception
   goes up so that the kernel can scale and retry. Extreme-scale executor: workers under MPI, managers speaking for
   them (hierarchical distribution). Low-latency executor: the interchange "does not do any task tracking, and simply
   acts as a relay", workers connect to it directly (one hop less each way), on a fixed set of machines.
2. Sizes. Latency per task (1,000 tasks one after another, two nodes): low-latency 3.47 ms (2.43 ms above a local
   thread pool), high-throughput 6.87 ms, extreme-scale 9.83 ms, against 11.72 ms and 16.19 ms for two other Python
   systems. Largest number of connected workers seen: 65,536 on 2,048 nodes and 262,144 on 8,192 nodes (both bounded
   by the allocation, not by an error); a system with one central scheduler reached 8,192 on 256 nodes, then
   "connection failures due to the fact that each worker must connect to the centralized scheduler"; a system on a
   central database 1,024 on 32 nodes. Highest throughput with empty tasks (50,000 tasks): 1,181 and 1,176 tasks/s;
   the central-scheduler system 2,617; the database system 4. Weak scaling (10 tasks per worker): completion time
   stops being constant at 32 workers (database system), 256, and 1,024 workers (the central-scheduler system and
   both Parsl executors). Authors' guide: low-latency up to 10 nodes; high-throughput up to 1,000 nodes with task
   duration in seconds over number of nodes at about 0.01 (10 nodes: tasks of 0.1 s); extreme-scale above 1,000
   nodes with tasks of about a minute (the inequality signs are lost in the extracted text). Design target of the
   high-throughput executor: "up to 2000 nodes, millions of sub-second tasks".
3. Depends on: results "specific to Blue Waters, one core per worker, and using default configuration".
4. Cannot: under MPI "job and node failures can result in the loss of the entire MPI application" (advice: "break
   their allocation into several smaller MPI worker pools"); in the low-latency executor "failures such as worker
   loss cannot be detected".
5. Place: s.4.3.1 to 4.3.3, s.5.1 to 5.3, Table 2, Fig. 7.

**Mechanism 3: blocks and elasticity.**
1. Steps and law. A block is "the most basic unit of resources to be acquired from a provider": one allocation
   request on a cluster, one API request on a cloud. "Any scaling in/out must occur in units of blocks." A strategy
   module "tracks outstanding tasks and available capacity on connected executors" and adds or releases blocks; a
   parallelism parameter says "how aggressively the resources should grow and shrink in response to waiting tasks".
   The trade as stated: "reserving sufficient resources for the widest parallelism will result in underutilization
   during periods of lower load; conversely, reserving minimal resources for the thinnest parallelism will lead to
   optimal utilization but also extended execution time".
2. Sizes: a four-stage workflow (20 tasks, 1, 20, 1; tasks of 100 s or 50 s). Without elasticity: utilisation
   68.15 %, makespan 301 s. With: 84.28 %, 331 s. "Utilization is increased by 23.6% at the expense of a 9.9% increase
   in makespan."
3. Depends on: blocks that arrive quickly. 4. Cannot: "in an HPC setting, elasticity may be complicated by queue
   delays". 5. Place: s.3.6, s.4.2.3, s.4.4, s.5.4, Figs. 5, 6.

**Mechanism 4: a file transfer is a task in the graph.** A remote file passed to an app makes the data manager add
"a dynamic data dependency" between the app and a new transfer task; with a third-party transfer service the manager
runs the transfer itself, "which allows the deferment of resource provisioning until the data has been staged".
Place: s.4.5.

## A4. Parsl user guide (thirteen pages of the current documentation: overview, configuration, executors, providers, elasticity, futures, memoisation and checkpointing, data staging)

Text: new `A-labsched\parsl\*.rst` (80,584 bytes in 13 files; no separate page on blocks exists). Level: system
documentation. Read: all thirteen whole.

**Mechanism 1: what a task can see (the three environments).**
1. Steps and law. "A Parsl app is executed in a distinct environment that only has access to local variables
   associated with the app function" (every executor except the local thread pool): modules must be imported inside
   the app and values passed as arguments. The guide's table: with the thread pool, tasks share memory and file
   system with the parent; with any other executor they share no memory, share a file system only "if tasks are
   executed on the same node or with access to the same file system", and all reach the same network services.
   Calling an app never blocks; "the calling program will only block (wait) when it is explicitly told to do so".
   The guide's distinction: "Two activities are concurrent if they can execute at the same time. Two activities occur
   in parallel if they do run at the same time. If a Parsl program creates more tasks that there are available
   processors, not all concurrent activities may run in parallel."
2. Sizes: none. 3. Depends on: explicit parameter or file passing. 4. Cannot: use a global variable or an outer
   import inside an app (the page's example fails on every executor but the thread pool).
5. Place: `overview.rst`, "Parsl and Concurrency", "The Parsl Environment", "Environment Summary".

**Mechanism 2: the pilot model and elasticity by blocks, with the rule that sizes the pool.**
1. Steps and law. The standard executor "implements a pilot job model": the provider asks the machine's resource
   manager for nodes, a worker agent on each node "connects back to the main Parsl process", and tasks and results
   go over that connection. Advantages stated: "it avoids long job scheduler queue delays by acquiring one set of
   resources for the entire program and it allows for scheduling of many tasks on individual nodes". A provider has
   three actions (submit, status, cancel) and manages resources in blocks of `nodes_per_block` nodes. Workers per
   node = the minimum of `max_workers_per_node` and the counts that follow from cores per worker and memory per
   worker. Pool size: `min_blocks`, `init_blocks`, `max_blocks`, and `parallelism`, "the ratio of the number of
   workers available to the number of tasks running or ready to run", between 0 and 1. At 1 (default):
   `blocks = min(max_blocks, ceil(num_tasks / (workers_per_node * nodes_per_block)))`. At 0:
   `blocks = min_blocks if active_tasks == 0 else max(min_blocks, 1)`. At 0.5: "one worker for every two tasks in
   queue". "The default for most Providers is to request a single block of workers at the beginning and only request
   another block if the current one expires."
2. Sizes (the guide's worked case): 2 workers per block and parallelism 0.5: "a new block will be requested for
   every 4 tasks"; the second block is requested when the fifth task is submitted. Example configuration: 7,168
   workers (128 nodes x 56) in one block.
3. Depends on: workers able to reach the main process over the network.
4. Cannot: the page gives no rule for when a block is released.
5. Place: `overview.rst` "Parsl and Execution"; `configuration_providers_providers.rst`;
   `configuration_providers_elasticity.rst`; `configuration_executors_htex.rst` "Defining Workers Per Node";
   `configuration_config.rst`.

**Mechanism 3: reuse of results: app caching within a run, checkpoints across runs.**
1. Steps and law. App caching (off by default, per app) reuses "results and exceptions within the same run";
   checkpointing "will store results (but not exceptions) on the filesystem and reuse those results in later runs"
   and needs caching on. Equivalence of apps is by name: "if two apps have the same name, then they are equivalent
   ... Changes inside the app, or by functions called by an app will not invalidate cached values" (the 2019 paper,
   A7, gave a hash of the function body as part of the key; this page gives the name). Equivalence of invocations:
   "hashing the input arguments"; only "data types for which a deterministic hash can be computed" (others raise an
   exception at the call; a hook registers new types); `ignore_for_cache` names arguments left out of the key (a log
   file name, say). Checkpoints are incremental ("each checkpoint file contains all results that have been updated
   since the last checkpoint"; "the most recent entry will be used"). Four modes: `task_exit` ("each time an app
   completes or fails (after retries if enabled)"), `periodic` (an interval), `dfk_exit` (at program exit), `manual`.
2. Sizes: none; the overhead of caching with many short tasks "has not been quantified".
3. Depends on: deterministic apps; hashable arguments.
4. Cannot, as the page's caveats state. Determinism: "caching an app that returns a random number will result in
   every invocation returning the same result". Timing: "If several identical calls to an app are made concurrently
   having not yet cached a result, many instances of the app will be launched." `dfk_exit` still loses results "if
   the program is terminated abruptly (machine failure, SIGKILL, etc.)". The modes other than `task_exit` keep task
   information in memory until the checkpoint and "can interfere with garbage collection".
5. Place: `workflows_checkpoints.rst`, all sections.

**Mechanism 4: a file as a future; staging inside the task or as its own task.** An app that writes files returns a
DataFuture per output; a dependent app "will not begin execution until the DataFuture is completed". A failed
dependency fails the dependents with a `DependencyError`. Staging "either occurs with the executing task (in-task
staging) or as a separate task (separate task staging)": the first is a wrapper on the machine where the task runs,
and "the staging tasks are less visible to Parsl"; the second "inserts a new Parsl task in the graph". The HTTP and
FTP providers "cannot be used to stage out output files". Place: `workflows_futures.rst`; `advanced_data.rst`
"Staging providers" and after.

**Mechanism 5: pinning workers to hardware; several executors in one program.** CPU affinity by strategy (`block`,
`block-reverse`, `alternating`, chosen by the cache hierarchy) or explicit lists ("If a thread is not explicitly
assigned to a worker, it will be left idle"); one worker per accelerator, or several per GPU (4 GPUs x 8 = 32
workers, "in contiguous blocks"). Apps are routed to an executor by label; two cases given: "different resource
requirements between tasks" and "different scales between workflow stages" (a fan-out on a cluster, a fan-in on
fewer nodes). With the Work Queue executor "by default, Parsl only runs one app at a time on each worker node"; a
declared need (cores, memory, disk) lets it "run as many parallel instances as possible"; `autolabel` measures use
and sets the needs, `autocategory` does so per app. Environment packaging: "a noticeable delay the first time Work
Queue sees an app ... This packaged environment is cached". Scales stated, not measured: "thousands of workers"
(standard executor), "tens of thousands of cores" (Work Queue and TaskVine executors). Place:
`configuration_executors_htex.rst`, `configuration_executors_wqex.rst`, `configuration_executors_index.rst`,
`configuration_config.rst` "Multiple Executors".

## A8. Flux (Ahn, Bass, Chu, Garlick, Grondona, Herbein, Ingólfsson, Koning, Patki, Scogland, Springmeyer, Taufer; Lawrence Livermore, 2019)

Text: old `A\flux\text.txt` (69,285 bytes). Level: builders' paper with measurements and two production case
studies. Read: whole, references included.

**Mechanism 1: schedulers nested inside schedulers (fully hierarchical scheduling).**
1. Steps and law. An instance is a tree-shaped overlay network with service modules (heartbeat, remote execution, a
   key-value store) and a scheduling module with policy plug-ins. "A Flux instance can spawn one or more child Flux
   instances that can manage a subset of the parent's resources, and such a nesting can further recurse." "The
   parent Flux instance grants a subset of its jobs and resources to each child." The hierarchy can have any depth
   and width, "while avoiding the high communication overhead of other distributed schedulers (e.g., fully connected
   graphs of schedulers and all-to-all communications)": a child talks to its parent only. In the implementation
   measured, the shape is fixed and given by the user; each level gets equal resources; every job is still submitted
   to the root, which hands jobs down round-robin. Why the root is not the bottleneck, as argued: "the work required
   to map and send a job to a child scheduler is significantly less than the work required to schedule and launch a
   job"; the root "must only consider tens to hundreds of children, while a traditional scheduler must consider
   thousands of cores as well as all other jobs in the queue"; and distribution at the root overlaps in time with
   scheduling and launching at the leaves.
2. Sizes (32 nodes of 36 cores; each point three runs, minimum, median, maximum). Throughput = jobs ingested,
   scheduled and launched per second. One scheduler (depth 1) on a real ensemble of short simulations "plateaus at
   10 jobs/sec, artificially limiting the overall performance ... and creating idle resources". Depth 2 (one child
   per node) and depth 3 (one more per core) raise the peak "by an order of magnitude"; "with a job throughput of
   100 jobs/sec, the scheduler is no longer on the critical path of the workflow and the compute resources are 100%
   utilized". With jobs that exit at once (up to about a million jobs): 370 jobs/s at depth 2 and 760 jobs/s at
   depth 3, "a 23.5x and 48x increase" over depth 1. Context given: central schedulers "are capped at tens of
   jobs/sec"; on the laboratory's clusters "48.1% of jobs involved the submission of at least 100 identical jobs by
   the same user with 27.8% submitted within one minute of each other"; a machine of 1.6 million cores met failures
   at about 1,500 small jobs at once and reached "about 3-5K simultaneously executing jobs" after tuning; a library
   that packs small jobs into one large job launched about 1.5 million tasks in about 19 minutes (about 1,200 per
   second) but with no scheduling: "once a task completes, the resources remain idle until all other tasks have
   completed".
3. Depends on: jobs alike enough that equal shares and round-robin fit ("non-uniform assignments of resources are
   possible but require careful consideration when distributing jobs"); a lower-level manager that offers the
   standard process-management interface.
4. Cannot: the measured form has "a fixed size and shape"; no figure is given for unlike jobs.
5. Place: s.I, s.III A, s.IV (opening), s.IV A, s.V, Fig. 3, s.VII.

**Mechanism 2: each instance chooses its own policy and granularity (specialisation), shown on a production run.**
1. Steps and law. The owner of an instance picks the scheduling policy and its parameters. The cancer-research
   workflow (a large simulation coupled by a learned model to tens of thousands of small ones) used
   first-come-first-served with the queue depth set to one, "so that the scheduler does not have to look ahead for
   later jobs": "considering only a fewer jobs when making a decision of what to run, which would be inappropriate
   for a center-wide scheduler that must maintain fairness, but that provides significant performance benefits for
   this application". Resources were scheduled per CPU core and per GPU, not per node, so that nine jobs share a
   node; and "a child Flux instance was launched on every node and the eight jobs related to the four micro
   simulations running on each node are managed through this local instance", to cut what the top instance must
   schedule and hold. The workflow keeps a priority queue of candidate jobs, re-evaluated "when new resources
   become available", and "a small buffer of already setup simulations ... so available GPU resources can be
   utilized as soon as they become available".
2. Sizes: 4,000 nodes; "up to 36,000 simultaneous jobs"; at peak 16,000 GPUs and 176,000 CPU cores all in use;
   after a restart the machine is filled "in less than 1 hour"; over 116,000 small simulations chosen and run; 5.6
   million GPU hours.
3. Depends on: a workload whose owner may give up fairness between its own jobs.
4. Cannot: the look-ahead-free policy is stated to be wrong for a shared scheduler.
5. Place: s.II B, s.III B, s.IV B, s.VI A, Fig. 4.

**Mechanism 3: jobs coordinate through a key-value store and status events, not through files.**
1. Steps and law. "All of a job's metadata is stored in Flux's KVS, including the resources requested, the
   environment variables used, and the contents of stdout and stderr"; watcher callbacks let a workflow manager read
   a job's output "as it is being generated" and "detect job failures as they happen and take corrective actions,
   such as re-submitting". Status: subscribers get an update "whenever a job changes its state". The practice it
   replaces: "having jobs create an empty file whenever they start or complete", which tracks every job "at the cost
   of creating a large and unnecessary metadata load on the target file system" ("millions of job status files").
2. Sizes: in the second case study (36 jobs per node, work sized for eight minutes) scheduling and launch overhead
   "only account for less than 5 percent at 32 nodes"; the maximum time to create a job grows with node count, and
   the 32-node run "shows a number of jobs with large discrepancies from the average", cause not found.
3. Depends on: the instance's message overlay (publish-subscribe, request-reply, push-pull).
4. Cannot: explain the 32-node outliers ("more experiments will need to be performed").
5. Place: s.III C, s.IV C, s.VI B, Fig. 5.

**Mechanism 4: one interface on every machine.** Without a common layer, "porting m workflows to n environments
amounts to an m x n effort". An instance starts wherever the lower manager offers the process-management interface;
the port to a second, unlike machine needed three changes in Flux and "only minimal changes" in the workflow. Place:
s.III D, s.IV D, s.VI C.

## A3. HyperQueue (a task runtime for supercomputers from IT4Innovations; fifteen pages of its documentation)

Text: new `A-labsched\hyperqueue\*.md` (136,364 bytes in 15 files: jobs, arrays, failure, open jobs, job file,
multi-node, resources, CPU resources, architecture, server, worker, automatic allocation, FAQ, comparison with other
tools, Python dependencies). Level: system documentation. Read: all fifteen whole.

**Mechanism 1: one server, volatile workers, tasks balanced over whatever workers are connected.**
1. Steps and law. A long-lived server takes jobs (a job is "a collection of tasks (a task graph)"; a task is one
   execution of a program) and hands tasks to workers, which connect to it from compute nodes (never the other way
   round). "Workers are fully and dynamically controlled by server; you do not need to specify what tasks are
   executed on a particular worker or preconfigure it in any way." The scheduler is a work-stealing scheduler; some
   tasks are sent to a worker ahead of need. "HyperQueue workers are designed to be volatile": each knows its
   remaining lifetime (from its allocation). A task's time request is "the minimal remaining lifetime that a worker
   must have in order to start executing the task"; a task's time limit ends it as failed and "has no impact on
   scheduling". Worked case: most tasks take 10 minutes, some up to 30, which ones unknown: limit 35 minutes, request
   10, because starting on a worker that will end sooner "would only cause unnecessary lost computational
   resources". A drained worker "will not receive any new tasks, but tasks that are already running on it will be
   finished normally. Tasks that were sent to the worker in advance but have not started yet will be returned back to
   the server". When the server is lost a worker either stops at once or finishes what runs (`finish-running`).
   Priority is an ordinal number per task: the higher runs first.
2. Sizes: "the overhead of HQ is around 0.1 ms per task"; the server "consumes only ~0.3ms of CPU time every second
   per a thousand tasks executed"; "hundreds of thousands of tasks"; idle workers stop after 5 minutes by default.
3. Depends on: a network path from workers to the server; programs and paths present on every worker node.
4. Cannot: isolate users ("Multi-tenancy is out of the scope"); express dependencies between jobs ("only ... between
   tasks within a single job"); the drain state "does not survive a server restart", and automatic allocation "does
   not spawn a replacement for the capacity of a drained worker".
5. Place: `deployment_index.md`; `deployment_worker.md` "Draining workers", "Time limit", "Idle timeout", "Lost
   connection to the server"; `jobs_jobs.md` "Time management", "Priority"; `faq.md`.

**Mechanism 2: a task lost with its worker starts again from the beginning; counters stop the repeats.**
1. Steps and law. "Sometimes a worker might crash while it is executing some task. In that case the server will
   automatically reschedule that task to a different worker and the task will begin executing from the beginning."
   Each execution gets an instance id, larger for each later execution, so that the program and its output files can
   tell a restart from the first run. Crash limit: "When a worker is lost, then all running tasks on the worker are
   suspicious that they may cause the crash of the worker"; the server counts, per task, how often it was running
   when a worker was lost, and fails the task at the limit; the count does not rise when the worker stopped for a
   known reason (server stop, time limit reached). In an array a failed task does not stop the others unless
   `--max-fails X` is set: "once more tasks than X tasks fail, the rest of the job's tasks that were not completed yet
   will be aborted". Failed tasks alone are resubmitted by listing their ids. States of a task: Waiting, Running
   (back to Waiting if its worker crashes), Finished, Failed, Canceled, Aborted ("due to failure of a dependency or
   reaching fail limit"); the job's state is the first match of seven rules over its tasks' states. The server's own
   state survives through a journal: on restart "it will continue from the last point".
2. Sizes: crash limit 5 by default (`never-restart` and `unlimited` also allowed); a task's own error message is
   kept up to 2 KiB.
3. Depends on: tasks that may be run again from the start.
4. Cannot: resume a task part-way; after a server crash "the last few seconds of progress may be lost ... the task
   will be recomputed"; the journal "does not restore worker connections".
5. Place: `jobs_failure.md`; `jobs_jobs.md` "Task state", "Job state", "Crash limit"; `deployment_server.md`
   "Resuming stopped/crashed server".

**Mechanism 3: automatic allocation: the server asks the machine's batch system for workers as demand needs.**
1. Steps and law. An allocation queue holds the settings; the allocator "coordinates with the HyperQueue scheduler
   to figure out how many workers (and allocations) are needed to execute tasks that are currently waiting".
   Parameters: time limit of an allocation (required); backlog, the "maximum number of allocations that should be
   queued (waiting to be started) ... at any given time" (it "does not limit the number of running allocations");
   workers per allocation; a ceiling on all workers; minimal utilisation ("to avoid creating allocations if there is
   not enough computational demand", a share between 0.0 and 1.0 of one allocation's resources that the scheduler
   must expect to use); idle timeout. Until the first worker of a queue connects, its resources are not known
   exactly; the documented cases for a queue declared with 4 cores: waiting tasks that need 8 cores, no allocation;
   tasks that need 2 cores, "as many allocations are required"; tasks that need 2 cores and a GPU, "first submit a
   single allocation", then more only if the worker that connects has a GPU. A test allocation is submitted
   suspended and cancelled at once to check the settings. A start command runs "once per worker ... not ... for each
   task", and what it sets is inherited by the tasks.
2. Sizes: backlog default 1; workers per allocation default 1; idle timeout 5 minutes; a queue is paused "if 10
   allocations in a succession fail to be submitted or if 3 allocations that were submitted fail to start in a
   succession"; a worker in a one-hour allocation starts with "e.g. 59m 58s", so a one-hour time request never fits.
3. Depends on: the batch system's queue; resources declared "as precisely as possible".
4. Cannot: act through a large backlog without "potentially overloading the allocation manager" (warning given).
5. Place: `deployment_allocation.md` "Parameters", "Behavior", "Rate limits", "Automatic dry-run submission".

**Mechanism 4: resources as named logical pools; alternatives and weights.**
1. Steps and law. "Resources in HyperQueue exist on a purely logical level." An indexed pool is a set of
   identities (a GPU, a core), possibly in groups (sockets): "no individual resource from the indexed pool is
   allocated to more than a single task at any given time". A sum pool is an amount (memory): the sum over running
   tasks never exceeds it. A task asks for amounts, with a strategy over groups (`compact`, strict `compact!`,
   `tight`, `scatter`); pools can be coupled with weights so that cores and accelerators come from the same group.
   Fractions are allowed, and a fraction of an indexed resource "is always taken from a single index". A task may
   carry alternative requests ("4 cpus OR 1 cpus and 1 gpu"); "when a task is started exactly one configuration is
   chosen", the first defined having priority. Weights multiply a request's value; the documentation's table: a
   priority is ordinal and "can completely block lower-priority tasks"; a weight is cardinal and "never" blocks.
2. Sizes (worked cases): 6 units over 3 groups of 4: compact [3, 3], tight [4, 2], scatter [2, 2, 2]; two indices
   each 0.75 used: a request for 0.5 does not start although 0.5 is free in total; a worker with 16 cores and 4
   GPUs runs 4 tasks in the first alternative and 3 in the second; precision four decimal places; "keep unique
   weight values to a minimum (under 20)".
3. Depends on: the user keeping the logical resources true to the hardware.
4. Cannot: multi-node tasks are "in the experimental stage", each of their nodes "exclusively reserved".
5. Place: `jobs_resources.md`; `jobs_cresources.md`; `jobs_jobfile.md` "Resource variants"; `jobs_multinode.md`.

**Mechanism 5: jobs that stay open, arrays, and one stream for many outputs.** A job is normally closed (its tasks
created at once); an open job takes new tasks "as long as it is open", each scheduled "immediately"; it counts as
completed only "when all tasks have been completed and the job is closed". An array makes one task per integer,
per line of a file or per item of a JSON array, and is not bound by the batch system's limits on job arrays. Many
tasks each writing two output files "can be problematic especially on network-based shared filesystems"; the
answers given are to switch outputs off, remove them on success, or stream all into one file. Place:
`jobs_openjobs.md`, `jobs_arrays.md`, `jobs_jobs.md` "Automatic file cleanup".

**The authors' comparison (their own, called "opinionated", as of October 2024).** The recurring difference they
state: other systems make the user fix by hand how tasks are grouped into allocations (clustering modes, wrappers,
partitions, preconfigured queues or blocks), whereas here "tasks are automatically load balanced across all
available workers regardless of allocations and workers do not have to be preconfigured for specific tasks". On the
system with distributed scheduling they write that its scale needs "tasks submit new tasks from worker nodes
dynamically", so that "batch computing use-cases that simply want to execute a predetermined workflow might be
unable to achieve such high performance". Place: `other-tools.md`.
