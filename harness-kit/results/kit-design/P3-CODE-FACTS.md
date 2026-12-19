# P3: facts read from the code (layer 2), part designer P3, 1 December 2026

Sources and quoted passages: `P3.notes.md` beside this file (item numbers as in `sources-F1.md`).

## Hands to the others

**Interface correction (FRAME section 3).** The frame's check is one-directional ("a change that alters a symbol
another landed change reads"). Code dependences persist: a published change P that adds a caller of `f` keeps reading
`f` after a later landing L rewrites it, and L's author never saw that caller. Horwitz, Prins and Reps test both
directions (item 10 p363: affected points of A and of B are each checked against the merged graph). So the overlap is
symmetric (D44). Database validation checks one direction only because a database read happens once (`assumption`,
from memory).

Every answer is `(value, flag)`, flag in {`sound`, `approximate`, `unknown`}. `unknown` means "touches everything".
`sound` is given only by measured dependences under their premises (D45); every static answer is at best
`approximate` (item 27 slide 15: no practical whole-program static may-analysis is sound).

| query (to) | answer | flag |
|---|---|---|
| `rw(diff, tree)` (P2) | `R`: non-local symbols read or called by the changed and added definitions; `W`: symbols whose definitions changed, were added or deleted, plus non-local write targets in changed definitions (D43) | `approximate`; `unknown` on the D42 triggers |
| `interferes(L, Δ)` (P2, at the head) | `I = R(L)∩W(Δ) ∪ W(L)∩R(Δ) ∪ W(L)∩W(Δ)`, Δ = changes published since L's base; plus `resdiff(L, Δ)`: references whose resolution in the merged tree differs from their own tree (D44) | `unknown` if either side is unknown |
| `reach(symbols or files)` (P1 D14, P2) | test ids whose recorded file dependences include a changed file (measured), else tests that reach the symbols in the static graph | measured: `sound` under D45's premises; static: `approximate` |
| `nbhd(item)` (P1 D8) | predicted or seen write set plus one hop; edge between items iff neighbourhoods meet (D47) | `approximate`; `unknown` = edge to every item |
| `size(item)` (P1 D9) | lines of the definitions in `nbhd`, scaled by the job's own measured items (D47) | advice only |
| `startmap(batch)` (P1, the helper brief) | definitions of the predicted write set, signatures of callers and callees, the tests that reach them (D48) | advice only |

**Remedy for a non-empty or unknown `I`** (P2 encodes it): the landing goes back to its session for a re-read of the
overlapping part of Δ (all of Δ when unknown), charged as P1's `Sync`; then the level's check on the merged tree, with
the full suite rather than a selection. At C0 the re-read is the only remedy. A non-empty `resdiff` is a definite clash:
the landing is rejected to its session.

### D40. The fact model: a symbol graph per published tree, built in two stages

**Depends on.** FRAME sections 1 and 3.
**Alternatives.** (a) Text search on the diff only. (b) A program dependence graph per tree (statements, flow and
control edges). (c) A symbol graph: definitions, references with role (read, write, call, import), import edges and the
enclosing definition of each reference, built per file, references resolved by a separate language-independent stage.
**Ruled out.** (a): names without binding; text merge gives "no guarantees" about behaviour (item 10 p346). (b): its
theory covers "scalar variables only ... We ignore procedure calls" (item 08 slide 3, item 10 p345); no builder exists
across languages, and the kit's units of change are definitions, not statements.
**Choice.** (c). Scopes, declarations, references and imports as in scope graphs; a reference is attributed to its
enclosing definition by range containment; edges definition to definition by reference role.
**Why.** Neron et al. split resolution into a language-specific construction and a language-independent resolution
(item 18 p205), and construction "should be syntactic" (p208); stack graphs keep each file's subgraph isolated so
it can be built from that file alone (item 15 p8:1). SCIP's occurrence roles (Definition, Import, WriteAccess,
ReadAccess, Generated, Test) and enclosing ranges (item 30) are the same data in exchange form. The graph keeps
ambiguous and missing bindings as data (item 18 p206), which is what a tree under edit holds.
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md
**Refuted if.** On replayed landings the symbol graph misses a dependence that a statement-level graph of the same
files shows and that the merged-tree check then fails on.

