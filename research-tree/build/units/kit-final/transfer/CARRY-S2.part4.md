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
