# Positions for code: a reasoned hypothesis (10 December 2026)

Written by session 098f62e2 (kind analyse, Fable) on the brief `research-tree/build/briefs/KIT-POSITIONS-SESSION.md`.
His words are in `research-tree/build/KIT-SANDBOX-PLAN.md` (the blocks headed "His words") and outrank this file.

**Standing. A design on paper. Nothing here was built, run, counted or tested, and he has not passed it.** Every size
is a derivation with assumed inputs or a start value; section 9 names what replaces each.

Not reached by a graph of thoughts: one session read the material itself and reasoned decision by decision in the order of section 4; no separate thoughts were generated or scored.

Marks: [read] a text this session read itself; [account] a reader's account of a text, not opened here; [mine] this
session's own reasoning; [assumed] an input nobody has measured.

## 1. What he asked

"Is giving it positions by means of a graph the best decision?"; if it is a graph, "it is of utmost importance that the
graph be optimized for our use case and not just be a general graph"; "will the result be like we can get greater than
4 speed up?"; the ways of solving it from "learning material, not research papers"; a hypothetical solution before any
model test.

## 2. The answer in short

1. **A graph is the right carrier, and it is one particular graph.** Its nodes are the places of code a writer can own
   (a body, an outline, one field of a type, one entry of a list, one configuration key). Its links say who uses whose
   outline, who writes what, and which tests run what. The folder-and-type tree is its index and the text line is
   kept for one thing only: no two writers on one text. A line cannot carry it: a genome's links form a band along
   one ordering; code has hubs used from everywhere, and no ordering puts all their users near them (D155).
2. **The change that gives code its "margin": a piece depends on its neighbour's outline, not on its inside.** The
   outline (name, inputs, outputs, the stated promise) is to code what the 3-kilobase overlap is to a genome region.
   Two pieces that keep their outlines are independent by default; what changes an outline is written first, in the
   template. The final design tested independence on everything a piece can reach, callers and callees, and so
   chained jobs into islands; this design tests on direct, typed reads (D157, D161).
3. **The guarantee is stated honestly.** "Independent" is proved for everything an outline states and a program can
   compare. For behaviour an outline does not state, the guarantee is the tests that reach the piece and nothing
   else (D158).
4. **Four lanes cannot pass four against one line of the same work; fifty give about 12 to 15 on a job of 100 pieces
   and under 4 on a job of 20, by the formula with assumed inputs.** Against the shipped session the two gains
   multiply: about 7 to 10 at four lanes if a session spends three requests a piece (section 6).
5. **Not known:** how often real changes keep their outlines; the share of links a program cannot resolve in code
   without types; whether one request writes a piece right. The count that is running and Test 3 settle the first
   two; the third is the model test.

## 3. What a position has to give

From the genome pipeline as the last round carried it (D128, D129 of the final design): (P1) every unit of work has a
place known before the work; (P2) the work on a unit needs only what is near, within a fixed margin; (P3) what spans a
cut can be named from places alone and is small; (P4) results join by place with no conflict. A coordinate on a line
gives all four at once. The question of each decision below is which carrier gives which of the four for code, and
at what guarantee.

## 4. The graph of decisions, and the decisions

D155 (the carrier) decides D156 (nodes) and D157 (links). D157 decides D158 (what is exact). D156 to D158 decide D159
(building and upkeep) and D160 (questions, cost, storage). D157 and D158 decide D161 (the cut) and D162 (removals).
D160 and D161 decide D163 (the test side). D155 decides D164 (the learned model). All rest on D125 to D154 of
`docs/program/hypotheses/KIT-FINAL-HYPOTHESIS-2026-12-10.md` except where a block says it replaces one.

### D155. The carrier: a graph of typed reads and writes, indexed by the containment tree, with the text line kept for write against write

**Depends on.** P1 to P4 of section 3; D128's definition of a location; his question whether a graph is best.

**Alternatives.** (a) The line of text: file and line number, the carrier of a textual merge. (b) The containment
tree: repository, package, file, type, member; a place is a path. (c) A graph of who reads and writes what.
(d) Declared footprints checked piece by piece: ownership, regions, effects. (e) The rules of database concurrency
control. (f) Nearness seen in test runs. (g) Nearness in the history of joint change. (h) Nearness in meaning, learned.
(i) c with b as its index and a for writes, d and e as the form of its test, f, g and h only as sources of likely
links.

