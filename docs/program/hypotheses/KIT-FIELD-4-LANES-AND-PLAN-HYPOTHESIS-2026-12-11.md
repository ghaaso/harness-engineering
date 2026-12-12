# Lanes and waves, the chain and the plan request, taken through their field: a reasoned hypothesis (11 December 2026)

> **Read with `research-tree/build/KIT-CURRENT-FACTS.md` (note added 11 December 2026).** The figures in this file were worked out before the teammate's raw logs were measured, and were not computed again. Measured since on kit v3: the second model's look takes 5.7 s at the median and 7.6 s at the mean, not the fitted 33 s; a wave's own time is 84 s, not 29 s; each failed round failed on one place left without an accepted change, whose old text no longer built against the plan; accepted places always fitted (0 misfits in 1,005). Where this file and that one differ, that one is the later.

Written by session e6dc8264 (field session F4; kind analyse, Fable). His words are in
`research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`, section 1, and outrank this file. State file:
`research-tree/build/KIT-FIELD-4-STATE.md`. Decisions D214 to D223 continue the kit's own numbers.

**Standing. A design on paper and a formula's arithmetic. Nothing was built, no model was called, no codebase was
run, and he has not passed it.** Every number is marked: [m] measured by the teammate's report; [c] computed by a
program; [fit] fitted to the kit v3 runs; [assumed]; [quoted] with its source; [mine] this session's reasoning. A
figure of the formula is an estimate, not a test.

Not reached by a graph of thoughts: one session read the teaching material itself, named the classical problems, took the decisions in the order of section 4 and computed the gain with one small program; no separate thoughts were generated or scored.

The learning notes behind every decision: `docs/program/learning/MECHANISMS-PARALLEL-SCHEDULING.md` ("the notes",
with entry numbers). Program and output: `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/fields/F4/f4-lanes-plan.mjs`,
`kit-sandbox/runs2/formula/fields/F4/f4-lanes-plan.md` and `.json`.

## 1. What was asked

To take one bottleneck through its field: requests that run in waves and wait for their slowest; the chain of places
that wait for one another; and the plan request, one serial request before any place, growing with the job and made
again for every later round. Learn the field from teaching material at least as wide as the problem, then solve the
bottleneck from the principles that carry over, with the gain computed through the repaired formula: first against
the brief's baseline cells, then with the changed terms of fields F1 to F3 in place.

## 2. The answer in short

1. **The plan request is the part of this bottleneck that costs the time.** At 3,000 places the baseline spends
   1,945 s on plan requests before the first place and about 1,400 s more on each later round [fit, outside the
   measured range above 352 places]: together about half the kit's time at 50 lanes and 16 slots. The waves cost
   nothing in the baseline cells, because the design the cells describe already has no barrier; the chain does not set
   the time from 350 places up.
2. **What the field gives.** Three things, each with its law. (a) Use the plan while it is being produced: the head
   writes interfaces first, every entry is final and checked when it arrives, and a place is released as soon as its
   own entry and the entries it reads are out. The plan then stands in front of the lanes for the time a request
   needs before its first entry, not for its whole length. (b) Ask for as many plan requests side by side as keep
   the lanes fed, and no more: one where one stream feeds them, three to seven on jobs of 350 to 1,000 places at 50
   lanes. (c) A later round's plan request is an amendment at the size of what it touches; keys on the entries decide
   which places run again.
3. **The gain by the formula, only these terms changed** (median speed-up against the plain session, set-up
   included; kinds in the order like places, linked, need thought with quick checks, need thought with slow checks)
   [c]: at 3,000 places and 50/16 from 0.54, 1.37, 2.50, 2.02 to 0.98, 2.29, 4.70, 3.29; at 16/4 from 0.24, 0.58,
   1.33, 0.82 to 0.31, 0.71, 1.81, 0.97. On a job that takes the plain session one hour it takes 16 to 51 minutes
   off the kit; on a six-hour job 63 to 177 minutes (50/16). If a plan cannot be used before it is whole (the careful
   end), 13 to 44 and 53 to 162 minutes.
4. **With F1, F2 and F3's changed terms in place** [c, this session's joint reading of their programs]: at 3,000
   places and 50/16 from 0.72, 1.92, 3.04, 2.97 to 1.47, 3.75, 5.98, 5.76; one-hour jobs then save 18 to 40 minutes
   against the session and six-hour jobs 148 to 291, where before this field they saved -26 to +27 and +6 to +236.
   After all four the lanes are the largest demand on every kind and size computed (about 70 % of the kit's time at
   3,000 places); the plan before the first place is 22 to 77 s.
5. **What it costs.** No more requests a place and no weaker gate: every place still passes its check, its look and
   the whole check. The risks are in quality of the plan: a plan written in a forced order, or in parts, may need
   more amendments; and the design needs a request's output to be readable while it is produced.
6. **Not known.** The time a plan request takes before its first entry; how often a streamed or divided plan has to
   be amended; the plan law above 352 places; whether the port can hand over output as it arrives. Section 10 lists
   the measurements; the planned stage C5 covers the first and third if it logs when each entry arrives.

## 3. The bottleneck in the field's terms

The field is parallel computing: the scheduling of a graph of tasks on a fixed number of workers. The pipeline is
such a graph. Its three symptoms are three classical problems.

- **Waves that wait for their slowest request** are the superstep of the bulk synchronous model: a step costs the
  largest work of any worker in it, and "processors with less ... have to wait" (notes 1.3) [quoted]. The classical
  answer is the greedy schedule, which never leaves a worker idle while a task is ready, with its bound of work over
  workers plus span (notes 1.1).
