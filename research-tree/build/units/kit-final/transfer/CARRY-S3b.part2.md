---

## Part 2. A workflow engine with a kept record, in its code (X-095 aiida-core)

The two papers on this system are carried by S5b (S5b-10 to S5b-16) and its place among laboratory job software by S2.
The blocks below carry what the code adds: the order of acts, the defaults, and three places where the code differs
from the papers (S3b-19, S3b-21, S3b-26).

### S3b-18. Submitting writes the first checkpoint and then sends only an id; the worker rebuilds the work from the record
- From: `ACC-AR2` AR2-1 (X-095 `engine/daemon/worker.py` 24 to 88; `engine/runners.py` 63 to 98), AR2-2
  (`engine/runners.py` 176 to 215; `engine/processes/process.py` 284 to 308).
- In the field: to submit, the runner makes the process (which stores its record), saves a checkpoint, closes the
  instance in memory and sends `continue_process(pid, nowait=False, no_reply=True)`; the worker that receives the
  task rebuilds the process from the checkpoint. Law: none in numbers; an order of acts. The first checkpoint is the
  only one whose failure is fatal, since "The daemon loads a submitted process from that checkpoint". Conditions:
  what cannot be sent is refused before its record is stored, "so a rejected submit must fail beforehand"; a runner
  that submits through the broker has to have a persister (`assert not (broker_submit and persister is None)`). A
  worker is one runner on one event loop; on a stop signal it cancels every task on the loop. Sizes: one worker by
  default; a recursion limit of 3,000 set in each worker [all account].
- In the kit: a work order is an id; everything a worker needs is in the record before the order is sent. A rule the
  kit could follow: store the place's row, write its first state, and only then put its id on the queue; an order
  that will be refused is refused before anything is stored.
- Law carried: record, then first checkpoint (fatal if it fails), then the id. What becomes what: the process node,
  the ledger's row of a place; the checkpoint, the place's stored state. No counterpart at one border: a model cannot
  load by id, so between the worker process and the model the text itself travels; "only the id" holds between the
  dispatcher and the worker process [mine].
- Condition carried: met by v2's D92 (the worker holds nothing). Not known: nothing here.
- Size carried: none.
- Group: 8.
- Competes with, depends on: S2-7 (the central channel carries references, not values); S5b-10 (the record is written
  first); S3a-19. S3b-19 and S3b-20 depend on it.
- Opened: account only.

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

### S3b-20. Continuing a task is made safe to repeat: the record is read first
- From: `ACC-AR2` AR2-4 (X-095 `engine/processes/launcher.py` 23 to 142), AR2-21 (`engine/processes/control.py` 67 to
  104).
- In the field: before a worker rebuilds a process it loads its record. (a) If the record is already terminal the
  process is not run; the result is rebuilt from the record and returned ("not continuing process ... which is
  already terminated") [opened]; the case arises when the work was "already completed by another worker that however
  failed to send the acknowledgment" [account]. (b) If the record is gone, the task is acknowledged and not rejected,
  since rejecting "would cause the task to be resent and start to ping-pong between RabbitMQ and the daemon workers"
  [opened]. (c) If this worker already holds the process, the second task is acknowledged and dropped, on the
  assumption that "the process is still being run by this worker"; "this will only occur when the tasks is resent to
  the *same* daemon worker. If another worker were to receive it, no exception would be raised as the check is client
  and not server based" [opened]. (d) If the rebuild fails the record is marked excepted and sealed by hand, so that
  it is not left in its first state for ever [account]. A lost task can be made again by hand, which "can lead to
  multiple instances of the task being executed and should thus be used with caution", "only as a last resort"
  [account]. Sizes: none.
- In the kit: every start of a place first reads the ledger. A rule the kit could follow: a place already landed is
  not run and its result is returned from the record; an order for a place the ledger does not know is dropped and
  not sent back; a second order for a place this dispatcher already holds is dropped.
- Law carried: delivery at least once, plus a start that reads the terminal state first, gives at most one effect for
  work that finished. The hole stays: two live holders on two workers are not seen.
- Condition carried: met with one dispatcher on one machine, where the hole has no counterpart. With two dispatchers
  on one job (two sessions) the field's hole is the kit's. Not known: nothing here.
- Size carried: none.
- Group: 8. Also 10, and the record's group 2, point 5 ("once and only once").
- Competes with, depends on: the record's group 2, point 5 (a set of places closed during a round gives once-only
  with no lock) and its section 5, row 3; S2-16 (attempts compared by a checksum). Depends on S3b-21 (the terminal
  state has to be in the record before anyone is told).
