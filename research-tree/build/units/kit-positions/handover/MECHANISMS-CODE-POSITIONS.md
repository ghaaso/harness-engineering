# What each way of giving code positions can and cannot do

Compiled 2026-12-10 by the session that wrote `docs/program/hypotheses/KIT-POSITIONS-HYPOTHESIS-2026-12-10.md`, from
teaching material and tool manuals it read itself. The lens is the owner's (CLAUDE.md rule 9): what a mechanism can
and cannot do, with the counterexample, and the place in the source. No leaderboard figures. Line numbers are those of
the plain copies in `C:/Users/User/Documents/projects/research-runs/kit-positions-2026-12-10/`. This file holds no
choice; the hypothesis does.

## Sources

| short | source | address | bytes | read | why the scope fits |
|---|---|---|---|---|---|
| **S6, S10** | MIT 6.031, Software Construction, readings 6 "Specifications" and 10 "Abstract Data Types" | web.mit.edu/6.031/www/sp22/classes/06-specifications/ ; .../10-abstract-data-types/ | 140,826; 149,398 | whole | when a user of code may ignore its inside |
| **C15 to C18** | CMU 15-445 Database Systems (Fall 2023), lecture notes 15 to 18 | 15445.courses.cs.cmu.edu/fall2023/notes/ | 324,462; 327,575; 308,541; 264,763 | whole | when two changes conflict, by four protocols |
| **RB** | The Rust Programming Language, ch. 4.2 "References and Borrowing" | raw.githubusercontent.com/rust-lang/book/main/src/ch04-02-references-and-borrowing.md | 10,608 | whole | ownership as a checked rule |
| **RN** | The Rustonomicon: "Splitting Borrows", "Aliasing", "Send and Sync" | raw.githubusercontent.com/rust-lang/nomicon/master/src/ | 7,993; 5,277; 10,895 | whole | where that checker stops |
| **SC** | SCIP index schema, `scip.proto` (the indexer format's own manual) | raw.githubusercontent.com/sourcegraph/scip/main/scip.proto | 35,781 | whole | what a standard index records |
| **KY** | Kythe, "Storage Model" | kythe.io/docs/kythe-storage.html | 51,346 | whole | storing and reading a code graph |
| **GL** | Glean, "Incrementality" | glean.software/docs/implementation/incrementality/ | 36,144 | whole | keeping an index current |
| **CV** | coverage.py, "Measurement contexts" | coverage.readthedocs.io/en/latest/contexts.html | 15,094 | whole | which test ran which line |
| **BQ** | Bazel, "Query guide" | bazel.build/query/guide | 345,061 | lines 22 to 116 and 262 to 297 | reverse dependencies |
| **G1, G0, G2** | Berkeley CS267 (Demmel), notes on graph partitioning: part 1 (1996), the 1995 lecture, part 2 (1999) | people.eecs.berkeley.edu/~demmel/cs267/lecture18/ , lecture19/ , lecture20/ | 42,749; 9,092; 62,981 | G1 whole, G0 whole, G2 from line 585 | choosing a cut |

Fetched and not read: Møller and Schwartzbach, "Static Program Analysis" (cs.au.dk/~amoeller/spa/spa.pdf, 1,269,216
bytes); Nielson and Nielson, "Type and Effect Systems" (190,639 bytes). Not had: a review of separation logic (bot
check); a chapter on communities in graphs; a chapter on depth-first search.

---

## 1. When a user of code may ignore its inside

**1.1 The contract as firewall.** "The contract acts as a firewall between client and implementer. It shields the
client from the details of the workings of the module ... And it shields the implementer from the details of the usage
of the module". It allows "the code of the module and the code of a client to be changed independently, so long as the
changes respect the specification". (S6 lines 254 to 260)
- Can: make a change behind an unchanged contract invisible to every user, with no analysis of the users.
- Cannot: hold without the contract being written. Whether two implementations may replace each other "is in the eye
  of the beholder — that is, the client"; one needs "a specification that states exactly what the client depends on".
  (S6 lines 96 to 98)
- **Counterexample (S6 lines 56 to 94).** A search that returns the lowest matching index is replaced by one that may
  return the lowest or the highest. Same signature; different behaviour when the value occurs twice. Safe only if the
  contract said "occurs exactly once".

**1.2 What a contract is made of, and who checks which part.** A signature; a precondition, "an obligation on the
client"; a postcondition, "an obligation on the implementer", including "whether and how objects are mutated". Types
are "a part that is automatically checked and enforced by the compiler. The rest of the contract — the parts that we
can't write as types — must be described in a comment ... and generally depends on human beings to check it and
guarantee it." (S6 lines 264 to 298, 365 to 368)
- Cannot: be checked by a program beyond its typed part.
- A contract "should never talk about local variables of the function or private fields of the function's class".
  (S6 lines 580 to 583)

**1.3 Tests are users too.** "even glass box tests must follow the specification"; a test that asserts more than the
postcondition promises is a "bad test case". (S6 lines 710 to 747)
- Counter-case: a test that asserts an implementation's exact output depends on the body, not on the contract.

**1.4 Representation independence.** "the use of an abstract type is independent of its representation ... so that
changes in representation have no effect on code outside the abstract type itself." (S10 lines 576 to 579)
- Condition: "you will only be able to safely change the representation of an ADT if its operations are fully
  specified with preconditions and postconditions, so that clients know what to depend on". (S10 lines 583 to 585)
- Enforced part: a private field read from another class is a static error in a language that enforces access
  (S10, the exercises at lines 41 to 250).
- **Counterexample (S10 lines 728 to 870).** A type with a public field; a client reads the field directly; the
  representation changes from an array to a set, or gains a second list: the client depended on the representation
  although the documented operation did not change.

## 2. When two changes conflict (databases)

**2.1 The definition.** "A conflict between two operations occurs if the operations are for different transactions,
they are performed on the same object, and at least one of the operations is a write." Objects may be of any grain
"but all objects must be of the same type". (C15 lines 149 to 150, 53 to 55)

**2.2 The test for an order.** One node per transaction, an arc where a conflicting operation of one precedes the
other's; "a schedule is conflict serializable iff the dependency graph is acyclic". (C15 lines 179 to 181)
- Cannot: admit every schedule that would be correct; it is the notion used "because it can be enforced efficiently".
  (C15 lines 161 to 163)

**2.3 Locks by hierarchy.** A lock on a node "implicitly acquires the locks for all its children objects"; intention
locks "signal that there are explicit locks held at lower levels". (C16 lines 145 to 170)
- Can: answer "is anything below this node taken" at the node, and trade many fine locks for one coarse lock.
- Cannot: give parallelism under a coarse lock: "there are less opportunities for parallelism". (C16 lines 140 to 141)

**2.4 Optimistic control.** Work in a private workspace; validate at the end: Ti before Tj is correct if "Ti does not
write to any object read by Tj", and, when their read phases overlap, also not to any object Tj writes. It "works
best when the number of conflicts is low ... when transactions access disjoint subsets of data". (C17 lines 74 to
127)
- Cannot: be cheap when wrong: "Aborts are potentially more wasteful than in other protocols because they only occur
  after a transaction has already executed." (C17 lines 133 to 135)