- **The chain** is the span of the graph. It is shortened by changing what a task waits for: in a compiler's build a
  dependent starts when the interface it reads exists, not when its producer has finished (notes 3.2, 4.1).
- **The plan request** is the serial fraction in front of a parallel stage, and here it also grows with the job. The
  field has three answers for a serial producer: let consumers start on each item as it is produced (pipelining with
  futures, notes 3.1); divide the producer (notes 5.1); and recompute only what a change reaches (keys on
  interfaces, notes 4.2).

One number of the field frames the rest: observed work efficiency, the parallel program on one worker over the best
serial program. For the kit it is one pass of a place over the session's seconds a place: 54 s against 1.5 to 10 s,
so 5 to 36 [m, fit]. The textbook calls 10 unacceptable (notes 5.2) [quoted]. With a ratio that high the kit wins
only by width, so nothing serial may stand in front of the lanes and no lane may wait.

## 4. The graph of decisions, and the decisions

D214 (the pipeline is one graph of tasks) decides D215 (how requests are handed out) and D218 (the plan used while
produced). D215 decides D216 (the slow request) and D217 (what a place on a chain waits for). D218 decides D219 (how
many plan requests at once) and D220 (a plan check that fails, and a later round). D214 decides D221 (the size of a
piece) and D222 (the scan). D215 to D222 decide D223 (the gain, the floor, the costs, the measurements).

### D214. The pipeline is one graph of tasks on lanes and slots; the scan and the plan are tasks of it, not phases before it

**Depends on.** The brief's section 2; the formula's D175 and D178; notes 1.1, 1.3, 1.4.