- Opened: `engine/processes/launcher.py` 60 to 125.

### S3b-21. A checkpoint on every entry into a state, announced only after it is written; a store whose write order can leave garbage and never a dangling reference
- From: `ACC-AR2` AR2-7 (X-095 `engine/processes/process.py` 284 to 308, 554 to 659;
  `engine/processes/workchains/workchain.py` 91 to 124, 310 to 323), AR2-8 (`engine/persistence.py` 32 to 174).
- In the field: on entering a state the engine attaches outputs and sets the state on the record, then saves the
  checkpoint, then the time stamp, and only then broadcasts the change, because "parent processes may start running
  again before the state change is completed. It is possible that they will read the old process state and outputs
  that they check may not yet have been attached" [opened]. No checkpoint is written in a terminal state; there it is
  deleted and the record sealed [opened]. A failed checkpoint after the first is only logged: "you will not be able
  to restart in case of a crash until the next successful checkpoint" [account]. The store: the payload's reference
  on the record is a prefix plus its digest; "The bytes go in first, so the attribute never refers to a file that was
  not written"; the old file is discarded "Only now, since until the attribute refers to the new file the old one is
  what revives it"; deletion runs the other way, "Attribute first, matching the write: a kill leaves an unreferenced
  file, never a dangling reference"; an unchanged reference is still read back, since "mere existence cannot prove
  readability or digest integrity" [opened]. Conditions: differently from the 2020 paper as S5b's account has it (a
  text form stored on the record itself), this snapshot stores a binary payload as a file and the record holds only
  the reference; loading a checkpoint can run code, "Only load from trusted profiles" [account]. Sizes: a digest of
  64 hex characters.
- In the kit: the ledger's writes. Two rules the kit could follow: the record is written before the event that tells
  of it; a stored state is written content first, pointer second, old content last, and deleted pointer first.
- Law carried: write = (content, pointer, discard old); delete = (pointer, content); tell = after write. A crash
  between any two acts leaves at worst a file nothing points to. What becomes what: the parent that "may start
  running again", the dispatcher or a waiting step that reads a place's row on the event.
- Condition carried: met in full; all of it is a program's work and none of it hangs on the platform. What is
  checkpointed in the field is the whole state of a step function (a context of named values): the record's group 8
  asks that the kit's record be sufficient in the same sense, and this entry says nothing on whether it can be.
- Size carried: none.
- Group: 8.
- Competes with, depends on: S2-33, S3a-19, S5b-16 (state saved at every step boundary); S5b-12. S3b-20, S3b-22 and
  S3b-26 depend on it.
- Opened: `engine/processes/process.py` 554 to 600; `engine/persistence.py` 60 to 100, 157 to 168.

### S3b-22. A job as stages, each a state entry, each first reading the stored stage and skipping what is done
- From: `ACC-AR2` AR2-10 (X-095 `engine/processes/calcjobs/tasks.py` 57 to 413, 496 to 772;
  `engine/processes/calcjobs/calcjob.py` 620 to 653).
- In the field: a remote job is one waiting state entered again and again, with one command per stage: "UPLOAD ->
  SUBMIT -> UPDATE -> STASH -> RETRIEVE". Each stage is a state entry, so a checkpoint follows each (S3b-21). "The
  advantage of this design, is that the sequence is interruptable, meaning, the process can potentially come back
  and start from where it left off." Each stage's task first reads the job's stored state and skips work already
  done: the submit returns the stored job id if the job is already with the scheduler; the update returns done if
  retrieval has begun; the retrieval re-attaches an output that exists. Conditions: an error code from the
  submission itself ends the job at once, as "a non-transient problem"; a kill during the job retrieves what exists.
  Sizes: five stages [all account].