**Ruled out.** (a) alone: it proves that two writes do not overlap and nothing about reads; on three projects a third
of the merges a version system called clean failed the build or the tests [account: P49-18]. A line carries a graph
only where some ordering makes it a band: spectral ordering is "embedding the graph G into the real axis" so that
there are "few edges connecting distant v(i) and v(j)", shown on a chain and on the fragment-by-probe matrix of DNA
mapping, a "consecutive-ones matrix"; with entries far from the diagonal the result "degrades" (CS267 part 2, lines
1003 to 1069) [read]. A node used from k places has k links, so on any line some user sits k/2 places away [mine]:
hubs are what code has and a genome lacks. (b) alone: geometric cuts "completely ignore where the edges are; they
implicitly assume that edges connect nearby nodes only" (CS267 part 1, lines 233 to 234) [read]; imports cross the
tree freely. It proves one thing and that is kept: what a language keeps private cannot be read outside its
container. (d) alone: it is a discipline of run-time data the code must already be written in; its checker cannot see
"disjointness in general container types" (the Rustonomicon, lines 51 to 54) [read]. (e) alone has no map: it says
how to test two sets, not how to get them. (f), (g), (h) alone prove nothing: "You can check if an FD is violated by
an instance, but you can't prove a FD using just an instance" (D 4.2).

**Choice.** (i). A position is a node of the graph with its path in the tree. Near means: linked by a typed read or
write (D157). The three carriers nest by what each states exactly, and each is used for that: the line for "one
writer per text"; the tree for visibility and as the index (D160); the graph for every other read.

**Why.** Independence is a relation between two places; a line or a tree can state it only for graphs of their own
shape. The field's own split is the same: graphs with coordinates are cut by geometry, and "coordinate free" graphs
"require combinatorial rather than geometric algorithms" (CS267 part 1, lines 240 to 245) [read]. What the kit needs
from a carrier is not a band but a small set whose removal separates the rest, "a vertex separator, a subset Ns of N,
such that removing Ns and all incident edges from G also results in two disconnected subgraphs" (lines 333 to 337)
[read]. Its size is a property of the graph: about the square root of the nodes for planar graphs (lines 374 to 382),
one node for a tree, none that is small for a densely knit core [mine]. So whether code "works like the genome" is the
question whether a job's graph has a small separator, and the template is that separator (D161). The test on the
graph is the database's and the type checker's test, which agree: a conflict needs "the same object, and at least one
of the operations is a write" (15-445 lecture 15, lines 149 to 150); "you can have either one mutable reference or
any number of immutable references" (the Rust book, lines 259 to 260) [read].

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/cs267-18/page.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/cs267-20/page.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/cmu445-15/notes.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/rust-borrow/ch04-02.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/nomicon-split/borrow-splitting.md` ;
D 4.2; the block P49-18 as account; assumption: the k/2 argument for hubs is this session's and is elementary.

**Refuted if.** On the counted changes the places of most jobs can be laid on one ordering of the code such that
linked places are within a fixed small distance (then a line would do and the graph is overhead); or most jobs have
no separator smaller than about a third of their places under every way of linking tried.

### D156. Nodes and grain: the location is the node, the file is the unit of upkeep, nothing below a body

**Depends on.** D155; D128 items 1 and 2 (locations and places).

**Alternatives.** (a) The file. (b) The symbol whole. (c) The location: a symbol's outline (called face in the final
design), its body, a type's shape field by field, one entry of an accumulating list, one key of a non-code file, a
name that does not exist yet; with files, packages, tests and outside libraries as nodes of their own kinds.
(d) The statement, as in program dependence graphs.

**Ruled out.** (a): two functions of one file would always conflict; the count measures how much this costs (its
way c). (b): it cannot say "a body changed and its outline did not", which is the fact the whole design turns on
(D157). (d): the cut never cuts inside a body, so a finer node buys nothing for the cut, and its price is the field's
dearest: summary edges cost O(P x E x Params + CallSites x Params^3) and interprocedural slicing "is log-space
complete for P", so it does not spread over workers [account: P50-14, P50-17].

**Choice.** (c), at two grains for two jobs: the node is the location; the unit a program rebuilds is the file.
Start sizes [assumed, to be replaced by the count's codebases]: one symbol per 10 to 20 lines and three locations a
symbol give 15,000 to 30,000 nodes per 100,000 lines; 5 to 10 references a body give 0.25 to 1 million links per
100,000 lines counting the mirrored copy.

**Why.** The engine that serves an editor keeps exactly this split: a per-file summary "stable over modifications to
function bodies", with the invariant "typing inside a function's body never invalidates global derived data"
[account: P52-64, opened by the final round]. The indexer that updates by increments says why the unit of upkeep
must be coarser than the node: "one unit per file or module is good, but one unit per function would lead to more
sets" (Glean, lines 116 to 118) [read]. Field by field is the grain at which a checker can prove two writers of one
type apart: it knows "it's possible to borrow disjoint fields of a struct simultaneously" (the Rustonomicon, lines 5
to 7) [read]. An entry of a list is the grain below which it cannot: disjoint elements of a container need a trusted
splitter, which for the kit is the key of the entry (D162).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/glean-incr/page.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/nomicon-split/borrow-splitting.md` ;
record: `research-tree/build/units/kit-final/accounts/ACC-P50-codestruct.md` ;
count first: symbols per line, locations per symbol and references per body on the count's three codebases.

