# The positions design rechecked against graph partitioning and graph optimisation theory (10 December 2026)

Written by session 957c9508 (kind analyse, Fable) on the brief `research-tree/build/briefs/KIT-GRAPH-THEORY-READING.md`.
His words are in `research-tree/build/KIT-GRAPH-THEORY-STATE.md` (section "His words") and outrank this file. It
rechecks `docs/program/hypotheses/KIT-POSITIONS-HYPOTHESIS-2026-12-10.md`, decisions D155 to D164.

**Standing. A recheck on paper. Nothing here was built, run, counted or tested, and he has not passed it.** Staged
beside the state file because the session's window line was reached before the landing steps; the state file says how
it is landed.

Not reached by a graph of thoughts: one session read the material itself and went through the decisions in their order; no separate thoughts were generated or scored.

Marks: [read] a text this session read itself, with its lines; [mine] this session's own reasoning; [count] a figure
of `research-tree/build/units/kit-positions/COUNT.md`; [assumed] an input nobody has measured. Line numbers are those
of the plain copies named in the state file's table of sources.

## 1. What he asked

"are you sure the particular kind you mentioned is the most optimized for this usecase and we cant do better?"; "not
just against alternatives, what if you missed things. Have you read thorugh graphoptimzations and partitioningh
learning resrouces and theory?"; "Yes, read it all".

## 2. The answer in short

1. **The carrier stands.** A graph of typed reads and writes is still the only one of the carriers that can state
   independence of two places; nothing read gives a carrier that proves more. No partitioning method gets more
   pieces out of a graph than its separators allow: "the fill is large for graphs that do not have good separators"
   (Pothen and Toledo, lines 116 to 117), and sparse graphs with no small separator exist (expanders; Cygan, lines
   11104 to 11106) [read].
2. **It was not the most optimised form of the cut, and one argument was wrong in kind.** Seven things were missed.
   Three change what is computed for every job (D165, D166, D171), three are switches for cases the count shows to
   be a minority (D167, D168, D170), one is a rule that prevents a fault (D169).
3. **The count's headline is the floor of the design's ceiling, not the ceiling.** The count cut each change into
   connected pieces and bounded the gain by one over the largest piece's share: 2.0 for the typical change, 1.02 with
   code places only [count]. The positions design makes only rings into islands and orders one-way reads, so its
   bound is the scheduling law's: work over the heaviest chain. For the same links that is never below one over the
   largest piece's share (D166). The count measured the chains (2 places at the median, 4 at the 90th percentile, a
   quarter of the places) [count] and did not turn them into that bound.
4. **Two fields that bear on whether the links themselves are true were not read**: how a call is resolved where
   types do not say, and effects as part of a function's type. The window line came first. What holds the pieces in
   the count after the removals is calls into changed bodies (53 %) and flows of data (18 %) [count]; that is a
   question about the truth of links, and those two texts and Test 3 b answer it, not partitioning theory.

## 3. Decision by decision

**D155, the carrier.** Stands in its choice; its reasoning against the line and its refutation test change (D165).
The design argued: a node used from k places has some user k/2 places away, so no line carries hubs. That is a
statement about bandwidth, the measure of a band solver, "the smallest non-negative integer b such that a_ij = 0 for
|i - j| > b" (Bindel, lines 11 to 12) [read]. The fields have a second way to lay a graph on a line: a sequence of
small sets in which every node's sets are consecutive, the path decomposition (Cygan, lines 10918 to 10934) [read]. A
hub with k users then costs nothing: the hub stays in every set, each user sits in one [mine, from the definition].
That carried set is the template. So "code is not like the genome because of hubs" was the wrong test; the right one
is the width of the decomposition.

**D156, nodes and grain.** Stands. The fields' model for "work is owned, what it reads is copied" is the partition of
edges with replicated vertices: "the number of vertices that will be replicated or mirrored in multiple blocks",
measured as a replication factor (Çatalyürek, lines 686 to 690) [read]; the outline is the replicated node, the body
the owned work. By file the count's median bound falls from 2.0 to 1.23 [count]: the location grain stands. One
addition, in D169: which tiny places may share a request.

**D157, typed links, the outline by default.** Stands on what was read; not strengthened. Nothing in the
partitioning texts speaks against it. Its four listed cases and its rule for unresolved calls still rest on accounts:
the chapters on control flow and pointers and the tutorial on effects were not read (section 7).

