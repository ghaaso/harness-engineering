
---

## D. Invalidation and reuse: what is redone, and what may be reused, after something changed

### S1-32. A task whose inputs can be listed without running it can be ordered beforehand; one whose inputs depend on what it reads cannot
- From: P49-29, P49-32, P49-33, P49-55, P49-59 (Mokhov, Mitchell and Peyton Jones, "Build systems à la carte",
  `kit-arch-2026-12-01/C/bsac/paper.txt` 394-951, 2152-2172, 2405-2467); P49-5 (Salsa, `t3-salsa/algorithm.md` 12,
  47-55); P51-52 (Bazel's Skyframe page, `t3-skyframe/skyframe-content.txt` 25-71); P52-28 (the audit's copy).
- In the field: a task computes one key from the values of the keys it fetches. If its fetches do not depend on any
  fetched value (applicative), its dependencies are found "without doing any of the actual work"; if they do
  (monadic: which cell is read depends on another cell's value), "This cannot be done statically": the task has to be
  run with tracking. A function "can request SkyKeys in multiple passes if it cannot tell in advance all of the nodes
  it needs". One system gives no declarations at all: a script in the user's order, each command traced for what it
  reads, later runs skipping commands whose inputs did not change; it is the one system the paper's model cannot
  express. Cycles: every system discussed is "correct only under the assumption that the given task description is
  acyclic"; loops to a fixed point are encoded as a bounded number of steps (Excel's default 100). [account]
- In the kit: a place is static if the map can list its reads before it is written, and dynamic if what it must read
  turns up while it is written. The record's closed round (group 2, point 5) is the static case.
- Law carried: static reads ⇒ the round's order and its independent sets are computable before any worker starts
  (S1-33, topological); dynamic reads ⇒ only an order found while running. A ring of places that read each other has
  no order at all: it is one piece (the record's section 9, question 5), or a bounded number of passes.
- Condition carried: whether a place is static is partly the code's (S1-15) and partly the worker's: a model's reads
  are not fixed by the place. A registered read outside the given set is the dynamic case showing itself.
- Size carried: none in the field. To be measured: the share of places whose registered reads stayed inside what the
  map listed (the record's measurement 14).
- Group: `new: invalidation and reuse`; 2 (closure); 1.
- Competes with, depends on: S1-25 is the dynamic case built on models; list (d) 5.
- Opened: `skyframe-content.txt` 42-71. The paper's sections 3.4 to 3.8: account only.

### S1-33. Three ways to order the work: fixed beforehand, restart on a missing input, suspend on a missing input
- From: P49-34, P49-35, P49-36, P49-37, P49-45, P49-46, P49-52 (`bsac/paper.txt` 57-84, 346-392, 953-1073,
  1389-1616, 1999-2026); P52-29 (the audit's copy).
- In the field: a build system is a scheduler (the order) composed with a rebuilder (does this key need work), and
  the two choices are independent: of 12 combinations 8 are existing systems and the other 4 work. Topological: the
  order is computed first; "any missing keys or dependency cycles can be detected from the graph and reported to the
  user before any work has commenced"; static dependencies only. Restarting: start in any order; a task that fetches
  an out-of-date key is aborted and later "restart[ed] from scratch"; "not minimal in the sense that a task may start,
  do some meaningful work, and then abort"; one system keeps the order it found and "uses it as the starting point for
  the next build", reducing aborts "often to zero". Suspending: the task waits while its dependency is built, then
  resumes; minimal; suspension is by blocked threads ("can require significant resources, especially if a large number
  of tasks are suspended") or by captured continuations. The rule between the last two: suspending "is better than a
  restarting scheduler only if the cost of avoided duplicate work outweighs the cost of suspending tasks. Note,
  furthermore, that the cost of duplicate work may often be just a fraction of the overall build cost"
  (`bsac/paper.txt` 1002-1073 [opened]). Parallel building "is restricted to the scheduler"; with a restarting
  scheduler a key is sometimes requeued "only because of races", and a kept order separates such keys "over time".
- In the kit: a worker that finds it needs a place that is not finished can be discarded and started again later
  (restart) or kept waiting (suspend); or the order is fixed so that this never happens (topological, S1-32).
- Law carried: suspend iff cost(work repeated on restart) > cost(holding the worker). In the kit's quantities
  [mine]: for a worker of one request the repeated work is at most that one request (its output, and its prefix read
  from the cache), while a held session is re-read at every wake and loses its cached prefix after five minutes
  without a hit (Q4, Q6): the smaller the unit, the further the rule leans to restart. The remembered order becomes a
  fact kept per repository from earlier jobs.
- Condition carried: restart needs a discard that leaves nothing behind (v2: proposals in a copy). The order
  remembered from an earlier job can be out of date and is only a starting point.
- Size carried: none in the field ("often to zero", "a fraction" have no numbers). The costs on both sides hang on
  Q3 and Q13.
- Group: 5 (dispatch) and `new: invalidation and reuse`.
- Competes with, depends on: restart is the record's "discard and make again" (section 5, row 4) met from another
  field; suspend is v2's chain kept in one hand.
- Opened: `bsac/paper.txt` 1002-1073.

### S1-34. Redo only what depends on a change; and stop where a redone thing comes out the same
- From: P49-30, P49-31, P49-38, P49-60 (`bsac/paper.txt` 120-174, 290-294, 668-737, 896-904, 2469-2564); P49-2, P49-3
  (Salsa, `algorithm.md` 10-60); P51-54, P51-55 (`skyframe-content.txt` 88-122); P52-30 (the audit's copy).
- In the field: "A build system is minimal if it executes tasks at most once per build, and only if they transitively
  depend on inputs that changed". What is invalid after a change is "the reverse transitive closure of the set of
  changed input files"; found bottom-up from the changed inputs (best when the same target is built again) or
  top-down from the target (best when "the node graph is large, but the next build only needs a small subset").
  Early cutoff: "When it executes a task and the result is unchanged from the previous build, it is unnecessary to
  execute the dependent tasks"; the same under two other names: backdating ("even though the inputs changed, the
  output didn't") and change pruning ("the nodes that were invalidated due to a change in this node are
  'resurrected'"; a changed comment gives the same object file, so no link) (`skyframe-content.txt` 88-122 [opened]).
  It needs an equality test on results. Correctness: every non-input equals what its task computes from the final
  store, and inputs are untouched. [account, except where marked]
- In the kit: when a place lands during a job, the places to look at again are those that read it, transitively;
  and the walk stops at any place whose outward summary (S1-29) is the same as before.
- Law carried: redo(change) = reverse closure of the changed places over "reads", cut at every node whose summary is
  equal before and after. So a landed piece that changed only bodies invalidates nothing downstream; a changed
  signature invalidates its readers and no further unless their summaries change too.
- Condition carried: needs a summary that is a function of text (S1-29) and equality on it. A worker's product is
  not a function of its inputs (a model's output differs from run to run), so "redo" does not reproduce the old
  result; the cutoff compares summaries, not whole texts, for that reason.
- Size carried: one field size: with a shared cache, a compiler's build of an hour took 3 minutes for a commit that
  did not change the binaries (P49-49) [account]. Nothing for code jobs.
- Group: `new: invalidation and reuse`; 1 (it is the test of whether a margin is still true).
- Competes with, depends on: against re-running the whole check after every landing (the record's group 7, point 4
  sizes the check slots for every returning place).
- Opened: `skyframe-content.txt` 88-122.

### S1-35. What the record of a finished task must hold for it to be skipped or copied: hashes of what it read; inputs alone are not enough when tasks are not deterministic
- From: P49-39, P49-40, P49-41, P49-42, P49-43, P49-44, P49-47, P49-54, P49-56, P49-57 (`bsac/paper.txt` 232-237,
  301-371, 1087-1387, 1764-1809, 2093-2150, 2174-2364).
- In the field: four ways to decide. A dirty bit per key: the mark may over-approximate, "it is safe for it to make
  more cells dirty than necessary, but not vice versa". A verifying trace: the hash of the result and the hashes of
  the dependencies used; skip if all still match. A constructive trace: the same, with the value stored, so that it
  can be copied instead of made; several values per key are allowed "because some build tools are
  non-deterministic". A deep constructive trace: hashes of the terminal inputs only, one lookup for a whole target;
  its conditions: "Tasks must be deterministic: If the tasks are not deterministic then it is possible to violate
  correctness", and "No early cutoff"; the counter-case is a build in which a non-deterministic intermediate was
  remade with a new hash and a downstream file fetched by the deep key no longer fits it ("violates all three
  definitions of correctness"). The task's own script is a dependency (self-tracking); entries carry the version of
  the rule: "If either version changes, then it is as though the key has changed and nothing will match". A task
  with several outputs is one key for the set, and each output must resolve to the same key or the task runs twice.
  Sizes: a hash 32 bytes against a key of 4; one trace per key bounds the store by the number of keys. [account]
- In the kit: the record's group 6, point 6 ("a place whose prefix, text and joins equal those of a place already
  done ... is not run; its result is copied") is a constructive trace. The field says what its key has to be.
- Law carried: reusable(place) iff version(instruction) and the hashes of every text the earlier worker actually
  read are equal now. Keyed on the request and the base text alone (the deep form) it is sound only if every place
  between is deterministic, which a model's write is not: a copied place can then disagree with a neighbour that was
  written afresh. Over-marking as changed is safe; under-marking is not.
- Condition carried: needs the list of what a worker read (registered reads) kept with its product. A piece that
  writes several places is one key.
- Size carried: none for code jobs. Reuse saves a place's whole cost when it hits; no text gives a hit rate.
- Group: `new: invalidation and reuse`; 6 (point 6).
- Competes with, depends on: sharpens the record's group 6, point 6: list (c) 5. Depends on S1-36.
- Opened: account only.

### S1-36. Only registered reads make parallel work equal to sequential work; a shared store punishes what a local run forgives
- From: P51-53 (`skyframe-content.txt` 42-86); P49-48, P49-49, P49-51, P49-53 (`bsac/paper.txt` 1817-1997,
  2031-2091); P52-68 (rust-analyzer, `architecture.md` 260-279).
- In the field: "Since functions can only interact with each other by way of requesting dependencies, functions that
  don't depend on each other can be run in parallel and Bazel can guarantee that the result is the same as if they
  were run sequentially"; "If all the input data of all functions is recorded, Bazel can invalidate only the exact
  set of nodes"; a read "without a registered dependency" can "cause incorrect incremental builds"
  (`skyframe-content.txt` 57-86 [opened]). With a shared cache, "things that are wrong but usually harmless in local
  builds often cause serious problems": irrelevant differences (tool paths, embedded times) stop sharing; an output
  that is not declared is missing when the declared one is copied; a missing dependency is worse because results
  "might only be built once ever". Non-deterministic tasks lower cache hits; volatile tasks "cannot be cached"; rules
  that "mutate a shared file" are excluded from caching by hand. Work that may crash or be non-deterministic is run
  in a process of its own. Sizes from one large build: "on unlimited CPUs the speed up would be less than 10%", and
  "a handful of build tasks ... take up a significant fraction of build time (at least 15%)"; a warm cache, 5 s
  against up to 2 h. [account, except where marked]
- In the kit: (1) the condition under the record's group 1 ("the checks pass alike at any width"): every read of
  every worker registered. (2) Text shared through the cache by exact prefix (Q4, Q5) is a shared store in this
  sense: any irrelevant difference in a program-made prefix (an order of files, a time, an absolute path) ends the
  sharing. (3) A piece that mutates a shared file cannot be reused or run beside its like (S1-5 or the spanning
  piece). (4) A wrong product in a reuse store is copied into every later job.
- Law carried: registered reads for all ⇒ result at any width equals the one-hand result, as far as each task is a
  function; the kit's tasks are not functions, so what carries is the weaker form the record already states (the
  same checks pass) plus the exact form for everything a program makes.
- Condition carried: v2 registers reads; whether a worker can read around the register (a shell command, a tool) is
  a platform fact not in the record.
- Size carried: the build's "less than 10 % from more CPUs" is that build's span (S1-39), not carried.
- Group: 1; 6 (the prefix as a shared store); `new: invalidation and reuse`.
- Competes with, depends on: gives S1-1, S1-8 and S1-35 their condition.
- Opened: `skyframe-content.txt` 42-86.

### S1-37. A unit is redone whole or not at all; a dear unit is cut into groups; a node is split so that its readers depend on as little of it as they use
- From: P51-51, P51-56, P51-57 (`skyframe-content.txt` 5-23, 124-203).
- In the field: "the invalidation of a node is an all-or-nothing affair: when a dependency changes, the dependent
  node is always rebuilt from scratch, even if a better algorithm would exist that would mutate the old value".
  Reasons for not mending in place: "limited performance gains" and the "Difficulty to validate that the result of
  the mutation is the same as that of a clean rebuild would be". Instead a dear step is decomposed (an app's classes
  split into groups compiled apart, so unchanged groups are kept). Nodes are split by what readers need: the state
  of a file (does it exist, its kind) apart from its content, "because the latter can be used in cases where the
  contents of the file are not actually needed". Sizes: none. [account]
- In the kit: a place that failed or was invalidated is written again whole from its inputs; a place too dear to
  redo is cut smaller; and a place's summary is kept apart from its body so that most readers depend on the summary
  only.
- Law carried: no formula. The field's reason carries as a statement about checking: a mended product cannot be
  shown equal to a fresh one without making the fresh one.
- Condition carried: met where places are small enough that redoing is cheap (the record's group 3, "discard-and-
  remake ... is cheap only if the place is small").
- Size carried: none.
- Group: 7 (the size of a piece; the way out) and `new: invalidation and reuse`.
- Competes with, depends on: stands with "few tries, then discard" in the record's section 5, row 4, from a field
  that had the choice and gave its reason.
- Opened: account only.

### S1-38. Work reads an unchanging snapshot; a change makes a new revision and cancels what read the old one; inputs that rarely change are not re-examined
- From: P49-1, P49-4 (Salsa, `algorithm.md` 6-8, 62-77, `durability.md`); P49-58 (`bsac/paper.txt` 2366-2396);
  P52-60, P52-63, P52-66, P52-69, P52-72 (rust-analyzer, `architecture.md` 19-37, 136-151, 202-225, 285-292,
  377-388).
- In the field: the store "always tracks a single revision"; each set of an input increments it. A host "to which
  you can transactionally apply_change"; readers hold "an immutable snapshot". On a change the counter is bumped, and
  a computation that "notices that the counter is incremented" stops itself: "its results are now stale, and it also
  blocks modification of the inputs". Inputs carry a durability; "If a tracked function depends (transitively) only
  on high durability inputs, and you change a low durability input, then we can very easily determine that the
  tracked function result is still valid, avoiding the need to traverse the input edges one by one"; high: library
  code "that aren't actively being edited"; low: the workspace. The inputs are held as plain facts with the build
  tool and the file system kept out; the file layer gives "consistent snapshots". With file watching in place of
  polling, "a running task may become obsolete" and is cancelled and restarted; a precomputed order "cannot be easily
  adapted". Sizes: two durability levels; no numbers. [account]
- In the kit: a round's base text is a snapshot with a number; a landing makes the next number; a worker whose reads
  include something a landing changed is stale and is cancelled; text from outside the workspace (libraries,
  vendored code) is of high durability and its margins are never re-examined within a job.
- Law carried: valid(product) iff no location it read has a last-changed revision above the revision it started
  from; for a product that read only high-durability text, one comparison (the high class's last-changed revision)
  replaces the walk.
- Condition carried: met where landing is by a program on a copy (v2). The cancel is cheap only where the cancelled
  unit is small.
- Size carried: none.
- Group: `new: invalidation and reuse`; 8 (state outside the worker).
- Competes with, depends on: v2 has leases and generations for the same end (the record's section 5, row 3); this
  is the same mechanism with its two refinements (the summary cutoff of S1-34; durability classes).
- Opened: account only.

---

## E. The theory of dispatch

### S1-39. Work, span and the greedy bound: never leave a slot idle while something is ready, and the finish is within twice the best with no knowledge of durations
- From: P52-97, P52-98, P52-99, P52-100, P52-101, P52-102, P52-103, P52-104 (CMU 15-210 notes on parallel
  scheduling, `t2-cmu210/scheduling.txt` 5-291); P51-38 (the heartbeat paper's related work); C50-1, C50-2 (Graham
  1966 through LANE-C lines 440-447).
- In the field: a computation is a graph of dependences; work W is its nodes, span S its longest path. With p
  processors at least max(⌈n/p⌉, d) rounds are needed; "Any greedy strategy will take at most n/p + d rounds", so
  greedy is "at most twice" the optimum; "time = Θ(W/p + S)"; W/S is "the parallelism ... about how many processors
  can be usefully utilized ... Beyond that, the returns begin diminish". Finding the best schedule is NP-complete;
  "There exists an optimal greedy strategy", and not every greedy one is optimal. Graham's system: identical
  processors, a partial order, a priority list; a free processor "immediately ... scans the list L" for the first
  task not begun whose predecessors are complete; no task is interrupted (`kit-algorithm-2026-12-01/text/
  05-graham-ocr.txt` lines 32-64 [opened]); finish at most total work over n plus (n−1)/n of the longest chain,
  hence within 2 − 1/n of the best [account]. The proofs use only which tasks are ready. Limits of the models: no
  cost for starting a task, no wrong precedence, no redo; unit tasks in the pebble game.
- In the kit: W is the sum of the places' times; S is the longest chain of places that truly depend on each other,
  with the spanning piece at its head and the whole check at its tail; p is the slots the meter carries (R3).
- Law carried: finish ≤ W/p + S for any dispatcher that starts a ready place whenever a slot is free; useful width
  ≈ W/S; nothing about durations is needed. The record's bound 1/(s + (1 − s)/p) is the same statement with s = S/W.
- Condition carried: "ready" must be known (S1-32); starting must cost little against a place (the model has no
  start cost: S1-41 puts it back); a place redone after a failed check is new work not in W.
- Size carried: "The true span of any past job" was not counted (C50-24). One bound from what was counted: the
  largest piece held 21 % of the work pooled, so S ≥ 0.21 W and W/S ≤ 4.8 for jobs cut as they then were [mine].
- Group: 5 (one simple dispatcher suffices; its distance from the best is bounded) and 1 (the size).
- Competes with, depends on: against a dispatcher that estimates durations or optimises an order (the record's
  group 5 gives the price of a model-based controller from another field).
- Opened: `05-graham-ocr.txt` lines 1-420 (the system and examples 1 to 3). The course notes: account only.

### S1-40. Under greedy dispatch, more slots, shorter tasks or fewer constraints can each finish later; the damage is bounded
- From: C50-3, C50-4 (Graham 1966 through LANE-C lines 448-451); P52-40 (the audit, from the abstract).
- In the field: "an increase in the number of processing units can cause an increase in the total length of time
  needed to process a fixed set of tasks" (`05-graham-ocr.txt` lines 8-12 [opened]); the same for shortening tasks
  and for relaxing the order [account]. The ratio of the two finishing times is bounded by 1 + (n − 1)/n', "best
  possible in the sense that it cannot be replaced by any smaller function of n and n'" (lines 441-443, found by
  search [opened]). The list alone matters this much: in the paper's third example, "by simply using a different
  list L', we have shortened ω by nearly a factor of two" (lines 376-420 [opened]). With the list ordered by longest
  remaining chain the ratio to the best is still up to 2 − 2/(n+1) [account].
- In the kit: a change that looks like pure gain (another slot, a faster model on some places, a dependence removed
  by S1-5) is not guaranteed to shorten a job run by a greedy dispatcher; the loss cannot pass the bound.
- Law carried: finish(after)/finish(before) ≤ 1 + (n − 1)/n', n and n' the slots before and after: 1.75 at
  n = n' = 4, 1.875 at 8 [mine].
- Condition carried: the model's (fixed list, no interruption, known precedence). The kit's dispatcher may reorder
  when a place finishes, which the model forbids; whether anomalies survive that is not in the text.
- Size carried: the bound only; how often an anomaly occurs is not given.
- Group: 5.
- Competes with, depends on: qualifies S1-39 and every "more width" statement of the record's group 1: a
  comparison of two widths needs the same order of hand-out.
- Opened: `05-graham-ocr.txt` lines 1-420 and lines 441-443, 884, 1381 by search.

### S1-41. Split off a new worker only after enough own work since the last split, and split the outermost part first: overhead and delay are then both bounded with no estimate of sizes
- From: P51-29, P51-30, P51-31, P51-32, P51-33, P51-34, P51-35, P51-36, P51-37, P51-39 (Acar and others, "Heartbeat
  scheduling", `kit-algorithm-2026-12-01/text/07-hb.txt` 26-719); C50-7, P52-37 (second-hand copies).
- In the field: parallel calls run as ordinary calls; every N units of work the oldest pending parallel call is
  promoted to a real thread. With τ the cost of one promotion: total work ≤ (1 + τ/N) w and span ≤ (1 + N/τ) s; with
  N = kτ: "bounded overheads (e.g., 5% for k = 20), while increasing the span by k"; near optimal "for all programs
  with sufficient parallel slackness", w/s ≫ kP (`07-hb.txt` 40-90 [opened]; the Greek letter is lost in the copy).
  The bounds "rest[s] upon promoting the oldest possible frame"; the decision is "processor-local", "never too lazy
  nor too eager", and "cannot be defeated by adversarial programs". What it replaces, each with its failure:
  hand-tuned cut-offs and block sizes (2048 items; min(8P, 2048), which "in an already-parallel context ... might end
  up creating an overwhelming number of threads"); cost prediction ("breaks down when confronted with parallel
  functions whose complexity cannot be predicted"); splitting when another worker asks (a burst of requests "might
  all have to wait ... because the system has been 'too lazy'"); and any "irrevocable sequentialization", after
  which "the work of the sequentialized task, which is large, now directly factors into the span". Sizes [account]:
  τ measured 1.2 to 1.9 µs, N set to 30 µs; below 10 µs over-parallelised, above 100 µs under-used; hand-tuned codes
  showed thread-creation overheads over 25 % in 10 of 28 cases, heartbeat under 5 % in all, with threads fewer "in
  many cases at least one order magnitude". Mechanics: a join counter per thread, a pool of ready threads; a loop is
  one descriptor split in half at promotion. Condition: the forks are written in the program; it decides only when
  latent parallelism becomes real.
- In the kit: a worker holding a piece with independent parts hands one off only after it has itself done k times
  what a hand-off costs, and hands off the largest (outermost) remaining part.
- Law carried: tokens ≤ (1 + 1/k) × the one-hand tokens; longest chain ≤ (1 + k) × the fully split chain. τ → the
  cost of starting a worker; N → own work between two hand-offs; "oldest frame" → the largest remaining independent
  part; the loop descriptor → a list of like places halved at each hand-off.
- Condition carried: "the forks are given" is met only where the independent parts of a piece are known from the
  map (S1-3). Slack w/s ≫ kP is the record's Q12, not measured.
- Size carried: τ here is between a launch of 3.8 s and a helper's median 209 s to its first write (C50-24;
  `MEASUREMENTS.md` line 214 [opened]; the start cost apart from useful reading was "not counted"). At k = 20 that
  puts N between about 76 s and about 70 minutes of own work per hand-off [mine]: with workers that are sessions the
  5 % rule allows a split only on pieces of the order of an hour; with a worker of one request, τ is one start and N
  is of the order of a minute. The size hangs on Q13 and on what a start costs in tokens (Q3).
- Group: 7 (the size of a piece) and 1.
- Competes with, depends on: against the cut made wholly beforehand into more pieces than slots (the record's group
  1) and against a piece size from a measured order (group 7): list (d) 1. The field's verdict on fixed cut-offs
  ("no guarantee ... on different input data") is about the first.
- Opened: `07-hb.txt` 40-90; `MEASUREMENTS.md` line 214.

### S1-42. A plan written by a model as a graph of calls, handed out by a program as inputs arrive: what the model's turn costs and where it stops paying
- From: C50-5, C50-6, C50-18 (LLMCompiler and the learning file R 3.1, through LANE-C lines 566-578, 397-399);
  P52-33 (the audit's copy).
- In the field: a planner model writes tasks with placeholders for earlier outputs; a fetching unit "with no model"
  starts every task whose placeholders are filled; tasks are started as they are written (streaming). Sizes
  (`kit-arch-2026-12-01/C/llmcompiler/paper.txt` 259-263, 915-923, 987-993, 1091-1103, found by search [opened]):
  streaming gave 1.30 (21.72 s → 16.69 s) where tool calls were long enough to "hide the Planner's latency", and 1.01
  and 1.03 where they were short; it is "not achieving the N× latency speedup", "mostly due to the overhead
  associated with [the] Planner and final answering process that cannot be parallelized": 1.88 s and 1.62 s, "more
  than half" of one benchmark's latency; and "the straggler effect": the slowest of the parallel calls took 1.13 s
  against a mean of 0.61 s. Its conclusion: "(i) reduce the planner overhead and (ii) minimize the occurrence of
  stragglers". Limits [account]: a task depends on another "exactly when it uses its placeholder" (calls without
  shared state: nothing expresses two tasks that touch one file); "for more complex branching it may be better to do
  a recompilation or replanning". From the learning file: a split finer than the problem's joints adds wrong
  branches; expanding the points of an outline one by one "ignores dependencies between points".
- In the kit: the planner as the one centre made of model turns (the record's group 5, point 2), with a measured
  case of its share and of the straggler at the join.
- Law carried: time = planner + max over parallel tasks + join; with the planner and the join fixed, width shortens
  only the middle, and the middle is its slowest member.
- Condition carried: tasks there are look-ups of about a second; places take tens of seconds, so the planner's
  share is smaller in the kit and the straggler's larger [mine]. Dependence as "uses an output" misses S1-1's anti
  and output dependences.
- Size carried: the field's figures are for look-up tools and are not carried. The straggler ratio (slowest about
  twice the mean of a handful) is the kind of spread the record's group 2 lap rule needs measured (Q13's spread).
- Group: 5 and 1 (the planner off the default path); 2 (the straggler).
- Competes with, depends on: against a program's cut (S1-17, S1-24) for who names the pieces: the record's section
  5, row 11.
- Opened: `llmcompiler/paper.txt` at the lines above.
