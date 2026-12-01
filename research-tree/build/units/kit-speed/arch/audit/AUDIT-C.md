# Audit C: the kit's architecture against the field "the structure of code and of work" (2 December 2026)

Audit session C of the kit's architecture round (kind analyse, Fable; top session 470516f5; brief
`research-tree/build/briefs/KIT-ARCH-AUDIT.md`). Audited: `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md`
(D80 to D91) and its notes file from section 4 to the end, against `arch/LANE-C.md` and the texts under
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\C\`.

Standing: nothing was run, simulated, built or counted. No count over past jobs was made. Nothing was fetched. No file
but this one was written. Every statement about the field has its place in a text; "read at source" means read by this
session in the kept text, and section 8 lists what was not read.

## 0. The judgment first

**In two sentences.** The design took this field's main results and used them in the right direction: only true
dependence orders work, the shared summaries are fixed first, own copies remove false order, a program hands out
greedily, a batch is checked together. But it took them as sentences and left most of the machinery that makes those
sentences true in the field's own systems, above all the registration of what each piece reads, so its claim that
independence is "proved from declared write sets" is not what the field teaches, and its expected gain is not derived
from the field's own measure.

- **Used properly or picked from?** Used properly where it was used: no principle of this field is turned against its
  text. Picked from in this sense: of the 25 rows of section 2 (18 principles, 6 candidate parts, the section on a
  trained part), 9 are used as taught (A5, A6, A10, A11, A12, A14, A16, A17, D2), 4 are changed soundly (A1, A8, D1,
  D5), 6 are used only in part with no reason given for the part left (A3, A7, A9, A15, D3, D6), 3 are claimed or
  applied in a way the text does not support (A2 in the gain, A4, A13), 2 are not used for a reason that stands (A18,
  E), and 1 candidate part (D4, the history source) is dropped with no reason. The design read the field file and
  three passages of the texts; where the field file's sentence and the text's mechanism differ, the design has the
  sentence.
- **The strongest thing it took.** That "two pieces touch one file" is not a dependence, that only "B needs what A
  writes" belongs on the path, and that a shared summary fixed first lets the rest run apart (the field file's A14, A5,
  A16; D80 and D84). This is taught exactly so, and it is the field's licence for the whole shape.
- **The most important thing it left.** The read side of dependence. In the field a dependence is a pair of accesses of
  which one is a write; own copies remove the two false kinds and hide the true kind; the systems in real use register
  every read and act the moment a registered input changes. The design tracks writes only (finding 1).
- **On the size of the gain.** The field does not teach a moderate ceiling. It teaches that no schedule beats the
  larger of work over workers and the longest chain, and that the chain is a property of how the work is cut. The
  figure of 3.6 to 4.8 comes from the earlier rounds' table, which is the span of the earlier model on one person's
  jobs; by this field's own teaching it is not the ceiling of the new design (finding 3). The field gives no number in
  its place: it gives the form, and says the number differs by the shape of the job.

## 1. How this audit was done, and on which rule each step rests

Rules are those of the notes file, section 2.2; the method of its section 3 was read as the design's, not copied.

1. **Everything in before any verdict** (A1, A4). Read whole, in this order: the brief, the owner's two sections, the
   field file, the eleven outside teaching texts end to end, the hypothesis, the notes file's sections 2.2, 3 and 4 to
   13. Only then were verdicts written.
2. **One fixed sheet, one row per offer, nothing the field offers left out; empty cells are findings** (A3, A11).
   Section 2 below. Columns fixed before filling: what the text teaches and where; what the design did; verdict;
   at which link a loss happened (text, field file, the design's chart, the design).
3. **The unit is the mechanism, not the sentence and not the system** (A16, A17). For each principle the question was:
   what makes this true in its home system, and did the design carry that? What a system provides is not its mechanism.
4. **The connection inside the source, and the features it depends on** (A23, steps 1 to 3), applied inside one field:
   for each result the design leans on, the features the text's own argument needs were named and looked for in the
   design.
5. **How each item is known** (A9, A21). Marked in every row: a teaching text read end to end; a paper read at the
   passage; the field file's account only; a count of past jobs. A count of past jobs is noted and set aside as a
   reason (the owner's ruling), and the field's own teaching is asked instead (section 4).
6. **Read for what speaks against** (A7). Every "used" in the design's own list (its section 13) was tested against the
   text; the carrying passages were re-read at source.
7. **Conflicts reconciled by context before one side is preferred** (A22). Used once: "never a summary of code" against
   "pieces depend on summaries" (finding 5).
8. **Attack the conclusion; list what it assumes** (A10, A8). Section 7.
9. **Narrowings recorded** (A20). Section 8.

## 2. Every principle and candidate part of the field: what is taught, what the design did, the verdict

Short names: A1 to A18, D1 to D6 and E are the field file's; C1 to C18 are the same in the design's chart. T1 to T11
are the teaching texts as the field file numbers them; slide numbers for T1 and T2 are the footer numbers. O1 to O7
are the papers. "Design" cites the hypothesis.

| # | What the field teaches, with its place | What the design did | Verdict |
|---|---|---|---|
| A1 | A schedule that never leaves a worker idle while something is ready finishes within work/p + span, at most twice the best, knowing only what is ready; finding the best is NP-complete; it holds when forks are made at run time by any piece (T3 1, 3.1, 3.2, read). Limit, from a paper: more workers can lengthen the finish (Graham, abstract seen by search only) | D89: a program starts what is ready, woken by events. Two departures, both named by the design: a ready place starts only if its expected work exceeds a start; no new place while the landing backlog is over its size | **Used, changed soundly.** Both departures lie outside the theorem's model (it has no start cost and no stale work). Not carried: that any piece may fork at run time (finding 2); the width past which more workers stop paying, which the text gives as work over span (T3 4) and which the design leaves to a count |
| A2 | No schedule beats the larger of work/p and span; "we strive to obtain algorithms with low span" (T3 4); the span belongs to the decomposition: a chain of sums becomes a tree (T3 2), a serial loop nest becomes parallel by skewing or transposing (T1 46-50). Overheads: the serial part, barriers where "processors wait for all iterations to finish", moving dependent data (T2 25) | D80 states it and builds on it. Section 6 then takes the expected gain from the earlier table, and D80's refuter is the longest chain counted in past jobs | **Used as taught in D80; not applied to the design's own gain.** Finding 3 |
| A3 | Dependencies found while working are the normal case: a function "can request SkyKeys in multiple passes", a missing one stops it and it is run again, several asked together are built in parallel (T4 Evaluation, read); restart repeats work, waiting pays "only if the cost of avoided duplicate work outweighs the cost of suspending" (O1 4.2, 4.3, read at source); stale work "should be cancelled" (T6 Cancellation, read) | D80 rules out a full plan. D84: work on a place whose join changes is cancelled at once; "a place a writer finds enters through the planner". D90: a blocked writer goes on with a marker | **Used in part.** Carried: no full plan; cancellation, for a changed join only. Not carried, no reason given: cancellation when something a writer read has changed; the choice between redo and wait by cost; several findings served at once; discovery handled by the program that registers work (finding 2). Lost at the design |
| A4 | A dependence is two accesses to one place of which one is a write (T1 16). Analysis can prove independence inside a domain it decides ("to prove independence but not dependence", T2 8; no solution means "No data dependence", a solution means "there may be a dependence", T2 15); outside it everything is dependent ("undecidable at compile time", T2 14). Parallel work gives the sequential result only if every read is registered: "read side effects ... are an unregistered dependency" (T4, read). Field file: declare and enforce write sets, register reads, treat the unregistered as dependent | D80: "order is taken from declared sets and a check". D85: claims kept from observed writes; own copies. Section 8: "independence proved from declared write sets". No read is registered anywhere in the hypothesis or the notes (searched) | **Used but changed; the change is not sound as stated.** The write half is kept (observed, not enforced); the read half is dropped. Disjoint write sets settle one of the three kinds of dependence. Finding 1. Lost at the chart: its row C4 lists only write sets under "forces" |
| A5 | Pieces depend on a summary that is "stable over modifications to function bodies"; "typing inside a function's body never invalidates global derived data" (T6 hir crates, read); an interface is changed through an alias so users move one by one (T7 Language support and the scoped_ptr case, read); signatures alone "may give it enough context to solve many tasks" (T9, read) | D84: the joins are written first, built as stubs and checked by a program; an interface change is staged as add, move, remove | **Used as taught.** One difference to keep in view: in T6 the invariant is guaranteed by how the engine is layered; here a writer can move a summary and this is seen only afterwards (see A9) |
| A6 | An impact set that misses "is in fact useless"; over-reporting costs sharpness; prune by checking each candidate, not by a distance cut-off (T8 2, 2.3, read); "it is safe ... to make more cells dirty than necessary, but not vice versa" (O1 5.1, read at source) | D82: the map is built to over-report; the planner prunes; checks catch a miss | **Used as taught** |
| A7 | The textbook loop: change one thing, find what is related, change that, repeat; ask a senior person or a full test suite when nothing more is found (T8 5, read). In a system: each merged edit is classified and "the right dependencies in the dependency graph" are followed to the affected blocks, which become new obligations (O2 2.1 step 5, 2.2.2, read at source). The order found last time is kept as the next start (O1 4.2, read at source) | Places are given away as named (D84). After a landing the map only says "whether a change moved a signature"; the list of the hypothesis's section 13 reads "a change that moves no signature re-opens nothing". Found places go through the planner | **Used in part.** Growth of the plan by a program from each landed change is not in the fourteen rules; the kept order between jobs is absent from the chart. Finding 2 |
| A8 | Fine splits "can even lead to slowdowns"; the two remedies: "don't parallelize if the amount of work ... is too small", or move the split outward (T1 48-49, read); the outer split needs a whole-program view (T2 26, 28, read); redo is all-or-nothing per unit, so a dear step is cut into groups (T4 Incremental linking, read). From a paper: hand out only after enough work since the last hand-out, the oldest first, with no size estimate, because a scheme that needs estimates "breaks down" where cost depends on the data (H10 p. 2-3, read at source) | D83: a size gate from the map's groups. D85: a writer takes a run of nearby places and pays one start. D89: start a place only if its expected work exceeds a start, "the longest run behind it first" | **Used, changed in one rule, soundly against the teaching text.** The size threshold is T1 49's first remedy. The paper's rule that needs no estimate was replaced by one that needs an estimate of a place's work (the job's running median); no reason is given, and the paper warns of exactly that case. A caution for testing, not a fault |
| A9 | When a redone thing comes out the same, what was invalidated because of it is "resurrected" (T4 Incrementality); an unchanged result is backdated; results resting only on rarely changing inputs skip the check (T5, read whole) | D82 gives the landing line "whether a change moved a signature" | **Used in name only.** Cut-off is the second half of a mechanism whose first half (invalidate by registered dependency) the design does not have, so it has almost nothing to release. No rule says what happens when a signature outside the joins does move. Durability is absent. Part of finding 1 |
| A10 | The guarantees need every input requested and every function deterministic (T4); non-deterministic code is put outside because it "conflict[s] how salsa works" (T6 proc macros); untracked dependencies and non-determinism break caching (O1 8.3, read at source) | A model's output is never cached; a check at each write and a whole check at the end (D87, D88) | **Used as taught** |
| A11 | Facts about code come in layers: syntax per file, no build, parallel, robust on broken code (T6 syntax, read); name binding across files from per-file facts, which stops at data flow, inheritance and generics, and can change because an intermediate file changed (T10, read); full analysis, strong for typed languages (T7 Language support); none sees behaviour (T7 scoped_ptr case) | D82: a map from syntax per file, kept between jobs; a full index as a later layer; tests behind; trust per codebase to be measured | **Used as taught.** The binding layer is not named; over-reporting by name covers its job |
| A12 | The starting set needs understanding ("difficult to fully automate", T8 2.1); the growth is mechanical, from several sources: joint change in history, call-use-define links, layout, developer, recency, names (T8 5.2); the actual set "is not unique" (T8 2); a repository map leaves finding the files to change to the user (T9 Future work) | "The planner starts the list, the map grows it"; a predicted set is never a write set (D91). The map holds syntax facts only | **Used as taught, less one source.** History is the first source the text lists and the field file's candidate part D4; it is in the chart's row and not in D82, with no reason. Finding 6 |
| A13 | What a model plans is unverified; the checker behind it is not a model; what the checker cannot settle goes to a slower judge: "a senior developer or even a comprehensive test suite", and "Gurus rarely exist" (T8 5, 5.1); "Ask users for help on unresolved dependences" (T2 28); pattern tools approve the expected, people see the anomalies (T7 Reviewing) | Programs check at each write and at landing. The joins get a program's check (stubs build, existing tests pass) and "one fresh session that did not write them". The end gets "one fresh reader". The way out of the repair loop is a stronger session, then the planner | **Used in part; one change the field does not support.** The design counts a fresh session of the same model as a check "of another kind". This field's texts give that standing only to a program, a test run or a person. Finding 7 |
| A14 | Anti and output dependences are removed by a private copy, with "a final assignment to maintain the correct value" (T1 37-39); an accumulation runs in parallel if the operation is associative and "the result is never used within the loop" (T1 40-41); only true dependence must order work | D80 (re-opened at source by the design); D85 own copies; D88 "entries added to a shared list are combined" | **Used as taught.** Not specified: who classifies a shared file as true, output or list (the field file gives this to the landing check), and the second condition of the list case |
| A15 | Many small tests are run cheapest first, results remembered, an exact one behind; "in practice, we rarely need" the exact one (T2 19-22). The field file applies it to the question "are these two pieces independent": disjoint files, then symbols, then binding, then tests | D87 orders the correctness checks at a write by rising cost | **Used for another object.** The ordered test of independence between two pieces does not exist in the design (own copies stand in for it; see finding 1). "Results remembered" is not used (finding 4) |
| A16 | A large change is cut "into changes that can be submitted atomically"; pieces "should be committable independently", or dependent edits ("a header file and its implementation") are grouped into one (T7 Sharding, Testing); a shared interface is passed through an alias rather than one large change (T7 scoped_ptr) | D84 stages interface changes; the stubs make each side able to land alone. D85 groups nearby places into one writer's run | **Used as taught for staging.** Grouping is done for the worker's warmth, not for landing: nothing says dependent edits without a seam between them land as one |
| A17 | A batch is checked together and the culprit found afterwards, resting on two stated facts: the changes are "very narrow in scope, preserving local semantics" and "correct more often than not" (T7 TAP train). The text's steps: a sample of tests per change before boarding; the union of affected tests once; "for each nonflaky test that fails, rerun it individually against each change" | D88: all waiting pieces as one batch, the whole check on the joined result, a failed batch split; the condition is stated and a count is named | **Used as taught in its core.** Thinner than the text in four details (finding 4 and section 3, small points) |
| A18 | Changes are regenerated rather than merged where a tool generates them, and each is disposable (T7 Change creation, Cattle versus pets) | Only for the scripted operation of D85 | **Not used beyond that, for a reason that stands**: the text's own condition is cheap generation |
| D1 | A streamed plan (A7; O3 4.2, read at source: streaming gains where tasks are long enough to "hide the Planner's latency": 1.30 on one benchmark, 1.01 and 1.03 on two) | D84: a place is given away once its borders are fixed | **Used, changed soundly**: streamed only behind a fixed border, which is A5 |
| D2 | A staging step (A5, A16) | D84 | **Used as taught** |
| D3 | A code-graph cascade that also classifies each landed change, proves disjointness for pairs and finds the outermost independent split | D82: the map; groups for the gate | **Used in part**: the map and the split; classification as one clause; no pairwise proof |
| D4 | A history node: joint change counted from the repository's own history, to grow the starting set and flag hot pairs | None | **Not used, no reason given.** Finding 6 |
| D5 | An amortising dispatcher | D89 | As A1 and A8 |
| D6 | Registration, claims and the landing check: write sets declared and enforced, reads registered at file grain, shared files classified, batches | D85, D88 | **Used in part**: claims and landing; reads not registered; classification unspecified |
| E | No trained decider of independence or of the pieces; the model supplies the start, the graph grows it | D91 | **Not used, for a reason that stands on the texts**: a ranker cannot prove independence (T2 8, 15) and its target is not unique (T8 2). The other reasons D91 gives are the owner's own record |

**Where the field file itself is thinner than its texts** (the design could not have these, since it did not read the
texts; each is a text item with its place):
- The rule for a read under private copies: "Who did the last write on the location read? Same processor: just read
  the local copy. Different processor: get the value from the writer. No one: get the value from the original array"
  (T1 60, read; the slide's arrows are written here as colons; slides 59 to 66 are partly garbled as text). The field
  file cites the slide only for "finds more
  independence". It is the text's own statement of what own copies still owe to true dependence.
- The two practical conditions of a batch check: failures that exist before the change are set aside ("we also
  aggressively ignore presubmit check failures that preexist the change"), and so are flaky tests ("recently flaky
  tests are now ignored") (T7 Mailing reviewers, Testing).
- A worker that carries no state: "the server is stateless ... the second request should include enough info to
  re-create the context from scratch"; work runs on "an immutable snapshot of the state" (T6 crates/rust-analyzer,
  crates/ide). Bears on the hand-over (section 5).
- A check sized to what a change can reach: "the reverse transitive closure of the set of changed input files" (T4
  Incrementality); "we run each shard over the transitive closure of every test it might affect" (T7 Testing).

## 3. What the field teaches that would change the design if it were used properly

Each is a finding, not a redesign: the decision, the change the teaching asks for, why it follows, where it was lost.

**Finding 1. Dependence is a matter of reads against writes; the design registers writes only.** Decisions D80, D85
(with D82 and D89). The teaching: a dependence exists when two accesses touch one place and one of them writes (T1
16). A private copy removes the two kinds in which nobody needs the other's value (T1 38-39), and for the kind that
remains the text asks, for every read, who wrote the value last (T1 60). A build engine runs independent work side by
side with the sequential result only because each read is a registered request (T4); an incremental engine tracks
"what other tracked functions it depends on, and the revisions when their value last changed" and re-checks exactly
those (T5); work whose inputs changed is cancelled because "its results are now stale" (T6). In the design a writer
reads in its own copy, so a read of something another piece is changing returns the old state without any sign. Such
a dependence, where it is not one of the written joins, is found at the landing check, minutes later, or not at all
where no test sees it. The change the teaching asks for: what each writer reads is recorded (tool reads are visible at
file grain; the hand-in's sources are known); when a piece lands, the map says whether its change escaped its body;
writers still at work whose reads meet an escaping change are told or stopped at once and their copies brought up to
the landed state; reads that meet only non-escaping changes are released, which is the cut-off of A9 doing its real
work. The same field has a second answer to the same gap, from a paper: merge the running copies in the background
and build and test the merge ("it actually merges ... builds it, and runs its tests", O5, read at source; on three
projects of human teams "33% of the 399 merges that the version control system reported as being a clean merge,
actually were a build or test conflict"). Either way the design's own rule that an error is caught where it happens
would then hold between pieces as it holds inside one. As written, "independence proved from declared write sets"
(the design's section 8) claims more than the field allows: what is established is that two pieces do not write the
same place. Lost at the chart (row C4), not at the field file.

**Finding 2. Found work queues at one session.** Decisions D84 and D89. The teaching: in the systems of this field
the piece that finds it needs something asks the engine, a program registers the need and serves several at once (T4:
"the dependent nodes are evaluated in parallel"); the greedy bound holds when any piece forks at run time (T3 1);
after each edit a program classifies the change and derives the next places from the code graph, and a change that
does not escape creates none ("the change is localized to the method and there are no affected blocks", O2 2.2.2,
read at source); the textbook loop asks a senior judge only "when the maintenance engineer cannot identify more
entities" (T8 5). The design sends every found place through the planner, one session. That makes the planner's
handling of findings a chain on the path, and by the design's own first criterion it is a limit the design put there,
not the problem's. The change the teaching asks for: a found place that needs no new shared decision (a body behind a
fixed summary; the users of a thing the map already lists) is registered by the program; the planner is asked only
where a finding needs a new or changed shared decision, which the map's classification can tell. The design's reason
for the planner (one owner per shared decision, from the agent-systems field) stands for that second kind only. Lost
at the design; the field file and the chart both carry "the plan extended from each landed change".

**Finding 3. The expected gain is not derived from the design's own work and span.** Section 6, D80's refuter, D89's
"count first". The teaching: time is at least the larger of work/p and span and a greedy schedule reaches their sum
(T3 3.2, 4); the text's own example of the serial part is "Suppose 90% of a program is parallelized, what is the limit
of the parallelism speed up?" (T2 25); and the span is set by the decomposition (T3 2; T1 46-50). The design names
what its path is made of (the shared decisions, the longest true chain, one whole check, a writer's start) and then
takes its figure from the earlier rounds' table, which is another decomposition's span on one person's mix of jobs.
By the field's teaching, as the field file itself says of the 3.08, that table is not the ceiling of this design. What
the teaching supports instead, with no count of past jobs: the cap of a job is the smaller of the sessions allowed and
its work over its span under the new cut; it is near the number of sessions for a wide job with a short first step,
and 1 for a chain; a pooled figure is a property of the mix of jobs and belongs to testing. One system's own account
agrees on what holds the gain down: it is "not achieving the N x latency speedup ... mostly due to the overhead
associated with [the] Planner and final answering process that cannot be parallelized", and to "the straggler effect
among the parallel tasks when they need to join together" (O3 appendix E.1, read at source). Two further
consequences. D80's refuter (the longest chain of true dependence in past jobs) measures the chain of how those jobs
were cut by stock; the same work has another chain under another cut, so that count cannot refute D80, by D80's own
"why". And the width at which more writers stop paying is given by the text as work over span (T3 4), which the
dispatcher can compute on the job in hand from the places it knows; D89 leaves it to a count.

**Finding 4. At landing the design batches but always runs the whole check.** Decision D88. The teaching: after a
change only what can be reached from it is redone (T4), each shard is tested on "the transitive closure of every test
it might affect", a batch on the union and each member then only on what failed (T7 Testing), and results of small
repeated tests are remembered (T2 19). The design's own review says the pile moves to the landing check once writing
is relieved; the field's first tool there is a smaller check, and the design took only the second tool, the batch.
The problem's own limit asks for one check of the whole, once. The change the teaching asks for: batches before the
last are checked on what they can reach, over-reported; the last batch is the whole check. Lost at the design; the
field file has the material under A6 and A17.

**Finding 5. A writer's start: the map is used for places, not for context.** Decision D86, which the design names as
its weakest point. The teaching: a map of signatures is what lets a model use code it has not read ("GPT doesn't need
to see the entire implementation ... it just needs to understand it well enough to use it"; "this alone may give it
enough context to solve many tasks", T9, the tool's own claim); an engine keeps exactly such a summary per file (T6);
one system hands each edit the sketch of its enclosing class and, from its record, the earlier edits that caused this
one with the relation between them (O2 2.3, read at source). The design hands in the joins and locations and adds
"never a summary of code". The two do not conflict once the context is named: the agent-systems field warns against a
model's prose summary; this field's summary is the exact lines of the definitions, cut out by a program, which can be
checked against the file. The change the teaching asks for: the hand-in carries, beside the joins and locations, the
program-made signatures of what the place uses.

**Finding 6. The repository's own history is dropped without a reason.** Decision D82. The teaching: joint change in
history is the first source the textbook lists for growing a change (T8 5.2), and it shows "item coupling that is
undetectable by program analysis" (O6 abstract, read at source), which is the syntax map's stated blind spot. Its
standing is weak precision: given one starting item its tool makes suggestions in 66 percent of queries, with average
recall 33 percent and precision 29 percent, and a likelihood of 70 percent that the top three hold a right location;
new code "cannot be predicted from history" (O6 7.4, read at source; eight open projects). For a map that is built to over-report and judged on what it does not lose,
that is the right kind of second source, and it is a count over the codebase in hand, not over anyone's past jobs. The
related item from the build-systems paper is also absent: keeping what one job found about order for the next job on
the same codebase ("uses it as the starting point for the next build", O1 4.2).

**Finding 7. The one inherited step has one sound check, and it sees form.** Decision D84. The teaching: behind a
model's plan stands a checker that is not a model, and what it cannot settle goes to a slower judge (T8 5; T2 28). A
paper the field session fetched and did not read says the same more sharply: "LLMs cannot verify plans and thus cannot
improve by self-critiquing", a model-based critic can serve only for style, and "the soundness ... is inherited from
the soundness of the correctness (hard) critics" (O7 2.2, 3.1, read at source; a position paper, its results from
other tasks). The joins' program check establishes that the seams fit each other and the old tests still pass. That
the joins are right for the request rests on a fresh session of the same model. The design calls this a check of
another kind; this field's texts do not. No change is named here beyond the standing: the fresh reader is a second
look, not a proof, and the design's dearest failure (a wrong join inherited by every piece) has no sound check on its
meaning before work spreads.

**Small points, each from T7.** A fault that belongs to two pieces is "covered by splitting the batch": splitting
names a piece only when one piece fails alone; where each passes alone, the text's answer is upstream (group dependent
edits, A16) or an order of landing. Failures that exist before the job and flaky tests are not mentioned; a batch
check that splits on every failure needs both set aside.

## 4. Reasons that rest on a count of past jobs, and what the field's own teaching says of the same choice

| Choice in the design | The count it rests on | The field's teaching |
|---|---|---|
| D80: a piece is not a file | count 15 (largest piece, files written once) | **Supports, without the count.** Dependence is defined on places accessed, not on files (T1 16); body edits behind a summary are local (T6); dependent edits are grouped whatever their files (T7) |
| D80's refuter: the longest true chain in past jobs | a count to be made | **Opposes it as a refuter.** The chain belongs to the cut (T3 2, T1 46-50); finding 3 |
| D82: structure from a program, not from the model's turns | count 14 (look-ups) | **Supports.** The outer split needs a whole-program view (T2 26, 28); T6, T9, T10 are that view built by programs |
| D82, D91: no trained predictor | the owner's record on his repositories | **Supports, on other ground**: T2 8, 15; T8 2 |
| D83: a gate that keeps small jobs in one session | count 15 | **Supports.** "Don't parallelize if the amount of work ... is too small" (T1 49) |
| D84: no planning phase that must finish first | the ceiling table (the front's share) | **Supports.** T4 (passes), T8 5 (the loop), O1 4.2 |
| D85: runs of places, not one fresh helper per file | counts 13 and 15 | **Supports the direction**: start-up of a parallel region can make it slower (T1 48). The sizes are the job's own running figures, which is testing's matter |
| D86: a fork is not the main means | one measurement, one start per arm; count 6 | **Says nothing either way in the texts read.** The field file's own note on H10 leans the other way (a fork would shrink the start). One measurement with one start per arm rules nothing out |
| D88, D89: nothing awaited as a group; a program takes results in | count 15 (83 s to the next message) | **Supports.** Barriers are an overhead by name (T2 25); a fetch unit "without a dedicated LLM" (O3 3.2, read at source) |
| Section 6: 3.6 to 4.8 | the earlier table, sized on his jobs | **Opposes it as this design's ceiling.** Finding 3 |
| Candidate II falls: about 1.4 | counts 14, 15 | **Supports the form, not the figure**: with one worker the time is the work, less the waits removed |

The field file leans on counts in three places of its own (A4's share of shell writes, A8's "not counted" start cost,
section E's condition for a trained part). None of them carries a principle.

## 5. The hand-over: what this field teaches, and whether the design has it

**What the field teaches.** No text here treats a worker whose state is understanding held in a window; the field
file says as much (what is unregistered is "the model's memory"). What the texts do teach is how one worker's stopping
costs little:

1. **Keep what the work needed outside the worker, so a second run is cheap.** A function that lacks an input stops
   and "the original node builder is invoked again"; by then everything it asked for is a kept value (T4). The price of
   this is named ("a task may start, do some meaningful work, and then abort, repeating that same work"), and so is the
   other way, to pause and resume, with the rule for choosing: waiting pays "only if the cost of avoided duplicate work
   outweighs the cost of suspending" (O1 4.2, 4.3, read at source).
2. **A worker holds nothing the next one needs.** "The server is stateless ... the second request should include enough
   info to re-create the context from scratch"; work runs on a snapshot and changes are applied as transactions (T6).
3. **A program puts together what the next worker needs, from the record.** For each next edit: the related code from
   the graph, and "the before/after fragments" of the earlier edits that caused it with the relation stated ("B calls
   A") (O2 2.3, read at source). In that system every model call is a new worker; the hand-over is this packet.
4. **The unit that can be lost is the unit of registered work, so keep it small** (T4 Incremental linking; A8).
5. **Work that a tool can make again is disposable** (T7, cattle).

**Whether the design has it.** In part. It has: the joins as a written record that outlives every session; claims and
done-state kept by a program; each writer's own copy, whose difference from the base is an exact record of what it did;
locations handed in; runs of bounded length; unstarted places taken over by others. Its stance is to avoid hand-over
along a chain, which the field supports (A8). It lacks, with no reason given:
- what a successor is handed for a **place in work** when its writer is stopped (a full window, a loop, a stall). The
  way out names "one fresh, stronger session in its own copy" and not what that session receives;
- any record of **what a writer read**, so a successor cannot be told where its predecessor looked (the same gap as
  finding 1);
- the **earlier edits that bear on the next place**, put together by a program (point 3 above);
- any hand-over for **the planner**. It is one session for the whole job, it receives every found place and every
  changed join, and on the longest jobs it is the session most certain to fill its window. The joins survive it; the
  reasons behind them and the open findings are in its window only;
- the comparison of **redo against wait** that the field uses to choose between stopping a worker and letting it
  finish.

The two leads the brief names in the other field files were not read here (they are the other auditors' texts). From
this field the answer is: hand-over is solved to the extent that state is registered outside the worker; the design
has done that for the plan and the ledger and not for a worker's reads or for the planner.

## 6. The judgment in full

- **Used properly, or picked from?** The design's frame is this field's frame, correctly: D80 is A2 and A14 as taught;
  D84 is A5 and A16 as taught; D88 is A17 with its condition; D89 is A1 with its limits named; D91 is section E. The
  three passages the design re-opened at source (privatisation, "to prove independence but not dependence", and the
  batch) agree with the texts. Nothing is cherry-picked in the sense of a text quoted against its meaning.
- **What was thinned.** The field's systems are engines of registration: every read is asked for, every change is
  classified, every dependant is found, stale work is stopped, unchanged results release what waits. The design kept
  the map and the claims and left the rest. Six rows of section 2 are "in part" (A3, A7, A9, A15, D3, D6), and in every
  one the missing part is of this kind. The design's list (its section 13) enters the field as "C1 to C7, C14 (D80, D82, D84, D85, D89)", seven
  principles against five decisions with no statement of which part of each was used; that line hid the thinning.
- **Where a principle is claimed beyond what was built.** "Independence proved from declared write sets" (finding 1);
  "no check that counts is the same model" (finding 7); C9 as used (the cut-off with nothing to cut off).
- **What this means for the hypothesis.** None of the findings overturns the choice of architecture. Findings 1, 2 and
  4 each name a place where the design, by this field's teaching, still carries a delay or a late detection of its own
  making. Finding 3 says the stated gain is not this design's ceiling and that the field's own form of the ceiling
  depends on the shape of the job; whether that is a breakthrough on real jobs is for testing, as the owner ruled.

## 7. What speaks against these findings, and what the judgment assumes

- **Finding 1.** Reads seen at file grain over-report: most writers read many files, so without a sharp test of
  "escaped or not" the rule would stop work that is fine. That test is strong for typed code and weak for dynamic code
  (T7; O2 section 6). Shell reads stay unseen. And if the written joins catch nearly every true dependence, registering
  reads buys little. How often a piece reads what another piece changes outside the joins is not known and is testing's
  to find. The wording "proved" is wrong either way.
- **Finding 2.** Growth by closure over a graph over-reports on a dense graph (T8 2.3); the system it is drawn from
  edits "one block at a time", "trusts the LLM's response", and is strongest on typed languages (O2 section 6, read at
  source). A flood of derived places could waste writers.
- **Finding 3.** Work and span of a job are not known at its start, so the per-job form gives no forecast; it replaces
  a figure with a rule. No number is offered here.
- **Finding 4.** A check sized to what a change can reach needs the links from tests to code; from syntax alone these
  over-report, and the text itself calls its closure "overkill" (T7 note 6). On a small codebase the reachable set may
  be nearly everything.
- **Finding 5.** The gain from signatures in the hand-in is the tool's own claim, worded "may".
- **Finding 6.** Weak precision by the paper's own figures; nothing on a codebase with no history.
- **Finding 7.** The paper is a position paper; the teaching texts say only who the slower judge is.
- **Assumptions.** (1) The texts the field session chose stand for the field as the round defined it. (2) Where the
  hypothesis and its notes do not state a mechanism, it is called "not stated" and treated as absent; the design's
  author may have meant more than was written. (3) The design was searched by word for reads, history, flaky tests and
  hand-over before these verdicts; a mechanism under another name could have been missed.
- **What would change the judgment.** A passage in the design that registers reads or grows the plan by program; or
  ground from another field for counting a fresh session as an independent check, which is another auditor's part.

## 8. What was and was not read

**Read end to end:** the brief; the owner's two sections in the state file and the section before them; the board
(`library/INDEX.md`, to its journal table); `arch/LANE-C.md` whole; T1 to T11 (all eleven outside teaching texts:
`t1-mit6189`, `t1-cs243`, `t2-cmu210`, `t3-skyframe` content file, `t3-salsa` both, `t3-rustanalyzer`, `t4-swegoogle`,
`t4-impact-lecture`, `t5-aider` both, `t5-stackgraphs`, `t4-york`); the hypothesis whole; the notes file's sections
2.2, 3 and 4 to 13.

**Read at the passage only (papers):** O1 sections 4.1 to 5.1, 8.2, 8.3; O2 section 2.1's five steps, 2.2.2, 2.3, 6;
O3 sections 3.1 to 3.4, 4.2, table C.1, the opening of appendix E.1; O5 abstract, sections 1 to 3.2, 4.2 to the start
of 4.4; O6 abstract, section 1, the summary of 7.4; O7 abstract, 2.2, the start of 2.3, 3.1; H10 pages 2 to 3; the
learning file's entries D 1.2, 4.2, 4.3, 4.8, 7.2, 7.3.

**Not read:** O4 (the fourth paper the field session used); the rest of O1, O2, O3, O5, O6, O7, including O2's section
5.2 on what its two contexts are worth; Graham's paper beyond its abstract lines (seen by search); the learning files N
and R and the rest of D; the field file's sources H5 to H8, H11, H12; the notes file's sections 1 and 2.1 (so every P
rule the design cites is taken in the design's wording); the other four field files and their texts; the measurements
file and the ceiling table (the brief's rule); the diagram. Garbled as text and not opened as pictures: the figures of
T3 pages 2 to 3, the matrices of T2 slides 16 and 21, parts of T1 slides 59 to 66. Not on disk: the three lectures the
field session could not fetch.

Tokens: not counted from the transcript by this session; the largest window was not read either.