### D41. Builders: tree-sitter for every language with a grammar, a compiler-backed SCIP indexer where one exists

**Depends on.** D40.
**Alternatives.** (a) tree-sitter tags only. (b) Stack graphs. (c) Compiler-backed indexers only. (d) Tier A always:
tree-sitter tags plus import and assignment queries, resolved per file with file-level scopes (local definitions over
imported ones over the rest, item 18's ordering D < I < P); tier B where a language has a compiler-backed SCIP
indexer, replacing tier A's answers for that language on trees where it has run.
**Ruled out.** (a): tags give role and name but no binding (item 19). (b): "no longer supported or updated by GitHub"
(item 29); used as the model, not as a dependency. (c): runs the project's build and needs per-project setup (item 15
p8:10-8:11); no indexer for most languages.
**Choice.** (d). Attribute calls `x.m()` bind to every definition named `m` (reachability by name, item 24: sound but
not precise where every call names its target); overrides join through SCIP's `is_implementation` where tier B runs.
Tier B runs in a container with the network off.
**Why.** Search-based navigation is "fast and always available" with false positives and negatives; precise needs
configuration but is "compiler-accurate" (item 23). Over-approximation costs re-reads (speed); tier B buys precision
where a language offers it.
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md
**Refuted if.** Tier A on a replayed job flags overlap on so many landing pairs that the regime (P1 D13) never splits
where tier B would have.

### D42. Soundness flags and what makes an answer unknown

**Depends on.** D40, D41.
**Alternatives.** (a) Trust every answer. (b) Mark the whole repository unsound if any dynamic feature exists. (c)
Defensive: an answer is `unknown` when its region holds what the model cannot see; otherwise `approximate`.
**Ruled out.** (a): reflection, dynamic loading, native code and eval defeat static call graphs (item 03 slides 33-36).
(b): every real program has such a site; the kit would never split.
**Choice.** (c). `unknown` when a changed region: is in a language with no parser (F0); parsed with ERROR or MISSING
nodes (item 20); is not code (configuration, data, build script, lockfile) or is generated; contains a site from the
language's list of dynamic features (eval, exec, reflection by string, dynamic import or loading, native calls),
found by a tree-sitter query.
**Why.** Defensive analysis treats "unknown" and "all values" as one (item 27 slides 23-26); "be explicit about
unsupported language features" (item 03 slide 38). The cut is per region, so one `eval` stops overlap claims only
where it sits.
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md
**Refuted if.** A replayed clash that the merged-tree check found came through a region marked `approximate` by a
mechanism absent from the language's site list (then the list is incomplete for that language: count the misses).

### D43. `rw(diff, tree)`: the read and write sets of a change

**Depends on.** D40 to D42.
**Alternatives.** (a) Changed files. (b) Changed definitions only. (c) `W` = definitions changed, added or deleted
plus non-local write targets inside changed definitions; `R` = non-local symbols referenced by changed or added code.
**Ruled out.** (a): two changes to different functions of one file are not in conflict; two changes in different
files can be. (b): two functions that communicate through a shared variable would be missed: `L` changes `f`, which
writes `G`, `P` changes `g`, which reads `G`.
**Choice.** (c). Field accesses by name (`x.count` writes `*.count`); a rename is a deletion plus an addition.
**Why.** Data dependence is a definition reaching a use (item 09 slide 13); the write targets carry it at symbol level.
Field-insensitive merging by name over-approximates as Steensgaard does (item 02 section 1.3): speed, not safety.
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md
**Refuted if.** A replayed pair whose merged tree fails a test has disjoint `R` and `W` while both are `approximate`.

### D44. The interference check at the commit point

