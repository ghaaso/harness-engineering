# Database engine engineering: account for the redo round (reader 4, Opus, 2026-12-08; part 1 of 2)

In the field's own terms only; nothing carried over to software. The base is the round-2 field file
`research-tree/build/units/context-tree-2/FIELD-DATABASE.md` (DB0-DB8, and its section 9 "What this material does not
teach"), read in full before this was written. **Part 1** (this reader) covers the texts of group 3, which answer
section 9's gaps: query planning and cost estimation (DB-7), multi-version concurrency (DB-10), write-optimised trees
(DB-5, and DB-9 in part), LRU-K and ARC (DB-4), the working set (DB-3). **Part 2**, still owed, is the whole
round-2 database set read for the designer's side (DB-1) with its sizes (DB-R) for DB0-DB8; the table in section 2
below gives only what group 3's texts add.

Short names, each with its entry and places in `SOURCES-INDEX-TREE.md` part 2: **N15**, **N16**, **N21** = CMU
15-445 fall 2026 notes 15, 16, 21 (course notes, read whole); **BE** = Bender and others 2015, B-epsilon trees
(tutorial article, whole; its formula table lost in extraction); **ARC** = Megiddo and Modha 2003 (paper, whole;
symbols lost); **LK** = O'Neil, O'Neil, Weikum 1993, LRU-K (paper, whole; OCR); **WS** = Denning 1968, the working
set (paper, whole; OCR). **How each size is known:** read in the text named, at the place in its entry; the papers'
sizes are from simulation on traces or synthetic workloads unless said otherwise.

## 1. Mechanisms, with law, sizes, dependencies and limits

**DB-A. Choosing how to compute a declared request: rewrite, search, cost.** The request says what, not how; the
optimizer maps it to an equivalent physical plan (N15 1). Three parts decide plan quality: the rewrites, the search,
the cost model (N16 1). *Rewrites* preserve the result set (filter early, most selective first, project early,
flatten or precompute nested requests; rules applied until none matches; N15 2, 3, 13). *Search:* bottom-up dynamic
programming over join orders keeping the cheapest plan per intermediate result (System R and most open engines), or
top-down branch and bound from the goal with memoised sub-plans, "enforcer" rules for required properties, and
pruning of any branch already dearer than the best complete plan (N16 2). Plans grow "rapidly" with the number of
joins, so the space is restricted (N15 9). *Stopping:* a time limit, a cost threshold, exhaustion, or a count of rule
applications (N15 6). *Heuristics against cost:* rules that never look at the data are easy and good for simple
requests and "nearly impossible" to get right for complex ones with inter-dependent operators (N15 4); most new
engines choose a single table's access path by heuristics (N15 8).

**DB-B. Estimating before running, and how the error grows.** The cost only needs to rank plans; running them all
is too dear (N16 3). Postgres's default weights: memory 400 times faster than disk per tuple, sequential I/O 4 times
faster than random; "no well-defined method" for setting them (N16 3). Output sizes come from summaries built by
scanning and kept in the catalog: histograms (equi-depth has "better worst-case and average error"), sketches
(Count-Min over-estimates, never under-estimates; HyperLogLog), samples, rarely learned models; refreshed by
background tasks, schedules, change thresholds or by hand; the choice trades accuracy, efficiency, memory, coverage
and upkeep (N16 4). Three assumptions carry the arithmetic: uniform values within a bucket, independent predicates
(conjunction = product), containment of join keys (join size = N_R N_S / max V) (N16 5). *Counterexample:* 10 makes
and 100 models: estimated 1/1000, actual 1/100. *Law of the error:* each estimate is built on its inputs' estimates,
so an error of 10 times in one filter passes to every join above it; measured on a real dataset in five engines the
estimates "are usually underestimates" and can be "off by several orders of magnitude", worse with each join (N16 5).
Remedies named: statistics over groups of columns; damping each added predicate's weight.

**DB-C. Several versions instead of waiting.** A write makes a new version; a reader sees the newest version that
existed when it began, so "writers do not block readers and readers do not block writers"; read-only work needs no
locks (N21 1). *Cannot:* snapshot isolation allows write skew (two writers of different objects reach a state no
serial order gives); the serializable form detects two-way anti-dependencies at run time and aborts one (N21 1).
Version chains with the index at the head; newest-first chains cost an index update per version and are "typically
the better approach because most txns only care about the newest version"; delta storage writes faster and reads
old versions slower (N21 2). *Reclaiming:* a version goes when no active transaction can see it; background scans
(skip pages unchanged since the last scan) or cleaning by workers as they pass ("never be cleaned if it is not
accessed"), or per transaction from its own write set (N21 4). Compaction should group what is "likely to be accessed
together within a time window": by time since last update, by time since last access ("Expensive to maintain unless
tuple has READ-TS"), or by application meaning (N21 6). Secondary indexes through a fixed logical id need only the
mapping updated; physical pointers need every index updated, "very expensive" (N21 7). *Sizes:* none but the 32-bit
transaction id that wraps and must be "frozen" by vacuum.

**DB-D. Write-optimised trees: changes held in inner nodes and moved in batches.** An inner node of size B keeps
B^epsilon of pivots and the rest as a buffer of messages for keys below it; a full buffer flushes a batch to the child
with the most pending messages; a node is rewritten only "if a sufficiently large portion of the node will change"
(at least about B^(1-epsilon) messages per flush) (BE 1-2). Deletes are tombstone messages; an updating function can
travel as a message and be applied on arrival or by a reader on the way (BE 2, 6). Every message for a key lies on
that key's root-to-leaf path, so a query reads one path and applies what it finds (BE 3). *Law (I/O model):* point
query O(log_B N / epsilon); insert cost divided by B^(1-epsilon) against a B-tree; epsilon = 1 is a B-tree, epsilon =
0 a buffered binary tree; at epsilon = 1/2 and B = 1024, inserts 16 times cheaper and queries at most twice as many
I/Os (BE 4). *Node size:* a B-tree must keep nodes small because each insert rewrites a node: 4 KB nodes give range
scans 800 KB/s on a 100 MB/s disk with 5 ms seeks; batching lets nodes reach 4 MB, over 88 MB/s; in practice 4 MB
nodes, fan-out 4-16, flushes of at least 256 KB (BE 5). *The asymmetry:* updates become "orders of magnitude" cheaper
than point reads, so read-before-write runs at read speed; more indexes become affordable (BE 6). *Against the LSM
tree:* equal inserts; but a range query searches every level (filters do not help ranges) and pending update
messages for a key can sit in every level (BE 7). *Cannot:* key sizes vary, so B and epsilon are not known in
advance; in the prototype file system large renames, large deletes and large sequential writes were "considerably
worse" (everything logged first, so written "at least twice") (BE 8).

**DB-E. Telling frequent pages from rare ones: the backward K-distance.** LRU uses only the last reference, so it
keeps rare pages "for an extended period" (LK 1). LRU-K evicts the page whose K-th last reference is oldest; K = 2
measures an actual interarrival interval (LK 2). Two time constants make it work: a *correlated reference period*
(about 5 s) during which a page is kept and repeat references count as one, because references within one
transaction, a retry or the same process say nothing about popularity; and a *retained information period* (about
200 s, twice the Five Minute Rule's 100 s for a 4 KB page) during which history is kept for pages no longer in the
buffer, without which a page referenced regularly just beyond its residence is "never ... noticed as referenced
twice" (LK 3, 4). *Law:* under independent references with stable probabilities, with m buffers LRU-K's expected
cost is below any algorithm's with m - 1 buffers given the same knowledge (LK 6). *Sizes:* two pools of 100 and
10,000 pages: LRU-1 needs 140 pages to match LRU-2's hit ratio at 60 (2.3 times); a bank trace of about 470,000
references: below 600 pages LRU-2's hit ratio more than double LRU-1's; above 3,000 no difference; about 1,400 pages
pass the Five Minute Rule and LRU-2 holds them with two thirds of LRU's memory (LK 7). *Cannot:* K > 2 adapts more
slowly; the two periods are rules of thumb; how much room to give history of absent pages is open (LK 4, 8).

**DB-F. Splitting the cache between recency and frequency, and moving the split by what the ghosts see.** The
directory tracks 2c pages: pages seen once recently (L1) and twice or more (L2); the cache holds the most recent
part of each (T1, T2), the rest are remembered without data (B1, B2) (ARC 4). A request that finds its page in B1
means T1 was too small: raise the target p by max(1, |B2|/|B1|); in B2, lower it by max(1, |B1|/|B2|); evict from T1
if it exceeds p, else from T2 (ARC 5). New pages reach T2 only if requested again while in T1, so a long one-time scan
flushes only T1 and lowers p further ("scan-resistant", ARC 6). *Law:* p performs a random walk driven by ghost hits;
constant time per request; no counts, so no rescaling. *Why adapt:* fixed tunables of the older policies reverse
with cache size: LRU-2 on one trace gives 0.87 % at the low setting and 4.07 % at the high one with 1,024 pages, but
15.95 % against 9.03 % with 32,768 (ARC 3). *Sizes:* on a trace of long scans mixed with random reads at 4 GB, LRU
9.19 % hit ratio, ARC 20.00 %; on a trace that swings between recency and frequency, p sweeps its whole range
(ARC 7). *Cannot:* on stable workloads it stays slightly below the best fixed split, because it never stops moving;
the gain is empirical on these traces, with no analysis of convergence (ARC 7). *Depends on:* page identity
recurring within the ghosts' reach of about 2c requests.

**DB-G. The working set: what a process has used in the last tau, and admission by its size.** W(t, tau) = the pages
referenced in the last tau of process time (WS 4). *Laws:* size increasing and concave in tau; the recent past
predicts the near future only for separations short against tau; reentry rate lambda(tau) = (1 - F_x(tau)) / mean x;
return traffic Phi = beta M lambda / (1 + lambda T); shrinking tau never lowers reentries (WS 5). *Choosing tau:*
residency of a page drops from 100 % to tau / (tau + 2T) once its interval passes tau; to keep the drop to 50 %, tau
>= 2T; recommended tau comparable to the transfer time T (WS 6). *Mechanism:* a timer per frame or sampled use bits;
pages outside every set are only eligible for removal (WS 7). *Admission:* "a program will not be run unless there is
space in memory for its working set"; memory demand min(w/M, 1); processor demand from the expected time to the next
interaction; admit whatever restores balance, memory first, because overcommitted memory gives "thrashing": sets
displacing each other, programs stalled in page wait, a congested channel (WS 8, 10). *Older policies:* FIFO and LRU
both collapse under many competing processes; "Paging is no substitute for real core" (WS 3). *Cannot:* look-ahead
loading is futile when the set changes at each block (WS 2); balance favours small jobs; sharing's charging is open
(WS 9, 10). *Sizes:* none measured in the paper.

## 2. Round-2 mechanisms: what group 3's texts add to their sizes and conditions

| round-2 | sizes or conditions added | place |
|---|---|---|
| DB0.2 sizes follow medium and workload | B-epsilon nodes 4 MB, fan-out 4-16, flushes >= 256 KB; B-tree nodes tens to hundreds of KB; 4 KB against 4 MB nodes: 800 KB/s against 88 MB/s range scans | BE 5 |
| DB0.3 what a miss costs | Postgres defaults: memory 400 times faster per tuple, sequential 4 times random; Five Minute Rule: a 4 KB page earns its place if re-used within about 100 s | N16 3; LK 4 |
| DB0.6 knowledge of the future; MIN as yardstick | MIN bounds every online policy; optimal policies under the two reference models (LRU under stack depth, LFU and A0 under independent references) | ARC 2; LK 6 |
| DB2.2 LRU fails on scans and frequency | 101 buffers, 100 hot leaves: LRU holds about 50; 5,000 of a million pages take 95 % and are swamped by scans | LK 1 |
| DB2.3 LRU-K, 2Q, ARC: algorithms not in the notes | now given whole: DB-E, DB-F | LK; ARC |
| DB2.8 thrashing and admission | the working-set admission rule and balance policy; tau >= 2T | WS 6, 8, 10 |
| DB3.1 LSM merge | levels grow by a factor; range queries search every level; pending updates defeat filters | BE 7 |
| DB4.5 buffered updates (one sentence in the notes) | whole mechanism and costs: DB-D | BE |
| DB0-DB8 sizes from the round-2 set | not done here; part 2 | |

## 3. What these texts do not hold, and what is unread

No text read gives page-fault-frequency control (only its name, in round 2). The buffer tree of Arge (on disk, three
texts) is not read. ARC's and LRU-K's figures are simulations on traces filtered by upstream caches; LK's two
periods and WS's tau rule are stated, not derived from a workload. N16's estimation errors are quoted from one study.

Unread on disk for this field (index part 1): `arge-buffer-tree-*` (three), `comer1979-ubiquitous-btree`,
`cornell-cs432-2006-spatialdb`, `denning1980-working-sets-past-present` (a scan with no text layer),
`duke-cps216-index-notes-part2`, `freiburg-infosys-multidim-indexing`, `guttman1984-rtrees`,
`itu-blg341-lecture14-spatial`, `oneil1996-lsm-tree`; and the whole round-2 set for part 2 (DB-1, DB-R).
