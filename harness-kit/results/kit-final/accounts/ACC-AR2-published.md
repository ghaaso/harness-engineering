# ACC-AR2: published, engineered systems, the aiida-core source archive (reader AR2, step 2 of the kit's final-design round, 10 December 2026)

Field: published, engineered systems. Existing account: `research-tree/build/units/kit-redo/FIELD-PUBLISHED-SYSTEMS.md`
(head read, lines 1 to 60; it has no entry for AiiDA). The two AiiDA papers are written up in `ACC-P08-published.md`
(X-088 aiida-2020, entries P08-25 to P08-50) and `ACC-P12-published.md` (X-087 aiida-2015, entries P12-14 to P12-30);
those were read first. Every entry below gives what the code shows beyond them or differently; where a paper entry
names the same mechanism, the entry says so and adds only what it lacks. The system in its own terms only: no
judgment, no design, nothing carried over.

Archive: `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\repos\aiida-core\aiida-core.zip`
(2248 members, branch `main`, no commit or date recorded in the archive). Read with `unzip -p`, never unpacked. Every
place is `member:lines`, the member path given after `aiida-core-main/src/aiida/`, line numbers of the member as stored.
Defaults are the code's defaults in this snapshot; none was run.

| id | key | lines in the plain copy | lines read | entries written |
|---|---|---|---|---|
| X-095 | aiida-core | archive, no plain copy; 79 engine and manage members (about 30,000 lines) plus brokers, caching and node members listed below | about 5,900 lines of 24 members, read whole or by the ranges named in the entries (list below) | 22 (AR2-1 to AR2-22) |

Members read whole (blank lines and import lines skipped): `engine/daemon/worker.py` (88), `engine/processes/launcher.py`
(142), `engine/runners.py` (381), `brokers/rabbitmq/defaults.py` (144), `brokers/rabbitmq/tasks.py` (541),
`brokers/zeromq/queue.py` (272), `brokers/zeromq/defaults.py` (49), `engine/transports.py` (143),
`engine/processes/calcjobs/manager.py` (303), `engine/processes/calcjobs/tasks.py` (772, lines 420 to 452 `task_unstash_job` skipped),
`engine/processes/calcjobs/monitors.py` (217), `engine/persistence.py` (174), `engine/processes/workchains/awaitable.py`
(68), `engine/processes/workchains/workchain.py` (lines 60 to 375), `engine/processes/workchains/restart.py` (lines 9
to 460 of 563), `engine/processes/workchains/utils.py` (lines 23 to 136), `orm/nodes/caching.py` (181).
Members read in part, by the ranges in the entries: `engine/utils.py` (128 to 413), `manage/manager.py` (445 to 507),
`manage/configuration/schema/config-v9.schema.json` (option blocks 9 to 180), `brokers/rabbitmq/broker.py` (177 to 190),
`brokers/zeromq/server.py` (9 to 62, 150 to 172, 288 to 692), `engine/processes/process.py` (284 to 308, 554 to 659,
1226 to 1246), `engine/processes/generic/process.py` (1096 to 1220, 1310 to 1365), `engine/processes/persistence.py`
(outline of classes only), `orm/nodes/process/process.py` (35 to 155), `orm/nodes/node.py` (843 to 940),
`orm/nodes/process/calculation/calcjob.py` (164 to 188), `engine/processes/calcjobs/calcjob.py` (528 to 549, 620 to
700), `manage/caching.py` (148 to 204), `engine/processes/control.py` (67 to 104), `engine/processes/graphs/run.py`
(196 to 420), `transports/transport.py` (68 to 73), `transports/plugins/local.py` (39), `orm/computers.py` (74).
Not read (no time within the window line): `engine/daemon/client.py` (1085), `engine/daemon/execmanager.py` (899), most
of `engine/processes/calcjobs/calcjob.py` (1226), `engine/processes/communications.py` (946), `engine/processes/functions.py`
(706), `engine/processes/workchains/outline.py` (582), `engine/processes/states.py` and `state_machine.py` (882 together,
outlines only), the ports and spec members, `common/hashing.py` (320), the rest of `engine/processes/graphs/` (about 9,000
lines: ir, lowering, expressions, tasks, validate), `brokers/rabbitmq/communicator.py` and `threadcomms.py`, the zeromq
communicator, the ORM, storage, CLI, tests and documentation.

---

