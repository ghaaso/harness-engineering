# What the mechanisms of graph partitioning and graph optimisation can and cannot do

Compiled 2026-12-10 by session 957c9508, which wrote the recheck of the positions design
(`KIT-POSITIONS-RECHECK-2026-12-10.md`), from teaching material it read itself. The lens is the owner's (CLAUDE.md
rule 9): what a mechanism can and cannot do, with the counterexample and the place in the source. No leaderboard
figures. Line numbers are those of the plain copies in
`C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/` (and, for the Berkeley partitioning
notes, `.../kit-positions-2026-12-10/`). This file holds no choice; the recheck does. Staged beside the state file
`research-tree/build/KIT-GRAPH-THEORY-STATE.md`; it belongs at `docs/program/learning/MECHANISMS-GRAPH-THEORY.md`.

## Sources

The table of sources, with address, bytes, the lines read and why each scope fits, is in the state file (section
"Sources fetched"). Short names used below:

| short | source | read |
|---|---|---|
| **G1, G0, G2** | Berkeley CS267 (Demmel), graph partitioning part 1, the 1995 lecture, part 2 | whole |
| **BU** | Buluç and others, "Recent Advances in Graph Partitioning" | lines 1 to 1376 |
| **CA** | Çatalyürek and others, "More Recent Advances in (Hyper)Graph Partitioning" | lines 1 to 1481, 1855 to 2012 |
| **TR** | Trevisan, "Lecture Notes on Graph Partitioning, Expanders and Spectral Methods" | lines 476 to 3725 |
| **ER** | Erickson, "Algorithms", chapters 6, 10, 11 | lines 11824 to 13389, 17008 to 19451 |
| **WS** | Williamson and Shmoys, "The Design of Approximation Algorithms" | 2.3, exercise 2.3, 7.2, 8.1 to 8.4, 8.7 |
| **CY** | Cygan and others, "Parameterized Algorithms" | 3.3, 4.3 to 4.3.1, 7.1, 7.2, 7.3.1, 7.5, 7.6, 8.5, 8.6 |
| **BL** | Blelloch and co-authors, "Introduction to Parallel Algorithms" | sections 2, 3, 6, 8 |
| **PT** | Pothen and Toledo, "Elimination Structures in Scientific Computing" | lines 1 to 1302 |
| **DS** | Berkeley CS267, lecture 27, sparse Gaussian elimination | whole |
| **BI** | Bindel, Cornell CS 6210, notes of 15 September 2022 | whole |

Fetched and not read: MIT 18.337 lecture 5; the slides of Mining of Massive Datasets chapter 10 (the chapter itself
was not had); Møller and Schwartzbach, "Static Program Analysis"; Nielson and Nielson, "Type and Effect Systems".

---

## 1. Cutting a graph into balanced parts

**1.1 The problem and its price.** Parts of about equal weight, least weight of links between them (G1 lines 69 to
84). NP-complete (G1 lines 185 to 190; BU lines 184 to 185); for exactly equal parts no polynomial method is within
a constant factor (BU lines 185 to 187).
- Can: without the balance, be solved exactly: "the bisection problem is efficiently solvable if the balance
  constraint is dropped - in this case it is the minimum cut problem" (BU lines 196 to 197).
- Cannot: be had cheaply with tight balance. **Counterexample (WS lines 13038 to 13040):** a clique on two thirds of
  the nodes joined by one edge to a clique on the rest: the best cut at a third costs 1, the best at a half of the
  order of n squared.
- Exact methods "can typically solve only very small problems" or depend on the size of the best cut (BU lines 437
  to 444).

**1.2 Multilevel.** Merge nodes, cut the small graph, expand, improve (G2 lines 530 to 564; BU lines 722 to 748).
A merged graph keeps cuts exactly: "balanced partitions on the coarse level represent balanced partitions on the
fine level with the same cut value" (BU lines 733 to 734).
- Cannot: merge by matched pairs on graphs with hubs. **Counterexample (BU lines 849 to 851):** on a star "a
  matching algorithm can contract only one edge per level". Cure: contract "whole groups of nodes", clusters grown
  by label propagation under a size limit (BU lines 853 to 867; CA lines 458 to 467).

**1.3 Local improvement.** Move the node of greatest gain, accept the best prefix of a pass (G1 lines 706 to 797; CA
lines 355 to 364).
- Cannot: be run in parallel as it stands: the two classic methods "are known to be P-complete" (CA lines 1317 to
  1318); "local search is inherently sequential" (BU lines 1012 to 1014).