**D158, exactness.** Stands, with one addition (D171, first part). The fields use the same direction of error: a tree
of dependences valid "for any sequence of pivot rows" whose "predicted dependences are necessarily only loose upper
bounds, but they are nonetheless useful", tightened once the sequence is known (Pothen and Toledo, lines 1215 to
1220, 1256 to 1258) [read].

**D159, building and upkeep.** Stands. The fields' rule for a graph that changes while it is used is to trade the
quality of the new cut against what has to move: "Larger changes between the old partition and the new one ...
result in a higher migration volume" (Buluç, lines 1129 to 1131) [read]. The design already moves the least: only
the readers of an outline that changed are made again.

**D160, the five questions and the store.** Stands. One change of measure, in D171: what crosses a cut is weighed per
shared item and reading piece.

**D161, the cut.** Its choice stands; three things change. What is reported and how the count is read (D166); a ring
is no longer one hand's island without a look at the smallest set that opens it (D167); the sentence that grouping
under a cached level merges the heaviest link first (D171). Its claim "the separator is forced, not chosen" holds for
outlines, fields, entries, keys and names. It does not hold for reads of bodies and for rings: there a promise in
the template is a choice with a price, and the fields say which choices are smallest.

**D162, the removals.** Stands. Two supports from the fields. A solver of logic formulas does the same thing as
removals (iii) and (7): it finds the variables to fix first "such that the formula is split into two once variables
in the cut are assigned. The two sub-formulas can be solved independently" (Çatalyürek, lines 284 to 287) [read].
And removal (5), work now and compare at acceptance, is how the fields run a search they cannot prove apart: moves
are made at once on stale information, then "the gains of this sequence are recomputed sequentially, and the prefix
that yields the smallest edge cut ... is applied" (lines 1351 to 1354) [read]. A third: a place that needs another
place's old text waits for nothing, because all reads of a frozen round are of the old state; only a need for new
text orders two places (the exercise on parallel assignment, Erickson, lines 13051 to 13073) [read].

**D163, the test side.** Changes (D170): one broad test defeats the batching, and the design has no rule for it.

**D164, the learned model.** Stands. The fields give two rankings that need no learning and could fill its place
(c): unresolved links by whether they bridge pieces (D171), and nearness by short random walks, since "once a random
walk reaches a dense region, it is likely to stay there for a long time" (Buluç, lines 687 to 688) [read]. Neither
proves anything; both only order candidates, which is all (c) allows.

## 4. The graph of decisions, and the blocks that change or are new

D165 amends D155. D166, D167 and the last part of D171 amend D161. D170 amends D163. D171 amends D158 and D160. D168
and D169 are new. All rest on D155 to D164 as written except where a block says it replaces a sentence.

### D165. The measure of "like the genome": the width of a decomposition, with the template as the carried set

**Depends on.** D155; P1 to P4 of the hypothesis's section 3.

**Alternatives.** (a) The design's test: one ordering of the code with every link inside a fixed distance (a band).
(b) The sum of link lengths on one ordering (linear arrangement). (c) The width of a path decomposition: an ordering
with a carried set. (d) The width of a tree decomposition. (e) The size of one balanced separator.

**Ruled out.** (a) and (b) as tests of the carrier: both charge a hub for every user, and the design carries hubs in
the template, so they refute a design nobody proposes. For (b) the textbook gives no exact method, only one
within a factor of the order of log n of the best (Williamson and Shmoys, lines 13996 to 13997) [read]. (e) alone says nothing of
what is left on each side.

**Choice.** (d), with (c) as its special case. For each job: the graph of places and written locations; the smallest
width of a tree decomposition of it, exact where the job is small, else the width of the decomposition a
smallest-degree-first elimination gives. The design's refutation test for D155 is replaced by the one below.