## AR2-1. A daemon worker is one runner on one event loop; shutdown cancels every task (X-095 aiida-core; P08-27)
- What it is: as P08-27. Added from the code: a worker loads the profile, builds a daemon runner and runs its asyncio loop
  for ever (`runner.start()` is `loop.run_forever()`); SIGTERM and SIGINT schedule `shutdown_worker`, which cancels every
  task on the loop except itself, gathers them with `return_exceptions=True` and resets the profile. The daemon runner
  is an ordinary runner with `broker_submit=True` plus a `ProcessLauncher` added as the task subscriber of the
  communicator.
- Law: none stated.
- Sizes: `daemon.default_workers` default 1, minimum 1; `daemon.recursion_limit` default 3000 (set with
  `sys.setrecursionlimit` in each worker); `daemon.timeout` default 2 s for calls to the daemon
  (`config-v9.schema.json` 15 to 37). Each runner's `poll_interval` is `runner.poll.interval`, default 60 s, and 0.0
  on a test profile (`manage/manager.py` 461; schema 9 to 14).
- Conditions: a runner without a communicator falls back to local scheduling with a warning (`runners.py` 93 to 98).
- Cannot do: none stated.
- Depends on: AR2-3.
- Place: `engine/daemon/worker.py` 24 to 88; `manage/manager.py` 445 to 507; `engine/runners.py` 63 to 98, 149 to 151.

## AR2-2. Submitting writes the first checkpoint, then sends only the process id as a task (X-095 aiida-core)
- What it is: `Runner.submit` instantiates the process (which stores its node), and on a daemon runner calls
  `persister.save_checkpoint(process)`, closes the in-memory instance and sends `continue_process(pid, nowait=False,
  no_reply=True)`. The worker that receives the task rebuilds the process from the checkpoint. Without a broker, the
  same call schedules `step_until_terminated()` as a task on the local loop. Refused at submission: process functions
  ("cannot submit a process function to the daemon; run it in this process instead"), checked before the node is
  stored "so a rejected submit must fail beforehand"; `store_provenance=False`; `dry_run=True`. The first checkpoint
  is the only one whose failure is fatal: "If the first checkpoint, saved in the `CREATED` state, fails. The daemon
  loads a submitted process from that checkpoint."
- Law: none stated.
- Sizes: none stated.
- Conditions: `assert not (broker_submit and persister is None)`, "Must supply a persister if you want to submit
  using communicator" (`runners.py` 80 to 82).
- Cannot do: a process function cannot be submitted to the daemon (189 to 195).
- Depends on: AR2-7, AR2-4.
- Place: `engine/runners.py` 176 to 215; `engine/processes/process.py` 284 to 308.

## AR2-3. The RabbitMQ task queue: persistent messages, a prefetch window per worker, acknowledgement at the end of the whole process (X-095 aiida-core; P08-28)
- What it is: as P08-28. Added from the code: every task message is published with `delivery_mode=PERSISTENT` ("Task
  messages need to be persistent") and `mandatory=True` to a durable queue `process.queue`; the channel's QoS sets
  `prefetch_count` to the config option `daemon.worker_process_slots`, so a worker holds at most that many
  unacknowledged tasks. A subscriber's result may be a future; "a task is not considered done until the chain of
  futures ... finishes and produces a concrete result", and the message is acked only in `_task_done` once that outcome
  is done. For a process task the outcome is the process run, so one slot is held for the process's whole life. A
  cancelled outcome is requeued ("so it is not left unacknowledged (which would consume a prefetch slot and leave the
  sender hanging)"); a task leaving the `processing()` context without an outcome is requeued; a message that cannot be
  decoded or has the wrong shape is `nack(requeue=False)`, i.e. dropped. Subscribers are tried in turn; `TaskRejected`
  passes the task to the next subscriber.
- Law: task states `pending`, `processing`, `finished`, `requeued`; requeue only from `pending` or `processing`
  (`tasks.py` 280 to 283, 324 to 332).
- Sizes: `daemon.worker_process_slots` default 200, "Maximum number of concurrent process tasks that each daemon
  worker can handle" (schema 27 to 32; `brokers/rabbitmq/broker.py` 189); `TASK_MESSAGE_TTL` 7 days
  (`defaults.py` 32); broker connection heartbeat 600 s (`defaults.py` 65); `MESSAGE_TTL` 66 s, queue expiry 60 s, reply
  queue expiry 60 s, task fetch timeout 5.0 s (`defaults.py` 28 to 35); `broker.task_timeout` default 10 s for task and
  RPC communications (schema 146 to 151).
- Conditions: the paper's "two consecutive missed heartbeats" is the broker's rule; the code sets only the interval
  (600 s). A task older than the TTL leaves the queue (7 days).
- Cannot do: none stated.
- Depends on: AR2-4.
- Place: `brokers/rabbitmq/tasks.py` 48 to 277, 286 to 407, 435 to 471; `brokers/rabbitmq/defaults.py` 16 to 35, 57 to 67.

## AR2-4. Continuing a task is made safe to repeat: a finished process is not run again, a lost node is acknowledged, a duplicate is dropped (X-095 aiida-core)
- What it is: `ProcessLauncher._continue` loads the node by pid before rebuilding the process. (a) If the node is
  already terminated, the process is not continued; the future is rebuilt from the node (outputs if finished,
  `PastException` if excepted, `KilledError` if killed) and returned: "This scenario may occur when the Process was
  already completed by another worker that however failed to send the acknowledgment." (b) If the node does not exist
  (deleted), the method returns `False` instead of raising `TaskRejected` "because the latter would cause the task to be
  resent and start to ping-pong between RabbitMQ and the daemon workers". (c) If the worker already has a subscriber
  for that pid (`DuplicateSubscriberIdentifier`), the task is acknowledged and dropped, on the assumption that "the
  existence of another subscriber indicates that the process is still being run by this worker"; the check is "client
  and not server based", so a duplicate sent to another worker is not caught. (d) If rebuilding fails (for example the
  class cannot be imported), the node is set EXCEPTED and sealed by hand, since acknowledging would otherwise leave "an
  uncleaned node in the `CREATED` state for ever".