- What the fields do instead: move at once on stale information and repair. Gains "can be incorrect due to
  concurrent moves in their neighborhood" (CA lines 1320 to 1322); moves are collected and approved in a second
  step (lines 1323 to 1324); or the whole sequence is recomputed in order and "the prefix that yields the smallest
  edge cut subject to the balance constraint is applied" (lines 1351 to 1354); or rounds are split into sub-rounds
  after each of which "some of the moves are approved and some are denied" (lines 1471 to 1476).

**1.4 Flows inside a partitioner.** A region around the cut, a maximum flow, a possibly better cut (BU lines 628 to
639; CA lines 501 to 509). "This approach completely ignores balance" when used alone (BU lines 484 to 487).

**1.5 Spectral.** The second eigenvector of the Laplacian orders the nodes; cut at the best prefix (G2 lines 117 to
122; TR lines 1178 to 1191). The number of zero eigenvalues is the number of connected components (G2 lines 105 to
108; TR lines 950 to 955).
- Can: bound every cut from below and find one near it: the two-sided bound of TR lines 1194 to 1208; the smallest
  bisection is at least a quarter of n times the second eigenvalue (G2 lines 412 to 413).
- Cannot: be tight everywhere: for a chain or a grid the lower bound is low by a factor of n; for a star or a
  complete graph it "is nearly exact" (G2 lines 428 to 437).
- With k small eigenvalues there are k sets each weakly joined to the rest, and conversely (TR lines 1809 to 1836);
  where the next eigenvalue jumps, the nodes split into k parts each well joined inside (TR lines 2562 to 2571).
- Cost irony: finding the vector costs as many matrix products as the work it was to speed up, so it pays "only
  when one expects to multiply by M many more times" (G2 lines 521 to 527).

**1.6 Graphs with no good cut exist.** Expanders: of constant degree, yet removing a small share of the edges leaves
one component with nearly all nodes (TR lines 704 to 713, 739 to 742). A path, a grid, a hypercube and a clique in
that order need more and more edges removed to split them in half (TR lines 572 to 614).

**1.7 What is minimised matters.** For work spread over machines "the communication volume is often more appropriate
than the cut": per node the number of other parts it has a neighbour in (BU lines 107 to 116). For hypergraphs: the
sum over nets of the parts each touches less one (BU lines 163 to 170; CA lines 214 to 219). Worked case: records as
nodes, queries as nets, parts as machines; the sum is "the average number of shards involved in a query" (CA lines
233 to 248).
- Cannot: stand for the application: "primarily minimizing edge-cut or vertex-cut fails to represent the workload
  performance in practice" (CA lines 909 to 911); which model is right "depends on" the machine count and the
  implementation (CA lines 1014 to 1016).
- Price of the truer model: hypergraph methods are heavier and worth it only "if the underlying application profits
  significantly from the difference" (BU lines 172 to 175).

**1.8 Owning edges, copying nodes.** Edges are assigned to parts and a node touched by several parts is replicated;
the measure is the number of replicated nodes or the replication factor (CA lines 664 to 690). Rule of thumb with
its reason: "high-degree vertices should preferably be cut, i.e., be replicated in several blocks, since there are
very few of them" (CA lines 845 to 851).

**1.9 A graph that changes.** Cut again from scratch: good cut, much moved; move only the overload: little moved,
poor cut; the methods in use mix the two (BU lines 1129 to 1139). A fixed extra node per part, tied to its members
by links priced at the cost of moving, puts both aims in one cut (BU lines 1141 to 1145).

**1.10 One pass with part of the graph in view.** Nodes arrive and are placed for good (CA lines 645 to 662).
- Cannot: match a method that sees the whole graph: such methods "don't have a global view" (CA lines 1985 to 1987).

**1.11 Graphs with direction.** For a graph without cycles the parts should themselves have an order: "a partition
with an acyclic quotient graph" (CA lines 1048 to 1050). NP-complete, no constant-factor method for three parts or
more (lines 1050 to 1051). Kept by merging only along levels counted from the sources (lines 1059 to 1063) and by
refusing moves that close a circle (lines 1067 to 1070).

## 2. Cuts, flows and the structure of connection

**2.1 Minimum cut.** The largest flow equals the smallest cut (ER lines 17231 to 17233); the cut is read off the
residual graph (lines 17353 to 17365); in the order of nodes times edges (line 17881). "The minimum cut is the
cheapest way to disrupt all flow from s to t" (lines 17167 to 17168).
- Nodes instead of edges: split each node into an in-node and an out-node joined by an edge of the node's capacity
  (ER lines 18342 to 18352); the largest number of node-disjoint paths follows (lines 18354 to 18356).
- The minimum cuts between two nodes are closed under union and intersection (exercise, ER lines 17910 to 17911).