**Why.** A path decomposition is "a linear structure of separators, such that each separator separates the part
lying on the left of it from the part on the right" (Cygan, lines 10870 to 10879); in a tree decomposition a part
"can communicate with the rest of the graph only via bag Xt, which is of small size" (lines 11234 to 11236) [read].
That is P2 and P3 said of a graph. The width has three equal forms: the largest clique of an interval graph laid
over it, the number of searchers that clean it, the bags (Theorem 7.14, lines 12772 to 12777) [read]: the second is
the number of places that must be held open at once. Size in its field: a tree has width 1, a cycle 2, a t by t grid
t, a clique of n nodes n - 1, and expanders have width of the order of n although sparse (lines 11084 to 11106)
[read]. Small width gives a separator of at most width + 1 nodes that leaves no part above half the weight (Lemma
7.19, lines 13216 to 13218) [read]. Finding the best width is "NP-hard" in general (lines 13014 to 13015); the
median change has 6 places and the 90th percentile 22 [count], where every ordering can be tried [mine].

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/cygan/read.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/bindel/2022-09-15.read.txt` ;
record: `research-tree/build/units/kit-positions/COUNT.md` ;
assumption: jobs stay at the sizes the count saw, so that exact width is affordable;
count first: the width of each counted change's graph, with and without the template's entries carried.

**Refuted if.** On the counted changes the width with the template carried is, for most changes of ten or more
places, above about a third of the places (then no small set of promises separates them and the carrier does not
matter); or the width without the template is already 1 or 2 for most changes (then the template buys nothing and a
line with a small margin would have done).

### D166. The bound is work over the heaviest chain; the job reports it and its width in lanes; the count is read by it

**Depends on.** D161; D165; the count.

**Alternatives.** (a) One over the share of the largest connected piece (the final design's bound, the count's
headline). (b) Work over the heaviest chain, rings counted whole. (c) b, and the largest set of places no two of
which are ordered (the width in lanes). (d) The best schedule, searched for.

**Ruled out.** (a) as the positions design's bound: a connected piece of ten places whose reads all go one way into
one place is two steps, not ten. (d): finding the schedule with the fewest steps "is NP-hard" (Blelloch and
co-authors, lines 2887 to 2888) and the greedy one is within twice the best (lines 2918 to 2920) [read].

**Choice.** (c). Each job reports, beside places, entries, h and d: W, the lines to write; D, the heaviest chain in
lines over the one-way reads of bodies, a ring counted as the sum of its places; W/D; and the largest set of
mutually unordered places. Lanes above that set are never used; lanes above W/D do not shorten the job.

**Why.** Law [read]: "Any p processor schedule of a DAG of depth d and size w requires at least max(w/p, d) steps",
and a greedy one takes "at most w/p + d" (lines 2895 to 2896, 2906 to 2907); W/D "indicates ... how many processors
can be effectively used" (lines 215 to 217). The proof counts equal steps; with unequal ones, starting any available
job when a lane is idle is within twice the best (Williamson and Shmoys, exercise 2.3, lines 3363 to 3370) [read].
The chain is found in linear time once rings are contracted, since the graph of strong components "is always a dag"
(Erickson, lines 12452 to 12458, 12366 to 12374) [read]. The fewest chains that cover a graph without cycles is its
nodes less a largest matching (lines 18635 to 18665) [read]; taken over all ordered pairs that is the largest
unordered set [mine]. Floor [mine]: every chain lies inside one connected piece, so D is at most the largest piece's
lines, and W/D is at least 1/h for the same links. Limit: a wave ends when its slowest request ends, and "there is
no equivalent to linearity of expectations for maximums" (Blelloch, lines 423 to 431) [read]; W/D is a ceiling by
formula, like 1/h.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/acar/read.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/erickson/read.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/wshmoys/read.txt` ;
record: `research-tree/build/units/kit-positions/COUNT.md` ;
count first: W/D by lines on the 900 counted changes, all places and code places only, base links and after the
removals (the count kept its per-change files; this is a rerun of its analysis, not run here).

**Refuted if.** On the counted changes W/D by lines is within a tenth of 1/h for most changes (then pieces are
chains and the two bounds are one); or the heaviest chain is one large body in most code-only changes (then no order
helps and only a finer grain could).

### D167. A ring is opened by the smallest set of pinned promises before it is given to one hand

**Depends on.** D161 (rings are islands; its switch d); D162 (7); D166.

**Alternatives.** (a) One hand writes the ring (D161). (b) Rounds of requests until the ring settles (D161 d).
(c) Pin a promise, in the template, for a smallest set of the ring's places such that the rest has no circle; write
the rest in order against those promises; the pinned places are written like any other place and compared with their
promise at acceptance. (d) c where the set is at most about a third of the ring, else a.

**Ruled out.** (b) until measured, as in D161. (c) without a limit: a ring that needs most of its places pinned is a
ring the head writes, which is (a) at a higher price.

**Choice.** (d), as a switch that is off until Test 3 b shows that a place written against a pinned promise passes
about as often as one written against the text.