- In the kit: a place's life in stages (prepared, written, checked, landed), each a row state. A rule the kit could
  follow: each stage begins by reading the ledger and returns the stored result where its work is already there.
- Law carried: stage k runs only if the stored stage is below k; else it returns what is stored. What becomes what:
  the remote operation saved on resume, the request saved on resume (a written stage costs tokens, so skipping it
  saves them).
- Condition carried: met: the record's group 8, point 3 asks that no hand-over fall inside a unit; here hand-overs
  fall only at stage borders, where the state is stored. Not known: nothing here.
- Size carried: none.
- Group: 8 (point 3).
- Competes with, depends on: S5b-16; S2-33; S3b-20. Depends on S3b-21.
- Opened: account only.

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

### S3b-25. Watchers called with each status reading that can stop a running job and say whether its partial result is kept
- From: `ACC-AR2` AR2-14 (X-095 `engine/processes/calcjobs/monitors.py` 23 to 217;
  `engine/processes/calcjobs/tasks.py` 599 to 618, 670 to 699).
- In the field: a job may carry monitors, functions called with the job's record and a connection after each status
  update while the job runs. They run in order of priority; the first that returns something ends the round. Law:
  order key `(-priority, key)`; actions KILL ("no other monitors should be called"), DISABLE_ALL, DISABLE_SELF;
  flags say whether what exists is retrieved and parsed and whether the exit code is overridden; not retrieving
  while parsing is invalid. Conditions: called only while the job is with the scheduler; each call is itself a
  remote operation with S3b-23's retry; a job stopped by a monitor ends with its own exit code (150), which is among
  the codes that bar a result from reuse (S3b-28). Sizes: a least interval per monitor, a positive whole number of
  seconds [all account].
- In the kit: a program that looks at a worker while it runs (its stream, its registered reads) and can end it
  early, stating whether what it has written so far is kept and parsed. A rule the kit could follow: watchers in a
  fixed order, the first to speak ends the round, and work stopped this way is never served as a reused result.