**2.2 Choosing a closed set by a cut.** Projects with prerequisites and profits or costs: the best set that
contains all it depends on is a minimum cut (ER lines 18889 to 18995).

**2.3 Cut vertices and cut edges.** A node or link whose removal disconnects the graph; all found in linear time
from a depth-first tree (exercises, ER lines 12863 to 12900).

**2.4 Covering an order by chains.** The fewest disjoint paths that cover a graph without cycles is its number of
nodes less a largest matching of a two-sided copy (ER lines 18635 to 18665).

**2.5 Separating many pairs.** Terminals each in its own part: twice the best by one minimum cut per terminal (WS
lines 12218 to 12219), three halves by rounding (lines 12560 to 12561). Given pairs to be parted: within a factor of
the order of log k by growing a ball until its surface is small against its volume (WS lines 12788 to 12791, 12853
to 12854). A balanced cut at a third within the order of log n of the best cut at a half (lines 13241 to 13242).
- Cannot: do much better for pairs under a standard conjecture (WS lines 12998 to 12999).

**2.6 Sparsest cut.** Cut edges against separated pairs; three relaxations of one form: spectral, by distances
that obey the triangle inequality (within log n), and both together (TR lines 3033 to 3098, 3669 to 3677). Where
each is poor: the spectral one on a cycle, the distance one on an expander (TR lines 3712 to 3716).

**2.7 A tree in place of a graph's distances.** Any distance function can be replaced by a tree's, built by cutting
balls level by level, at a cost of the order of log n in the weighted sum (WS lines 13976 to 13984).
- Can: carry sums of distances. Cannot: prove anything about a single pair.

## 3. Order, rings and breaking them

**3.1 Order.** A graph without cycles has an order with every edge pointing one way; the reverse of the order in
which a depth-first search finishes (ER lines 12162 to 12174). A graph with a cycle has none (lines 12165 to 12166).
Doing a fixed job at every node "after the subproblems it depends on" is a walk in that order (lines 12311 to 12316).

**3.2 Strong components.** Nodes that reach each other; contracted, they form a graph without cycles (ER lines 12439
to 12459); found in linear time (lines 12493 to 12496, 12780 to 12788).

**3.3 The longest chain.** Hard in general, linear in a graph without cycles (ER lines 12366 to 12374). With times
on the jobs it gives the shortest time for all, the earliest start of each and the slack (exercise, lines 13089 to
13101).

**3.4 Which needs which copy.** Several assignments made at once all read the old values; turned into a sequence,
an assignment that reads x must come before the one that writes x, and a circle needs a saved copy (exercise, ER
lines 13051 to 13073). With a saved copy of the old state no such order exists.

**3.5 One of, or all of.** Keys locked in boxes, any one key opening its box: the fewest boxes to break is counted
on the graph of strong components (exercise, ER lines 13003 to 13021). Where a node needs all its predecessors, the
set to break must meet every circle: 3.6.

**3.6 Feedback sets.** The fewest nodes whose removal leaves no cycle (WS lines 10129 to 10137).
- Undirected: within twice the best by a method of the textbook's later chapter (WS lines 10358 to 10360); exact in
  time 5 to the power k for a set of k (CY line 6247). Rules that shrink the instance first: a node of degree at
  most one is on no cycle; a node of degree two can be passed over (CY lines 4181 to 4194).
- Directed: "notoriously more difficult" (CY lines 18182 to 18186); nodes and edges reduce to each other by
  splitting a node (lines 18399 to 18412); exact in (k + 1)! 4^k k^3 n (n + m) (lines 18606 to 18608).
- Removing transitive edges: the smallest graph with the same reach is unique exactly when there is no cycle
  (exercise, ER lines 12902 to 12915).

## 4. A line, a line with a carried set, a tree with carried sets

**4.1 The band.** Width b: no link between places more than b apart. Work n b squared, storage n b (BI lines 11 to
15, 86 to 88). Spectral ordering recovers a band where one exists and "degrades" with entries far from the diagonal
(G2 lines 1003 to 1069). Minimising the sum of link lengths on a line is within the order of log n (WS lines 13996
to 13997).
- **Counterexample (BI lines 135 to 188).** The arrow: one node linked to all. Handled first, every pair of the
  others becomes linked; handled last, nothing is added.

**4.2 Path decomposition.** A sequence of sets; every link inside some set; each node's sets consecutive (CY lines
10918 to 10934). "A linear structure of separators" (lines 10870 to 10875): two neighbouring sets' common nodes
separate left from right (lines 10984 to 10987). "The only information we need to remember" when moving on is the
state on that set (lines 10889 to 10893).
- Equal forms: the largest clique of an interval graph laid over the graph; the searchers needed to clean it with
  no part fouled again (CY lines 12772 to 12777).