**Refuted if.** Most needs for text in Test 3 name a stretch inside a body that the place did not own (then bodies
are too coarse); or grouping by file loses little against grouping by function in the count (then the file would do).

### D157. Links: every link says what it touches on its target; a read of an outline is the default and a read of a body is a listed exception

**Depends on.** D155, D156. It replaces D127 item 5 and the read set of D128 item 2 ("its read set is its reach").

**Alternatives.** (a) The final design: a place's read set is a walk over every kind of link, callers as well as
callees. (b) Direct neighbours only, untyped. (c) Typed links: each carries its kind, what it touches on the target
(outline, body, one field, one entry, one key), whether it reads or writes, and how it is known; the read set used
for the independence test is the direct typed reads; reach is kept for candidates and for tests only.

**Ruled out.** (a): a caller and a callee that are both in a job each "read" the other, so every such pair is a
ring and reaches merge across the job; the final design named this itself ("over-reported reaches ... can chain a
job into one island"). It also proves less than it seems: no walk sees a configuration key or a name built from a
string [account: P50-27]. (b): it cannot tell a use of a signature from a need for the inside.

**Choice.** (c). Kinds: contains; calls; uses a type; reads or writes a field; instantiates; inherits or overrides;
imports; registers or decorates; adds an entry; reads a key; a test runs it; changed with it. The forward direction
is the dependence, and the mirror is derived (D160). **A link from a body to another symbol is a read of that
symbol's outline.** It is a read of the other's body only where: (1) the outline is thin: no declared types and no
written promise, so what callers rely on lives in the body; (2) inheritance ties the two bodies (a method an
inherited body calls back into); (3) the outline is computed from the body (macros, decorators, generated code);
(4) the reader is a test that asserts the body's exact output. Shared state is a node of its own (a module-level
variable, a field), so two bodies that meet through it meet at a location with exact read and write marks, never
body to body. Places a program cannot see into (reflection, names built at run time) get a link to the whole
container they could reach, marked maybe.