**Depends on.** D43; P2's head-only commit; P1's `Sync` charge.
**Alternatives.** (a) git's textual merge alone. (b) Backward validation of optimistic concurrency control:
`R(L) ∩ W(Δ) = ∅`. (c) Symmetric overlap `I` plus a resolution diff on the merged tree. (d) Integration by dependence
graphs (Horwitz's Integrate) or a merge verifier.
**Ruled out.** (a): diff3 returned variant B unchanged as the merge with no conflict (item 10 p351); git reads no
dependences. (b): one direction misses a published caller of what L rewrites (Hands). (d): theory and tools exist for
restricted languages only (item 10 p345; w1-0347: Java, one method at a time); no general form across languages.
**Choice.** (c), at the head, against Δ = everything published since L's base. `I ≠ ∅` or `unknown`: re-read and the
full check (remedy above). `resdiff ≠ ∅` (a reference that resolves in its own tree and is unresolved, or bound to
another definition, in the merged tree: a deleted, renamed or shadowing definition): reject to the session.
**Why.** Interference as Horwitz defines it is undecidable, so integration computes "a safe approximation (i.e., a
superset)" (item 10 p345, p349) and tests both variants' affected points (p363); the test is linear in the graphs
(p377). Item 10 names optimistic concurrency control as what integration enables for long transactions (p379). The
resolution diff is Neron's equivalence of resolutions applied to a merge (item 18 p226-227), exact where resolution
is. What each guarantees: Integrate, on its toy language, preserves both changed behaviours (p377); validation in a
database guarantees serialisability when read sets are exact (`assumption`); this check guarantees neither: it sends
every pair with a seen dependence to a re-read and the full check, and nothing more.
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md; assumption; count first: share of landing pairs with I non-empty on replayed jobs, per tier
**Refuted if.** Replays show clashes (merged-tree failures, or owner-found defects) between landings whose `I` was
empty and not unknown, at a rate that the re-read rule would have caught.

### D45. `reach`: measured file dependences as the sound source, static reach as approximate

**Depends on.** D40; P2's base run and observation key.
**Alternatives.** (a) Static reach over the symbol graph (class-level static selection). (b) Per-test file
dependences recorded while the base run executes, by tracing file opens at the process boundary. (c) Method- or
statement-level dependences.
**Ruled out.** (c): "Can be unsafe!" and costlier (item 11 slide 30); a naive method intersection misses an added
override (item 26 section 2). (a) as a gate: "May miss dependencies (reflection!)" (item 11 slide 28); safety
violations from reflection and library exclusion (item 12).
**Choice.** (b) as the source of `sound`; (a) as `approximate`, used for ordering and before the base run ends. A test
with no record is always selected (item 26). Premises of `sound`: the test is deterministic under the observation's
environment; the tracer recorded every file read; no file was added or renamed in a directory the test searched (a new
file shadowing one on a lookup path is never read by the old run; if the tracer cannot record lookups, an addition is
`unknown`).
**Why.** "RTS is safe if ... the subset of selected tests includes all tests whose behavior may be affected"; files,
not classes, because tests read external files (item 26, lines 27-33, 190-193). Tracing files is the same for every
language. Ekstazi's safety is argued, not proven (item 26 line 141): stated as premises here.
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md; count first: tracer overhead on the base run, per suite
**Refuted if.** The closing full run (D46) fails a test that a measured selection had skipped while its premises held.

### D46. What selection does to the check levels

**Depends on.** D45; P2 decides the obligations; P1 D14.
**Alternatives.** (a) The full suite per landing. (b) A selected check as the publication gate, with no audit. (c) A
selected check per landing, the full suite on the published head when a context is free and always at the close.
**Ruled out.** (a): the cost P1 D14 removes. (b): selection is safe only under premises a run can break (D45).
**Choice.** (c) at C2 and C3, with the selection `reach(W(L) ∪ W(Δ))`; when `I` is non-empty or unknown, the full suite
(D44). At C1 no selection: one command cannot run a subset. At C0 nothing to select. Selection pays only when the
suite is long: the regime uses measured analysis plus selected-run time against the full run (item 25 slide 3).
**Why.** Exactly what it guarantees: under D45's premises, every test not selected would give on the landing's tree
the verdict it gave on the tree where it last ran. Not guaranteed: tests whose inputs are not files (time, network,
order), additions the tracer cannot see. The close keeps C2's promise on the final tree; a miss there names a broken
premise, not a guess. Ekstazi was slower than running all on some short suites (c1-0329).
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md; count first: selected share of the suite per landing, and its run time against the full run
**Refuted if.** On replayed jobs, selected checks plus the closing run take longer than the full check per landing.

### D47. `nbhd` and `size` for P1

