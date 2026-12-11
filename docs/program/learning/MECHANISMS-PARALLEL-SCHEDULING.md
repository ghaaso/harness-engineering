# What the mechanisms of parallel scheduling can and cannot do: greedy hand-out, waves, the slow request, pipelines, interfaces first, the size of a piece

Compiled 2026-12-11 by session e6dc8264 (field session F4 of the kit's bottleneck round), which wrote
`docs/program/hypotheses/KIT-FIELD-4-LANES-AND-PLAN-HYPOTHESIS-2026-12-11.md`, from teaching material it read itself.
The lens is the owner's (CLAUDE.md rule 9): what a mechanism can and cannot do, with its law, its conditions, its
sizes and the counterexample, and the place in the source. No leaderboard figures. This file holds no choice about
the kit; the hypothesis does. Entries marked "derived here" are short arguments of this session that rest on the
entries beside them. Work and span, the greedy bound for two kinds of worker, the slowest of several and Amdahl's law
are already in `MECHANISMS-PERFORMANCE-MODELS.md` (sections 3 and 5) and `MECHANISMS-GRAPH-THEORY.md` (section 5);
they are built on here and not repeated. Line numbers are those of the plain copies under
`C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/F4/`; the state file
`research-tree/build/KIT-FIELD-4-STATE.md` gives each source's address, bytes and why its scope fits.

## Sources

| short | source | read |
|---|---|---|
| **AC** | Acar, "Parallel Computing: Theory and Practice" (Carnegie Mellon 15-210 course book, 2015), `acar-tapp/tapp.txt` | chapters 4 to 8, 11 and 12 whole (lines 334 to 2755, 4428 to 5240) |
| **BS** | Bisseling, "Parallel Scientific Computation", lecture 1.2, "The Bulk Synchronous Parallel Model" (slides), `bsp/psc1_2.txt` | whole |
| **TS** | Dean and Barroso, "The Tail at Scale", Communications of the ACM, February 2013, `tail-at-scale/wayback.txt` | whole |
| **MR** | Dean and Ghemawat, "MapReduce", section 3.6 "Backup Tasks" (field F3's copy) | the section |
| **WI** | Wirth, "Compiler Construction", chapter 15, "Modules and Separate Compilation", `wirth-cc/cc2.txt` | the chapter (lines 2712 to 3150) |
| **RM** | The rustc development guide, "Libraries and metadata", `rustc-metadata/libs-and-metadata.md` | whole |
| **RP** | Crichton, "Evaluating pipelined rustc compilation" (the Rust internals forum, May 2019), `rustc-pipelining/thread.txt` | the opening post and the four replies after it (lines 1 to 140 of 1,724) |
| **IJ** | Bazel, `third_party/ijar/README.txt` (interface jars) | whole |

---

## 1. Handing out a graph of tasks

**1.1 Level by level, and greedy.** A computation is a graph of tasks without cycles; work W is its size, span S its
longest chain; no schedule on P workers is shorter than W/P or than S (AC lines 547 to 554, 803 to 839). Two schedulers
have a proved upper bound. The level-by-level one runs every task of level 0, then of level 1, and so on, and takes
at most W/P + S steps (Brent). The greedy one "never leaves a process idle unless there are no ready vertices" and
takes at most W/P + S (P - 1)/P (AC lines 856 to 957).
- The proof of the greedy bound: every step in which a worker is idle runs all ready tasks, and every longest chain
  of what is left starts at a ready task, so such a step shortens the span of what is left by one; there are at most
  S of them (AC lines 935 to 953).
- Can: both are within twice the best schedule; finding the best is NP-complete (AC lines 849 to 853, 964 to 967).
- Cannot: say where between the two bounds a schedule falls. With steps of equal length the two schedulers have the
  same bound; they part when times are unequal (1.3).
- Derived here from the proof: a step in which every worker is busy shortens the span of what is left only if the
  head of the longest remaining chain is among the tasks run. Giving that head a worker first makes busy steps count
  against the span too.

**1.2 The schedule is made while the work runs, and making it costs.** "The dag unfolds as we run the program", and
the scheduler's own work and time count (AC lines 976 to 993). The plain form keeps one pool of ready work: each
idle worker takes from the head of a queue, new ready work goes to the tail (AC lines 1101 to 1110). "Since the
thread queue is global, the algorithm can only insert and remove one thread at a time. For this reason, centralized
schedulers do not scale beyond a handful of processors." The cost of creating tasks and moving them between queues
is "scheduling friction" (AC lines 1115 to 1132). The remedy is a queue per worker and stealing from another's queue
when one's own is empty (AC lines 1137 to 1158).
- Can (one queue): be exactly greedy and keep one order of preference over all ready work.
- Cannot (one queue): serve workers faster than one queue operation at a time.
- The condition, derived here: the limit is the ratio of one queue operation to one task. The source's tasks are a
  few machine instructions; where a task takes seconds and a queue operation milliseconds, one queue serves
  thousands of workers before it is the bottleneck, and stealing buys nothing.
- Not in this edition of the book: the analysis of work stealing ("we consider work-stealing in greater detail in a
  future chapter", AC line 1157).

**1.3 The superstep: a wave with a barrier.** In the bulk synchronous model an algorithm is a sequence of supersteps
separated by a global synchronisation. A computation superstep costs T = w + l, "where w is the maximum number of
flops of a processor in the superstep. Processors with less than w flops have to wait. This waiting time is called
idle time", and l is the cost of the synchronisation itself. The cost of an algorithm is the sum over its supersteps,
a + b g + c l (BS slides 8, 14 to 16).
- Can: make cost predictable and programs portable: nothing about the machine but four numbers is needed (BS slide 17).
- Cannot: avoid the idle time. It is in the model by definition: every superstep is charged its slowest member.
- With `MECHANISMS-PERFORMANCE-MODELS.md` 3.4 (the largest of n times has no bound in the mean: for exponential
  times it grows like the logarithm of n): the wider the wave, the more of it waits.
- **Counterexample (derived here).** Tasks that all take exactly the same time lose nothing to a barrier; the loss is
  the spread. A level-by-level schedule of unequal tasks is the upper bound of 1.1 by construction.

**1.4 Three ways to say what may run side by side.** Fork-join: branches fork and join in pairs. Async-finish: any
number of branches end at one finish (AC lines 2187 to 2196, 2318 to 2356). Futures: a computation is a value;
whoever needs it demands it; synchronisation follows "data dependencies", not the shape of the code, so "we can
parallelize essentially any piece of computation, even if it depends on other parallel computations" (AC lines 2370
to 2389).
- Cannot (fork-join, async-finish): express work that depends on part of another unfinished piece of work; the
  branches "must be independent" (AC lines 2672 to 2677).

---

## 2. The slow request

**2.1 Fan-out makes the rare slow case the common one.** If one server in a hundred answers slowly and a request
needs a hundred servers in parallel, 63 % of requests are slow (TS lines 41 to 44). In the paper's measured service,
waiting for the slowest 5 % of the leaves "is responsible for half of the total 99%-percentile latency" (TS line 45,
table at 115 to 128).
- This is 1.3 seen from a service: whoever waits for all of a fan-out waits for its slowest member.

**2.2 The hedged request.** Send the same request again and take whichever answer comes first; cancel the other.
"Defer sending a secondary request until the first request has been outstanding for more than the 95th-percentile
expected latency for this class of requests. This approach limits the additional load to approximately 5% while
substantially shortening the latency tail." (TS lines 62 to 65)
- Why it works: "the source of latency is often not inherent in the particular request but rather due to other forms
  of interference" (TS line 65).
- Cannot: help where the slowness belongs to the request itself; a copy of an inherently long request is long too.
- Condition, in the source's words: "effective only when the phenomena that causes variability does not tend to
  simultaneously affect multiple request replicas" (TS line 187).
- A tied request sends both copies at once and lets the first to start cancel the other; it needs cancellation that
  is fast against the request's own time (TS lines 66 to 68, 134 to 138).

**2.3 Backup tasks at the end of a job.** "When a MapReduce operation is close to completion, the master schedules
backup executions of the remaining in-progress tasks. The task is marked as completed whenever either the primary
or the backup execution completes." It is tuned to cost "no more than a few percent" of the resources (MR 3.6).
- Can: cut the wait for the last few tasks, which is where a straggler holds a whole job.
- Cannot: be applied to everything from the start without doubling the work.

**2.4 The canary.** Before fanning a request out to thousands, send it to one or two; fan out only if they answer.
It guards against a request that fails everywhere at once, and costs little because "the system must wait for only a
single server to respond" (TS lines 204 to 211).

**2.5 What does not carry.** "Good enough" answers (give up on the slowest leaves, TS line 203) are for results that
tolerate a missing part. A job in which every part must be right cannot use them.

**2.6 Head-of-line blocking.** A long request in front of short ones delays them all; the remedy named is to "break
long-running requests into a sequence of smaller requests to allow interleaving" (TS line 51).

---

## 3. Using a result while it is still being made

**3.1 Pipelining.** "Decompose a task T into a sequence of smaller subtasks T0, ..., Tk to be performed in that order
and overlap the computation of multiple tasks by starting another instance of the same kind of task as soon as the
first subtask completes." Then several can be "in flight" at once without waiting for one to complete. "When
computing sequentially, pipelining does not help performance"; with parallel hardware it keeps several workers busy
on work that looked serial (AC lines 2509 to 2538).
- With futures it needs no redesign: one function fills an array with futures, another maps over it, and "the i-th
  element of the destination array depends only on the i-th element of the source, thus as soon as that element is
  available, the function g might be invoked" (AC lines 2678 to 2726).
- Cannot (stated as open): scheduling futures well. A value many consumers wait on makes "dag vertices, whose
  out-degree is non-constant" and can be a bottleneck; locality can be lost (AC lines 2734 to 2744).
- Derived here: let a producer emit n items over a time P and consumers need a time W for them once all are out.
  Run one after the other they take P + W. Pipelined they take about max(P + the time of the last item, the first
  item's delay + W): the producer is on the path only while it is the slower of the two. The gain is at most a
  factor two for one producer and one consumer, and is the whole of P when W is the larger.
- Condition, derived here: an item must be final when it is handed on. A producer that may still change an item it
  has emitted turns every early consumer into work that may be thrown away.

**3.2 The same in a compiler's build.** "Start building a crate as soon as the metadata for its dependencies is
available. For a library, there is no need to wait for the code generation of dependencies to finish." The compiler
writes the metadata file "as early as it can", before code generation, and tells the build tool, which starts the
next compilation (RM, section "Pipelining").
- Cannot: cross a step that needs the finished product: "this pipelining isn't possible for binaries, because the
  linking phase will require the code generation of all its dependencies" (RM); nor procedural macros and build
  scripts, which must be complete before their users start (RP lines 52 to 57).
- Conditions named by its author: there must be idle workers ("if your machine is already full on work ... there's
  no benefit to spawning rustc sooner"); the early part must come well before the end of its producer ("if metadata
  is produced 10ms before compilation finishes it's not much of an opportunity"); a graph that is wide everywhere
  gains little (RP lines 50 to 57).

---

## 4. Interfaces first

**4.1 Separate compilation.** A module's "set of exported objects effectively constitutes a module's interface with
its partners. If an interface remains unchanged, a module's implementation can be improved (and corrected) without
needing to adapt and recompile the module's clients." And for a team: "Once agreement is reached about the
partitioning of a system into modules and about their interfaces, the team members can proceed independently in
implementing the module assigned to them." (WI 15.2)
- The mechanism: compiling a module reads the symbol files of what it imports (an excerpt of their symbol tables)
  and writes its own beside its code. Type checks then hold across modules, which independent compilation with a
  linker does not give (WI 15.2, figures 15.1 and 15.2).
- Cannot, said by the source "for the sake of honesty": see a change of meaning. "Exported procedures must in their
  semantics not have altered, because compilers could not detect such changes reliably"; an unchanged interface
  means the declarations and signatures, "and only implicitly ... their semantics" (WI 15.4).
- Cannot: promise that interfaces stay: "later changes in the specification of interfaces are avoidable only rarely"
  (WI 15.2).

**4.2 Keys.** Every symbol file carries a key; a client records the key of each interface it was compiled against;
the compiler and the loader compare keys and refuse a mixture (WI 15.5).
- **Counterexample (WI figure 15.9).** Module B is compiled against A; A's interface is changed and recompiled; C is
  compiled against the new A. B and C now hold different keys for A (8325 and 8912), and the difference is found
  before anything runs. Without keys the mixture "almost certainly leads to disaster when the inconsistent parts are
  bound and executed".
- A key taken from the clock makes every recompilation look like a change. A key computed from the symbol file
  itself (a fingerprint) has "the advantage that every recompilation of the same text generates the same key": a
  change that is undone, or that does not reach the interface, invalidates no client (WI 15.5).
- What must stay out of an interface: anything that changes when only the inside changes (the addresses of exported
  objects, replaced by numbers fixed up at load time), or every inside change invalidates every client (WI 15.4).

**4.3 Cutting an interface out of a finished product.** A compiled Java archive serves as code and as interface, so
"even a change that is insignificant to the compiler (such as the addition of a print statement ...) will cause the
jar to change, and any code that depends on this jar's interface will be recompiled unnecessarily". The interface
archive keeps only what a dependent's compilation reads: no method bodies, no private members, no debugging
information, times set to zero (IJ, "Rationale", "Details").
- **Counterexample to cutting too much (IJ, "Notes").** Package-private members look droppable and are not: tests in
  the same package are compiled apart and read them. What belongs to an interface is decided by who reads it.

---

## 5. Divide and conquer, work efficiency, the size of a piece

**5.1 A loop over independent items as a tree.** Split the range in two, recurse on both halves side by side: O(n)
work and O(log n) span (AC lines 1760 to 1785; with one finish for all branches, lines 2285 to 2356).

**5.2 Work efficiency.** A parallel algorithm that does more work than the best serial one needs more workers just to
draw level. Observed work efficiency is r = T1 / Tseq, the parallel program on one worker over the best serial
program. "A parallel algorithm that runs 10x slower on a single processor than the fastest sequential algorithm ...
We consider such algorithms unacceptable"; at 1.1 to 1.2, acceptable (AC lines 4517 to 4554).
- **Counterexample (AC lines 4564 to 4601).** The array loop of 5.1 forked down to single elements: 0.88 s serial,
  45.97 s on one worker, r about 60; it "would not run faster than the serial algorithm even when using less than
  60 processors". The work was the same; the cost was the creation of a task per element.
- A good parallel algorithm has three properties at once: the same order of work as the serial one, a small r, a low
  span (AC lines 4613 to 4642).

**5.3 The size of a piece (granularity control).** "Work efficiency increases with parallelism and can thus be
controlled by limiting it." With far more possible parallelism than workers, "it would be sufficient to limit the
parallelism so as to feed tens of processors and as a result reduce impact of excess parallelism on work
efficiency": below a threshold size a piece is run serially (AC lines 4653 to 4674).
- After tuning the example of 5.2 runs at r = 1.012 (AC lines 4739 to 4765).
- Cannot: be set once. The right threshold depends on the machine, on the size of an element and on the cost of the
  function applied; a search on one machine "may behave poorly on another" (AC lines 4776 to 4804).
- The automatic form: each parallel region carries a function giving its predicted work; the predicted work is
  mapped to time from measurements made while the program runs; a region whose predicted time is under a threshold
  runs serially, others in parallel (AC lines 4835 to 4919).
- Related, from serving systems: make many more partitions than machines so that load can be moved in small units
  ("micro-partitions", TS lines 189 to 195). The piece should be small against a worker's load and large against
  the cost of handing it out.

---

## 6. What the material read does not cover

The analysis of work stealing (not in this edition of AC). Blelloch and Reid-Miller's paper on pipelining with
futures (four addresses gave "not found"). The law for the best chunk size when task times are random (Kruskal and
Weiss; not had). Schedules in which a task's time depends on how many run at once. A proved bound for a producer and
consumers with release times (3.1's argument is this session's). How good a plan is when a model writes it in parts
or in a forced order: a measurement, not a text. How long a provider's request takes before its first output and
whether its output can be read while it is produced: platform facts, field F5's, not looked up here.