- Law: none stated.
- Sizes: none stated.
- Conditions: the duplicate check works only when the task returns to the same worker (launcher.py 116 to 119).
- Cannot do: a duplicate delivered to a different worker is not detected (116 to 119).
- Depends on: AR2-3, AR2-7.
- Place: `engine/processes/launcher.py` 23 to 142 (comments 64 to 69 and 98 to 119).

## AR2-5. A broker without RabbitMQ: a task queue kept as files in two folders (X-095 aiida-core)
- What it is: the ZeroMQ broker keeps each task as one JSON file named `{timestamp}_{task_id}.json`; `pending/` holds
  tasks waiting, `processing/` tasks handed out and not yet acked. Push writes a temporary file and renames it ("Write
  atomically"); pop moves the file to `processing/`; ack deletes it; nack with requeue moves it back to the front of
  pending ("at the front for retry"). On start, "Processing tasks are moved back to pending (crash recovery)", then
  pending files are loaded in timestamp order. A file that fails to decode is deleted.
- Law: FIFO by the microsecond timestamp in the name; a requeued task goes first (`queue.py` 75 to 78, 184 to 190).
- Sizes: timestamp in microseconds "for uniqueness" (line 77).
- Conditions: a task in `processing/` at a crash is delivered again after restart (lines 62 to 66).
- Cannot do: none stated.
- Depends on: AR2-6.
- Place: `brokers/zeromq/queue.py` 23 to 272.

## AR2-6. The ZeroMQ broker server: slots per worker, release on ack, dead workers found by probing and their tasks requeued (X-095 aiida-core)
- What it is: one ROUTER socket carries tasks, RPC and broadcasts. A worker declares `prefetch_count` when it subscribes;
  the server keeps per worker its in-flight count and hands a task only while that count is below the limit, "the
  equivalent of AMQP's `basic.qos`". Dispatch pops a free worker, pops the next pending task, sends it, records the
  assignment, and puts the worker back if it still has a slot; an ack or nack frees the slot. A task from a sender is
  persisted first and the sender is answered at once ("the caller learns that the broker accepted the task without
  having to wait for a worker"). ZMTP heartbeats detect a dead peer; because the monitor event does not say which peer,
  the server "probe[s] all workers with in-progress tasks" with a PING; a send that fails marks the worker dead,
  `_remove_dead_worker` requeues every task assigned to it and removes it from all registries. An ack or nack from a
  worker that does not own the task is refused with a warning.
- Law: `_has_capacity`: `worker_load < prefetch`, no limit when none declared (`server.py` 631 to 642).
- Sizes: heartbeat interval 2.0 s, heartbeat timeout 6.0 s, socket poll 1.0 s, broker status written every 5.0 s,
  client loop timeout 5.0 s, broker-ready timeout 10.0 s (`brokers/zeromq/defaults.py` 36 to 62).
- Conditions: defaults are "developer-tunable ... not exposed to end users" (defaults.py 24 to 26).
- Cannot do: the worker's own result is "not forwarded back to the original sender" (server.py 297 to 299).
- Depends on: AR2-5.
- Place: `brokers/zeromq/server.py` 35 to 48, 152 to 169, 288 to 327, 338 to 376, 495 to 649.

## AR2-7. A checkpoint on every entry into a state; dropped at the end (X-095 aiida-core; P08-30, P08-33)
- What it is: as P08-30 and P08-33, with the code's points. `on_entered` first attaches outputs and sets the process
  state on the node (in a `finally`), then `_save_checkpoint()`, then the state-change timestamp, and only then the
  broadcast of the state change, because "parent processes may start running again before the state change is
  completed". A checkpoint is also written on pause. No checkpoint is written in a terminal state; on termination the
  checkpoint is deleted and the node sealed. A failed checkpoint after CREATED is only logged: "you will not be able to
  restart in case of a crash until the next successful checkpoint". A work chain adds its context and its stepper state
  to the checkpoint, and stores any unstored nodes in the context on leaving a state, since otherwise "the serialization
  necessary for checkpointing will fail".
- Law: none stated beyond the order above.
- Sizes: none stated.
- Conditions: persistence enabled and a persister set (process.py 293 to 299).
- Cannot do: differently from P08-30 (YAML stored "as an attribute of the corresponding node"): in this snapshot the
  checkpoint is a pickle stored as a file, and the node holds only a reference (AR2-8).
- Depends on: AR2-8, AR2-9.
- Place: `engine/processes/process.py` 284 to 308, 554 to 600, 639 to 659; `engine/processes/workchains/workchain.py`
  91 to 124, 310 to 323.

## AR2-8. The checkpoint store: bytes written first, then the reference, then the old file removed (X-095 aiida-core)
- What it is: the checkpoint payload is pickled; its reference on the node is `checkpoint-pickle-v1:<digest>` (64 hex
  characters). Save: if the reference is unchanged the file is still re-read, because "mere existence cannot prove
  readability or digest integrity", and rewritten if missing or bad; otherwise "The bytes go in first, so the
  attribute never refers to a file that was not written", then the node's reference is set, then the previous file is
  discarded "Only now, since until the attribute refers to the new file the old one is what revives it". Delete
  reverses the order: "Attribute first, matching the write: a kill leaves an unreferenced file, never a dangling
  reference." Load: "Checkpoints can execute Python code during deserialization. Only load from trusted profiles."
  Checkpoint tags are not supported.
- Law: write order bytes, reference, discard old; delete order reference, files (`persistence.py` 73 to 91, 166 to 168).
- Sizes: digest 64 hex characters (line 40).
- Conditions: an unsupported prefix or a missing checkpoint raises `PersistenceError` (lines 127 to 133).
- Cannot do: "Checkpoint tags not supported yet" (lines 56, 114).
- Depends on: none.
- Place: `engine/persistence.py` 32 to 174.

## AR2-9. One step at a time; pause and kill arrive as interruptions turned into deferred actions (X-095 aiida-core)
- What it is: the loop runs `step_until_terminated`: while not terminated, `step()`. A step awaits the current state's
  `execute`; its result is the next state. If the state raises an `Interruption` (pause or kill), an interrupt action is
  built and run in place of the transition; any other exception sends the process to EXCEPTED. `pause()` during a step
  does not stop it at once: it sets a `PauseInterruption`, interrupts the state, and returns a `CancellableAction`;
  `play()` before the pause takes effect cancels it ("Not going to pause after all"). A paused process waits at the next
  step until played.
- Law: "The step is run synchronously with steps in its own process, and asynchronously with steps in other
  processes" (generic/process.py 1313 to 1314).
- Sizes: none stated.
- Conditions: pause or kill of a terminated process returns False (1106 to 1107).
- Cannot do: none stated.
- Depends on: AR2-7.
- Place: `engine/processes/generic/process.py` 1096 to 1220, 1310 to 1365.

## AR2-10. A calculation job as one re-entrant waiting state with a command per stage, each stage guarded by the stored job state (X-095 aiida-core; P12-15, P08-34)
- What it is: as P12-15 (the 2015 daemon's state sequence) and P08-34, with the 2020s form: `CalcJob.run` returns
  `Wait(UPLOAD)`; the `Waiting` state executes one command, then creates a new `Waiting` state for the next:
  "UPLOAD -> SUBMIT -> UPDATE -> STASH -> RETRIEVE" (or "UPLOAD -> STASH -> RETRIEVE" when `skip_submit`), then a
  `Running` state that parses. Each new state is a state entry, so a checkpoint follows each stage (AR2-7). "The
  advantage of this design, is that the sequence is interruptable, meaning, the process can potentially come back and
  start from where it left off." Each transport task first reads the job's stored state and skips work already done
  (submit returns the stored job id if already WITHSCHEDULER; update returns done if RETRIEVING or STASHING; retrieve
  re-attaches an existing `retrieved` output if PARSING). A scheduler exit code from submission ends the job with that
  code ("a non-transient problem"). A kill during the job retrieves what exists.
- Law: the command sequence (tasks.py 554 to 568).
- Sizes: none stated.
- Conditions: a dry run stops before upload; a `remote_folder` input imports instead of running (calcjob.py 630 to 636).
- Cannot do: none stated.
- Depends on: AR2-11, AR2-12, AR2-13, AR2-14.
- Place: `engine/processes/calcjobs/tasks.py` 57 to 413, 496 to 772; `engine/processes/calcjobs/calcjob.py` 620 to 653.

## AR2-11. Each remote operation retried with doubling waits, then the process is paused, not failed (X-095 aiida-core; P08-35)
- What it is: as P08-35, with the law and sizes. Every transport task (upload, submit, update, monitor, retrieve, stash,
  kill) is wrapped in `exponential_backoff_retry`. After the last failed attempt a `TransportTaskException` ("... failed
  {max_attempts} times consecutively") is raised, and the `Waiting` state turns it into `PauseInterruption("Pausing after
  failed transport task: ...")`: the process is paused and its checkpoint saved (AR2-7). Not retried: cancellation and
  interruptions, and an exception in `presubmit`, which "is not transient so we circumvent the exponential backoff". A
  retried retrieve starts in a fresh temporary folder, because "A retry into a partial directory can nest the complete
  download beneath stale files". A stashing error ends the job with exit code 160 instead of pausing.
- Law: wait after the N-th failure = `initial_interval * 2 ** (N - 1)` (`engine/utils.py` 250 to 253, 285 to 287); the
  last failure re-raises.
- Sizes: `transport.task_retry_initial_interval` default 20 s; `transport.task_maximum_attempts` default 5, "before a
  Process is Paused" (schema 128 to 139); the function's own defaults 10.0 s and 5 (utils.py 243 to 244). With 20 s and
  5 attempts the waits are 20, 40, 80, 160 s, 300 s in all before the pause (sum computed here from the law).
- Conditions: `ignore_exceptions` are re-raised at once (utils.py 274 to 275).
- Cannot do: none stated.
- Depends on: AR2-10, AR2-9.
- Place: `engine/utils.py` 241 to 289; `engine/processes/calcjobs/tasks.py` 47 to 48, 88 to 118, 306 to 313, 391 to 409, 647 to 652.

## AR2-12. One connection per computer and user, opened after a safe interval and shared by every waiting request (X-095 aiida-core; P08-36)
- What it is: as P08-36, with the code's rule. `TransportQueue.request_transport(authinfo)` returns a future. The first
  request for an authinfo creates a `TransportRequest` and schedules `do_open`, which sleeps `safe_open_interval` and
  then opens the transport if anyone still wants it; every request made in the meantime receives the same future: "it
  will open the transport and give it to all the clients that asked for it up to that point. This way opening of
  transports (a costly operation) can be minimised." A counter tracks users; at zero the request is removed before the
  transport is closed ("This prevents a race condition where a new task could get a reference to a transport that is
  being closed"), or the pending open is cancelled.
- Law: open at time of first request + `safe_open_interval`; close when the user count returns to 0 (transports.py 92
  to 143).
- Sizes: `_DEFAULT_SAFE_OPEN_INTERVAL` 15.0 s in the transport base class, 0.0 s for the local transport
  (`transports/transport.py` 73; `transports/plugins/local.py` 39).
- Conditions: the queue belongs to one runner (`runners.py` 87), so the sharing holds per worker.
- Cannot do: none stated.
- Depends on: none.
- Place: `engine/transports.py` 28 to 143.

## AR2-13. Scheduler status polled in one batch per computer and user, never faster than a minimum interval (X-095 aiida-core; P08-36, P12-16)
- What it is: a `JobsList` per authinfo holds the jobs waiting for a status change. A job asks for an update and gets a
  future; one scheduler call (`get_jobs` for the user, or for the listed job ids) answers all of them; jobs added while
  a poll runs wait for the next one. Polling continues only while requests are outstanding. On a failed poll every
  waiting future receives the exception (then each job's retry of AR2-11 applies). A job not found in the answer "is
  computed or not found", and is taken as done.
- Law: next poll delay = `max(minimum_interval - (now - last_updated), 0)`, 0 before the first poll (manager.py 239 to
  249).
- Sizes: minimum job poll interval default 10.0 s (`transports/transport.py` 69; `orm/computers.py` 74).
- Conditions: "these guarantees only hold per runner" and per authinfo: two authinfos on one computer, or two workers,
  each poll on their own (manager.py 41 to 44, 264 to 267).
- Cannot do: no coordination between `JobsList` instances (manager.py 43 to 44).
- Depends on: AR2-12.
- Place: `engine/processes/calcjobs/manager.py` 31 to 303; `engine/processes/calcjobs/tasks.py` 193 to 207.

## AR2-14. Monitors: user functions run with each status poll that can stop a running job (X-095 aiida-core)
- What it is: a calculation job may carry `monitors`, each an entry point called as `(node, transport, **kwargs)` while
  the job is with the scheduler, after each status update. They run in order of priority (high first, then by key);
  the first one to return something stops the round. A string result becomes a result with action KILL. Actions: KILL
  ("no other monitors should be called"), DISABLE_ALL, DISABLE_SELF. Flags: `retrieve` (if False the job ends with
  exit code 150 STOPPED_BY_MONITOR without retrieval), `parse`, `override_exit_code`; a monitor may attach outputs.
  Each monitor may set `minimum_poll_interval`, and is skipped until that time has passed since its last call.
- Law: `retrieve False` with `parse True` is invalid (monitors.py 73 to 74); order key `(-priority, key)` (line 166).
- Sizes: `minimum_poll_interval` must be a positive integer of seconds (lines 117 to 118); exit code 150
  (`calcjob.py` 548).
- Conditions: called only during UPDATE (tasks.py 599 to 618); the monitor call is a transport task with the retry of
  AR2-11 (tasks.py 255 to 271).
- Cannot do: none stated.
- Depends on: AR2-10, AR2-13.
- Place: `engine/processes/calcjobs/monitors.py` 23 to 217; `engine/processes/calcjobs/tasks.py` 599 to 618, 670 to 699.

## AR2-15. A parent learns of a child's end by broadcast, with polling kept as a fail-safe (X-095 aiida-core; P08-29)
- What it is: differently from P08-29's "without the need to periodically poll": `call_on_process_finish` subscribes to
  the broadcasts `state_changed.*.finished|killed|excepted` of the child and also starts `_poll_process`, which checks
  the node and re-arms itself every `poll_interval`, "As a fail-safe ... should the broadcast message be missed by the
  subscriber, in order to prevent the caller to wait indefinitely". The callback is wrapped so that it runs once only
  (a `threading.Event`) and removes the broadcast subscriber.
- Law: none stated.
- Sizes: `runner.poll.interval` default 60 s, 0.0 on a test profile (schema 9 to 14; `manage/manager.py` 461).
- Conditions: the poll runs even when a communicator exists (runners.py 352 to 359).
- Cannot do: none stated.
- Depends on: AR2-16.
- Place: `engine/runners.py` 322 to 381.

## AR2-16. Work chain waiting: children recorded as placeholders in the context, the next step released when all are resolved (X-095 aiida-core; P08-33, P12-23)
- What it is: as P08-33 and P12-23, with the code's mechanism. A step returns `ToContext(key=node)`; each becomes an
  `Awaitable` (pk, action ASSIGN or APPEND, target PROCESS). The awaitable itself is placed in the context where its
  value will go, so APPEND keeps the order "since ... the awaitables will not necessarily be resolved in the order in
  which they are added". If any awaitables exist the step returns `Wait`, else `Continue`. On entering WAITING, each
  awaitable registers `call_on_process_finish` (AR2-15); each finished child replaces its placeholder; when none remain
  and the state is WAITING, the chain resumes. The node's status reads "Waiting for child processes: <pks>". A step that
  returns a positive integer or an `ExitCode` with status above 0 ends the chain with it.
- Law: resume when `self._awaitables` is empty (workchain.py 374 to 375).
- Sizes: none stated.
- Conditions: on reload from a checkpoint, pending awaitables are registered again (workchain.py 123 to 124).
- Cannot do: the only awaitable target is a process (awaitable.py 23 to 26, 53 to 57).
- Depends on: AR2-7, AR2-15.
- Place: `engine/processes/workchains/workchain.py` 163 to 375; `engine/processes/workchains/awaitable.py` 19 to 68.

## AR2-17. The base restart work chain: run, inspect with prioritised handlers, restart up to a limit or pause for a person (X-095 aiida-core; P12-25)
- What it is: as P12-25's restart sub-workflow, in its general form. Outline `setup`, `while_(should_run_process)(run_process,
  inspect_process)`; each run is a child with call label `iteration_NN`. Inspection: an excepted child ends the chain
  (301), a killed child (302). Otherwise handlers (methods marked `@process_handler(priority, exit_codes, enabled)`) are
  called from high priority to low; a handler limited to `exit_codes` is skipped for other exit statuses; a handler that
  acts returns a `ProcessHandlerReport(do_break, exit_code)`. Matrix: report with exit code 0 means restart, non-zero
  means abort, whether the child succeeded or failed; no report and success means done. A failed child with no report
  follows `on_unhandled_failure`: `abort` (default, 402), `pause`, `restart_once`, `restart_and_pause`. Every handler
  considered and its result are appended to the node's `considered_handlers` extra, one list per iteration. Handlers
  can be switched or re-prioritised per run through `handler_overrides`.
- Law: the matrix (restart.py 270 to 276); stop at `iteration >= max_iterations` with 401, or, if
  `pause_on_max_iterations`, reset the counter to 0 and pause (379 to 414).
- Sizes: `max_iterations` default 5 (lines 161 to 166); exit codes 301, 302, 401, 402 (199 to 208); `restart_once`
  allows one extra run after an unhandled failure (332 to 343).
- Conditions: handlers with equal priority run in an order that "is not well defined" (utils.py 72 to 73); outputs of
  the last child are exposed; changing an output's content must go through a calcfunction "in order to not lose the
  provenance" (restart.py 426 to 428).
- Cannot do: none stated.
- Depends on: AR2-16, AR2-9 (pause).
- Place: `engine/processes/workchains/restart.py` 33 to 460; `engine/processes/workchains/utils.py` 23 to 136.

## AR2-18. The cache key: what goes into a node's hash, and how a hit is stored (X-095 aiida-core; P08-41)
- What it is: as P08-41, with the code's content and differences. The objects hashed are the class, the attributes
  less `_hash_ignored_attributes` and `_updatable_attributes`, the repository hash, the computer's UUID; for a process
  node also each input's hash by link label, except `CALL_CALC` and `CALL_WORK` links. For a calculation job the
  ignored attributes are `queue_name`, `account`, `qos`, `priority`, `max_wallclock_seconds`, `max_memory_kb`,
  `version`, and the updatable ones include job state, remote workdir, retrieve lists and scheduler job id. The hash is
  kept in the extra `_aiida_hash` (P08-41 has "a node property"); a lookup is a query on that extra for the same class
  (`subclassing=False`). In `store()`, when caching applies and a match is found, `_store_from_cache` copies the
  attributes (not the sealed flag) and reuses the repository without copying files (the repository "automatically
  deduplicates the content"), stores, links clones of the outputs, and sets `_aiida_cached_from` to the source UUID. A
  calculation job taken from the cache has an exit status already, so `run` returns it without upload: "this node was
  taken from the cache, so the process should not be rerun".
- Law: same hash of (class, hashed attributes, repository hash, computer UUID, input hashes) means same result; the
  first valid match is used (`orm/nodes/caching.py` 115 to 130).
- Sizes: none stated.
- Conditions: a source with RETURN links cannot be used ("Cannot use cache from nodes with RETURN links", node.py 922
  to 924).
- Cannot do: none stated.
- Depends on: AR2-19, AR2-20.
- Place: `orm/nodes/caching.py` 17 to 159; `orm/nodes/process/process.py` 35 to 130; `orm/nodes/process/calculation/calcjob.py`
  164 to 188; `orm/nodes/node.py` 843 to 940; `engine/processes/calcjobs/calcjob.py` 638 to 653.

## AR2-19. What may serve as a cache: finished and sealed, not failed in a listed way, versions that match (X-095 aiida-core; P08-41)
- What it is: a process node is a valid cache only if its `_aiida_valid_cache` extra is not False, it is finished and
  sealed, it is not a task node with RETURN links ("Matching input hashes do not guarantee the same returned node
  identities"), container inputs and created containers still match their stored hashes ("Membership edits invalidate
  the root hash"), its process class loads, and the class's `is_valid_cache` agrees: an exit status whose exit code has
  `invalidates_cache=True` excludes it. A run can opt out with `metadata.disable_cache`. A calculation job and its
  parser may declare `CACHE_VERSION`; the values are written into a node attribute, which is hashed, so a changed
  version gives a different hash.
- Law: `return not cls.spec().exit_codes(exit_status).invalidates_cache` (process.py 1244).
- Sizes: calculation job exit codes that invalidate the cache: 100 no retrieved folder, 110 out of memory, 120 out of
  walltime, 131 invalid account, 140 node failure, 150 stopped by monitor, 160 stashing failed (`calcjob.py` 530 to
  549).
- Conditions: overriding `is_valid_cache` must still return False where the base does, "Otherwise, the
  `invalidates_cache` keyword on exit codes may have no effect" (process.py 1234 to 1237).
- Cannot do: none stated.
- Depends on: AR2-18.
- Place: `orm/nodes/process/process.py` 41 to 112; `engine/processes/process.py` 1227 to 1246;
  `engine/processes/calcjobs/calcjob.py` 528 to 549, 681 to 698.

## AR2-20. Caching off by default, switched on per process type by patterns, the most specific pattern deciding (X-095 aiida-core; P08-41)
- What it is: P08-41 says users "can activate it for all calculation types or only for specific ones". The code's rule:
  `caching.default_enabled` (default false), `caching.enabled_for` and `caching.disabled_for` (lists of entry-point
  patterns with wildcards, default empty). If only enable patterns match, caching is on; only disable patterns, off; if
  both match, the pattern matched by all the others is the most specific and decides; two most specific, or none, is a
  configuration error.
- Law: the most-specific rule (manage/caching.py 168 to 199).
- Sizes: defaults false, [], [] (schema 163 to 180).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: `manage/caching.py` 148 to 204; `config-v9.schema.json` 163 to 180.

## AR2-21. A lost task is recreated by hand, at the risk of a double run (X-095 aiida-core)
- What it is: "When RabbitMQ loses the process task before the process has completed, the process is never picked up
  by the daemon and will remain 'stuck'. This method recreates the task, which can lead to multiple instances of the
  task being executed and should thus be used with caution." `revive_processes` sends `continue_process` again for
  each named process; it requires the daemon running and is to be used "only as a last resort" after checking daemon
  and broker status and trying `play`.
- Law: none stated.
- Sizes: none stated.
- Conditions: the daemon must be running (control.py 86 to 87).
- Cannot do: it cannot tell whether the original task still exists; duplicates are possible (lines 77 to 79).
- Depends on: AR2-4 (which absorbs some duplicates).
- Place: `engine/processes/control.py` 67 to 104.

## AR2-22. A static graph of steps with checkpointable scheduling: dispatch every step whose predecessors are done (X-095 aiida-core; read in part)
- What it is: a newer kind of process, `engine/processes/graphs/`, "Checkpointable scheduling decisions for static
  graphs". `GraphRun` holds how far a graph has progressed, separate from dispatch ("dispatch itself belongs to
  GraphProcess"): `instances`, `dispatched` (instance to pk), `done`, `passed`. `step()` first continues running loops,
  then in up to as many passes as there are steps begins every undispatched step whose predecessors are all done or
  passed ("Each productive pass starts at least one previously undispatched step"); expression steps are evaluated
  without a process; branch and loop controls have their own rules. Only this progress (not the graph or the inputs) is
  checkpointed, with a version that must match on reload; a checkpoint naming an unknown step raises.
- Law: a step is ready when `graph.predecessors(step_id) <= done` (run.py 404).
- Sizes: none stated in the part read.
- Conditions: the graph is static (fixed before the run).
- Cannot do: not established; the IR, lowering, loop and branch members were not read.
- Depends on: AR2-7, AR2-16.
- Place: `engine/processes/graphs/run.py` 9, 196 to 420.

Also seen and not written as separate entries: the state-change timestamp kept as a global variable per process type,
whose failed write on SQLite is ignored because it "is likely to be updated soon again" (`engine/utils.py` 329 to 368);
interruptible futures used to cancel a transport task on pause or kill (`engine/utils.py` 128 to 212).