**Why.** Mechanism, the contract as firewall: "The contract acts as a firewall between client and implementer",
"allowing the code of the module and the code of a client to be changed independently, so long as the changes
respect the specification" (MIT 6.031 reading 6, lines 254 to 260) [read]; for data, "changes in representation have
no effect on code outside the abstract type itself" (reading 10, lines 576 to 579) [read]. Condition, in the
source's words: "only ... if its operations are fully specified with preconditions and postconditions, so that
clients know what to depend on" (lines 583 to 585); and the part of a contract that types cannot hold "generally
depends on human beings to check it and guarantee it" (reading 6, lines 367 to 368). That condition is what cases
(1) to (4) list, and why a changed promise is a template entry with a contract line (D162). Size in its field: none
stated. In the kit [mine]: with this rule two places of kind body on different symbols never conflict; the only
conflicts left are a written outline, field, entry, key or new name that another place reads, and the listed body
reads. The mechanics exist in a standard index: an occurrence carries roles ("WriteAccess", "ReadAccess", "Test",
"Generated") and the range of the enclosing definition, given for "Call hierarchies: to determine what symbols are
referenced from the body of a function" (the SCIP schema, lines 524 to 546, 747 to 756) [read].

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/mit-spec/page.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/mit-adt/page.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/scip/scip.proto` ;
the blocks P50-27, P52-64 as accounts; assumption: most outlines in typed code state enough for a caller;
count first: in real past changes, the share of linked pairs of changed places in which the linked-to place changed
its signature (only those pairs are conflicts under this rule).

**Refuted if.** In Test 3 more than about a third of accepted body places turn out to have changed behaviour their
callers relied on while their outline stayed equal (found by the reaching tests or the whole check); or thin
outlines are so common in the chosen codebases that the body exception is the rule.

### D158. Exactness: which links must never be missing, which may be likely, and what "independent" then proves

**Depends on.** D157; D125 (the quality limit); D127 (two kinds of answer never mixed).

**Alternatives.** (a) One certainty for all links. (b) The final design's two marks, proved and maybe, with every
maybe counted as a dependence. (c) A mark per link of how it is known (resolved by a compiler-backed indexer;
resolved by scope rules; matched by name only; seen in a run; from history), and for each use of the graph a stated
direction in which it may err.

**Ruled out.** (a) hides the difference the design lives on. (b) is right in direction and makes every unresolved
name an island (D128 item 4), which D162 removes by argument.

**Choice.** (c). Never missing: contains; a place's own text; the users of every outline, field, entry or key the job
writes; names the job creates. For these the builder over-reports. May be likely: name-only matches, history,
runs. Direction by use: the independence test and the candidates take a maybe as yes; the view takes it by the price
rule of D134; test selection takes it as yes and its misses are caught by the one whole check. **What "independent"
proves:** no written location of one place is among the typed reads of the other, for everything an outline states.
Behaviour that no outline states is covered by a contract line where the head changes it on purpose, by the tests
that reach the place, and by nothing else.

**Why.** An index's own account of itself: indexers lie "on the spectrum between precision, such as indexes
produced by compiler-backed indexers" and those from "local syntax-directed analysis for scope rules" (the SCIP
schema, lines 6 to 9) [read]. Syntax-only binding stops where data flow, inheritance or generic types decide the
target [account: P51-76]; richness differs by language [account: P50-27]. The safe direction is the field's rule for
every such set: a dependence test "to prove independence but not dependence" [account: P49-10]. The limit on runs
and history is D 4.2. The honest wording of the guarantee follows from D157's condition [mine].

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/scip/scip.proto` ;
record: `research-tree/build/units/kit-final/accounts/ACC-P51-codestruct.md` ;
D 4.2; count first: the share of links of each certainty per language on the count's codebases (the final design's
measurement 8).

**Refuted if.** On a typed codebase more than a few per cent of the users of a changed outline are found only by the
build or the whole check; or on an untyped one name-only links are most of the links into changed outlines, so that
candidates swamp the writing.

### D159. Building and upkeep, with no model

**Depends on.** D156, D158; D138 (frozen in a generation, rebuilt and compared at its end).

**Alternatives.** (a) Rebuild the whole graph after every change. (b) Facts per file, made in isolation and merged;
a changed file's facts replaced. (c) Update in place link by link. (d) One layer of facts per generation stacked on
a frozen base.

**Ruled out.** (a) inside a job: the levels must stay equal byte for byte (D138). (c) alone drifts (D138).

**Choice.** (b) and (d) together, behind a cascade. Where a compiler-backed indexer exists its index is taken as it
is (definitions, references with roles, enclosing ranges, relationships, signature text); else scope-rule binding
per file; else names from syntax. Each file is a unit that owns its facts. A generation's accepted edits are a layer
over the base. A place of kind body replaces only the out-links of that body. A changed outline re-resolves its
users. At the generation's end the references are resolved again on the new text and compared: a reference that now
binds elsewhere, or a new name that an existing read now matches, is a found conflict (D162).