**4.3 Tree decomposition.** The same on a tree: the nodes whose sets hold a vertex form a connected subtree (CY
lines 11047 to 11074). A subtree "can communicate with the rest of the graph only via" its top set (lines 11234 to
11236); every tree edge is a separator (lines 11115 to 11119).
- Sizes: trees 1, cycles 2, a t by t grid t, planar graphs of the order of the square root of n, a clique n - 1,
  expanders of the order of n though sparse (CY lines 11084 to 11106).
- Small width gives a separator of width + 1 nodes leaving no part above half the weight (CY lines 13216 to 13218).
- Equal forms: chordal supergraph, cops and a visible robber, brambles (lines 12999 to 13004).
- Cost: the best width is NP-hard (lines 13014 to 13015); within four times it in time 8^k k^2 n^2 (lines 13087 to
  13089).
- Cannot: help where the width is large; the work on a set grows as 2 to its size (lines 11446 to 11449).

**4.4 Elimination and its tree.** Handling a node links all its unhandled neighbours (PT lines 74 to 79). The
parent of a node is its first later neighbour in the filled graph (lines 155 to 159). Nodes in different subtrees
never meet (lines 197 to 198); "two columns that are not in an ancestor-descendant relationship can be factored in
any order" (lines 547 to 549). The tree is the filled graph with transitive edges removed (lines 214 to 221) and is
a superset of the true dependences (lines 545 to 553).
- Time with unlimited workers "depends essentially on the height of the elimination tree" (DS lines 435 to 437).
- **Counterexample (DS lines 414 to 444).** A chain in its natural order: no added work, a tree of height n. The
  same chain cut in halves again and again: a little added work, height log n. The three aims (storage, work,
  parallel steps) cannot always be had together (DS lines 453 to 466).
- Nested dissection: separator last, parts first; the cost sits in the top separator: for N unknowns on a plane
  mesh of the order of N to the 1.5, in space N squared (BI lines 224 to 277).
- Nodes with the same later neighbours are merged into one block (PT lines 329 to 354).
- For any outcome of choices made during the work, a tree that bounds the dependences from above; tighter graphs
  once the choices are known (PT lines 1192 to 1236, 1256 to 1283).
- Shortest trees: remove at each step a largest set of mutually unlinked nodes that add nothing (PT lines 805 to
  814).

## 5. Work in parallel on a graph of tasks

**5.1 Work and span.** Work W, the count of steps; span D, the longest chain. With P workers the time is at least
the larger of W/P and D and at most of the order of their sum (BL lines 178 to 185). W/D says "how many processors
can be effectively used" (lines 215 to 217).
- Greedy: never idle while a task is ready: at most W/P + D steps of equal length (BL lines 2906 to 2916); within
  twice the best (lines 2918 to 2920). The best schedule is NP-hard (lines 2887 to 2888).
- Jobs of unequal length: no job shorter than the longest job or than the total over the machines (WS lines 2352 to
  2371); starting any ready job on an idle machine is within twice the best, also with precedence (WS lines 2436
  to 2463; exercise at 3363 to 3370).
- A step of several parts takes the time of its slowest part, and "there is no equivalent to linearity of
  expectations for maximums" (BL lines 423 to 431).

**5.2 Conflict and race.** "Two instructions conflict if one writes to a memory location that the other reads or
writes the same location"; they race if also unordered; with no race every order gives one result (BL lines 271 to
277).

**5.3 Independent sets round by round.** One at a time: add a node, drop its neighbours (BL lines 1688 to 1691). In
parallel: random priorities, take local leaders, remove them and their neighbours; half the edges go per round in
expectation, so of the order of log rounds (BL lines 1693 to 1711, 1729 to 1730, 1832).

**5.4 Clusters of small diameter.** Balls grown from random starts cut at most a chosen share of the edges with
diameter of the order of log n over that share (BL lines 1389 to 1391, 1592 to 1594): fewer cut edges, wider
clusters.

**5.5 Colours as rounds.** Parts whose pairs are coloured alike can be improved at the same time (BU lines 1006 to
1008).

## 6. What the material read does not cover

How a call is resolved where types do not say, what a pointer may reach, and effects as part of a type: fetched
(the Aarhus book, the Nielsons' tutorial), not read; the window line came first. Communities beyond what the two
surveys and Trevisan's chapters 7 to 9 say. Schedules with communication costs. How often real changes keep their
outlines, and what a pinned promise is worth to a writer: counts and tests, not texts.