**2.5 Phantoms.** "The phantom problem arises when transactions only lock existing records, neglecting those that are
in the process of being created." Cures: "Re-Execute Scans" at commit; predicate locks; index locks, "including
virtual keys for non-existent values"; without an index, "lock every page in the table or the entire table".
(C17 lines 144 to 184)

**2.6 Snapshots and write skew.** Under snapshot isolation each transaction reads the state at its start and "If two
transactions update the same object, the first writer wins". "Write Skew Anomaly can occur ... when two concurrent
transactions modify different objects resulting in non-serializable schedules." (C18 lines 49 to 63)
- **Counterexample (C18 lines 61 to 63).** One transaction turns all white marbles black, the other all black marbles
  white: no object is written twice, and the outcome matches no serial order. Disjoint writes are not independence;
  the reads have to be checked.

## 3. Ownership as a checked footprint

**3.1 The rule.** "At any given time, you can have either one mutable reference or any number of immutable
references." With it the compiler "can prevent data races at compile time". (RB lines 131 to 144, 259 to 260)
- Can: prove two uses apart piece by piece, from declared types, with no whole-program analysis.
- Why writes are the thing: "writes are the primary hazard"; nothing prevents moving a read except "re-ordering it
  with a write to the same location". (RN aliasing, lines 98 to 101)

**3.2 The grain it can prove.** The checker "does understand structs sufficiently to know that it's possible to borrow
disjoint fields of a struct simultaneously". (RN splitting, lines 5 to 7)
- Cannot: see below that: an array's two elements are refused, and it is "pretty clearly hopeless for borrowck to
  understand disjointness in general container types like a tree, especially if distinct keys actually do map to the
  same value". The cure is a trusted primitive that hands out provably disjoint parts (`split_at_mut`).
  (RN splitting, lines 26 to 81)
- Cannot: see through "function calls (which may mutate things we don't see)", raw pointers, or cells that allow
  mutation behind a shared reference. (RN aliasing, lines 131 to 134; RN Send and Sync, lines 25 to 32)

## 4. What a code index records, and how it is stored and kept

**4.1 Precision is a spectrum.** Indexers lie between "indexes produced by compiler-backed indexers" and those
"produced by local syntax-directed analysis for scope rules". (SC lines 6 to 9)

**4.2 The facts.** Per file: occurrences, each a source range, a symbol and a set of roles: Definition, Import,
WriteAccess, ReadAccess, Generated, Test, ForwardDefinition. Per symbol: kind, signature text, documentation,
relationships (is_reference, is_implementation, is_type_definition, is_definition), the enclosing symbol. An
occurrence may carry the range of its enclosing definition, given for "Call hierarchies: to determine what symbols are
referenced from the body of a function". Local symbols "cannot be accessed from outside the Document". (SC lines 75
to 99, 188 to 189, 253 to 263, 465 to 546, 747 to 806)
- Cannot: say what a reference touches of its target beyond the role; no behaviour.