**Alternatives.** (a) Phases in turn, each parallel inside: scan, then plan, then writing, then the whole check (the
build, and the formula's "front + writing"). (b) One graph: every request and every check is a task that becomes
ready when the things it reads are final; lanes and slots are the two kinds of worker. (c) A flow line of fixed
stations with buffers between them.

**Ruled out.** (a): a phase is a barrier at the largest grain. Its time is the sum of the phases by construction
(notes 1.3; `MECHANISMS-PERFORMANCE-MODELS.md` 3.3), and the front it creates was 18 and 26 minutes as built [m].
(c): a flow line fixes the order of stations; here a place may go back (a remake, an amendment), and which place
needs which differs by job. The graph holds both.

**Choice.** (b).

**Why.** "The dag unfolds as we run the program" and a schedule only has to respect its arcs (notes 1.1, 1.2)
[quoted]. Written as one graph, the bound of two kinds of worker and a chain applies to the whole job and not to the
writing alone: the time lies between the largest of lane work over lanes, slot work over slots and the longest chain,
and their sum. What the phases added on top of that bound is what this field can remove.

**Rests on.** record: `docs/program/learning/MECHANISMS-PARALLEL-SCHEDULING.md` ;
record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ;
record: `research-tree/build/units/formula-paper/REPAIR.md`

**Refuted if.** A build on this rule takes longer than the sum of its lane work over lanes, its slot work over slots
and its longest chain, each computed from its own counts and times with the plan and scan requests counted as lane
work.

### D215. Requests are handed out greedily, event by event, from one queue in the controller; there is no wave and no barrier at any grain

**Depends on.** D214; the audit's B4; the final design's part 8; notes 1.1, 1.2, 1.3.

**Alternatives.** (a) Waves with a barrier inside (the build: all writes, then all checks, then all looks, the next
try in the next wave, levels in turn). (b) Waves whose stages overlap. (c) Greedy and event-driven: when a lane or a
slot falls free it takes the first ready task of its kind from one queue. (d) A queue for each lane with stealing.

**Ruled out.** (a): the superstep's law. On f1 the writing was the sum of its three demands, 163.7 min by the terms
against 161.8 measured [fit, m]; a wave of 16 writes behind a barrier waits 2.27 times the mean write and a wave of
50 waits 2.88 times [c, the write's measured spread]. (b): a failed place still waits for the next wave. (d):
stealing exists because one queue hands out one task at a time, which matters when a task is a few instructions
(notes 1.2). Here a task takes 7 to 30 s and a queue operation is a line in the ledger, so one queue is not the
limit at any width in reach [mine]; stealing would also give up the one order of preference.

**Choice.** (c), with this order among ready lane tasks: the head of the longest remaining chain first; then remakes
and amendments; then fresh places, longest first as the final design has it.

**Why.** A greedy schedule takes at most work over workers plus span, within twice the best (notes 1.1). The proof
shows why the order matters: a step with an idle worker shortens the longest remaining chain; a step with every
worker busy shortens it only if the chain's head is among the tasks run (notes 1.1, derived there). The baseline
cells already describe a design with no barrier (the repaired formula puts its writing at the balanced point), so
this decision moves no cell; against the build it is the difference between the sum and that point.

**Rests on.** record: `docs/program/learning/MECHANISMS-PARALLEL-SCHEDULING.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ; record: `harness-kit-final/ARCHITECTURE.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F4/f4-lanes-plan.md` ;
assumption: a request's time does not depend on how many are in flight (field F5's term, the planned stage C6).

**Refuted if.** In a built run, lanes stand idle while ready requests wait for more than a few per cent of the
writing; or the controller's own queue work is a visible share (over 1 %) of a request's time.

### D216. The slow request: a second start by the request's own kind, only where one request holds many

**Depends on.** D215; the final design's reserve (part 8); notes 2.1 to 2.4.

**Alternatives.** (a) No second start. (b) The reserve as written: it fires when 0.9 of its kind in the wave has
answered and the request has passed 3 times their median. (c) A second start when a request has been out longer than
the 95th percentile of its kind's measured times, the first answer kept and the other cancelled, and only for
requests whose delay delays the job: plan and amendment requests, the heads of the longest chain, the last requests
of a round. (d) Two copies of every request from the start.

**Ruled out.** (b): its trigger counts answers in a wave, and D215 leaves no wave. (d): it doubles the requests.
(a): a plan request is a single task on every path of the graph.

**Choice.** (c).

**Why.** Sent at the 95th percentile, second starts add about 5 % load and cut the tail (notes 2.2) [quoted]; the
same idea at the end of a job is the backup task (notes 2.3). The condition is that slowness is interference and
not the request itself (notes 2.2): a place that needs long thought is slow twice. For a write, computed from its
measured spread: 5.1 % second starts, 2.1 % more request-seconds, the mean of the slowest of 50 from 23.6 s to
21.5 s [c]. That is small, and it should be: without a barrier one slow write holds only its own lane. The rule is
kept for the requests that hold many others.

**Rests on.** record: `docs/program/learning/MECHANISMS-PARALLEL-SCHEDULING.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F4/f4-lanes-plan.md` ;
assumption: the spread of a plan request's time is not measured; the rule is stated for it and its effect is not in
any figure here.

**Refuted if.** Second copies of slow requests are themselves slow more than half the time (the slowness is the
request's own), or the platform cannot cancel the loser and both are paid for in full.

### D217. A place on a chain waits for the text it reads to be final by programs, and for nothing else

**Depends on.** D215; the positions design's D157 and D161 (an order is a true read of a body); F1's fast check and
F2's look beside the path; notes 3.2, 4.1.

**Alternatives.** (a) The reader starts after its predecessor's acceptance: check, tests and look (the final design;
the formula's chain of a place's whole time). (b) The reader starts when the predecessor's text has passed its own
program check. (c) The reader starts on the predecessor's text as written, unchecked, and is redone if that text
changes. (d) The reader starts on a guess of the text.

**Ruled out.** (a): it puts the look and the reaching tests on every level of the chain; a build does not make a
dependent wait for its producer's last step, only for what the dependent reads (notes 3.2). (c): at the design's
pass shares, a twentieth to a third of readers would be written against a text that then changes, and the chain does
not set the time where time matters: at 50/16 it is 135 to 361 s against a lane demand of 334 to 3,085 s from 350
places up [c]. (d): no source for it.

**Choice.** (b). It is the release point F1 and F2 reached from their side (a fast check of the place alone; the look
beside the path). This field adds no further change to the chain's term; with their terms in place the chain is 42 to
164 s [c].

**Why.** The pipelined build starts a dependent "as soon as the metadata for its dependencies is available", and
cannot cross a step that needs the finished product (notes 3.2) [quoted]. Here the finished product of a place, for
a reader, is its text that builds; a look or a late test that rejects it is an amendment (D220), rare by F2's and
F1's counts. An idle lane is the condition for any gain from an earlier start (notes 3.2), and from 350 places up
the lanes are not idle.

**Rests on.** record: `docs/program/learning/MECHANISMS-PARALLEL-SCHEDULING.md` ;
record: `docs/program/hypotheses/KIT-POSITIONS-HYPOTHESIS-2026-12-10.md` ;
record: `docs/program/hypotheses/KIT-FIELD-2-LOOK-HYPOTHESIS-2026-12-11.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F4/f4-lanes-plan.md` ;
count first: the depth of true body reads on the counted large jobs under the positions cut (median 2 on the 900
changes).

**Refuted if.** On counted large jobs the chain of true body reads is typically deeper than about ten levels, so
that the chain exceeds the lane demand; then (c) has to be weighed again with its token cost.

### D218. The plan is used while it is produced: interfaces first, every entry final and checked on arrival, a place released when its entry and what it reads are out

**Depends on.** D214; the final design's part 4 (the head, the entries, the checks before any worker starts); the
formula's D178; notes 3.1, 3.2, 4.1, 4.2.

**Alternatives.** (a) The whole plan, then its checks, then the writing (the design and the build). (b) The plan as
a stream: the head writes entries in the order of leaning, each once; programs check each entry as it arrives; a
place is released when its own entry and every entry in its read set are checked. (c) No plan first: places are
written at once and conflicts repaired afterwards. (d) The plan made by a program alone.

**Ruled out.** (a): the serial fraction. Before any lane works the baseline waits h x plan(n): 598 s at 350 places,
1,064 s at 1,000, 1,945 s at 3,000 [fit; outside the measured range above 352]. (c): the split held because the plan
fixes first what places must agree on (14 of 810 places asked for something not given [m]); without it conflicts are
found after the work is done, the costly case of the optimistic rule (`MECHANISMS-CODE-POSITIONS.md` 2.4). (d): a
program cannot write a new contract.

**Choice.** (b). The rule:
- The head writes each entry after the entries it leans on, and an entry that is out is final. A change to it is an
  amendment (D220).
- The controller reads the request's output as it arrives. For each entry, at once: every name resolves or is
  reserved once; no ring so far; one owner for each written location; applied as a stub, it builds (F1's warm
  worker). An entry carries a key computed from its content.
- A place is released to the lanes when its own entry and every entry it reads have passed. Its request records the
  keys it was given.
- An entry that fails its check stops the request; it is asked again from that entry with the checked entries given
  as fixed. The tries stretch the stream; they do not restart it.

**Why.** Pipelining: a consumer may start as soon as the item it reads exists, and several are then in flight
without waiting for the producer to finish (notes 3.1) [quoted]. For a producer that emits n items over a time P and
consumers that need W for them, the pair takes about the larger of the two and not their sum (notes 3.1, derived
there). In the pipeline's terms [mine]: round 1 = scan + max(first release + writing of n places, last release + the
writing of the last part). The condition is the compiler's: agreement on interfaces first lets the parts "proceed
independently" (notes 4.1) [quoted], and an item must be final when handed on (notes 3.1). The checks are the final
design's own, made per entry; each is a property a violation of which appears at one entry, so nothing is released on
an unchecked entry. Size [c]: the plan before the first place falls to 22 to 77 s (two requests' time before a first
entry at most, plus the ramp until as many places are out as there are lanes).

**Rests on.** record: `docs/program/learning/MECHANISMS-PARALLEL-SCHEDULING.md` ;
record: `harness-kit-final/ARCHITECTURE.md` ; record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F4/f4-lanes-plan.md` ;
assumption: a request needs the fitted law's value at one place, 17.1 s, before its first entry; a plan written in
the order of leaning is as good as one written freely; the port can hand over a request's output while it is
produced (a platform fact, field F5's, not looked up here).

**Refuted if.** Plans written in the forced order need clearly more amendments: places that ask for something not
given rise above about twice the measured 2 %; or the first entry arrives later than a quarter of the way through
the request; or the port can only hand over a finished answer (then the careful end of section 7 is the design).

### D219. How many plan requests at once: the fewest whose streams keep the lanes fed; a top request for what crosses parts

**Depends on.** D218; the positions design's D155 and D161 (the containment tree; the plan as the job's separator);
notes 5.1, 5.2, 5.3; `MECHANISMS-GRAPH-THEORY.md` 4.3.

**Alternatives.** (a) Always one plan request. (b) A top request and sqrt(n) part requests: the shortest span two
levels can give. (c) A deeper tree down to the floor of the span. (d) A top request and k part requests, k computed
for the job: the k, from 1 up to sqrt(n) with no part under 5 places, that makes round 1 shortest by the formula.

**Ruled out.** (a): one stream emits n^0.45 / (h x 17.1) places a second: 0.58, 0.94 and 1.53 at 350, 1,000 and
3,000 places [fit]. Fifty lanes take about one place a second at the baseline's lane seconds and more with a shorter
look, so on small and middle jobs one stream starves them: at 350 places and 50/16 one request gives 0.53, 1.06,
2.02, 1.86 against 0.62, 1.26, 2.39, 1.98 with parts [c]. (b) and (c): the fitted law is concave, so k requests cost
more request-seconds than one: 3.95, 4.89 and 6.19 times at 350, 1,000 and 3,000 places for sqrt(n) parts [c], and
that work rides the lanes, which are the binding demand. This is the textbook's loss of work efficiency from more
parallelism than the workers can use (notes 5.2, 5.3). Every cut is also a place where the plan's coherence can be
lost: a hierarchy "cannot avoid choosing the partition" (N 12.4).

**Choice.** (d). Parts are subtrees of the containment tree (packages, directories). The top request writes only
the entries that bear on places in more than one part, and names the parts; each part request writes the entries
inside its part, as a stream (D218), given the top's entries as fixed. The part requests are lane work. Computed k
[c]: 1 on every cell at 16 lanes and at 3,000 places; 3 to 7 at 350 and 1,000 places at 50 lanes.

**Why.** Granularity control: "limit the parallelism so as to feed tens of processors", because work efficiency
falls with every piece beyond that (notes 5.3) [quoted]; the threshold is computed from measured times, here the
fitted plan law, the lane seconds a place and the number of lanes. A part can be planned apart because a subtree
talks to the rest only through its top set (`MECHANISMS-GRAPH-THEORY.md` 4.3), and a hierarchy shortens routes to
the order of the logarithm (N 11.3). The floor of the plan's span by the fitted law is h x 17.1 x e x 0.55 ln n
(fan-out about 6, depth 0.55 ln n): 210, 247 and 287 s at 350, 1,000 and 3,000 places [c]; the design does not go
there, because with D218 the span of the plan matters only while it is longer than the writing.

**Rests on.** record: `docs/program/learning/MECHANISMS-PARALLEL-SCHEDULING.md` ;
record: `docs/program/learning/MECHANISMS-GRAPH-THEORY.md` ; N 11.3 ; N 12.4 ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F4/f4-lanes-plan.md` ;
assumption: a part request's time follows the fitted law at the part's own size (inside the measured range of 5 to
352 places for the parts used here);
count first: on real past changes cut by containment-tree parts, the share of entries that bear on more than one
part.

**Refuted if.** On typical large jobs more than about a third of the entries cross parts (the top request is then
nearly the whole plan); or plans assembled from parts fail the plan's checks or need amendments clearly more often
than whole plans do.

### D220. A plan check that fails, and a later round: an amendment at the size of what it touches; keys decide which places run again

**Depends on.** D218; the audit's B2; F3's D208; notes 4.1, 4.2, 4.3.

**Alternatives.** (a) The whole plan written again (the build: "Write the whole template again, amended"). (b) An
amendment by a request sized to the whole job (the formula's baseline). (c) An amendment request that holds only the
contested entries and the places that bear on them; a place runs again only if a key it was given has changed.

**Ruled out.** (a): on f1 one place left had 329 of 348 places written again [m]. (b): 427, 760 and 1,389 s a later
round at 350, 1,000 and 3,000 places for an amendment that touches about 17 places [fit].

**Choice.** (c). The request's time is taken as the fitted law at the number of places that run again: 81 s for 17
places [assumed]. F3 reached the same rule from its own field (D208) and left the term here.

**Why.** "If an interface remains unchanged, a module's implementation can be improved (and corrected) without
needing to adapt and recompile the module's clients", and a key computed from the interface itself gives the same
key for the same text, so a change that does not reach an entry invalidates no reader (notes 4.1, 4.2) [quoted]. An
entry should hold only what its readers depend on, or every inside change invalidates them (notes 4.3). What a key
cannot see is a change of meaning behind an unchanged signature (notes 4.1): that stays with the checks, the look
and the whole check, as now. In the formula this term alone moves the 3,000-place cells at 50/16 from 0.54, 1.37,
2.50, 2.02 to 0.69, 1.68, 3.19, 2.47 [c].

**Rests on.** record: `docs/program/learning/MECHANISMS-PARALLEL-SCHEDULING.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ;
record: `docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F4/f4-lanes-plan.md` ;
assumption: an amendment's time follows the plan law at the places that run again; r = 17 places a place left rests
on one round of one job.

**Refuted if.** An amendment request takes as long as the first plan request; or amendments of single entries
regularly change the keys of more than a tenth of a job's entries.

### D221. The size of a piece: one place a request stays; the rule for coarsening is stated with its measurement; grouping is weighed and not taken

**Depends on.** D214; his words on grouping (the brief's section 1); notes 5.2, 5.3, 1.3.

**Alternatives.** (a) One place a request (the design; the measured point). (b) Several like places in one write
request. (c) The check and the look grouped over several places (the remedy he set aside). (d) A grain computed for
each kind of place from the measured fixed and marginal seconds of a request, coarser only where that lowers the
seconds a place with the share of places that ask for more unchanged.

**Ruled out.** (b): nothing measured says how a write's time splits into a fixed part and a part for each place
(the per-request logs are lost); a group that fails is redone whole; the split's one measured strength, 2 % of
places asking for more, is at one place a request. (c): by the field's own law a grouped check or look is a
superstep for its group: every member waits for the slowest and a failure is charged to the group (notes 1.3). The
law does not lead to it.

**Choice.** (a), with (d) as the standing rule, off until measured.

**Why.** The textbook coarsens a piece when the cost of handing it out is large against its work (notes 5.3). The
kit's ratio of 5 to 36 (section 3) is not in the write, which takes 7.2 s for work the session does in 1.5 to 10 s;
it is in what is attached to every place: the check (14.3 s) and the look (33 s) [m, fit]. So the law says to take
the attached cost off the piece, which is what F1 and F2 did, and not to make the piece larger. "The right threshold
... depends" on the function applied and cannot be set once (notes 5.3): a grain for a kind of place is a measured
number.

**Rests on.** record: `docs/program/learning/MECHANISMS-PARALLEL-SCHEDULING.md` ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
count first: the fixed and the marginal seconds of one write request holding 1, 2, 4 and 8 like places, and the
share that asks for more at each size.

**Refuted if.** That measurement shows the seconds a like place falling by more than half at four places a request
with the share asking for more unchanged; then (b) is taken for like places.

### D222. The scan follows the same rule; its gain is not computed

**Depends on.** D214, D218, D219; the final design's part 3; F1's note that the scan's waves belong here.

**Alternatives.** (a) As built: up to 150 candidates, 32 at once, in up to three passes, before the plan. (b) The
scan's requests as tasks of the graph: the tree of names first; then each area's request, feeding the plan request
of its own part as soon as it answers; no barrier between passes.

**Ruled out.** (a): 145 s whatever the job [fit], a phase with barriers (D214, D215). With the four fields in place
it is the second largest term at 350 places (145 of about 830 to 950 s) [c].

**Choice.** (b). No figure: no request times of the scan exist, so the scan stays at 145 s in every number of this
file.

**Why.** The laws of D215 and D218 do not depend on what a request is for. With parts (D219), an area's scan is read
only by its own part's plan, so it leaves the path of every other part.

**Rests on.** record: `docs/program/learning/MECHANISMS-PARALLEL-SCHEDULING.md` ;
record: `harness-kit-final/ARCHITECTURE.md` ;
count first: the scan's request times and which request reads which answer, from a run of the scan alone (the
planned stage C5).

**Refuted if.** The scan's requests form a strict chain in which each needs every answer of the one before; its span
is then its floor and only F5's terms shorten it.

### D223. The gain, the floor, the costs and what has to be measured

**Depends on.** D215 to D222; the repaired formula; the programs of F1, F2 and F3.

**Alternatives.** (a) Set the front and the later plan requests to zero (the stress report's "front out"). (b)
Change each term to what the design gives and charge what the design costs: the time before a first entry, the ramp,
the part requests on the lanes, the last part's writing after the last release; show the careful end beside it. (c)
Simulate the pipeline event by event.

**Ruled out.** (a): it prices the design at nothing; it is kept as the floor. (c): the distributions it needs were
never logged.

**Choice.** (b); sections 7 to 10.

**Why.** A projection is believed as far as its changed inputs are (the modelling cycle of the performance notes,
7.2): each changed term is marked with its basis, and the one resting on an unmeasured platform fact has its careful
end computed. A fitted law can be refuted by data and never proved by it (D 4.2).

**Rests on.** record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F4/f4-lanes-plan.md` ;
record: `research-tree/build/units/formula-paper/REPAIR.md` ; D 4.2 ;
record: `research-tree/build/FORMULA-PAPER-PLAN.md`

**Refuted if.** With the design built, the measured time before the first place is released is more than twice the
22 to 77 s computed; or measured speed-ups fall outside the bands of section 7 on more than a third of jobs chosen in
advance.

## 5. Consistency across the decisions

- D214 makes the plan and the scan tasks; D218, D219 and D222 say when each of those tasks is ready and how many
  run at once; D215 hands them out by the same rule as every other request. No term is counted twice: the part
  requests are added to the lane work once, and the top request is not, being one lane.
- D218 releases a place only on checked entries, so D220's keys are always keys of checked entries; an amendment is
  the only way an entry changes after it is out.
- D219's k is computed with D218's stream in it: without the stream (the careful end) the same rule gives larger k,
  because the span of the plan then stands in front of the writing.
- D216 names plan and amendment requests as the ones that get a second start; its effect is in no figure, so it
  cannot have been counted in D223.
- D217 adds nothing to the chain beyond F1's and F2's terms and D221 changes no term; neither enters the gain.
- D220 and F3's D208 are the same rule. In the second line of section 7 it is counted once, as this field's.
- The whole check, the look and the place's check are untouched: the design changes when work starts, not what must
  pass.

## 6. The rule in the pipeline's own terms

1. The controller keeps one queue of ready tasks for the lanes and one for the slots. A task is ready when
   everything it reads is final. A free lane or slot takes at once: the head of the longest remaining chain, then
   remakes and amendments, then fresh places.
2. The scan's first request (the tree of names) runs. From its answer the controller computes k from the plan law,
   the lane seconds a place and the lanes (D219). If k is 1 there is one plan request; otherwise a top request and k
   part requests over subtrees of the containment tree.
3. Each plan request writes entries in the order of leaning. Each entry is checked as it arrives and given a key.
   Places are released as their entries pass.
4. A place's reader on a chain is released when the place's text has passed its own program check.
5. A plan, amendment or chain-head request that has been out longer than the 95th percentile of its kind gets a
   second start; the first answer is kept.
6. A failed entry, a look's rejection, a late test or a need becomes an amendment request holding the contested
   entries; places whose keys changed run again; nothing else does.

## 7. The gain through the formula

All figures [c] by `f4-lanes-plan.mjs`; medians of 1,500 draws with the 10th to 90th in brackets; kinds in the order
like places, linked, need thought with quick checks, need thought with slow checks. The program's own paired
baseline at 3,000 places is 0.24, 0.58, 1.33, 0.82 and 0.54, 1.37, 2.50, 2.02 (the brief: 0.24, 0.58, 1.33, 0.81 and
0.54, 1.35, 2.49, 2.00): it draws the round events from its own stream and agrees to the draw.

**The terms that change.**

| term | baseline | this field | basis |
|---|---|---|---|
| plan before the first place | h x plan(n): 598, 1,064, 1,945 s at 350, 1,000, 3,000 places [fit] | 17.1 s a level before a first entry, plus the ramp: 22 to 77 s | D218; [assumed] the law at one place; the ramp [c] |
| round 1 | scan + h plan(n) + writing | scan + max(first release + writing, last release + the last part's writing) | D218 [mine] |
| plan requests at once | 1 | k, computed: 1 to 7 in the cells | D219 [c] |
| lane work | n x lane seconds a place | the same + k x h x plan(n/k) for the part requests | D219 [fit, assumed at part size] |
| a later round's plan request | plan(n): 427, 760, 1,389 s [fit] | plan(m), m the places that run again: 81 s for 17 | D220 [assumed] |
| the writing's place between its bounds; lanes; the chain; the scan | balanced point; given; d and a place's time; 145 s | unchanged | D215, D217, D222 |

**The baseline cells, only these terms changed.**

| lanes/slots | places | baseline | this field | careful end (no use before a part's plan is whole) |
|---|---|---|---|---|
| 16/4 | 350 | 0.23, 0.48, 0.99, 0.68 | 0.31, 0.63, 1.44, 0.86 | 0.28, 0.58, 1.20, 0.80 |
| 16/4 | 1,000 | 0.23, 0.54, 1.18, 0.76 | 0.31, 0.68, 1.69, 0.95 | 0.29, 0.65, 1.49, 0.91 |
| 16/4 | 3,000 | 0.24, 0.58, 1.33, 0.82 | 0.31, 0.71, 1.81, 0.97 | 0.30, 0.69, 1.65, 0.95 |
| 50/16 | 350 | 0.36, 0.78, 1.37, 1.21 | 0.62, 1.26, 2.39, 1.98 | 0.53, 1.11, 2.00, 1.73 |
| 50/16 | 1,000 | 0.43, 1.02, 1.85, 1.55 | 0.79, 1.76, 3.51, 2.66 | 0.69, 1.56, 2.96, 2.37 |
| 50/16 | 3,000 | 0.54, 1.37, 2.50, 2.02 | 0.98, 2.29, 4.70, 3.29 | 0.89, 2.11, 4.10, 3.07 |

Bands at 3,000 places and 50/16: baseline 0.54 (0.37 to 0.80), 1.37 (0.94 to 1.99), 2.50 (1.66 to 3.78), 2.02 (1.41
to 2.96); this field 0.98 (0.71 to 1.37), 2.29 (1.63 to 3.26), 4.70 (3.15 to 7.03), 3.29 (2.35 to 4.64). The two
halves apart at that cell: the first round only 0.72, 1.75, 3.33, 2.55; the amendment only 0.69, 1.68, 3.19, 2.47.
Every band is in the program's output.

**Jobs of one hour and six hours for the plain session** (minutes; medians).

| kind (places) | lanes/slots | this field takes off the kit | careful end | saved against the session: baseline, then this field |
|---|---|---|---|---|
| like places, 1 h (2,300) | 16/4; 50/16 | 51; 51 | 44; 44 | -185 to -132; -53 to -2 |
| like places, 6 h (14,300) | 16/4; 50/16 | 174; 177 | 162; 162 | -953 to -765; -134 to +39 |
| linked, 1 h (821) | 16/4; 50/16 | 26; 24 | 21; 20 | -56 to -30; +1 to +25 |
| linked, 6 h (5,107) | 16/4; 50/16 | 87; 86 | 79; 77 | -236 to -146; +132 to +222 |
| need thought, quick checks, 1 h (493) | 16/4; 50/16 | 17; 16 | 11; 13 | +2 to +19; +20 to +37 |
| need thought, quick checks, 6 h (3,064) | 16/4; 50/16 | 62; 63 | 46; 53 | +88 to +154; +206 to +274 |
| need thought, slow checks, 1 h (493) | 16/4; 50/16 | 17; 17 | 13; 13 | -25 to -8; +14 to +31 |
| need thought, slow checks, 6 h (3,064) | 16/4; 50/16 | 62; 63 | 55; 56 | -75 to -6; +177 to +245 |

**The second line: with F1, F2 and F3's changed terms in place.** Their terms as their programs state them, copied
term for term into one sampler and checked one field at a time against their printed cells (F1 and F3 agree to the
draw). F1: a fast check of 0.3 to 3 s for a slot visit, the tests once by readiness with remake generations and a
tail, no whole check for a round that leaves a place. F2: the look beside the path and 1 + min(0.3, 57/n) looks a
place; its shorter look as the check of a witness is [assumed] there and is not taken here. F3: a place left goes to
a last alternate, unresolved with chance 0.25. The joint figure is this session's reading; the joining session
settles it.

| lanes/slots | places | F1 + F2 + F3 | with this field | careful end |
|---|---|---|---|---|
| 16/4 | 350 | 0.32, 0.74, 1.13, 1.10 | 0.48, 1.06, 1.64, 1.56 | 0.38, 0.86, 1.33, 1.28 |
| 16/4 | 1,000 | 0.37, 0.94, 1.45, 1.43 | 0.55, 1.35, 2.08, 2.03 | 0.46, 1.14, 1.77, 1.73 |
| 16/4 | 3,000 | 0.40, 1.06, 1.63, 1.61 | 0.57, 1.47, 2.23, 2.20 | 0.50, 1.31, 2.01, 1.99 |
| 50/4 | 3,000 | 0.71, 1.87, 3.01, 2.89 | 1.39, 3.52, 5.77, 5.34 | 1.18, 3.01, 4.91, 4.60 |
| 50/16 | 350 | 0.47, 1.07, 1.71, 1.60 | 0.80, 1.75, 2.97, 2.63 | 0.65, 1.45, 2.38, 2.17 |
| 50/16 | 1,000 | 0.58, 1.46, 2.36, 2.26 | 1.11, 2.69, 4.46, 4.15 | 0.91, 2.22, 3.64, 3.43 |
| 50/16 | 3,000 | 0.72, 1.92, 3.04, 2.97 | 1.47, 3.75, 5.98, 5.76 | 1.23, 3.15, 5.02, 4.85 |

Bands at 3,000 places and 50/16 with all four: 1.47 (1.02 to 2.12), 3.75 (2.56 to 5.42), 5.98 (4.05 to 8.69), 5.76
(3.92 to 8.34). After the other three this field takes 42, 19, 13 and 13 minutes off the one-hour jobs and 136, 72,
52 and 52 off the six-hour jobs at 50/16 (43, 20, 14, 14 and 137, 73, 52, 52 at 16/4). Minutes saved against the
session at 50/16, the three fields and then all four: one-hour jobs -26 to +18, +18 to +37, +27 to +40, +25 to +38;
six-hour jobs +6 to +148, +203 to +277, +236 to +291, +234 to +289. At 16/4 the one-hour job of like places still
loses 46 minutes and the six-hour one 233.

**Which demand binds after them** (central inputs). With the three fields and not this one, the lanes are the
largest demand and the plan before the first place the second on every kind from 1,000 places at 50/16 (at 350 places
the plan is the largest): 1,945 s of plan and about 1,500 s of later rounds beside 2,356 to 2,577 s of lane work at
3,000 places. With this field added the lanes are the largest on every kind and size computed: at 3,000 places and
50/16, 2,356 to 2,577 s of a kit time of 3,263 to 3,560 s; then the later rounds (263 to 380 s), the slots (214 to
303 s), the scan (145 s) and the plan before the first place (33 s). At 350 places the scan is second. In two cells
(need thought, 1,000 places, 50/16) the plan's stream, not the writing, sets round 1.

**Where this field meets a term another field changed.** The later round's plan request: F3 computed it apart as
this field's term; counted once here (D220). The chain: F2 took the look out of it and F1 the tests; this field adds
the rule that covers both and no further seconds (D217). The slots' fast check is F1's; D218 uses the same warm
worker for the entries' stubs, a few slot-seconds an entry that are not in any figure. The lanes: a shorter look
(F2) or a faster request (F5) raises what the lanes can take, and with it k (D219). The scan was left to this field
and F5 by F1; D222 gives the rule and no figure. The number of requests in flight is F5's.

## 8. The floor

- **The plan before the first place** cannot go below the time one request needs before its first entry, once for
  each level of plan requests: 17 to 34 s by the fitted law at one place [assumed], to be measured.
- **The plan's own span**, if nothing may be used before it is whole, cannot go below h x 17.1 x e x 0.55 ln n by
  the fitted law: 210, 247 and 287 s at 350, 1,000 and 3,000 places [c], at 4 to 6 times the request-seconds.
- **The terms of this field at zero** (every plan request at no time) give 1.07, 2.47, 5.22, 3.54 at 3,000 places
  and 50/16 [c]; the design reaches 0.98, 2.29, 4.70, 3.29, 88 to 93 % of it. What is left is the amendment
  requests of later rounds and the part requests' lane work.
- **The writing** cannot go below the largest of lane work over lanes, slot work over slots and the chain; a greedy
  hand-out is within their sum and within twice the best (notes 1.1). No rule of this field lowers the lane work
  itself: that is F2's and F5's.
- **What stays serial**: the scan's first request, the first entries, the whole check, and each amendment.

## 9. What it costs elsewhere

| measure | effect |
|---|---|
| time | sections 7 and 8 |
| throughput | the lanes start earlier and are fed for the whole job; nothing else changes |
| token count | one plan request: the same plan tokens. With k parts: the top request and the parts read the same texts once between them, plus the top's entries given to each part; the concave law says more request-seconds, and how much of that is tokens is not known [assumed about level]. An amendment at the size of what it touches reads far less than the whole plan (the build's head read about 146 K tokens a try [m]). Second starts: about 5 % of plan and chain-head requests |
| token cost | as tokens; the plan stays on the strongest model |
| efficiency | work that used to wait is done in the same lane-seconds; no work is thrown away by design, because nothing is released on an unchecked entry |
| quality | the gates are the same. The risk is the plan's own quality: an order forced on the head, and a plan cut in parts, may leave more for amendments; a key cannot see a change of meaning behind an unchanged entry (notes 4.1) |
| hallucinations | no change in what a request is given or asked; an entry that names something that does not exist fails its check when it arrives, earlier than now |

**Nothing faulty handed back.** The kit's one measured strength rests on the place's check, the look and the whole
check. None is moved or thinned by this field. A place written from a part of the plan is checked against the same
entries as before; the whole check still runs on exactly what is handed back.

**The other terms.** Tries a place: unchanged, unless places written early ask for more (measured below). The share
left and the rounds: unchanged by design; more amendments would raise both. Checks: a stub check for each entry as
it arrives, in place of one stub build of the whole plan. Tokens of D181: the fixed part is not lowered.

## 10. What must be measured before this is believed

| | measurement | size | needs the pipeline | covered by a planned stage |
|---|---|---|---|---|
| 1 | The plan request as a stream: seconds before the first entry and each entry's arrival time, on jobs of 5 to 2,000 places | the 8 jobs of C5; no tokens beyond C5 | no | C5, if it logs each entry's arrival |
| 2 | The same plans written in the order of leaning with the entries checked one by one: tries, and at which entry they fail | the same 8 jobs again: about 20 to 40 M tokens [estimate, C5's basis] | no | no |
| 3 | The same jobs planned as a top request and k parts (k by D219): each request's time, the share of entries that cross parts, whether the assembled plan passes the checks | about 20 to 40 M tokens [estimate] | no | no |
| 4 | Amendment requests of one entry touching about 17 places: their time and how many keys change | 8 amendments, about 2 to 4 M tokens [estimate] | no | no |
| 5 | Places written when a quarter, a half and all of the plan is out: tries, and the share that asks for more | within C4's 200 places, drawn so; no extra tokens | no (the request code only) | C4, with that draw |
| 6 | Whether the port can hand over a request's output while it is produced, and cancel a request | a platform fact | no | no (F5) |
| 7 | The whole: the time before the first place and the idle lane time in a built run | D1's runs | yes | D1 |

Measurements 1, 2 and 6 decide D218; 3 decides D219; 4 decides D220; 5 decides whether early release costs tries.

## 11. What was read, what was not, and the limits

Read in full by this session: the teaching material of the notes' source table; the brief; the method rules; the
repaired formula, its stress report and its program; the formula hypothesis; the results page; the three earlier
mechanism notes this file builds on; both gate learning files; the final design's parts 3 to 8; the audit's B2, B4
and its list of the design's costs; the positions design's D157, D161 and section 6; F3's D208 and D212; the core of
the three field programs; the stages C2 to C6 of the measurement plan.

Not read or not had: the rest of the three field hypotheses (their hand-over notes and programs were used); the
positions recheck; her build's reports on her branch (the per-request logs are lost by her word); the analysis of
work stealing; the paper on pipelining with futures; the law of chunk size under random task times.

Limits. Every figure is the formula's arithmetic. The plan law is fitted on eight runs of 5 to 352 places and used
up to 14,300. The time before a first entry, the order of leaning, the parts and the amendment's time are assumed
forms of a fitted law. The joint figures with F1 to F3 are one session's reading of three programs. One build on
one machine on Go jobs stands behind every measured input. Nothing here rules out another way of producing the plan;
it says which terms would have to hold for this one.
