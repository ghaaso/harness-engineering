# Lane C: the structure of code and of work (graphs, learned models, planning), read for the kit

Field session C of the kit's research and architecture round (top session 470516f5; briefs
`research-tree/build/briefs/KIT-ARCH-COMMON.md`, `KIT-ARCH-LANE-C.md`). Kind analyse, Opus. Nothing here was built, run
or simulated. No design of the whole kit (session D's). Short names: N x.y, D x.y, R x.y = entries of the owner's
learning files (`docs/program/learning/`); "count n" = `units/kit-speed/MEASUREMENTS.md`; T1 to T12 = the teaching texts
of section 0; O1 to O7 = papers (ledger, section 6). Texts are under
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\C\` (MANIFEST.md there).

Status: **complete** (second session, 2026-12-01). The first session wrote 13 principles from papers (7 opened, no
outside teaching text) and stopped at its window. The second read eleven outside teaching sources end to end (compiler lectures
on dependence, a parallel-algorithms chapter on work and span, three design documents of incremental engines in real
use, an impact-analysis lecture, a slicing lecture, a book chapter on how large changes are split in real use, two
repository-map documents and a code-index engineering account) and corrected section A from them: A4 rewritten
(analysis can prove independence; history can only refute it; the read set is partly observable), A2, A3, A5, A8, A11
and A12 rewritten in part, the rest confirmed with their places cited, and five principles added (A14 to A18) that only
the teaching texts gave. Every principle is marked **confirmed**, **rewritten** or **new**. No paper was opened by the
second session. Teaching sources now lead the ledger: 15 (4 the owner's learning files, 11 outside) against 7 papers.

## 0. The texts the design session must read itself (in this order; all end to end; under `research-runs/kit-arch-2026-12-01/C/`)

| # | Text | File | Bytes of text | Why read it |
|---|---|---|---|---|
| T1 | MIT 6.189 lecture 11, "Parallelizing compilers" (Amarasinghe, 68 slides) | `t1-mit6189/lec11.txt` | 32,773 | The three kinds of dependence; privatisation and reduction remove the false ones; granularity (A4, A8, A14) |
| T2 | Stanford CS243 lecture 9, "Basic parallelization" (Lam) | `t1-cs243/L9.txt` | 18,531 | Tests prove independence, not dependence; cheap tests before exact ones; one missed dependence (A4, A15) |
| T3 | CMU 15-210 notes, "Parallel scheduling" | `t2-cmu210/scheduling.txt` (figures garbled; read the PDF beside it for them) | 15,883 | Work, span, greedy within two of best, parallelism W/S (A1, A2) |
| T4 | Bazel, "Skyframe" | `t3-skyframe/skyframe-content.txt` | 9,869 | Dependencies found while working, restart, registered reads, change pruning (A3, A4, A9, A10) |
| T5 | Salsa book, red-green algorithm and durability | `t3-salsa/*.md` | 4,304 | Backdating; durability (A9) |
| T6 | rust-analyzer, "Architecture" | `t3-rustanalyzer/architecture.md` | 28,013 | Summary layer stable over body edits; per-file facts; cancellation; syntax-only robustness (A5, A16, A11) |
| T7 | Software Engineering at Google, ch. 22 "Large-scale changes" | `t4-swegoogle/ch22.txt` | 50,989 | How a large change is split into shards that land alone; aliases; batched testing with culprit finding (A5, A16, A17) |
| T8 | Impact-analysis lecture (notes on Tripathy and Naik, ch. 6) | `t4-impact-lecture/lecture4.txt` | 43,251 (about a third is the lecturer's own code examples) | Impact sets; the actual set is not unique; adequacy before sharpness; the change-propagation loop (A6, A7, A12) |
| T9 | Aider, "Repository map" and its design post | `t5-aider/repomap-*.txt` | 14,187 | Signatures as context, ranked on a file graph under a budget (A11, A12) |
| T10 | GitHub, "Introducing stack graphs" | `t5-stackgraphs/blog.txt` | 18,070 | Cross-file name binding with no build, per-file facts, where it stops (A11) |
| T11 | York EECS 4313, "Slicing" slides | `t4-york/module11-slicing.txt` | 7,516 | Changed no principle; optional |
| H1-H3 | The owner's learning files (N, D, R) | `docs/program/learning/` | 82,061 | Already required by rule 9 |

Of the papers, only O1 (build systems à la carte, sections 2, 3.4-3.7, 4, 5, 8.2-8.3) is worth D's time: T4 to T6 are
its systems in real use, and O1 is the map that names their choices.

---

## A. What governs: the principles and limits, each with what it rules out or forces for a coding job

**A1. A greedy dispatcher needs the precedence, not the durations.** *Confirmed* (T3 3.1-3.2; Graham 1966, H9). Greedy
means: each round, start as many ready pieces as there are free workers. Any schedule can be turned into a greedy one
that is no slower ("you might as well be greedy", T3 3.1); finding the best schedule is NP-complete; every greedy
schedule finishes within work/p + span, at most twice the best (T3 3.2). The proof uses only which nodes are ready, so
it holds for a graph that unfolds while it runs (T3 1: nested fork-join, forks made at run time). *Forces*: a dispatcher
that never leaves a session idle while a ready piece exists. *Rules out*: holding pieces until their sizes are predicted,
and waiting for a complete plan. *Limit* (Graham, no teaching text): anomalies: shorter pieces, fewer dependencies or
more sessions can each lengthen the finish; no greedy order is guaranteed better than another without times.

**A2. The span caps every schedule, and the span is set by how the work is decomposed.** *Rewritten in part* (T3 4;
T1 46-50; T2 25-26). No schedule beats max(work/p, span); parallelism is work/span, and past that many workers the
returns vanish, "which is why ... we strive to obtain algorithms with low span" (T3 4). The teaching texts add what the
first version lacked: span belongs to the decomposition, not to the job. A serial loop nest becomes parallel by
skewing or interchanging it (T1 46-50); a chain of sums becomes a tree of depth log n (T3 2); a reduction runs in
parallel despite its dependence (T1 40-41). Overheads cap it further: Amdahl's serial part, barriers where every worker
waits for the slowest, moving shared data (T2 25). *Forces*: the lever on the ceiling is restructuring the job's
dependences (A14, A16), before more sessions or a better scheduler. The 3.08 ceiling of the earlier rounds is the span
of their model of a job; it is not the span of the jobs. *Not counted*: the true span of any past job.

**A3. Dependencies found while working are the normal case in systems in real use, and those systems run without a
plan.** *Rewritten in part* (T4 "Evaluation"; T6 "Cancellation"; T8 2; O1 2.2, 4). Bazel's functions "can request
SkyKeys in multiple passes if [they] cannot tell in advance all of the nodes [they need]": a request for a value not yet
built returns nothing, the function stops, the value is built, the function runs again (restart); several requests at
once are built in parallel (T4). rust-analyzer cancels any computation whose inputs changed under it, and it is redone
later (T6). In impact analysis the impacts discovered during the change (the discovered set) are the expected
under-estimate of any analysis made before it, and the process is iterative (T8 2). *Rules out*: a complete, fixed plan
of a job's pieces and dependencies before the work, except for propagation jobs with known seeds and a code graph (O2).
*Forces*: one of three answers to a dependency found mid-piece: over-approximate before (A6), restart (redo), or
suspend (wait), chosen per case by redo cost against wait cost (O1 4.3; library w1-0403); requests found together are
served together; and work whose inputs changed is cancelled at once, not finished and then redone.

**A4. Independence: analysis can prove it inside a domain it decides; observation can only refute it; outside the
domain everything is assumed dependent.** *Rewritten* (T2 8, 14-15; T1 16, 23, 43, 60; T4 "Evaluation"; D 4.2). The
first version said independence "can be refuted, never proved". The compiler texts say the reverse for analysis: a
dependence test that finds no solution proves there is no dependence; one that finds a solution says only that there
"may be" one (T2 15); the early tests were built "to prove independence but not dependence" (T2 8). Proof is possible
only where the accesses are known functions (affine indices); "memory disambiguation is undecidable at compile time"
(T2 14), and everything outside the domain is treated as dependent. Data (history, past jobs) can only refute (D 4.2).
Two refinements: a dependence exists when two accesses touch the same place and one writes (T1 16), and checking the
same *value* rather than the same *location* finds more independence (T1 43, 60). Bazel guarantees that independent
functions run in parallel give the sequential result only because every read passes through a registered request;
"read side effects ... are an unregistered dependency" and break it, while writes are allowed if they do not collide
(T4). *For model sessions*: the write set is observed exactly at each tool write (shell writes, 10.2 % of W in count 15,
are not); the read set is observed at file grain by tool reads, which the first version denied; what is unregistered
is shell reads, what the brief carries from the lead's own reads, and the model's memory. *Forces*: declare and enforce
each piece's write set so that disjointness is proved, not predicted; register the brief's sources as the piece's
reads; treat anything unregistered as dependent. *Rules out*: acting on a predicted independence with no proof or check
behind it.

**A5. Pieces depend on summaries, not on bodies; a fixed shared part lets them run apart.** *Rewritten in part* (T6
"hir" crates and "syntax"; T7 "Language support", scoped_ptr case; T9; D 4.3 as analogy). rust-analyzer keeps a summary
of each file ("stable over modifications to function bodies") and holds the invariant "typing inside a function's body
never invalidates global derived data" (T6). Google migrates a widely used interface without one atomic change by
making the old name an alias of the new, moving users shard by shard, then deleting the alias: "type aliasing and
forwarding functions are invaluable" (T7). A repository map gives a model the signatures of the code it uses, not the
code (T9). *Forces*: an interface step (signatures, schemas, shared decisions) before parallel writing; when an
interface must change, change it as expand, migrate, contract, so callers move independently; a check at the join.
*Rules out*: splitting on file boundaries alone, and changing an interface and all its users in one piece.

**A6. Errors in a dependency or impact set are safe in one direction only; adequacy first, sharpness second.**
*Confirmed* (O1 5.1; T2 15; T8 2-2.3; T7 "Testing"). An impact analysis that misses an impacted element "is in fact
useless" (adequacy, T8 2); over-reporting costs sharpness (the share of the system flagged), and on a dense graph the
transitive closure over-reports heavily (T8 2.3). Google runs every test that transitively depends on a change, "probably
overkill" (T7 note 6), and observes that failures far from the change in the graph are rarely caused by it. Two ways
to prune: a distance cut-off, which gives up adequacy, or an incremental build of the set that adds only elements
checked as impacted (T8 2.3). *Forces*: a structure-predicting node is biased to over-report shared parts, the node
behind it catches under-reports, and pruning is by checking, not by cut-off, where correctness is at stake. *Rules out*:
tuning a predictor of independence for precision.

**A7. The plan grows with the work.** *Confirmed* (T8 5; T3 1; T4; O1 2.2-2.3; O2 2.3; O3 3.4; R 2.1). The textbook
change-propagation loop: change an entity, find the entities related to it, change them, repeat, and when no more are
found ask a "guru", a senior developer or a comprehensive test suite (T8 5). The greedy bound holds on a graph that
unfolds as it runs (A1). *Forces*: pieces handed out as they are named, the plan extended from each landed change, the
order found in past work used as the starting guess. *Rules out*: a planning phase that must finish before work starts.

**A8. Granularity: split at the coarsest level that is independent, and no finer than the start cost; the unit of redo
must still be small.** *Rewritten in part* (T1 48-49; T2 25-26, 28; T4 "Incremental linking"; T7 "Merge conflicts";
H10). Parallel inner loops "can even lead to slowdowns" (start-up, teardown, synchronisation); the remedy is not to
split small work, or to move the split outward (T1 48-49); the compiler that tried it found "a lot of inner loops - ran
slower if parallelized", and the outer split needed whole-program (interprocedural) analysis (T2 26, 28). Bazel's
invalidation is all-or-nothing per node, so an expensive step is cut into groups to make redo partial (T4). As writers
multiply, the largest change that lands atomically "counterintuitively decreases" and conflicts grow with change size
(T7). Heartbeat scheduling (H10, a paper) gives the rule for when latent pieces become real: after work worth k times
the start cost, hand out the oldest. *Forces*: find the outermost independent split, which needs a whole-repository view
the lead lacks at its start (a code graph, A11); hand out the oldest unstarted piece; keep each piece's write small
enough that a collision redoes little. *Not counted*: a helper's start cost apart from its piece's own work (count 13).

**A9. Early cut-off releases dependants, and it is engineered, not found.** *Confirmed* (T4 "Incrementality"; T5; T6;
O1 2.3; O2 2.2.2). Bazel's change pruning "resurrects" dependants when a rebuilt value is unchanged (a comment edit
gives the same object file, so no relink); salsa backdates an unchanged result; salsa's durability lets results that
depend only on rarely changing inputs skip the check (T5). rust-analyzer gets cut-off by design: the summary layer
absorbs body edits (T6). *Forces*: classify each landed change (did a summary or signature move?) to release or hold
what waits on it, which a syntax-tree diff can do without a model; mark the parts of the repository the job does not
touch as durable, so pieces resting only on them never wait.

**A10. Parallel and incremental schemes are correct only for pure, registered work.** *Confirmed* (T4; T6 proc-macro
invariant; O1 8.3). Bazel's guarantees need every input requested and every function deterministic (T4);
rust-analyzer runs non-deterministic macro code in a separate process because it "conflict[s] with how salsa works"
(T6). Model sessions are impure on every count. *Rules out*: caching a model's output, or treating a piece as done
because its inputs did not change. *Forces*: an oracle at the end (build, types, tests) and the cheapest check per
piece where one exists.

**A11. Code graphs come in layers of cost and precision, each covering the cheaper one's blind spot.** *Rewritten in
part* (T6 "syntax"; T9; T10; T8 3; T7 "Language support" and scoped_ptr case; O2 6). Syntax trees per file: parallel,
incremental, robust on broken code, and need no build ("without semantic information, you don't need to be able to
build code", T6); they give definitions, references by name and signatures (T9). Name binding across files with no
build (stack graphs): facts extracted per file in isolation, merged at query time; it stops where data flow, inheritance
or generic types decide the binding, and a binding can change because an intermediate file changed (T10). Full semantic
analysis needs the build and is strong for typed code: large automated changes are "much easier" in statically typed
languages and "extra difficult" in Python, Ruby, JavaScript (T7). A call graph ignores dynamic behaviour and returns; a
dependence graph is more precise and costlier (T8 3). What none sees: behavioural dependencies (Hyrum's law), uses in
generated code, races between engineers, found at Google only by tests (T7). *Forces*: the code-graph node is a cascade
(syntax, binding, semantics, tests) with its trust measured per repository and an oracle behind it.

**A12. Predicting the files a task touches is two problems: the starting set needs understanding, the expansion is
mechanical; the target is not unique.** *Rewritten in part* (T8 2-2.3, 5.2; T9; N 9.7-9.10, 13.7, 8.4; H6). The
starting impact set comes from mapping the request's concepts onto code, "difficult to fully automate", and text search
fails when the concept is hidden or its names cannot be guessed (T8 2.1); the candidate set is then grown from it over
dependencies and history (co-change, call-use-define links, layout, recency, frequency), each heuristic judged by
precision and recall (T8 5.2). "Given that one can implement a CR in many ways, the AIS [actual impact set] is not
unique" (T8 2): the files of the final change are one valid answer among several. Aider's map ranks files for context
and leaves "which files need changes" to the user as future work (T9). From the learning files: the prediction is a
relation between task and file, with no per-file identity, and transfer is proved only within one family of graphs.
The owner's ranker: about one right file in seven of its top ten; its top 200 hold 79 to 99 % (H6). *Forces*: the model
(or retrieval) supplies the starting set; the graph and history expand it; both are judged on adequacy, then sharpness.
*Rules out*: a predicted file set as a declared write set.

**A13. A model's plan is unverified; the checker behind it is not a model, and its own gaps go to a slower judge.**
*Confirmed* (T8 5; T7 "Testing", "Reviewing"; T2 28; R 7.4, 5.4). The guru of the propagation loop is a senior
developer or a comprehensive test suite, and "Gurus rarely exist and comprehensive test suites are generally
incomplete" (T8 5.1). Google's reviewers approve by pattern tools what matches the expected change and look by hand
only at the anomalies (T7). "A single missed dependence renders [a] loop not parallelizable ... Ask users for help on
unresolved dependences" (T2 28). *Forces*: every model-made plan paired with a non-model checker; what the checker
cannot settle goes to a slower judge (the lead, a test run, the owner), not back to the generator.

**A14. Only true dependences must order work: output and anti dependences are removed by private copies, and
associative updates by a combine step.** *New* (T1 16, 37-43; T2 24). True: one writes, a later one reads. Anti: one
reads, a later one writes. Output: both write. A loop with anti or output dependences only becomes parallel when each
worker gets its own copy and the last value is assigned after (privatisation, T1 37-39, 43); a loop that accumulates
with an associative operation whose result is not read inside the loop runs in parallel with a combine at the end
(reduction, T1 40-41). *For a coding job*: "two pieces edit the same file" is not a dependence by itself. If neither
reads what the other writes, it is an output dependence: own copies, merged at landing. If both add entries to a shared
list (a registry, an index, a changelog, a table of exports), it is a reduction: own copies plus a combine step. Only
"B needs what A writes" belongs on the span. *Forces*: the landing check classifies each shared file this way; *rules
out*: serialising pieces because they share a file.

**A15. A cheap test first, an exact one behind it, results remembered.** *New* (T2 19-22, 8, 29). Dependence analysis
runs "a series of relatively simple tests" (common-divisor, range overlap), remembers their results because the same
small problems recur, and only then an exact solver; "in practice, we rarely need" the exact one. Its lesson: one
general formulation with a fast path for common patterns ended "years of incremental patches to heuristics" (T2 8, 29).
*Forces*: the independence check of two pieces is a cascade: disjoint declared files (cheap, exact), disjoint symbols
by syntax tree, then binding, then tests; each stage settles most cases and passes the rest down.

**A16. Stage the change so that it stays local.** *New* (T7 "Barriers", scoped_ptr case, "Sharding"; T6; T10).
Google shards a large change "based upon project boundaries and ownership rules into changes that can be submitted
atomically", grouping dependent edits ("a header file and its implementation") into one shard; shards must be
committable independently (T7). Where a shared interface made small changes hard, the remedy was not a larger atomic
change but an alias that made the steps independent (T7). Incremental engines get their parallelism from facts computed
per file in isolation (T6, T10). *Forces*: the kit chooses how a job is staged (interface first, expand-migrate-contract,
dependent edits grouped), because the staging decides how much runs side by side; *rules out*: taking a job's order of
edits as given.

**A17. When changes rarely interact, check them together and find the culprit afterwards.** *New* (T7 "Riding the TAP
train", "Testing"). Google's train: a small random sample of tests per change; the changes that pass are joined; the
union of their affected tests is run once; each failing test is rerun against each change to find the cause. It rests on
two stated facts: the changes are narrow and "correct more often than not". When most shards' unions cover nearly all
tests, adding more changes to the batch is "nearly free". *Forces*: landing several pieces through one check with
culprit finding on failure, only where pieces rarely interact (library c1-0311 to c1-0317 on batch size agrees);
*rules out*: a full check per piece when pieces are many and mostly right.

**A18. Regenerate rather than merge when generation is cheap.** *New* (T7 "Change creation", "Cattle versus pets").
Google keeps change generation automated "so that the parent change can be updated as users backslide ... or textual
merge conflicts occur", and treats each shard as disposable. *For model sessions*: regenerating a piece costs a model's
work, not a script's, so this holds only for pieces a script or a short brief can redo; for the rest the comparison is
redo cost against merge cost (A3).

## B. Each kind of knowledge a job's pipeline needs: who supplies it, when, how it is wrong, who catches it (revised)

| Knowledge | Supplier and when | How wrong, which direction | Caught behind it by |
|---|---|---|---|
| The starting set (what the task is about in the code) | The lead model from the task and a repository map, in its first turn; retrieval by content beside it (A12, T9) | Under: concepts hidden or named unguessably (T8 2.1) | Expansion over the graph and history; the discovered set during work (A7) |
| The pieces | The lead, streamed as it reads; for propagation jobs the closure over the graph from the seeds; staging chosen by the kit (A16) | Under: pieces that appear only after reading; splits past the job's joints (R 3.1) | The plan growing from each landed change; the oracle's errors as new seeds |
| True dependences between pieces | Analysis on declared write sets and registered reads, before each piece starts: proves independence where sets are known (A4); code graph cascade (A11, A15); history (refutes only) | Under where reads are unregistered or code is dynamic | The interface step (A5); cancellation when an input lands (A3); the landing check |
| False dependences (shared file, no read of the other's write; shared list) | The landing check's classification (A14) | Over if every shared file is treated as true | Own copies and a merge or combine step |
| Write sets | Declared per piece; observed exactly at each tool write | Plan: under or over; shell writes unseen | Claims or version checks at the write; a working-copy diff at landing |
| Read sets | Observed at file grain by tool reads; the brief's sources registered with it (A4) | Under: shell reads, the model's memory, the brief's unstated content | Fixed summaries (A5); tests; the final oracle |
| Whether a landed change escapes | Syntax-tree diff of summaries and signatures (A9) | Under for behaviour changes that keep the signature (T7: Hyrum's law) | Tests of the dependants |
| Sizes | Not knowable per piece before the work (A8); past jobs give a distribution | Any figure is an estimate | Amortised hand-out; backup copies of slow pieces (lane A) |
| The largest indivisible part | Set by true dependences, not by files: dependent edits grouped (T7); below a file, functions behind a stable summary (T6) | Not counted how often a large piece could be split below the file | Block claims and line-then-tree merge (library w1-0406: fewer reported conflicts, not fewer wrong clean merges) |

**What cannot be known before the work, and why**: the discovered dependences and impacts (A3; the discovered set of
T8); a piece's size when its cost depends on what it finds (A8); whether a change escapes its summary (needs the
change); interference that merges cleanly and is wrong (needs the joined result run); for jobs that are not
propagation jobs, the pieces themselves; and the "right" file set, which is not unique (A12). **What the solved fields
do instead**: over-approximate before (A6), register and observe during (A4), restart or cancel when a dependence
appears (A3), cut off what did not change (A9), check after (A10, A17), and above all reshape the work so that less
needs knowing (A14, A16).

## C. How the field builds systems as pipelines whose parts cover each other

- **Dependence analysis in a parallelising compiler** (T2 19-29, T1): cheap exact tests in the decidable domain,
  remembered → an exact solver behind them → anything outside the domain treated as dependent → privatisation and
  reduction remove false dependences → whole-program analysis to find the coarse split → the user asked about what
  stays unresolved. The cheap tests' gaps go to the solver; the analysis' undecidable cases go to the person.
- **Bazel's Skyframe** (T4): functions request every input (registered reads) → a missing input stops and restarts the
  function → independent requests are built in parallel → bottom-up invalidation after a change → change pruning
  resurrects unchanged dependants. All-or-nothing invalidation is covered by cutting steps into groups.
- **rust-analyzer** (T6): per-file parse, parallel and never failing → per-file summary stable over body edits → module
  map → bodies and types on demand; cancellation when inputs change; syntax-only tools stand when the build is broken.
- **Large changes at Google** (T7): an index of the codebase and compiler-based tools generate the whole change →
  Rosie shards it by project and ownership, grouping dependent edits → each shard tested on the transitive closure of
  its affected tests (over-approximate) → batched trains find culprits → pattern tools approve the expected, people see
  anomalies → submit → a static check stops backsliding. Analysis misses (behaviour, generated code) are covered by
  tests; test cost by batching; review load by pattern tools.
- **Change propagation in maintenance** (T8): concept location (search, execution traces, a person) gives the starting
  set → dependency and history heuristics grow the candidate set, pruned by frequency or recency → change → the
  discovered set feeds back → a test suite or senior person when the heuristics run dry.
- **Repository map** (T9): syntax trees give definitions and references → a file graph → ranking, personalised to the
  files in the chat → the map cut to a token budget → the model asks for whole files when the map is not enough.
- **Code navigation at scale** (T10): per-file facts at push time (incremental, no build) → merged at query time →
  path search with a symbol stack. Where syntax stops (data flow, generics), more machinery or a precise index is needed.
- From the papers (first session): build systems as scheduler times rebuilder (O1); CodePlan's seeds → graph → block
  edit → change classification → may-impact → obligations → oracle (O2); LLMCompiler's planner → greedy dispatcher →
  executors → replanner (O3); Agentless's narrowing stages each followed by one that covers its blind spot (O4).

## D. Candidate nodes for the kit's pipeline (each: what it must know and when, its trade-off, its neighbour, how it changes a job's shape)

1. **A streamed plan** (A7, O3): pieces handed out as the lead names them. Trade-off: early pieces named on less
   knowledge. Behind it: claims at the write, cancellation (A3), the landing check. Shape: the front stops being serial.
2. **A staging step** (A5, A16): interface first; interface changes as expand, migrate, contract; dependent edits
   grouped. Knows: the shared summaries, from the lead and the code graph. Trade-off: one serial step on the span.
   Shape: pieces that share only a fixed summary run side by side.
3. **A code-graph cascade** (A11, A15, A9): syntax trees per file (no build), name binding, semantic analysis where the
   build exists; change classification on each landing. Knows the repository before the work, updated incrementally.
   Trade-off: strong for typed code, weak for dynamic code. Behind it: tests. Shape: proves disjointness for many pairs;
   releases dependants of non-escaping changes; finds the outermost independent split.
4. **A history node** (A12, A6): co-change counts weighted by one over commit size; expands the starting set; flags
   hot pairs as shared. Trade-off: weak precision; nothing on a new repository. Behind it: claims at the write.
5. **An amortising dispatcher** (A1, A8): greedy on ready pieces, oldest unstarted piece first, nothing finer than the
   start cost. Knows: precedence only.
6. **Registration, claims and the landing check** (A4, A14, A17, A10): write sets declared and enforced, reads
   registered at file grain, each shared file classified as true, output or reduction, own copies merged or combined,
   batched checks with culprit finding where pieces rarely interact, build and tests at landing.

## E. A learned node: the case for and against (reasoned; nothing designed or run)

- **What it could predict**: the starting set of a task (A12), and pairs likely to collide.
- **Against, now**: on the owner's record every learned form ended within about 0.015 of counting on the change
  question (H6); the decision that matters to speed is independence, which analysis on registered sets can prove (A4)
  and no ranker can; a new repository has no history; transfer between people's repositories is not proved (N 8.4); the
  target set is not unique (T8), so precision against one final change understates a predictor and cannot be its goal.
- **For**: the starting set needs understanding of the task (T8 2.1); that is the model's job, helped by retrieval and a
  map (T9); a recall-oriented shortlist errs in the safe direction (A6).
- **So**: no learned node is justified as a decider of independence or of the pieces. The starting set is the language
  model's, with retrieval and the map beside it; the expansion is the graph's and history's, untrained. A trained node
  earns a place only if a count first shows the kit's decisions bounded by the starting set's recall (on past jobs, how
  often a piece's conflict involved a file outside the shortlist). Refuted if, on repositories never trained on, it does
  not beat counting plus retrieval (D 7.2).

## F. Where the systems read here stop

The closest system in real use is Google's large-change pipeline (T7): it shards a change into pieces that land alone,
groups dependent edits, and checks shards in batches. It assumes what a coding job does not give: the whole change is
generated by a tool before sharding, shards are narrow and keep local meaning, and most are right. Build systems and
incremental engines (O1, T4 to T6) need the tasks declared, registered and pure. CodePlan derives pieces exactly but
edits one block at a time (O2 6); LLMCompiler's independence is data flow between calls without shared state (O3);
Agentless is one issue, one fixed pipeline (O4); repository maps leave finding the files to change to the user (T9).
None decides, while a model-made job runs, how to stage and split it so that true dependences alone order its pieces.
Not read: conflict detection by speculative merging (O5), change coupling's limits (O6), planning with external
verifiers (O7); the teaching texts covered the mechanisms the principles needed (co-change heuristics T8 5.2, batched
checks T7, the non-model checker T8 5), so no gap called for them.

---

## 6. Reading ledger (teaching sources read end to end: 15, all held: 4 the owner's learning files, 11 outside; papers opened: 7, all by the first session, 4 read in their method parts, 3 fetched and not read; the second session opened none. Teaching texts lead.)

Outside teaching texts (second session; read by me, all of each):

| # | Source | Where (under `research-runs/kit-arch-2026-12-01/C/`) | Read | Bytes of text |
|---|---|---|---|---|
| T1 | MIT 6.189 lecture 11, parallelizing compilers | `t1-mit6189/lec11.txt` | all 68 slides | 32,773 |
| T2 | Stanford CS243 lecture 9, basic parallelization | `t1-cs243/L9.txt` | all (the matrix slides 16 and 21 garbled as text, their words read) | 18,531 |
| T3 | CMU 15-210 notes, parallel scheduling | `t2-cmu210/scheduling.txt` | all text; the figure overlay on pages 2-3 garbled | 15,883 |
| T4 | Bazel, Skyframe | `t3-skyframe/skyframe-content.txt` | all | 9,869 |
| T5 | Salsa, red-green algorithm and durability | `t3-salsa/` | all | 4,304 |
| T6 | rust-analyzer, architecture | `t3-rustanalyzer/architecture.md` | all | 28,013 |
| T7 | Software Engineering at Google, ch. 22 | `t4-swegoogle/ch22.txt` | all | 50,989 |
| T8 | Impact-analysis lecture (Tripathy and Naik ch. 6) | `t4-impact-lecture/lecture4.txt` | all | 43,251 |
| T9 | Aider repository map, documentation and design post | `t5-aider/` | all | 14,187 |
| T10 | GitHub, introducing stack graphs | `t5-stackgraphs/blog.txt` | all | 18,070 |
| T11 | York EECS 4313, slicing slides | `t4-york/module11-slicing.txt` | all; changed no principle | 7,516 |

(T5 and T9 are two pages each, counted once; with the four learning files that makes 15 teaching sources. Not
fetched: Notkin's slicing lecture, sign-in page; Reps' reachability slides, 403; Edinburgh's dependence lecture, 410.)

Held and read by the first session:

| # | Source | Where | Read by the first session | Bytes |
|---|---|---|---|---|
| H1 | Learning file, neural mechanisms (N) | `docs/program/learning/MECHANISMS-NEURAL.md` | all | 44,308 |
| H2 | Learning file, data steps (D) | `docs/program/learning/MECHANISMS-DATA.md` | all | 22,788 |
| H3 | Learning file, graph-of-thoughts steps (R) | `docs/program/learning/MECHANISMS-REASONING.md` | all | 14,965 |
| H4 | Our models held against the material | `docs/program/learning/COMPARISON-WITH-OUR-WORK-2026-11-25.md` | all | 16,780 |
| H5 | Prior work on file prediction | `docs/program/hypotheses/PRIOR-WORK-2026-11-30.md` | all | 6,086 |
| H6 | Graph transformer hybrid, its two counts and the trees test | `docs/program/hypotheses/GRAPH-TRANSFORMER-HYBRID-2026-11-30.md` | all | 11,829 |
| H7 | The owner's scope for file prediction (r58-0011) | `bash library/lookup.sh -f r58-0011` | all | 1 record |
| H8 | Counts 13, 14, 15 and the ceiling table | `units/kit-speed/MEASUREMENTS.md` lines 205-434; `start/ceiling.txt` | those parts | about 30,000; 1,880 |
| H9 | Graham 1966, multiprocessing anomalies (paper, classic) | `research-runs/kit-algorithm-2026-12-01/text/05-graham-ocr.txt` | all | 18,740 |
| H10 | Heartbeat scheduling, PLDI 2018 (paper) | same folder, `07-hb.txt` | pages 1-3 | 78,637 (about 22,000 read) |
| H11 | Research method rules | `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md` | all | 13,362 |
| H12 | The library's lane on several writers | `bash library/lookup.sh "structured merge"` | the records | 48 records |
| O1 | Mokhov, Mitchell, Peyton Jones, "Build systems à la carte", JFP 2020 | `bsac/` | sections 1, 2, 3.1, 3.4-3.7, 4, 5.1-5.4, 8.2, 8.3, 9.2-9.3 | 159,787 (about 60,000 read) |
| O2 | Bairi and others, "CodePlan", arXiv 2309.12499 | `codeplan/` | 1, 2.1-2.3, 6 | 137,204 (about 35,000 read) |
| O3 | Kim and others, "An LLM compiler for parallel function calling", ICML 2024 | `llmcompiler/` | 1, 2.2, 3, 4, 6 | 118,846 (about 25,000 read) |
| O4 | Xia and others, "Agentless", arXiv 2407.01489 | `agentless/` | 1, 3 | 130,524 (about 22,000 read) |
| O5 | Brun and others, "Proactive detection of collaboration conflicts", FSE 2011 | `crystal/` | fetched, not read | 100,621 |
| O6 | Zimmermann and others, "Mining version histories to guide software changes", TSE 2005 | `zimmermann/` | fetched, not read | 99,822 |
| O7 | Kambhampati and others, "LLMs can't plan, but can help planning in LLM-Modulo frameworks", ICML 2024 | `llmmodulo/` | fetched, not read | 77,397 |

Note: in the appendix below, "O0 heartbeat" means H10.

---

## 7. Appendix: per source as written by the first session (kept as written; section A above supersedes it where they differ)

### 2.1 The learning files (H1 to H4), for this lane's questions

Only the entries that bear on knowing the structure of a job are drawn out here; the files themselves are the record.

- **A prediction about a job's files is a relation between the task and each file, not a property of a file**
  (N 9.7, 9.8; the comparison's demand R1). Two files with the same surroundings get the same vector from any model
  that builds one vector per file, and a score built from two such vectors cannot prefer either. Remedy that carries
  to a new repository: mark the asked-about things inside the computation (N 9.10, "marking the root"), anchor
  distances (N 10.5), or the relation entering the attention score (N 12.7).
- **Counts must survive** (N 9.5): a mean or a softmax cannot count. Change coupling is a count.
- **No identities** (N 9.10, 13.7): a lookup table per file says nothing about a file or a repository it has not seen.
  A node that must work on any person's codebase cannot be a per-repository embedding unless it is fitted inside
  that repository from its own history.
- **Transfer is proved only inside one family of graphs, and is worse for small graphs** (N 8.2, 8.4). Two people's
  repositories are not known to be one family.
- **A dependency can be refuted by data, never proved by it** (D 4.2). Applied to work: "these two pieces are
  independent" can be shown false by an observed conflict; no amount of history proves it for the next job.
- **A split is safe only if the shared part determines one side** (D 4.3, 4.8: the lossless-join test). Read as an
  analogy for splitting work (marked as analogy, not as a result of the source): two pieces can be put back together
  without noise only when what they share (an interface, a key) is fixed and determines each side; a split whose
  shared part determines neither side "gains rows" (here: two pieces each consistent alone, wrong together).
- **Facts known at different times belong in different tables** (D 4.4). Applied: what is known about a job before
  the work (task words, the repository) and what becomes known during it (which files were read, which written) are
  different facts and feed different nodes.
- **All of the data is still a sample** (D 1.2): the owner's 564 jobs are one person's convenience sample; a node
  fitted to them carries his habits.
- **Only what was known at the moment of the question** (D 9.1, 9.4): a predictor used before the work may read only
  what exists before the work.
- **A plan fixed before the run cannot adapt to what is found** (R 2.1); **splitting past the problem's own joints
  adds redundant or wrong branches** (R 3.1); **an outline whose points are expanded each on its own "ignores
  dependencies between points"** (R 3.1, the overview's critique of outline-then-expand); **planning plus execution
  with no verification lets errors compound** (R 7.4); **a judge of the same kind as the generator is a self-judge**
  (R 5.4).

### 2.2 The owner's file-prediction track (H5, H6, H7)

- **Mechanism measured on his repositories**: a ranker of the files a change will touch, from history counts (joint
  change weighted by one over the commit's size), imports and folders, read by trees. Counting is the floor every
  learned form stayed within about 0.015 of. Pooled precision at 10 on the change question about 0.14 (the trees
  test, H6). The trees' top 200 hold 79 to 99 % of right files (H6, count (b)). 86 to 95 % of right files are tied
  (by a link or earlier joint change) to another right file (H6, count (a)), but a file tied to a top-10 file is right
  only 1.7 to 2.7 times as often as others: the tie is common and weak.
- **Can**: narrow a repository to a shortlist that holds most of the right files; rank by history where history
  exists.
- **Cannot**: name the few right files with high precision (about one in seven of the top ten is right on the change
  question); reach right files with no history and no link (30, 66 and 21 % by repository, H6); transfer is not shown
  (three repositories, all in training).
- **GREPO** (read in full by an earlier session, H5): issue text to code locations across 86 Python repositories,
  graph networks with query-relative anchors; "a right node outside the extracted subgraph cannot be recovered".
- **Which assumption fails for the kit**: the track predicts the files of the *final change*. The kit needs, before
  the work, the *pieces* of the job and whether they collide. A file set predicted at one in seven precision is far
  from a read/write set good enough to declare two pieces independent. The direction of its error matters (section
  4).

### 2.3 The counted facts this lane leans on (H8)

- One-file jobs: 191 of 564 (34 % of jobs, 14 % of hours). Files per job median 3, mean 7; 51 median over 240 minutes.
- 78.6 % of files are written once; 1.7 % are written by more than one thread (count 15, item 5).
- The front (lead alone before the first write) is 12 % of W pooled, 51 % in jobs under 7 minutes; 84 % model time;
  only 10 % of it is look-up turns (count 15, item 1).
- The largest piece is 2.1 times the mean piece in median (6.3 over 240 minutes) and holds 21 % of the work after the
  front pooled (count 15, item 5).
- Long commands (over 60 s): 21.6 % of W; a thread waiting alone on one command 15.8 % (count 15, item 3).
- Writing turns: 16 % of W model time; 62 % of write turns write a whole file (count 14, item 4).
- A helper's time to its first write is a median 209 s over 13 turns, 78 % model time; reading is 0.3 % of it; the
  launch is 3.8 s (count 13). A session at work reaches its next new file in 44 to 60 s (count 13, 6b).
- Not counted anywhere: which pieces of a past job were independent of each other; the read and write sets of
  pieces; how much of a piece's time is understanding shared with other pieces.

### 2.4 Graham 1966, list scheduling and its anomalies (H9)

- **Mechanism.** n identical processors; tasks with a partial order (precedence) and times; a fixed priority list L.
  Whenever a processor is free it takes the first task in L whose predecessors are done; it is idle only when no task
  is ready. No task is interrupted.
- **Can (the chain argument, p. 1567-1571).** For any list, whenever a processor is idle, some other processor is
  working on a task of one chain of the partial order. Hence the finishing time is at most the total work over n plus
  (n-1)/n of the longest chain. So a greedy dispatcher that never idles while work is ready is within a factor
  2 - 1/n of the best schedule **without knowing any task's time**; what it needs to know is which tasks are ready
  (the precedence) and that nothing ready is left waiting.
- **Cannot.** (1) Anomalies: shortening every task, relaxing the precedence, or adding processors can each make the
  finish *later*; the factor is bounded by 1 + (n-1)/n' and the bound is reached (examples 5 to 8). (2) Choosing the
  list well needs the times: with "longest remaining chain first" the ratio to the best is still up to 2 - 2/(n+1)
  (concluding remarks). (3) The model has no cost for starting a task, no wrong precedence, no redo.
- **For model sessions.** What carries: the work-span bound is a property of the job's graph (total work, longest
  chain), and greedy dispatch reaches it within a factor of two from precedence alone. What fails: a coding job's
  precedence is not given; it is partly unknown until pieces are read and written, and a wrong "independent" is not a
  relaxed precedence but a conflict that costs redo. The anomaly results warn that dropping dependencies the dispatcher
  is unsure of does not always help even when it is safe.

### 2.5 Heartbeat scheduling, granularity without predicting sizes (H10, pages 1-3)

- **The problem it solves.** Fork-join programs expose far more parallel calls than can pay for themselves: creating a
  thread costs thousands of cycles, and too many threads slow a program "sometimes as much as 50x"; too few starve the
  cores (p. 2). Two older families: granularity control (coarsen the leaves, which needs a cost estimate per call) and
  lazy splitting (split only when another worker asks).
- **Where the older families fail (p. 2).** Granularity control by an oracle needs each call's cost: "it breaks down
  when confronted with parallel functions whose complexity cannot be predicted reasonably precisely, e.g., functions
  whose complexity is data dependent ... and search algorithms". Lazy splitting driven by steal requests can promote
  too much under many requests, or be "too lazy" and blow past the span bound.
- **Mechanism (p. 2-3).** Every parallel call is first run as an ordinary sequential frame. Every N steps the runtime
  promotes the **oldest** (top-most) pending parallel frame into a real thread that load balancing can move. N is
  fixed once per system as a multiple k of the promotion cost.
- **Can.** Total work with overheads at most (1 + cost/N) times the raw work; span at most (1 + N/cost) times the
  fully parallel span; with N = k times the cost, overhead about 1/k (5 % at k = 20) and the span multiplied by k
  (p. 3). Holds for every nested-parallel program, "cannot be defeated by adversarial programs", with no size
  prediction and no tuning. The bound "rests upon promoting the oldest possible frame".
- **Cannot.** It assumes the parallel structure is written in the program (the forks are given); it decides only
  *when* latent parallelism becomes real. It needs enough parallel slack (work over span well above k times the
  processors) for the multiplied span not to matter (p. 3).
- **For model sessions.** What carries: (1) pieces finer than their start-up cost should not be handed out at all; the
  right rule is amortisation (hand out only after enough sequential work has been done since the last hand-out), not a
  prediction of each piece's size; (2) hand out the oldest unstarted piece, the one highest in the plan, which keeps
  the most work behind it. What fails: for a session the "promotion cost" is not a launch (3.8 s) but the context a
  helper must rebuild before it can write (count 13: median 13 turns to a first write), which a fork on the lead's
  cached context would shrink and which no count separates from the piece's own work; and the forks are not written
  in advance: the lead discovers them as it works.

### 2.6 Build systems à la carte (O1): a build system is a scheduler times a rebuilder

- **Mechanism (sections 3.1, 4, 5).** A store maps keys to values; a task description says how to compute one key
  from the values of its dependencies; a build brings a target and everything it depends on up to date. Two choices
  are separable and orthogonal: the **scheduler** (in what order keys are built) and the **rebuilder** (whether a key
  needs work at all). Schedulers: *topological* (compute the whole dependency graph first, then build in order; needs
  every task's dependencies in advance); *restarting* (build in any order, abort a task when it asks for an
  out-of-date key, build that key, restart the task; Excel keeps the discovered order, its "calc chain", for the next
  build so that aborts become rare); *suspending* (pause the task at the request, build the dependency, resume;
  minimal). Rebuilders: a dirty bit; verifying traces (hashes of the dependencies used last time); constructive traces
  (the result stored too, shareable across users: a cloud cache); deep constructive traces (only terminal inputs
  checked). **Early cutoff**: when a rebuilt key comes out unchanged, nothing that depends on it is rebuilt.
- **Static against dynamic dependencies (3.4, 3.5, 3.7).** A task whose dependencies can be read without running it
  (applicative) admits a topological plan made before any work; its dependencies are extracted "without doing any of
  the actual work". A task whose dependencies depend on computed values (monadic: Excel's INDIRECT, Shake's "read the
  list, then need each file") cannot be planned before the build: "it is impossible to compute the dependency graph
  before the build starts" (2.2). Between them, conditional tasks allow a static **over-approximation** of the
  dependency set.
- **Can.** Minimality (each task at most once, only if a transitive input changed) and correctness (inputs untouched;
  every computed key equals a recomputation from the final store) under stated assumptions; parallel builds of
  independent keys with all the complexity confined to the scheduler (8.2: topological starts a task when all its
  dependencies are done; restarting runs n threads on one queue and moves a blocked key to the back, and with the order
  kept across runs "potentially racey dependencies will be separated, giving better parallelism over time"; suspending
  requests several dependencies at once); skipping work already done anywhere (cloud cache keyed by the task and its
  inputs' hashes).
- **Cannot, with the case.** (1) Plan dynamic dependencies in advance (Excel INDIRECT, 2.2). (2) Be minimal with a
  restarting scheduler: "a task may start, do some meaningful work, and then abort, repeating that same work" (4.2);
  the authors add that duplicate work "may often be just a fraction of the overall build cost" and that a suspending
  scheduler is better "only if the cost of avoided duplicate work outweighs the cost of suspending tasks" (4.3).
  (3) Stay correct when tasks are impure (8.3): untracked dependencies (the compiler version not declared),
  non-determinism, volatility. Their remedies: sandboxing, which is "not likely to capture all dependencies", and
  marking an unknowable task volatile, which buys correctness "at the cost of minimality". (4) Deep constructive
  traces need deterministic tasks and give up early cutoff (5.4). (5) Correctness is defined only for acyclic task
  descriptions (3.6). Every dirty-bit and Excel over-approximation errs in one direction only: "it is safe for it to
  make more cells dirty than necessary, but not vice versa" (5.1).
- **What a build system knows that a coding job's plan does not.** The task description is written before the build,
  by a person, and each task names its output key; every task is a function of the values it fetches, so what it reads
  is observable at the fetch; tasks are (assumed) deterministic, so a recorded trace predicts the result. A coding job
  has none of these: the pieces are invented by the model while it works, a piece's outputs (which files it writes)
  are not declared, what it "reads" includes understanding that never passes through a fetch, and the same piece run
  twice gives a different result.
- **Which assumption fails for model sessions, and what still carries.** Carries: the split into a scheduler and a
  rebuilder; the three schedulers as the three answers to "a dependency was discovered while working" (know it before,
  abort and redo, pause and wait); over-approximation as the safe direction for a dependency set; keeping the order
  discovered last time as the next run's starting plan; early cutoff (a piece that turns out to change nothing others
  read releases its dependants at once). Fails: determinism (no cache of model outputs is sound), declared outputs,
  observable reads.

### 2.7 CodePlan (O2): a plan that grows from each edit through a dependency graph

- **Mechanism (2.1-2.3).** Inputs: the repository, seed edit specifications (a natural-language instruction or
  initial edits), an oracle (build, type checker, tests), a language model. A **plan graph** of obligations (block,
  instruction, pending or completed) starts from the seeds. A **dependency graph** of code blocks (imports, calls,
  inheritance, overrides, object creation, field use; built from syntax trees with class-hierarchy analysis) is kept
  up to date incrementally. Each pending obligation in turn: extract the block with a sketch of its enclosing class;
  gather spatial context (related code from the dependency graph) and temporal context (the earlier edits on the plan
  paths into this node, with the relation that caused it, "B calls A"); ask the model for the edit; merge it; update
  the dependency graph; **classify the change** (a method body changed with or without an escaping effect, a
  signature changed, a field, a class, an import) and, by a rule table, find the blocks it **may impact** (callers for
  an escaping body change; callers and override relatives for a signature change; and so on); add an obligation for
  each, with an edge labelled by the relation. When no obligation is pending, run the oracle; its errors become the
  seeds of the next round.
- **Can.** Derive the later pieces of a job from what was actually changed, not from a plan made before the work.
  A change classified as local (not escaping) creates no new obligation: the analysis can say "nothing else waits on
  this". It catches what the build oracle alone cannot: a change of behaviour that still compiles, and the case where
  the build blames the wrong side ("naively trying to fix the build error would end up reverting the seed change",
  section 1). The plan graph records cause and effect, which becomes the next piece's context.
- **Cannot (section 6).** The analysis is as good as the language allows: rich for statically typed code, weak for
  dynamically typed Python or JavaScript; it does not see data flow, dynamic dispatch, "algorithmic dependencies
  (e.g., when input lists are expected to be sorted)", threads or distributed effects; configuration and other
  non-code files are outside the graph. It trusts the model's edit. It edits "one block at a time"; several
  simultaneous changes are future work. The seeds come from the person; the method does not decide what the job is.
- **Which assumption fails for the kit.** CodePlan's jobs are propagation jobs (a migration, an API change): the work
  is a closure over a dependency graph from known seeds. Many jobs in the owner's record are not (research, scripts,
  model runs, pages). What carries: obligations as the unit of work (finer than a file: a block); "may impact" as an
  over-approximating rule that decides what must wait; two pending obligations with no path between them in the plan
  graph and in the dependency graph are candidates to run side by side, which CodePlan itself does not do.

### 2.8 LLMCompiler (O3): a plan as a graph of calls, dispatched greedily, streamed, replanned

- **Mechanism (3, 4.2).** A planner model writes the task list with placeholders ($1, $2) for outputs of earlier
  tasks, which fixes a directed acyclic graph; a task fetching unit, with no model, dispatches every task whose
  placeholders are filled ("a greedy policy") and substitutes the values; an executor runs dispatched tasks at once.
  **Streaming**: the planner's tasks are dispatched as each is written, not after the whole plan. **Replanning**: the
  executor's results go back to the planner, which writes a new set of tasks, until the answer is reached.
- **Can.** Turn a sequence of model turns that each wait on one call into one planning turn plus parallel calls;
  hide the planner's own time behind running tasks when tasks are long: streaming helped where the tool took long and
  not where the tool was short (4.2). The dispatcher is the greedy list scheduler of 2.4 on a graph the model writes.
- **Cannot.** Independence is data flow only: a task depends on another exactly when it uses its placeholder. The
  tasks are calls without shared state (searches, arithmetic, an agent on a sub-question); nothing in the scheme
  expresses two tasks that touch the same file. A plan that cannot be fixed in advance needs a replanning round
  ("for more complex branching it may be better to do a recompilation or replanning"), which serialises again. The
  plan's correctness rests on the planner model and on in-context examples supplied by the user per problem (4.1).
- **Which assumption fails for the kit.** A coding piece's dependency on another is rarely a value passed along; it
  is a shared file, a shared interface, an assumption about code another piece is changing. What carries: the split of
  roles (a model that writes the graph; a dispatcher with no model; executors), greedy dispatch, and streaming the plan
  so that the first pieces start while the rest is still being written (the "front beside the pieces" lever of the
  ceiling table, 3.64 against 3.08, is this mechanism).