**Why.** Per-file facts in isolation are what make indexing incremental and parallel [account: P51-72, P52-62].
Ownership by unit is the indexer's own way to drop and replace: a unit owns facts, "A derived fact should be visible
if and only if all the facts that it was derived from are visible", propagation "requires O(facts) time", and with
file units there are "between 10-100x more facts than sets" (Glean, lines 112 to 118, 178, 224 to 230) [read].
Stacked layers are in the same text and it names its own gap: derived facts over a changed base are "not
implemented yet" (lines 296 to 300), which is why the kit rebuilds and compares at the end and does not trust a
layer across generations. Cost [mine, assumed sizes of D156]: a rebuild is one pass over the files; an accepted body
costs its own links.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/glean-incr/page.txt` ;
record: `research-tree/build/units/kit-final/accounts/ACC-P52-codestruct.md` ;
count first: the time to index each of the count's codebases and to re-index one file.

**Refuted if.** The rebuilt graph differs from the layered one in most generations (D138's own test); or indexing a
codebase of the chosen size takes longer than a job.

### D160. The five questions, what each costs, and the store: sorted tables in memory, not a graph database

**Depends on.** D156 to D159.

**Alternatives.** (a) A general graph database with a query language. (b) Triples in a relational store. (c) Tables
of links in memory in two sort orders, with three small indexes made for the kit's questions. (d) A stored table of
all pairs that reach each other.

**Ruled out.** (d): 226 million rows at a million nodes in one field's store (D127, mechanism 8). (a) and (b): the
kit asks five fixed questions of a graph that fits in memory and is rebuilt from the code; a planner, a server and
transactions serve questions it does not ask [mine; nothing measured]. The index format's own authors keep storage
and serving apart and call graph-database triples one extracted index "for whole-graph analysis" (Kythe storage,
lines 49 to 57, 133 to 135) [read].

**Choice.** (c). Links sorted by (source, kind, target) and mirrored by (target, kind, source); one small table per
file unit, merged. Three indexes: the job's write table (location to the one place that writes it); marks on every
tree ancestor of a written location; the inverted table of which tests run which file or symbol. The questions:
Q1, are two places independent: look every typed read of every place up in the write table; the sum of the read
sets, about 10,000 look-ups for 100 places of 100 reads, not 4,950 pair tests. A container with no mark holds no
write, so whole subtrees answer at once. Q2, who uses this outline: one read of the mirror, in the size of the
answer; deeper reach is a walk, linear in nodes plus links [account: P50-2]. Q3, the pieces, rings and order:
linear (D161). Q4, the tests that reach a place: one look-up. Q5, a place's view: one read per neighbour. Memory at
D156's sizes [assumed]: 10 bytes a link, so 10 MB per 100,000 lines and about 100 MB per million.

**Why.** "A Read operation should be implemented with time complexity proportional to the size of the return set";
"one simple strategy is to pre-compute the 'mirror' of each calls edge"; forward links have "low out-degree"; one
ordered file is "unsuited for writing" and is kept as "a log of small append-only tables, one for each file being
analyzed" (Kythe storage, lines 572 to 576, 624 to 654, 799 to 803) [read]. The tree as index is the lock
hierarchy: a lock on a node "implicitly acquires the locks for all its children", and intention marks "signal that
there are explicit locks held at lower levels" (15-445 lecture 16, lines 145 to 159) [read]. A hub's long list of
users is read only when the hub's outline changes, and that job is the pattern lane (D132).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/kythe-storage/page.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/cmu445-16/notes.txt` ;
assumption: 10 bytes a link and the sizes of D156; count first: the time of Q1 to Q5 on the largest counted codebase.

**Refuted if.** Any of the five questions takes longer than a tenth of one request's time on the largest chosen
codebase; or the graph does not fit in a few gigabytes of memory there.

### D161. The cut: the job's conflict graph on typed reads; rings are islands, one-way body reads are orders, the rest is one wave

**Depends on.** D157, D158; D128 (kept: locations, places, one writer, pieces as what stays connected); D129, D130.

**Alternatives.** (a) D128 as written: independence on reach; every maybe a dependence. (b) A balanced cut by a
partitioning heuristic (Kernighan and Lin, spectral, multilevel). (c) A program builds the job's conflict graph on
typed reads; what must be fixed first is not searched for but follows from the kinds; pieces, rings and order by
linear graph steps. (d) c, and a ring too large for one request run as a few ordered rounds of requests in place of
one session.

**Ruled out.** (a) by D157. (b) for the job's cut: its problem is equal loads with the fewest crossing links,
"NP-complete", solved by heuristics (CS267 part 1, lines 77 to 84, 185 to 191) [read]; the kit has no load to
balance (an idle lane costs nothing, D128 item 6), and its separator is forced, not chosen: every written location
that another place reads has to be in it. (b) is used where the kit does balance: grouping places under a cached
level by shared read text (D135), by merging the heaviest link first ("heavy edge matching", part 2, lines 623 to
632) [read].

**Choice.** (c), with (d) as a switch that is off until measured. Steps, all by programs: (1) the write table; (2)
an arc from b to a wherever a location b writes is among a's typed reads; (3) the removals of D162; (4) what is
left is true reads of bodies: a one-way arc is an order (the reader starts after acceptance), arcs that close a
circle make an island; (5) depth is the longest chain of orders. Reported before the run: places n, entries, the
largest island's share h, depth d. Law: time is at least the larger of work over lanes and depth, and a greedy
hand-out is within their sum; more lanes stop paying at work over depth [account: P52-98 to P52-104]. The final
design's two bounds, 1/h and 1/(s + (1 - s)/p), are this law with an island as one long node and the serial steps
as depth.