- Law carried: order, first-speaks, three actions, two flags, and the bar on reuse. No law in numbers.
- Condition carried: met only for a worker whose progress shows while it runs: a streamed reply, or a session whose
  tool calls pass a hook (S4a's field). A one-request worker without a stream offers nothing to watch. Not known:
  which signs in a stream foretell a failed place.
- Size carried: none.
- Group: 3 (point 5, a look that acts before the writer has built on its own output). Also 2 (the lap of time), and
  new: enforcement outside the model.
- Competes with, depends on: S3b-47 (a time limit is the one watcher every system has); S2-11; the record's group 2,
  point 4. Depends on S3b-24 (ii).
- Opened: account only.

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

### S3b-27. A wrapper that runs, inspects with handlers in order of priority, and restarts only when a handler has dealt with the failure
- From: `ACC-AR2` AR2-17 (X-095 `engine/processes/workchains/restart.py` 33 to 460; `utils.py` 23 to 136).
- In the field: a wrapper runs a child, inspects it, and loops. Handlers are called from high priority to low; one
  limited to certain exit codes is skipped for others; a handler that acts returns a report, and may end the round.
  Law, the code's own matrix: a report with exit code 0 means restart and a report with another code means abort,
  whether the child succeeded or failed; no report and success means done; a failed child with no report is "an
  unhandled failure", whose action is `abort` by default, or `pause`, `restart_once`, `restart_and_pause` [opened].
  At the cap of iterations the wrapper aborts, or, if asked, resets the counter and pauses "for inspection"
  [opened]. Conditions: a child that raised or was killed ends the wrapper at once; every handler considered and its
  result are written to the record, one list per iteration; handlers of equal priority run in an order that "is not
  well defined" [account]. Sizes: 5 iterations by default; one more run under `restart_once` [account].
- In the kit: a place that failed is looked at by handlers keyed on which check failed and how. A rule the kit could
  follow: a handler that knows the failure changes the inputs and asks for another run; a failure that no handler
  knows is not run again by default; the handlers consulted are written to the ledger.
- Law carried: (success, no report) done; (any, report 0) restart; (any, report not 0) abort; (failed, no report)
  the set policy, abort unless set otherwise; at n runs, abort or pause. What becomes what: an exit code, the name
  of the check that failed with its outcome.
- Condition carried: met where checks are programs with named outcomes. Broken at one point: the field's failures
  come with codes from a finite list; wrong work by a model has no code unless a check names it (the record's group
  3: a fault no look can see passes every layer). Not known: the share of the kit's failures a handler could name.
- Size carried: 5 runs at most; by default an unknown failure gets none after the first.
- Group: 7 (the way back and the way out). Also 3 (point 4, few tries).
- Competes with, depends on: S3b-10 (the lighter path chosen by the attempt's number alone); S2-30; S5b-28 (failures
  sorted by the part they implicate); S3a-16; the record's section 5, row 4.
- Opened: `engine/processes/workchains/restart.py` 262 to 345, 379 to 414.

### S3b-28. The key of reuse: what goes into the hash, what is left out of it, and which finished work may serve
- From: `ACC-AR2` AR2-18 (X-095 `orm/nodes/caching.py` 17 to 159; `orm/nodes/process/process.py` 35 to 130;
  `orm/nodes/node.py` 843 to 940), AR2-19 (`orm/nodes/process/process.py` 41 to 112;
  `engine/processes/calcjobs/calcjob.py` 528 to 549), AR2-20 (`manage/caching.py` 148 to 204); `ACC-AR5` AR5-15
  (X-101 `src/paperqa/settings.py` 846 to 864), AR5-18 (`src/paperqa/docs.py` 156 to 435).
- In the field: the workflow engine hashes a piece of work from its class, its attributes less two lists, the hash
  of its files, the machine's id, and each input's hash under its label. Left out for a job: queue name, account,
  quality-of-service, priority, the limits of time and memory, the version; and the fields that change while it
  runs. A match is looked up among records of the same class; on a hit the attributes are copied, the files reused
  without copying, the outputs cloned, and the source noted; a job taken from the cache returns its stored exit
  status and is not run [account]. Which work may serve: "finished and sealed"; not one whose returned items are
  identities ("Matching input hashes do not guarantee the same returned node identities"); one whose containers
  still match their stored hashes ("Membership edits invalidate the root hash; older archives may have a stale
  hash"); one whose class still loads [opened]; and not one that ended with an exit code marked as barring reuse: no
  retrieved folder, out of memory, out of time, invalid account, node failure, stopped by a monitor, storing failed
  (100, 110, 120, 131, 140, 150, 160) [account]. A version declared by the job and its parser is written into a
  hashed attribute, so a changed version gives another hash [account]. Reuse is off by default and switched on per
  kind of work by patterns, the most specific pattern deciding and a tie being an error of configuration [account].
  The literature system names its stored index by a digest of every setting that changes what is stored (folder,
  embedding, parser, chunk size, overlap), so that changed settings make another index "instead of reusing a stale
  one", and keys a document by the hash of its content; a document already held is not added again [account, not
  opened].
- In the kit: the record's group 6, point 6: a place whose prefix, text and joins equal those of one already done is
  not run. A rule the kit could follow: the three lists below, kept by a program.
- Law carried: key = hash(kind of work; the inputs' hashes; every setting that changes the result; a version of the
  worker's instruction and of the check). Left out: what changes how it runs and not what it gives (slot, queue,
  limits of time and size). May serve: work that finished and is sealed, did not end on a failure of a resource or
  an early stop, and whose stored hash still equals the hash computed now.
- Condition carried: met as bookkeeping. Different at the root: the field's job is a fixed program, so an equal key
  means the same result; a model's reply differs from run to run (the record's limit for group 1), so an equal key
  gives a result that passed, not the result a new run would give. Not known: how often keys repeat within a job
  and across jobs.
- Size carried: none.
- Group: `new: invalidation and reuse` (S1's group). Also 6 (point 6).
- Competes with, depends on: S2-28; S5b-13; the record's line 1222 to 1223 (reuse keyed on command and inputs
  "cannot tell that an earlier output was changed afterwards": this code recomputes the stored hashes to tell).
  Depends on S3b-25 (a stopped job) and S3b-21 (sealed).
- Opened: `orm/nodes/process/process.py` 41 to 100.

