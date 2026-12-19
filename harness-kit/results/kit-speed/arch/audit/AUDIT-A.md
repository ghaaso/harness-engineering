# Audit A: the kit's architecture against the job-running software of laboratories, and scheduling

Auditor session (Fable, analyse), started by the top session 470516f5 on the owner's word, 1 December 2026. Brief:
`research-tree/build/briefs/KIT-ARCH-AUDIT.md`. The owner's words in `research-tree/build/KIT-SPEED-STATE.md` ("The
owner on the delivered design", "The owner's go for the audit") outrank it and were read first. Audited:
`docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` (whole) and its notes file, sections 4 to 13,
against `arch/LANE-A.md` (whole) and the texts under `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\A\`.

Standing: nothing was run, built, simulated or counted. No file but this one was written. A statement about a text was
read at the place named, by this session, unless it is marked "lane A's account" or "fragment". T numbers are lane
A's; U numbers are texts that were on disk and that neither lane A nor the design had read (list in section 9).

## 0. The judgment

**Picked from, not used whole.** The design took this field's scheduler and used it as taught, but it set the field's
main model aside as not fitting code and then rebuilt that model's conditions itself without seeing it, and it never
opened the texts on workers that keep their state, which were on disk. So "thin" is only partly the field's fault:
read at the texts, this field states both rows of the gain table in its own terms and holds a worked answer to the
hand-over, and none of that hand-over is in the design.

- **Strongest thing taken:** the part that decides content is apart from the part that runs; the runner is a program
  that starts whatever is ready, wakes on each result and waits for no group (D89). Used as taught.
- **Most important thing left:** what the field teaches about a worker that keeps state: what it buys, what it costs,
  and how its work passes to another worker without loss (section 5). The design's writer is such a worker. The
  design took the gain and none of the cost.
- **Second:** a planning step that one part cannot carry is divided by levels, and found work is added by the engine,
  not by the planner (findings 2, 3 and 5). The design keeps one planner as the gate for every addition.
- **Whose fault "thin" is:** about equal parts the field's nature, the field session's reading, and the design's
  reading (section 3).

## 1. How the audit was done, and the rule each step rests on

Rules are those of the notes file, sections 2.2 and 3.

1. The frame written before reading: the question (used properly, or picked from) and the five verdicts of the brief
   as the fixed scale (A2, A14).
2. Everything of the field taken in before any verdict: the field file, the design, the notes, then the texts (A1).
   Texts were opened where the design takes, changes or drops something, and where a verdict could turn (A4, A21).
3. One row per principle and per candidate part, the same three questions for each: what the text says and where,
   what the design did, the verdict. What the chart lacks is a finding (A3, A11).
4. The unit judged is the mechanism, not the field it was filed under (A16, A18). This decides section 3.
5. Each "opposed here" or "absent here" in the design's chart was checked at the home field: what the result there
   depends on, and whether that is really missing in a coding session once the design's own decisions are in (A23,
   and its sentence that which differences matter depends on the conclusion drawn).
6. How each item is known is kept with it: read here at the place; lane A's account; a fragment; a count of past jobs
   (A9). Two fields saying one thing is support, not a repeat.
7. Statements that conflict were first reconciled by context: workers that keep nothing against workers that keep
   state (A22).
8. My own findings attacked, each with what would undo it (A8, A10): section 8. What was left out: section 9 (A20).

## 2. Row by row

W1 to W9 are the chart's names for lane A's principles 1.1 to 1.9.

**W1. Work, the longest chain, and the bound of a scheduler that never idles.**
*Taught.* T1 slides 6 to 7 (work is the cost on one worker, span the longest chain of dependent work), 23 (no
schedule beats the larger of work over workers and span), 24 to 25 (any greedy schedule takes at most the sum of the
two, so within twice the best), 28 (more workers stop paying near work over span: "This is why we strive to reduce
SPAN!"). T3: the same theorem; an online scheduler needs only the ready set. T2, slide "Greedy scheduler", says what
the proof leaves out: workers in lockstep, the cost of switching, "different operations have very different costs".
*Design.* D80, D89, and the gate's second look in D83 (work over serial part plus largest piece plus check).
*Verdict.* Used as taught. (a) The kept decks prove the bound for equal unit steps; lane A's sentence that it keeps
the same form for uneven tasks names no place and is in no A text on disk. (b) D80 and D89 each ask for a count over
past jobs first (the longest chain; the number of writers at which time stops falling). The field gives both without
history: once a job's places are named, work over span of that job's own graph is the number of writers that can be
used (T1 slide 28). (c) One thing the design should say and does not: a worker that keeps state chains its tasks (U1
3.2, "stateful edges"), so every run adds edges. The span is that of the places plus the runs.

**W2. Idle workers take work; each take costs a reload.**
*Taught.* T2: a worker out of work takes from the far end of another's queue; the number of takes is of order workers
times span, and each costs a "cache reload". T6b: taking "can also backfire when we steal the wrong tasks"; take only
when the task's own time is long against the cost of moving what it needs (bins from 8 down, never below 1/256), or
when the loaded worker's last task "would finish more quickly if stolen"; take from the most loaded; only a task not
yet running.
*Design.* D85 (c), rule 6: an idle writer takes unstarted places of the longest remaining run, never a place in work.
*Verdict.* Used but changed. Sound: the longest run as the place to take from, and only unstarted work moves. Not
sound: the cost test is gone. The chart's row has it ("never a small piece"), rule 6 does not, and for a session the
reload is the dear part by the design's own model. Finding 4.

**W3. Grain: a task must be long against its overhead; engines merge, none splits.**
*Taught.* T9 12.1 and 12.2 ("The overhead of running any job on the grid is usually 60 seconds or more"; "jobs should
run at least 10 minutes"; merging is the planner's, by level, by run time with clusters filled evenly, or by label; a
merged job runs "sequentially on a single node"; merging by run time needs each kind's time beforehand). T4, T5
("Dask will not look inside a function ... it needs your help to find good places to break up a computation"). T7
("at least 1 second"). T6 ("task runtime should be significantly larger than network latency"). U4 adds the form at
run time: a worker runs its single next successor itself, "without returning to the leader".
*Design.* D85's runs; rule 4 and D86 (a place is started when its expected work exceeds a writer's start); the cutter
is a model.
*Verdict.* Used as taught in direction, changed in the measure. Every text asks a wide margin (ten to one in T9,
"significantly larger" in T6, eight to one for an unconditional take in T6b); the design's line is one to one. And
two questions the field keeps apart are merged: whether a piece is worth its overhead (efficiency) and where a ready
piece finishes soonest (time). Finding 4. Runs are grounded in the design on E3, F6 and counts 13 and 15; this field
says the same three times (clustering, grouping, chaining), so the choice stands without the counts.

**W4. Dataflow: a task starts when its inputs exist; there is no plan phase.**
*Taught.* T8 overview ("The data dependencies between these processes implicitly determine the flow of execution").
U1 3.2 (execution "is automatically triggered by the system when their inputs become available"). U6 3.4 ("execution
of tasks may start as soon as the first task is identified, rather than waiting for the entire task graph"). The
condition: every dependence is a declared value and a task does not change what it was given (T8 cache page: "If a
process modifies its input files, it cannot be resumed"; T5: "Don't mutate inputs", "Avoid global state"; U6 3.1:
"Apps must be pure functions, acting only on their input arguments"). One wrongly placed wait makes all serial (T5:
a result awaited inside the loop "would await the result of the computation every time, and so inhibit parallelism").
*Design.* The chart says "Opposed at the root: every piece reads and may write one repository" and keeps three
remains. Then D84 (c) gives a place away the moment its borders are fixed, D85 gives each writer its own copy, D80
takes order only from declared sets, D86 hands each writer its needs as written joins and locations.
*Verdict.* Used, under other fields' names, and "opposed at the root" does not survive the design's own decisions.
Own copies, exact joins and declared write sets are this field's condition, rebuilt. After them a place has declared
inputs (its joins, its locations in the base copy) and a declared output (its change in its own copy), and "give a
place away when its borders are fixed" is the dataflow firing rule. The design credits that rule to chemistry
(section 8) and reports this field as carrying no row. The same mechanism stands in lane A in running form (1.4;
section 3, "The serial start"; candidate part 1). What the misfiling cost: findings 2 and 3.

**W5. A graph not known at the start: three mechanisms.**
*Taught.* T11: a rule marked as a checkpoint; what depends on it is re-evaluated after it ran; an unknown number of
outputs is a directory listed afterwards. T12: a step returns an edit, `additions`, `detours` ("they will inherit
the current FW's children"), `defuse_children`, `update_spec`; T13: each step creates its successor. T9 12.3: a
sub-workflow is planned when it is reached, offered against the cost of planning a large graph at once; recursion
ends at a workflow of compute jobs only. U1 3.1 and 5.3.1: tasks that start tasks let many processes hand out work,
and where one driver could not keep up, the answer was a tree of aggregators.
*Design.* (1) The gate looks twice; a job whose target is found while working runs in one session "with read-only
finders beside it" (an open point, not a part). (2) "A place a writer finds enters through the planner"; a changed
join cancels its places. (3) Nothing.
*Verdict.* Used in part. (1) As taught but thin: finders are named three times in passing, are not among the eight
parts, and a finding is turned into places by the planner's naming, not by a program (finding 3). (2) Changed, not
soundly for the common case: the field's edit is applied by the engine, with different rules for add, insert and
cancel; the design sends every addition through the one serial session, which puts back at the planner the wait on a
model turn that D89 removes everywhere else (finding 2). (3) Absent with no reason recorded; section 13 of the
hypothesis lists W5 as used (finding 5).

**W6. Finished work kept under a key; a failure reruns one step.**
*Taught.* T8 cache page (a hash of all a task depends on; the failures are all inputs outside the key). T7 lineage
("Tasks are assumed to be deterministic and idempotent. Thus, by default, objects created by actor tasks are not
reconstructable"). T9 introduction (a rescue workflow "containing a description of only the work that remains to be
done"). T15 keeps this for a model step by a key over model, instruction, prompt, schema, skills and tools.
*Design.* Results kept as they land (D85); a failure back to the same writer (D87); a changed join cancels (D84); the
whole check on exactly what lands (D88).
*Verdict.* Used as taught, with the right change (keep, never rebuild by running again). Thin in one place: the list
of remaining work from which a stopped job goes on is implied by the dispatcher's record and stated nowhere.

**W7. Which ready task next, and on which worker.**
*Taught.* T6: five aims and "Accomplishing all of these objectives simultaneously is impossible"; a finished task's
dependants first; ties by a count of descendants standing in for the critical path; first tasks released only as
threads free up ("finish existing streams of work before starting on new work"). T6, "Choosing workers": among the
workers that hold at least one of the task's inputs, the one where it "will start running the soonest", counting what
is queued there and the transfer of what it lacks.
*Design.* Rule 5 (longest run first), rule 11 (no new place while the landing backlog is above its size), section 5
(the aims pull against each other). D90: "The job-running field starts the longest task first and fills its wait".
*Verdict.* Task order used as taught. Worker choice, the other half of the same page, is in neither the chart nor
the design (finding 4). D90's sentence is half right: "longest first" is T6; "fills its wait" is in no text as cited
(section 7). The ground this field does give D90 is the future: a call returns at once and the caller goes on (U1
Table 1, "This is non-blocking"; T7; U6 3.1.2). That is D90 (b) exactly, so D90 stands without count 15.

**W8. Deciding and running are separate parts.**
*Taught.* T9 introduction (abstract workflow, planner, executable workflow, the DAG manager; retries and the rescue
list on the running side). T8 ("what" against "how"). T14 (separate processes over queues; "Results are returned in
the order they are completed"). T15 ("Put agents where reasoning is required ... Everything else is deterministic").
Where the record of what runs is kept: U1 ("control state is stored in a sharded metadata store and all other system
components are stateless"); U4 (every job "backed by a file in the job store"; workers are "temporary processes").
*Design.* D89; four of eight parts are programs; the planner decides content only; claims and done-state kept by a
program from observed facts (D85).
*Verdict.* Used as taught; the strongest thing taken. Not taken: T15's rule has the reasoning part write "the
decomposition function" and a program do the cutting; the design's planner names the places itself (finding 3).

**W9. Estimates inside the engine.**
*Taught.* T6b (run time per kind of task, "an exponentially weighted moving average"). T9 12.2.4 (a run time
declared per kind of job). U4 (a job's kind name is "used to let the cluster scaler learn a model for how long the
job will take"). The learned scheduler, fragments only: trained offline "using a faithful simulator"; "never
preempts running tasks".
*Design.* D91 (d): running medians of the job at hand. Section 13 lists W9 as not used.
*Verdict.* The heavy form: not used, for a reason that stands. The light form: used, restricted, and listed wrongly
as not used. Limiting it to the job at hand is the design's choice, not the field's: every engine keeps its figure
per kind across jobs. The reason given ("stage times of a job are not known before it runs") holds for a first job
on a codebase and not after it. Finding 6.

**The nine candidate parts** (lane A section 4):

| part | what the design did | verdict |
|---|---|---|
| 1 dataflow start, no planning gate | D84 (c), credited to chemistry | used; credit and reading wrong (W4) |
| 2 finds as checkpoints, lists expanded by the scheduler | finders in passing; the planner names places | used thin (finding 3) |
| 3 graph edits from any running piece | every addition through the planner | changed, not soundly (finding 2) |
| 4 grain controller | the gate (D83), rule 4, runs | used; measure changed (finding 4) |
| 5 longest chain first, a bound on starts | rules 5 and 11 | used as taught |
| 6 planner and runner apart | D89 | used as taught |
| 7 kept results and a rescue list | kept results; no rescue list stated | used; thin |
| 8 estimator, light form | D91 (d), within one job only | used, restricted (finding 6) |
| 9 the agent as a node among programs | four programs of eight parts | used as taught |

**Absent from the design's chart.**
- Worker choice (T6): described in lane A 1.7 with no consequence drawn; no chart row. Finding 4.
- A sub-job planned when reached: five words in the chart's W5; absent from the design. Finding 5.
- Workers that keep state: unread by lane A; the chart says "taken up in section 12", which says it was not read.
  Section 5.
- Limits per kind of job on what runs at once (U7): not read by lane A. Finding 7.
- Lane A 2.1, the four layers each covering the one above: the field's own form of the owner's principle of parts
  that cover each other; no chart row. The design's part table has the same form, so nothing is lost but the credit.
- No part from this field went through the written transfer test of the notes' section 9, though the method asks it
  of every borrowed part and D89 borrows the greedy bound "whole". The chart's row C1 names its limits; the test
  table does not.

## 3. "Thin": the field's fault, or the design's reading

Three causes, about equal.

**The field's nature.** It runs work that somebody else already cut into tasks with declared inputs, known recipes
and steps that give the same result each time. It has nothing on making the cut, on understanding as the cost of a
start, or on many hands in one text. Its overheads are launches and transfers. Lane A said all this in its section 5,
correctly. The owner had also said that this was not the field he meant.

**The field session's reading.** Lane A left its one open question unread and pointed its successor at pilots and at
two documentations that were never fetched. The texts that answer the question were already in its folder: the
task-and-actor sections of U1, the "Actors" section of U2, the work chains of U3, and U4. A pilot keeps capacity,
not state (U5 abstract and 3.2), so the pointer led to a true and useless answer.

**The design's reading.** Three things.
1. It judged the field by whether it alone carries a row of the earlier ceiling table. That is a test of origin; the
   method's unit is the mechanism (A16), and agreement between fields that did not read each other is support (A9).
   By mechanism both rows are in this field. "The front beside the pieces" is dataflow firing with planning deferred
   (W4, W5; lane A section 3). "Pieces finer" is reachable only under the grain rule and is made by merging fine
   pieces onto one worker (W3). The table itself is arithmetic over past jobs in a model the design dropped; it is a
   weak scale for weighing a field.
2. It filed the field's model as opposed at the root and did not return to that after D84 and D85 had removed the
   opposition (W4).
3. It followed lane A's pointer, read the definition of a pilot, and closed the question. D86 then rules out warm
   writers "because the texts on workers that keep state were never fetched". That is not a reason against the
   alternative; it is a gap.

**What this bears on the size of the gain.** The owner doubts a moderate figure after so much work. From this field:
the bracket of 3.6 to 4.8 is the old model's arithmetic. Under the field's law the cap of the new design is work
over span of the new design's own graph, which nobody has. In that graph one planner's step lies on the span of
every job, so it bounds every job the way a serial part does. The field's levers on exactly that step are findings
3 and 5. Whether they move the cap much is for testing; that the design's cap is set there and not by the
scheduler follows from the teaching.

## 4. What the field teaches that would change the design

Findings, not a redesign. Each: the decision, the change, why it follows, what would undo it.

**Finding 1. The hand-over.** Section 5. Decisions D85, D86, D87, rules 7 and 13.

**Finding 2. Found work is added by the program; only what touches a join goes to the planner.** Decision D84 ("A
place a writer finds enters through the planner"). Taught: an edit to the graph is returned by the step that found
the work and applied by the engine, and the kinds are kept apart: add children; insert a step before my dependants,
who inherit it; cancel what follows (T12). Tasks start tasks (U1 3.1; U6 3.4: "tasks to generate new tasks during
execution"). Lane A, section 3: "the scheduler must accept new pieces from any session, not only from the lead".
Change: the dispatcher adds a found place that touches no written join (the map can tell); the planner sees only
additions that touch a join; "insert before my dependants" exists as its own edit. Why: otherwise every discovery
waits on the one serial session, which is the wait D89 removes elsewhere and the next place the design's own review
says the pile moves to. Undone if most found places touch a join.

**Finding 3. Places are listed by a program from a rule; the planner writes joins and rules, not lists.** Decisions
D84, D85; the design's own weak point "how many places a planner can name". Taught: one task per value on a channel
(T8); a checkpoint's outputs listed after it ran (T11); "plan, shard deterministically, map agents in parallel over
bounded shards, then reduce", with agents only for "synthesizing the decomposition function, inspecting the shards,
and the reduction" (T15); a find that returns a list is expanded by the scheduler (lane A, part 2). Change: where
the places of a join are a set the map or a finder can list (every user of a name, every file of a kind), the
planner writes the rule and the program makes the places; finders become a named part whose output is a list in a
fixed form. Why: it shortens the one serial step and gives coverage by construction. Undone if places cannot be
stated as rules over the map in most jobs.

**Finding 4. One rule of placement: a ready place goes where it will finish soonest.** Decisions D89 (rule 4), D85
(rule 6, runs fixed as "nearby places"). Taught: the worker for a task is the one where it starts soonest, counting
what is queued there plus what it must fetch (T6); take from another worker only if the task then finishes sooner,
or its own time is long against the move (T6b); every take costs a reload (T2). Change: one comparison for every
ready place over the warm writers and a new writer: what the writer still has to do, plus what it must read for this
place. It replaces "expected work exceeds a writer's start" (which compares the wrong pair for time: a new writer
pays when the wait elsewhere is longer than its start, however long the place) and the unconditional take of rule 6.
What a writer has already read is seen exactly by a program at file grain (the chart's row C4), so the second term
has a measure. The ratio of a piece to its overhead stays as a report on efficiency. Undone if reading for a place
cannot be told from files read.

**Finding 5. The alternative missing from D84: planners in levels.** D84 sets none, a full plan, one planner, and a
race of planners side by side. Taught: when planning a large graph at once is the cost, part of it is planned when
reached, by its own planner (T9 12.3); where one deciding process could not keep up, a tree (U1 5.3.1). Change: add
the alternative. The top planner fixes only the joins between boxes; a box's inner joins are fixed inside the box,
at the same time as other boxes'. Then what is serial by nature is the chain of decisions that depend on each
other, not all shared decisions, and section 8's "did not give any way to divide the making of the shared
decisions" is answered by this field. Price in the texts: a planning pass and a manager per level. Undone if boxes
of real code leak decisions across their borders often, or the platform cannot run it; I could judge neither.

**Finding 6. Estimates per kind of place kept across jobs on one codebase.** Decision D91 (d). Taught: W9. Change: a
table of running figures per kind (time per place, pass share, check time), kept per codebase and updated by each
job. It is no trained part. Why: rules 4, 5 and 7 consume estimates, and the first places of every job have none.

**Finding 7 (small). A limit per kind of heavy command.** The design's open point on machine load ("one slot").
Taught: the DAG manager limits how many jobs of each category run at once, each category with its own number (U7).

## 5. The hand-over, and the open question (workers that keep their state between tasks)

**What the field teaches.**
1. Two kinds of worker, and the trade between them. A task runs on a worker that keeps nothing; an actor is "a
   stateful computation". Tasks: fine balancing of load, cheap handling of failure, "high overhead for small
   updates". Actors: "low overhead for small updates", coarse balancing, "overhead from checkpointing" (U1 3.1 and
   Table 2). The actor was added to "amortize the overhead of expensive initializations" (U1 section 7). U2,
   "Actors": "Once an actor is running on a worker it is forever tied to that worker. If that worker becomes
   overburdened or dies, then there is no opportunity to recover the workload"; "high-performing, but not
   resilient". The nearest system to the kit chose the task: one invocation, one result, no memory across
   invocations (T15, non-goals).
2. Work passes between workers only at a step boundary. A running task is not moved (T6b). The state of running code
   cannot be saved from outside: "nearly impossible to save and later reconstruct the entire state of the call
   stack" (U3, II.B.2).
3. So the author makes long work able to pass on. It is written as steps, and what the next step needs goes into an
   explicit context that the engine saves at every step: "in between each step of a work chain, the engine
   automatically saves the progress to allow a restart from the last checkpoint"; "there is no way to pass data
   directly from one step to another", hence a context "persisted between step transitions" (U3, II.B.3). The same
   elsewhere: a step returns `update_spec` for its successors, and `_job_info` can "chain together information from
   the entire history of jobs" (T12, T13); "atomic updates to this state are used to ensure the workflow can always
   be resumed upon failure" (U4); state is saved "whenever a task completes" (U6 3.7). A stateful worker is rebuilt
   by replaying its calls from the last checkpoint its author defined, and the checkpoint bounds the replay (U1,
   the paragraph "Recovering from actor failures").
4. Who goes on is decided by a queue outside the workers. Task messages are durable and acknowledged at completion;
   a worker that misses two heartbeats is taken for dead and its task is queued again; any worker goes on from the
   last checkpoint (U3, III.C). After bounded retries a process is paused, state kept, not failed (U3, "Error
   handling and robustness").
5. The cheapest hand-over is none: with a single next step, the same worker runs it (U4, job chaining).
6. The spare is started ahead. A pilot is a placeholder started before the work; once active it is given tasks (U5).
   A pilot keeps capacity, not state. What it adds to hand-over is timing only.

**Whether the design has it.**
- Has, as taught: the record outside the workers (claims and done-state by a program); the unit of work as the unit
  that is kept; only unstarted work moves; a stalled writer is detected and stopped (rule 13); the same worker goes
  on along a run (point 5).
- Does not have: (a) the saved context. The notes' section 10 says a writer's window is "thrown away at the end of a
  run". When a run ends at its length, a writer is stopped, or a piece leaves the loop "to one fresh, stronger
  session" (D87), the successor gets joins, locations and the failing place, and nothing of what the first writer
  learned. (b) The rule for the place that was in work on a stopped writer: who goes on, and from what. (c) Any
  spare started ahead; section 13 drops it as "small, and no count asks for them".
- So the design's writer is the field's stateful worker with the gain taken (low cost per next place) and none of
  the three prices met. The hand-over is where the design's largest uncounted term, a writer's start, is paid again
  in full. For this field, the owner's memory is right: the problem and its solution are both there (points 2 to 4),
  and the solution is not in the pipeline.

**What follows (finding 1).** A writer writes a short record at every place boundary, in a fixed form, kept by the
program beside the place's result: what it decided that the joins do not say, what it found about neighbouring
places, what is half done. A place in work on a stopped writer returns to the ready set with the last record. One
writer may be started and oriented before it is needed. Per the design's own rule from the agent-systems field (its
chart, row G8), the record holds checkable items (locations, exact forms, test names), not a summary.

**Lane A's question, answered.** "Is a session that has already read the shared context, handed one piece after
another, the kit's form of a pilot?" No. It is the field's actor. The pilot gives only "start it ahead and bind
late". The design's dispatcher already binds late (rules 4 and 6), although section 12 of the hypothesis lists late
binding among the things that are gone.

## 6. Reasons that rest on counts of past jobs, for this field's rows

No new count was made. For each, what the teaching says without the count.

| where | the count used | the field's teaching |
|---|---|---|
| D85 rules out one helper per file or per place | counts 13, 15 | supports it: grain, clustering, chaining (W3) |
| D89 rules out the lead deciding turn by turn | count 15 | supports it: T14; T7; U1's wait for the first k results |
| D90 rules out the waiting session | count 15 | supports it: the future (W7) |
| D80, D89 "count first" (longest chain; writers at which time stops falling) | past jobs | not needed: work over span of the job's own graph (W1) |
| chart W3: "the median piece is 43 s" | count 15 | gives the rule, no number |
| section 13: capacity started ahead dropped, "no count asks for" it | absence of a count | opposes: started ahead where the start lies on the path (U5) |
| D86 (d) warm writers ruled out | none: "never fetched" | not a reason; section 5 |

## 7. Faults in the field file, found at the texts

1. Section 3 and part 5 of lane A: short work is attached to a long task "so its wait is used", citing T10. T10 says
   grouping saves "queueing and execution time ... by attaching short-running downstream jobs to long running
   upstream jobs": the short job is spared a second queue wait. Nothing fills the long job's wait. D90 inherited the
   sentence. D90 itself is unharmed (W7).
2. 1.1: the bound "of the same form (2 - 1/P) with arbitrary node times" has no place and is in no kept A text.
3. 1.2: that a take gets "the oldest, usually largest, piece" is not in T2, which says only "from the end of the
   victim queue".
4. Section 6 judged that none of the unread texts "would change a principle". U1 to U4 add one (section 5).
Every other quotation that was checked agreed with its text: all of T1, T3 to T6b, T8, T9, T11 to T15, and of T7 all
but the page on awaiting results in a loop, which was not opened here.

## 8. My own findings attacked

1. *Finding 1.* The field's checkpoint is exact program state; a session's record is a model's account of what it
   understood and can mislead. What the home result depends on (a complete, exact context) is missing here (A23,
   step 3). Standing: worth testing; undone if a successor handed the record does not start clearly sooner.
2. *Finding 4* needs a figure for what a writer must read for a place. Files already read are a stand-in, not the
   thing.
3. *Finding 5* could fail on the platform, or on couplings across boxes. I read neither the platform's documents nor
   the code-structure field.
4. *Finding 2:* "touches no join" is judged by a map that misses links made at run time. A miss becomes a clash that
   only the landing check catches.
5. *Section 3.* I read one field. That both rows stand in this field does not show the other fields stated them
   less well; it shows that "carries no row" is the wrong test.
6. U1, U3, U5 and U6 are builders' papers, not teaching texts. Only mechanisms were kept; no result figure of theirs
   is relied on. U2, U4 and U7 are system documentation.

## 9. What was read, and what was not

- **Read whole:** the brief; the owner's two sections and his words on lane A in the state file; `LANE-A.md`, its
  state file and manifest; the hypothesis; the notes file from section 2.2 to its end; the notes left by sibling
  sessions in the shared folder.
- **Lane A's texts, read at the place:** T1, T2, T3, T4, T5, T6, T6b, T8 (both pages), T10, T11, T12, T13, T14, T15
  whole; T7's lineage, limit-pending and nested pages whole, the fine-grained page in its opening; T9: the
  introduction whole, 12.1, 12.2 to the start of 12.2.3.1, 12.2.4, 12.3 to 12.3.1.1, 12.3.4, and two single lines
  (the 100 seconds; "sequentially on a single node").
- **On disk, unread by lane A and by the design, read here:** U1 the Ray paper, sections 1 to 4.2.1, 5.2.1 to 8,
  and the paragraphs on recovering from task and actor failures (`ray`). U2 Dask futures page, section "Actors"
  (`dask-futures`). U3 the AiiDA engine paper, introduction, II.B.2 end, II.B.3 start and (c), the calculation-job
  parts on error handling, the transport queue and bundled updates, III whole (`aiida-engine`). U4 Toil's
  architecture page, whole (`toil-arch`). U5 the RADICAL-Pilot paper, sections 1 to 4.3 (`radical-pilot`). U6 the
  Parsl paper, sections 1 (end) to 4.3 (`parsl`). U7 Pegasus 12.4 and 12.5 (`pegasus-optim`).
- **Fragments only** (single matched lines): the learned-scheduler paper; the Snakemake paper; the Colmena paper
  (one line, on keeping nodes "warmed" rather than "repeatedly stopping and starting"); `rp-blocks`; `dask-optimize`;
  Nextflow's `agent.mdx`.
- **Not read:** `aiida-1.0`, `flux`, `deepdrivemd`, `cromwell-cache`, the four surveys; the rest of the Ray, AiiDA,
  Parsl and pilot papers; T9 12.2.5 to 12.2.10, 12.3.2, 12.3.3, 12.6, 12.7; the rest of the Snakemake rules page;
  Nextflow's `workflow.mdx`, `executor.mdx` and two other design records. The three damaged downloads cannot be read.
- **Not on disk, and not fetched** (needs the owner's "approve:"): the documentation of task servers whose workers
  keep state, which lane A named. Section 5 rests on U1 to U4 instead.
- **By the brief, not opened:** the other field files, the measurements, the board's long records. Where this file
  names another field's row (E3, F6, G8, C4), it is from the design's chart, not from that field.
- Nothing was committed. No journal record was added.