**Depends on.** D40, D43; P4's `files(text)`.
**Alternatives.** (a) The files a test reaches. (b) The predicted or seen write set plus one hop in the symbol graph.
**Ruled out.** (a): reach sets share utilities, so every pair meets and nothing splits.
**Choice.** (b). The write set comes from the item's origin: named files or symbols in a given list; for a failing
test, the repository frames of its failure trace on the base run; for free text, P4's ranked files; once the session
writes, its diff. Edge iff neighbourhoods meet or either is `unknown`. `size` = lines of the definitions in the
neighbourhood, replaced by the job's own measured item work as items finish.
**Why.** Whether two neighbourhoods overlap depends on how they were recorded (D 2.5); a predicted write set is the
recording that matches what conflicts. A wrong edge or size costs speed: the commit check (D44) still runs.
**Rests on.** D 2.5; record: research-tree/build/units/kit-design/P1-ACCOUNT-SPLIT.md; count first: share of item pairs whose neighbourhoods meet, and share of items whose actual write set lies inside the neighbourhood, on replayed list jobs
**Refuted if.** On replayed jobs, items judged separate clash at the commit point more often than items judged joined.

### D48. The start map handed to a helper

**Depends on.** D47; P1's start charge.
**Alternatives.** (a) The item text only (today). (b) Whole files of the neighbourhood. (c) A map built by program:
definitions of the predicted write set in full, one-line signatures with file and line of callers and callees, the ids
and locations of tests that reach them, the import edges of those files.
**Ruled out.** (b): pays reading for code the item does not touch.
**Choice.** (c), built from the published tree the helper starts on, the same for the same tree and item; charged as
part of the start. The helper may read beyond it.
**Why.** The start is the largest fixed term (210 s and 1.26 M tokens before the first write, merged list sections 3
and 6). The map gives the facts a helper first searches for. A wrong map costs its own size plus the search done
today.
**Rests on.** record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; count first: tokens and seconds from spawn to first write, with and without the map, on replayed items
**Refuted if.** Replays show no fall in reading before the first write, or more redo.

### D49. F0 and C0: what the kit does with no facts and no tests

**Depends on.** D42, D44, D46; FRAME section 2.
**Alternatives.** (a) Guess facts from file names. (b) Every query `unknown`, and the uniform rules apply.
**Ruled out.** (a): a guess presented as a fact.
**Choice.** (b). F0: `nbhd` is `unknown`, so the conflict graph is complete and the width of a split by knowledge is 1;
`rw` is `unknown`, so every landing with Δ non-empty re-reads Δ and takes the full check; no selection. C0: `reach` is
empty; landings with empty `I` land without a check; others serialise with a re-read. C0 with F0: no check and no fact
bounds interference, so one session (FRAME).
**Why.** R7: layer 1 keeps safety and the spending bound alone; every extra cost here is a charged `Sync` or check, so
P1's regime sees it and stops splitting when it does not pay. No rule names the level: the levels only change which
remedies exist.
**Rests on.** record: research-tree/build/units/kit-design/FRAME.md; record: research-tree/build/units/kit-design/P1-ACCOUNT-SPLIT.md
**Refuted if.** An F0 or C0 replay publishes a tree that one session would not have, without the report saying so.

## A clash in meaning: what analysis catches and what it cannot

The owner is right that this is compiler-construction and graph work. Analysis catches three things without a test.
Exactly, where resolution is exact: a reference the merge leaves unresolved or binds to another definition (D44).
As a superset: every pair of changes with a read-write or write-write dependence (D43, D44). And it finds which tests
can see a change (D45). It cannot decide whether two connected changes clash in behaviour: that is undecidable (item 10
p345). Integration with proof exists only for restricted languages (item 10). A merge verifier works one Java method at
a time (w1-0347), and generated tests found 9 of 28 known clashes (w1-0348). Counterexample: lint and strict type
checking caught 0 of 10 located defects in one Python repository, "wrong rules that type-check" (t7-0105). Checking a
single tree is not checking interference, and most defects are in behaviour. So layer 2 narrows: it sends each
connected pair to a re-read and the full check. It does not prove a merge right. It also cannot see links through
external state (a database, files read by path, environment variables), configuration, build scripts and code
generators. D42 marks those `unknown`.

DONE