**Why.** The template is the job's vertex separator (D155), written first, as the field does where a hierarchy of
separators orders work. The validity of running the rest at once is the optimistic rule: correct when "Ti does not
write to any object read by Tj", and it "works best when ... transactions access disjoint subsets of data"; its
price when wrong is that aborts come "only ... after a transaction has already executed" (15-445 lecture 17, lines
74 to 78, 118 to 135) [read], here one request. A circle cannot be ordered: a schedule is serial-equivalent "iff
the dependency graph is acyclic" (lecture 15, lines 179 to 181) [read]. For (d): a circular computation can be run
as "a bounded series of iterative steps" [account: P49-55]; whether mutual body reads settle in two or three rounds
is not known, so the value used until measured is the final design's: one hand.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/cmu445-17/notes.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/cmu445-15/notes.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/cs267-18/page.txt` ;
the blocks P52-98 to P52-104 and P49-55 as accounts;
count first: h, d and entries per place on real past changes under this cut, against D128's.

**Refuted if.** On the counted changes the largest island under this cut still holds more than half the places on
most multi-place changes; or the template (changed outlines, lists, names) is itself more than about a third of the
places, so that the separator is not small.

### D162. What removes a far link: the four of the final design, and four more from the fields

**Depends on.** D161; D129.

**Alternatives.** (a) The four removals of D128: a list becomes entries a program combines; a new name is reserved;
a changed outline is read from the template; a spanning rename gets a forwarding form. (b) a, plus: (5) a link into
a place that keeps its outline is no dependence, whatever it resolves to; (6) writers of different fields of one
type are apart; (7) a changed promise with an unchanged signature is an entry of its own; (8) new names are guarded
as phantoms.

**Ruled out.** (a) alone leaves "every maybe from a name that does not resolve" as a dependence (D128 item 4).

**Choice.** (b). (5) A maybe link whose target place is of kind body is dropped from the test; if that place's
answer does change its outline, the comparison at acceptance (D131) says so, and the readers are made again. (6)
follows from D156's grain. (7) The head writes a contract line for every symbol whose behaviour the job changes on
purpose; a rule several bodies of a type keep among themselves is a convention entry, and a program lists the
bodies it bears on (all readers and writers of the field). (8) Every name the job creates is reserved in the
template, and at the generation's end every reference is resolved again (D159); a reference that changed its target
is a conflict found.

**Why.** (5): by D157 a reader of an unchanged outline is untouched by any change behind it; the case where the
outline does change is detected exactly, after the fact, at the price of one request (D161). (7): the unstated part
of a contract is the hole of D158, and two changes that each pass alone and break together are a known anomaly
with the same shape: "Write Skew Anomaly ... when two concurrent transactions modify different objects resulting in
non-serializable schedules" (15-445 lecture 18, lines 60 to 63) [read]; the cure there is to validate reads, here
to make the shared rule a location. (8): "The phantom problem arises when transactions only lock existing records,
neglecting those that are in the process of being created"; cures: locks on "virtual keys for non-existent values"
and "Re-Execute Scans" at commit (lecture 17, lines 144 to 161, 174 to 175) [read]. **What no method removes:** two
bodies that each need the other's new inside; coupling of behaviour that nobody wrote down; code a program cannot
see into. These stay the problem's.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/cmu445-17/notes.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/cmu445-18/notes.txt` ;
assumption: the head can name, before any body exists, the promises the job changes;
count first: how much of the largest island each of the eight removals takes away, one at a time.

**Refuted if.** Removal (5) takes away little on the counted changes (links into changed signatures are the bulk);
or in Test 3 the comparison at acceptance refuses more than about a fifth of answers for an outline nobody declared.

### D163. The test side: only the tests that reach a place, and places with disjoint tests checked in one run

**Depends on.** D160 (Q4), D161; D139, D143 (the row, the pace at the slots); D131 (one whole check).

**Alternatives.** (a) The whole suite per place. (b) The tests that reach the place, from recorded runs, with the
static users as the fallback. (c) b, and accepted places whose reaching tests do not overlap share one copy and
one run. (d) A learned selector.