**Why.** Kind of dependence [mine, on an exercise read]: where one key opens a box, the fewest boxes to break is one
per source component (Erickson, lines 13003 to 13021); a place needs all it reads, not one of them, so the set to
break is one that meets every circle. That is the feedback vertex set: "a minimum-cost subset of vertices S such
that removing S from the graph leaves the graph acyclic" (Williamson and Shmoys, lines 10133 to 10134) [read]. Cost
in its field: for directed graphs "notoriously more difficult" (Cygan, lines 18182 to 18186), solvable in time
(k + 1)! 4^k k^3 n (n + m) for a set of k (lines 18606 to 18608) [read]. A node no circle passes is never in the set:
"any vertex of degree at most 1 does not participate in any cycle ... so it can be deleted" (lines 4181 to 4184)
[read]. In the kit: rings occur in 15 % of counted changes and the longest chain seen is 14 places [count], so every
subset can be tried [mine]. The same move in another field is D162's support above: fix the cut variables, solve the
halves apart.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/cygan/read.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/wshmoys/read.txt` ;
assumption: the head can state, before any body exists, what a ring's place promises the others;
count first: rings under D157's links on the counted changes: how many, their size, the size of the smallest set.

**Refuted if.** Under D157's links rings are in under a few per cent of changes (then the switch is not worth its
code); or the smallest set is most of the ring in most rings; or in Test 3 b places written against a pinned promise
are refused at acceptance clearly more often than others.

### D168. Templates at levels for a job whose entries pass what one request can write

**Depends on.** D161 (the template is the separator); D165; the hypothesis's section 6 (a front of fixed length).

**Alternatives.** (a) One template for any job. (b) A tree of separators: a small top template, then each side's own
template written side by side, and so on; an entry lives at the lowest node of the tree that covers its writer and
all its readers. (c) b only above a size.

**Ruled out.** (a) for large jobs: the top separator is the serial part. In its field the whole cost is governed by
it: for a mesh of N unknowns in the plane the work is of the order of N to the power 1.5, in space N squared,
which "explains why sparse direct methods are attractive for solving 2D PDEs, but are less popular for 3D problems"
(Bindel, lines 267 to 277) [read]. (b) for small jobs: every level is a request of waiting.

**Choice.** (c), off for jobs of the size the count saw. The size at which it turns on is computed from one
request's output and the entries' lines, not chosen.

**Why.** "With enough processors ... the time ... depends essentially on the height of the elimination tree"; the
natural order of a chain gives a tree of height n, nested dissection one of height log n, at the price of more work
(Berkeley lecture 27, lines 428 to 444) [read]. Parts in different subtrees do not meet: "two columns that are not
in an ancestor-descendant relationship can be factored in any order" (Pothen and Toledo, lines 547 to 549) [read].
The rule for where an entry lives is the third condition of a tree decomposition: the nodes whose bags hold a vertex
form "a connected subtree" (Cygan, lines 11064 to 11068) [read]. Halving gives a depth of the order of log n (Williamson
and Shmoys, lines 13025 to 13030) [read]. Counterexample to insisting on equal halves: two cliques joined by one
edge cost 1 to cut at a third and of the order of n squared at a half (lines 13038 to 13040) [read]; the kit has no
load to balance and takes the cheap uneven cut.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/demmel-sparse/page.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/pothen/etree.read.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/bindel/2022-09-15.read.txt` ;
assumption: jobs of a hundred places exist in his use (the count's 90th percentile is 22 places; what its two
largest changes, of 412 and 626 places, consist of was not looked at);
count first: entries per job and their lines against one request's output.

**Refuted if.** No job in Tests 3 and 4 has a template longer than one request writes; or the top separator of
large jobs is itself most of the template (then levels add waiting and save nothing).

### D169. Groups of places: twins may share a request; the graph of groups stays free of circles

**Depends on.** D156; D161; D166; D143 (packing only for tiny places).

**Alternatives.** (a) No rule: pack by size. (b) Pack only places with no link between them and the same links to
everything else (twins), and after any grouping check that the graph of groups has an order. (c) Search for the best
grouping.

**Ruled out.** (a): two orders a to b and c to d packed as {a, d} and {b, c} make two requests that wait for each
other [mine]. (c): the problem with the order kept is "NP-complete" with "no constant-factor approximation" for three
parts or more (Çatalyürek, lines 1048 to 1051) [read].