**4.3 Storage is not serving.** One flat record per fact about a node or a link: (source, kind, target, fact, value),
in a fixed sort order. "This representation is for storage, not serving"; "the performance of general-purpose graph
queries is not a primary consideration"; indexes are extracted for a purpose, among them "graph-database triples for
whole-graph analysis". (KY lines 49 to 57, 93 to 97, 133 to 135, 398 to 459)
- A read by source should cost "time complexity proportional to the size of the return set"; a flat file in standard
  order suffices. (KY lines 624 to 654)
- Direction: the forward link is the one "that expresses some kind of dependency relationship between the source and
  the target"; to ask the other way, "pre-compute the 'mirror'". Forward links have low out-degree. (KY lines 549 to
  600)
- Cannot: be written in place: one ordered file is "unsuited for writing"; changes are kept as "a log of small
  append-only tables, one for each file being analyzed, say, and periodically" merged. (KY lines 799 to 803)

**4.4 Upkeep by units.** Every fact has owners; a unit is typically a file. Excluding a unit hides its facts; a fact
referenced by a visible fact stays visible. "A derived fact should be visible if and only if all the facts that it was
derived from are visible." Propagation "requires O(facts) time". (GL lines 12 to 30, 120 to 181, 222 to 230)
- Grain: "one unit per file or module is good, but one unit per function would lead to more sets"; with file units
  "between 10-100x more facts than sets". (GL lines 112 to 118)
- Cannot yet: keep derived facts right across a stacked layer: "At the time of writing, this isn't implemented yet."
  (GL lines 287 to 300)

**4.5 Which test ran what.** Dynamic contexts "answer the question 'what test ran this line?'"; one context per test
function; the data "is a SQLite database". (CV lines 40 to 59, 113 to 116)
- Cannot: say anything of a line no recorded run reached.
- Statically: "if you're going to change some code, you might want to know what other code you're about to break.
  You can use rdeps(u, x) to find the reverse dependencies". (BQ lines 104 to 107)

## 5. Choosing a cut

**5.1 The problem.** Split the nodes so that the node weights of the parts are about equal and the weight of links
between parts is least; "computing the optimal partitioning is an NP-complete problem". (G1 lines 69 to 84, 185 to
191)

**5.2 Two families.** With coordinates, geometric methods cut by a line or a circle and "completely ignore where the
edges are; they implicitly assume that edges connect nearby nodes only". Without, "edges have no simple interpretation
such as representing physical proximity" and the methods are combinatorial. (G1 lines 207 to 245)

**5.3 Separators.** An edge separator is a set of links, a vertex separator "a subset Ns of N, such that removing Ns
and all incident edges from G also results in two disconnected subgraphs". From one the other follows within a
factor of the largest degree. (G1 lines 320 to 351)
- Size is the graph's: a planar graph has a vertex separator of about the square root of its nodes with neither side
  more than twice the other (Lipton and Tarjan, as cited there); a mesh in d dimensions about n to the power
  (d - 1)/d. (G1 lines 357 to 382, 452 to 503)
- Cannot: promise a small separator for a graph with nodes of very large degree: the bound from links to nodes
  carries the largest degree. (G1 lines 345 to 351)

**5.4 The heuristics.** Levels of a breadth-first search (no link skips a level, G1 lines 682 to 696); Kernighan and
Lin, swapping the pair of greatest gain, good "to improve an already reasonable partition" (G1 lines 703 to 797);
multilevel: merge matched pairs, cut the small graph, expand, refine; "heavy edge matching" merges across the
heaviest link first so that heavy links are not cut. (G2 lines 585 to 640)

**5.5 A line from a graph.** Spectral ordering is "embedding the graph G into the real axis" so that there are "few
edges connecting distant v(i) and v(j)"; it recovers a band matrix from a shuffled one. (G2 lines 1003 to 1033)
- **Counterexample and limit (G2 lines 932 to 1069).** The fragment-by-probe matrix of DNA mapping is a
  consecutive-ones matrix under the right order, so a line exists; with a few entries added away from the diagonal
  the recovered order "is far from 'perfect', and in fact degrades more if the random entries ... are farther from
  the diagonal". A line carries a graph only as far as the graph is a band.

**5.6 A dependence graph made by inspection and then cut.** One system runs a loop symbolically to build the graph of
which data items depend on which, partitions it, and redistributes the data; it "is likely to be quite expensive, and
so is done only when the user wants to". (G2 lines 1084 to 1096, 1270 to 1293)

## 6. What the material does not cover

How to resolve a call in code without declared types (the chapters fetched and not read); effect systems; how often
real changes keep their outlines (a count, not a text); what a separator of a real job's graph looks like.