**Ruled out.** (a): a row's time is the suite's, and the slots set the pace from about a dozen places (D143). (d):
it rests on later stages that run everything [the library's c1-0330] and on a history the kit does not have.

**Choice.** (c). The table of which test runs which file or symbol is recorded once per codebase and kept with the
graph. Lanes on the test side = slots x one request's time / one row's time: 12 at four slots, 60 s and 20 s; 48 if
reaching tests cut the row to 5 s [assumed]; times the batch size under (c). A failing test in a batch names one
place, because the batch was formed so that each test reaches one of them. Suites shorter than about a minute are
run whole.

**Why.** The tool records it as a matter of course: dynamic contexts "answer the question 'what test ran this
line?'" and the data "is a SQLite database" (coverage.py, lines 40 to 44, 115 to 116) [read]; statically, "if
you're going to change some code, you might want to know what other code you're about to break. You can use
rdeps(u, x)" (the Bazel query guide, lines 104 to 107) [read]. Selection by recorded file dependences cut test time
by about a third on average and by about half on long suites, and cost time on short ones [the library's c1-0329,
quoted there]. A recorded run cannot prove a test does not reach a place (D 4.2); the one whole check on exactly
the result that lands is what covers a miss.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/coverage-contexts/page.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/bazel-query/page.txt` ;
D 4.2; count first: per chosen codebase, the share of the suite's time that reaches one changed place (Test 2).

**Refuted if.** On the chosen codebases the tests that reach a typical changed place are most of the suite; or
faults pass the selected tests and are caught only by the whole check on most jobs.

### D164. A learned model ranks and prices; it never proves and never removes a link

**Depends on.** D155, D158; D127 (likely-changes only adds candidates); D126 (no trained part in the design).

**Alternatives.** (a) No learned part. (b) A model on the graph decides which places are independent. (c) A model
ranks: the start set and candidates for locating; which maybe links to follow first; what a view shows within its
budget. (d) A model replaces the indexer.

**Ruled out.** (b) and (d): a model's answer is a likelihood learned from cases, and cases refute but never prove
a dependence (D 4.2); a wrong "independent" lands silently. A score built from one vector per node cannot even
state a fact about a pair (N 9.8), a table of identities says nothing of an unseen codebase (N 13.7), and transfer
is shown only inside one family of graphs (N 8.4).

**Choice.** (a) for this design, with (c) named as the only place a model may enter later: as one more source of
candidates and of order, judged by how many right places it keeps at the depth the next stage reads, never by its
top few. It writes no link of the never-missing kinds and takes none away.

**Why.** His graph models rank the files a change needs; that is the first stage of locating, and a first stage
serves the next one by recall at its depth [read: `docs/program/learning/MECHANISMS-RANKING.md` entry 3.7]. The
kit's speed turns on proofs of independence, which only a program over declared reads and writes can give (D155).

**Rests on.** record: `docs/program/learning/MECHANISMS-RANKING.md` ;
N 9.8; N 13.7; N 8.4; D 4.2.

**Refuted if.** With the graph and the template in place, locating still misses so many places that jobs are
decided by the four doors, and a ranker measured on codebases it never saw keeps clearly more of them at the same
depth than names, links and history do.

## 5. Consistency across the decisions

- D157 narrows D128's read set and D162 drops its rule on unresolved names; D128's test, its ladder's direction, one
  writer per text and D131's four tests at acceptance stand, and D131's comparison of outlines becomes the point
  where D162's removal (5) is checked. D127's candidates still follow reach; only the independence test changed.
- D158's wording of the guarantee is weaker than D128's "never wrong towards independent" and is the true one under
  both designs: neither sees behaviour that no outline states.
- D159's end-of-generation resolve is D138's rebuild used for one more purpose; D160's write table is D128 item 7.
- D161 (d) and D164 (c) are switches that are off; nothing else depends on them.
- The same word is kept: the final design's "face" is the "outline" of this file's plain text.

## 6. The two derivations he asked for

Inputs, all [assumed] unless marked: a job of n places; one request takes t = 60 s; the front (two naming stages and
the head) F = 180 s; one whole check C = 120 s; depth d = 2; p lanes. Law [account: P52-98 to P52-104]: the width
takes between max(n/p, d) and n/p + d request-times.

**(a) Against one line of the same work.** One line: F + n t + C. The kit: F + max(n/p, d) t + C.

| job | one line | 4 lanes | 50 lanes | the most any width gives |
|---|---|---|---|---|
| 100 places | 6,300 s | 1,800 s, 3.5 times | 420 to 540 s, 12 to 15 times | 15 |
| 20 places | 1,500 s | 600 s, 2.5 times | 420 s, 3.6 times | 3.6 |
| 5 places | 600 s | 420 s, 1.4 times | 420 s, 1.4 times | 1.4 |

Four lanes stay under four: arithmetic. Past four needs both more lanes and a wide job; a small job is held by its
front and its check whatever the width. Positions enter through d and h (D161) and through the lanes the tests can
carry (D163). Measured: nothing. Derived: the law. Assumed: every input.

**(b) Against the shipped session on the same job.** The session writes in one line and spends k requests a place
(it searches, reads, re-reads, tests, tries again); the kit spends about one, or 1.3 to 1.5 with remakes at 30 to
50 % failing (the final design's own loop figures). Gain = (k / the kit's requests a place) x the gain of (a).
With k = 3 [assumed; the third design's illustration]: 100 places, 18,000 s against 1,800 to 2,550 s at four lanes,
7 to 10 times, and 33 to 43 times at fifty; 20 places, 6 times at four lanes. Measured: a helper session here took
a median 209 s and 13 turns to its first write, on his own past jobs, which are other work [account: C50-24].
Not measured: k on a coding job; whether one request writes a place right. If the kit needs three requests a
place, this gain is gone and only (a) is left.

## 7. How the sandbox tests change with this solution in them

- **The count (Test 3 a)** gains one way of linking, cheap to add because a past change is its own answer key:
  count a link between two changed places only if the linked-to place changed its signature in that change; and
  split types by field. Report h, d and entries per place under it beside the four ways already planned.
- **Test 2** also records the table of which test runs what, once per codebase: its recording time, the share of
  the suite that reaches one changed place, and the time of one batch of places with disjoint tests.
- **Test 3 b**: the plan carries a contract line for every promise the change alters; each piece is shown outlines
  of what it uses, bodies only by D157's four cases. Read in addition: answers refused at acceptance for an
  undeclared change of outline (D162); needs for text that name a body; faults that only the whole check found
  between pieces called independent.
- Tests 1 and 4 are unchanged.

## 8. The count

`research-tree/build/units/kit-positions/COUNT.md` did not exist when this was written. Waiting for it: D157's
rule and D162's removal (5) (how many linked pairs involve a changed signature); D156's grain (function against
file); D161's h and d; whether history adds links that matter (D158). No choice above was made from a count.

## 9. What is measured to settle each number

| number | start value | settled by |
|---|---|---|
| nodes and links per line | D156's ranges | the count's codebases |
| share of links by certainty, per language | not known | the count; measurement 8 |
| largest island h, depth d, entries per place | not known | the count under D161 |
| pairs with a changed signature | not known | the count, section 7 |
| time to index, to re-index a file, of Q1 to Q5 | not known | Test 2's codebases |
| share of the suite reaching a place | not known | Test 2 |
| outline changes nobody declared; body needs | not known | Test 3 b |
| requests a place, for the kit and for a session | 1.3 to 1.5; 3 | Tests 3 b and 4 |
| rounds for a ring to settle (D161 d) | one hand | a later test, only if rings are common |

## 10. What was read, and what was not

Read in full by this session: his words; the final design's architecture; its decisions on locating, the cut, what
spans and the map; the account of the slicing survey and of four other texts (P49); the accounts of the reachability
report and the planning paper (P50), of the history paper, the build engine and name binding (P51), of the impact
lecture, the editor engine and the scheduling notes (P52); the field's earlier file, section A, and its audit,
section 3; five of the eight learning files (graph models, data, ranking, reasoning, the comparison); and, fetched
for this work: MIT 6.031 readings 6 and 10, CMU 15-445 notes 15 to 18, the Rust book on borrowing, three
Rustonomicon pages, the SCIP schema, Kythe's storage model, Glean's page on incrementality, coverage.py's page on
contexts, Berkeley CS267's notes on graph partitioning (part 1 whole, the 1995 lecture, part 2 from multilevel
onwards), two parts of the Bazel query guide.

Not read, and what leans on it: the chapters on call graphs and pointers of the Aarhus static-analysis book
(fetched; D158's classes of certainty rest on accounts and on the index schema's own words instead); a tutorial on
effect systems (fetched); part 2 of CS267 on spectral cuts before line 585; three learning files (calibration,
intervals, training on cards; no decision here trains a model); a review of separation logic (the site refused);
a textbook chapter on communities and one on depth-first search (the downloads failed). No source text behind an
account was opened by this session; where a block cites an account, it says so. The reading stopped at this
session's window line, not at the end of the list.

The learning notes are `docs/program/learning/MECHANISMS-CODE-POSITIONS.md` once landed (staged beside the state
file `research-tree/build/KIT-POSITIONS-STATE.md`, which says where).

DONE