**Choice.** (b). The check is one topological sort of the groups.

**Why.** The field's own condition: for a graph without cycles "one is often interested in finding a partition with
an acyclic quotient graph", kept by allowing only moves "that do not violate the acyclicity constraint" (lines 1048
to 1050, 1067 to 1070) [read]. Merging twins loses nothing: contraction keeps "the same balance and cut properties
when projecting a partition to the next larger hypergraph" (lines 331 to 335), and the factorisation codes merge
nodes that "have the same higher neighbors" into one block for the same reason (Pothen and Toledo, lines 329 to 333)
[read]. In the kit: the count's first example is twelve one-line places of one file with no link among them [count];
twelve requests for twelve lines.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/catalyurek/read.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/pothen/etree.read.txt` ;
record: `research-tree/build/units/kit-positions/COUNT.md`.

**Refuted if.** Packed twins fail together clearly more often than apart in Test 3 b (then one request cannot hold
several places and D143's "one place a request" stays without exception).

### D170. The test side: a batch is a set of places no test joins; broad tests are set apart

**Depends on.** D163; D131 (one whole check).

**Alternatives.** (a) D163 as written: batches of places whose reaching tests do not overlap. (b) a, with tests that
reach more than a computed number of the job's places taken out of the rule and run once per batch or left to the
whole check. (c) Split broad tests.

**Ruled out.** (a) alone: the places one test reaches must all be in different batches, so the number of batches is
at least the most places any one test reaches [mine]; one test through the whole application makes every batch one
place. (c) is a change to the codebase, not the kit's.

**Choice.** (b). A batch is found greedily: take places in order, skip one that shares a kept test with a place
already in. The number that makes a test broad is computed from Test 2's table: the size at which leaving the test
out saves more runs than its failures cost in searching.

**Why.** A batch is an independent set of the graph that joins two places sharing a test; a maximal one is built by
adding nodes "one by one, such that whenever a vertex is added we remove all its neighbors from consideration"
(Blelloch and co-authors, lines 1688 to 1691) [read]. The fields treat a node of very high degree apart: "high-degree
vertices should preferably be cut, i.e., be replicated in several blocks, since there are very few of them"
(Çatalyürek, lines 848 to 850) [read]; a merging scheme that does not "can contract only one edge per level" on a
star (Buluç, lines 849 to 851) [read]. A broad test that fails no longer names one place; finding which is the
library's pooled testing (c1-0311), not new here.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/acar/read.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/catalyurek/read.txt` ;
count first: per chosen codebase, the places of a job each test reaches (Test 2's table).

**Refuted if.** On the chosen codebases no test reaches more than a few places of a typical job (then D163 holds as
written); or most tests are broad (then batching gives nothing and reaching tests only shorten the row).

### D171. Unresolved links matter where they bridge; what crosses a cut is weighed per shared item and piece; grouping by shared text merges clusters, not pairs

**Depends on.** D158; D160; D161 (its sentence on D135); D164 (c).

**Alternatives.** For unresolved links: (a) each is a dependence (D158); (b) dropped where the target is a body
(D162 (5)); (c) a or b, and those whose removal would split a piece are resolved first, by a look. For the measure:
(d) links counted; (e) each written location once for every further piece that reads it, times its outline's tokens.
For grouping under a cached level: (f) merge the heaviest link first; (g) merge clusters grown around shared texts,
texts read by nearly all lifted to the level above first.

**Ruled out.** (d): one new name read by ten test blocks is ten links and one entry; the count has 5,758 such links,
53 % of all [count]. (f) on code: pair merging stalls on hubs (the star, Buluç, lines 849 to 851) [read].

**Choice.** (c), (e), (g). The links to look at first are the cut edges and the links at cut places of the job's
graph, found in one pass.

**Why.** A cut edge or cut vertex is found in linear time from a depth-first tree (Erickson, exercises at lines
12863 to 12900) [read]; the cheapest set of links to remove between two parts is a minimum cut, computed in the time
of a maximum flow, with nodes costed by splitting each in two (lines 17167 to 17168, 18342 to 18352) [read]. In the
count a single place splits the largest piece in 35 % of changes [count]. The measure (e) is the fields' own
correction of the edge count: "the communication volume is often more appropriate than the cut", defined per node by
"the number of different blocks in which v has a neighbor node" (Buluç, lines 107 to 116); for hypergraphs the sum over
nets of the blocks they touch less one (Çatalyürek, lines 214 to 219); its worked case is records and queries: to
cut that sum is to cut "the average number of shards involved in a query" (lines 246 to 248) [read]. Places and
shared texts are that case. For (g): graphs with hubs are merged by "size-constrained clusterings" or by contracting
"whole groups of nodes" (Buluç, lines 853 to 867) [read].

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/buluc/read.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/catalyurek/read.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/erickson/read.txt` ;
record: `research-tree/build/units/kit-positions/COUNT.md` ;
count first: the share of text-only names (the count's cross-check) that bridge two pieces.

**Refuted if.** Unresolved links that bridge pieces are most of the unresolved links (then the order of looks saves
nothing); or measure (e) ranks jobs the same as the count of entries does (then it is only a longer sum).

## 5. Consistency across the decisions

Added by session f7fa4647 at the landing because the form check asks for this section; it restates only what the
blocks above say of each other, and the sections after it are renumbered by one (the former 5 and 6 are 6 and 7).

- D165 replaces only D155's refutation test; D155's choice stands.
- D166, D167 and the last part of D171 each amend a different sentence of D161: what is reported, how a ring is
  treated, how grouping under a cached level merges. D161's cut is unchanged by all three.
- D167 depends on D166: with its switch on, a ring is no longer counted whole in the heaviest chain, so D166's report
  is computed after D167's choice. D169's check that the groups have an order is a topological sort of the same kind
  D166 uses to find the chain [mine].
- D167 is off until Test 3 b, D168 is off at the sizes the count saw; nothing else depends on either.
- D171's first part keeps D158's direction of error: an unresolved link is still a dependence by default; (c) only
  orders which ones are looked at first.

## 6. Measurements this recheck names and does not run

| what | on what | settles |
|---|---|---|
| W/D by lines, and the width in lanes | the count's 900 changes, kept files; all places and code only; base and after removals | D166; how far the headline 2.0 and 1.02 are below the design's ceiling |
| the design's own rule: a link counts only if the linked-to place changed its signature; types by field | the same | D157, D162 (5); still not counted |
| places that need a template entry, as a share of places and of lines | the same | D161's own refutation (a template above a third); D168 |
| width of each change's graph, template carried and not | the same | D165 |
| rings under D157's links and their smallest opening set | the same | D167 |
| places of a job reached by each test | Test 2's table | D170 |
| unresolved names that bridge pieces | the count's cross-check data | D171 |

What only a model test settles is unchanged: whether a place written from outlines is right (Test 3 b), and now also
whether a pinned promise can stand in for a body (D167).

## 7. What was read, and what was not

Read by this session itself, with the lines in the state file's table: the three Berkeley partitioning notes whole;
the two survey chapters on graph and hypergraph partitioning (the second without its part on distributed memory and
graphics cards); Trevisan's notes, chapters 2 to 11 and the start of 12; Erickson's chapters on depth-first search,
flows and cuts, and their applications; sections of Williamson and Shmoys on scheduling, feedback sets, multiway
cut, multicut, balanced cut and arrangement on a line; sections of the parameterized-algorithms book on tree and
path decompositions, balanced separators and feedback sets; the Carnegie Mellon notes on work, span and schedules;
three texts on elimination trees and nested dissection. Also the design, its notes, the count and its state file.

Not read by session 957c9508, and what leans on it: the chapters on control flow analysis and pointers of the Aarhus
book and the tutorial on effect systems (both on disk; the window line was reached at the step that was to read
them). Corrected by session f7fa4647: it has read both itself (the book's chapters 10 and 11, lines 6255 to 8142; the
tutorial whole) and examined D157 and D158 on that side in section 8. Still not read: the book's chapters 8 and 12,
on which chapters 10 and 11 lean; the slides on communities (fetched again, not read: this session's window line).
The textbook chapter on communities (no connection; its slides arrived too
late): communities are in this file only as the surveys and Trevisan treat them. The proofs of the last relaxation
in Trevisan's notes. The final design's own file beyond what the positions hypothesis restates of it. The two older
learning files on models and data were not read by this session; no block here rests on them or trains anything.
No helper read any text for this file.

## 8. Addendum of session f7fa4647: which function a call reaches, what a pointer reaches, effects

Session f7fa4647 (kind analyse, Opus) read itself Møller and Schwartzbach, "Static Program Analysis", chapters 10 and
11 (lines 6255 to 8142 of `spa.read.txt`), and Nielson and Nielson, "Type and Effect Systems", whole (1,157 lines of
`nielson.read.txt`), both in `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/`; what each
mechanism can and cannot do is in the notes, sections 7 and 8. Marks as in the head of this file. It has not read the
sources of D165 to D171 and changes none of their reasoning. No helper read for it.

**What the texts add to D157.** The four cases where a body is read stand. What D157 leaves open is on the other side:
which places a body reaches at all. Two things decide it that a syntax-level index does not settle: which function a
call reaches where a method is dispatched at run time or a function is a value, and what a write through a reference
reaches (aliasing). D157 gives a maybe link to the whole container only for "reflection, names built at run time";
dispatch and aliasing are not that kind: a program sees into them with control flow and points-to analysis, and the
fields give each a cheap floor that never misses (notes 7.2, 7.7, 7.9) [read]. The count bears on it: its writes were
"read off the source text (an assignment sign after the use), since neither indexer marks writes" [count]; a write made
inside a helper or through an alias is no link there, so the 18 % of pieces held after the removals by flows of data
is a floor on that side.

On the 53 % held by calls into changed bodies [count]: the count linked every call into a body the change rewrites;
D157 links one only where the callee's outline changed or one of its four cases holds, and the count did not apply
that rule. The effects tutorial names a case D157's default misses [mine, from the rule for application, NN lines 394
to 403]: a body that, in the job, newly calls an unchanged helper which writes a location another place of the job
reads. Its signature is equal, no place of the job writes that location, so D157 and D158 find no link; what the
reader sees has changed. D158 files this under "behaviour that no outline states". In an effect system it is stated:
the latent effect on the arrow of the function's type says which regions a call may read or write, the callee's
inside included.

**What they add to D158.** Never missing, as written: contains, a place's own text, the users of everything the job
writes, names the job creates. Two items have to join it for the guarantee to hold as worded: the targets of a call
the index leaves unresolved, and the writers of a location reached through a reference. D158's marks of certainty mix
two kinds: name and arity, declared type and points-to are all over-approximations that never miss, at different
precision; runs and history may miss. The marks stand; the floor below is added (D172), and what "independent" proves
widens by the effect (D173).

### D172. A sound floor for calls and writes the index leaves open

**Depends on.** D157 (its rule for places a program cannot see into); D158 (never missing); D159 (built with the
index, no model); D171 (c).

**Alternatives.** (a) As written: the index's links, and a maybe link to the whole container only for reflection and
names built at run time. (b) The floor: a call with no resolved target links to every definition of that name with a
fitting number of arguments, narrowed to the overrides under the declared type where there is one; a write through a
reference links to every location of that field name (field-based) whose holder is passed or stored somewhere.
(c) Inclusion-based points-to with the call graph solved at the same time, over the whole program. (d) c with call
strings for context. (e) Unification-based points-to.

**Ruled out.** (a): it misses links in the direction D158 forbids. (d): of the order of n to the sixth for call
strings of length one, and "the choice of k has a dramatic effect in practice" (SPA lines 7009 to 7015) [read].
(c) for every job: cubic in the worst case over the whole program, a bound the source calls a bottleneck, with its
improvements only named (SPA lines 6512 to 6550) [read].

**Choice.** (b) for every job, built with the index. (e) as the next rung for writes, then (c), each a switch that is
off; when on, run once per state of the repository like the index, and used only to drop links of (b) that join two
pieces (D171 (c) names them).

**Why.** A call graph "may contain too many call edges but never too few" (SPA lines 6264 to 6265); "a coarse but
sound CFG could be obtained by assuming that any function with the right number of arguments could be called" (lines
6566 to 6568); the hierarchy under the declared type and the classes actually made are "much faster than full-blown
control flow analysis, and for real-life programs they are often sufficiently precise" (lines 7121 to 7131); a
points-to set "may be too large but never too small", with address-taken as the floor and type filtering on top
(lines 7176 to 7193); field-based treats "each field name as a single global variable" (lines 7345 to 7347).
Unification is "less precise ... but is reached using the faster algorithm" (lines 7622 to 7623); inclusion is always
at least as precise (line 7652). Calls and pointers are solved together where functions are stored in data (lines
7658 to 7668) [read]. In the kit [mine]: every link (b) adds is a false dependence at worst, never a false
independence; it can only enlarge pieces, and D171 (c) orders which of its links are looked at first.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/spa.read.txt` ;
record: `research-tree/build/units/kit-positions/COUNT.md` ;
assumption: in the chosen codebases most receivers have a declared type, else (b) falls to name and arity;
count first: on the 900 changes, the links (b) adds beyond the index's, and how many of them join two pieces.

**Refuted if.** The links of (b) join pieces in most code-only changes (then the floor swamps and (c) is needed by
default); or on a typed codebase the whole check finds a conflict through a call or a write that (b) did not link
(then the floor is not sound as built).

### D173. The outline carries the body's effect, stated in terms of what the caller passes

**Depends on.** D157 (the outline is the default read); D162 (5) (the comparison at acceptance); D159; D172.

**Alternatives.** (a) D157: the outline is name, inputs, outputs and the written promise; shared state is a location
read or written directly. (b) The outline also carries the latent effect: the shared locations (fields by name,
module-level variables, keys) the body may read or write, through its calls included, local ones masked; one effect
per function. (c) b, with the effect stated in terms of the regions of the arguments and instantiated at each call
(effect polymorphism). (d) c with the order of the effects (behaviours). (e) Effects seen in runs.

**Ruled out.** (b) alone on hubs: a helper that writes into whatever list it is given gets the union of every
caller's lists, and every caller then seems to touch all of them (notes 8.6) [mine, by NN's rules]; calls into a
function many places call are the largest holder of pieces after the removals (53 %) [count]. (d): independence needs
which locations, not in what order, and order forces a harder one-stage inference (NN lines 571 to 580, 921 to 932)
[read]. (e): runs are "may be likely" in D158 and miss paths not run.

**Choice.** (c) where the code has types, inferred in two stages, types first and the effects as constraints on top
(NN lines 890 to 909) [read]; where it has none, the flow-based closure and points-to constraints of D172 stand in,
since they need no types (SPA lines 6271 to 6282) [read]. The effect is compared at acceptance with the rest of the
outline (D162 (5)); an effect the head changes on purpose is a template entry, like a contract line.

**Why.** Applying a function has the effect of the function part, the argument and the body of the function called;
defining one has none; the body's effect is written on the arrow (NN lines 394 to 403) [read]. Masking removes
"effect components that only deal with regions that are not externally visible" (lines 563 to 566); polymorphism
gives "finer control over when to 'enlarge' the types" (lines 528 to 530); "soundness often suffices" where
completeness fails (lines 963 to 967) [read]. In the kit [mine]: with (c), a call into a changed body is no
dependence when the callee's signature and effect both stay equal; that is D157's default made checkable for state
reached through calls, and it closes the case named above. What an effect cannot carry is the value computed (notes
8.4): that part stays where D158 puts it, with contract lines and the tests that reach the place.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/nielson.read.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/spa.read.txt` ;
record: `research-tree/build/units/kit-positions/COUNT.md` ;
assumption: effects for the chosen languages can be inferred by a program from the index's types;
count first: among the calls into changed bodies of the 900 changes, the share whose callee's effect, computed by
program from the old and the new text, changed.

**Refuted if.** Most changed bodies change their effect (then (c) removes little of the 53 %); or on untyped code most
effects come out as everything (then it says nothing there); or in Test 3 places accepted with equal signature and
effect break their callers about as often as places checked without effects.

**Measurements the addendum names and does not run.** The links D172 (b) adds on the 900 changes and how many join
two pieces (settles D172); the share of calls into changed bodies whose callee's effect changed (settles D173 and how
much of the 53 % stays); writes made inside helpers or through references in the counted changes, which the count's
assignment-sign rule did not see (says how far the 18 % is a floor).

## 9. Consistency across the decisions, with D172 and D173

Added by session f7fa4647; it covers only what D172 and D173 do to the blocks above.

- D172 only adds links, all in D158's safe direction; D171 (c) orders which of them are looked at; D165's width and
  D166's chain are computed on the links after D172.
- D173 widens what D157 calls the outline: with it, more answers count as a changed outline at acceptance, never
  fewer, so D162 (5) sends back as many readers or more. Against the count's rule (every call into a changed body is
  a link) the pair D157 and D173 is narrower.
- D173 uses D172's call targets to close a body's effect over its calls; D172 is built first.
- When D167's switch is on, a pinned promise includes the place's effect.

DONE
