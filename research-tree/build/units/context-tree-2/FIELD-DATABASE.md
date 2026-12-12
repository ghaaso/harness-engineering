# Field file: database engine engineering (refuter session b4b0f003, 2026-12-02)

What each mechanism can and cannot do, with the counterexample that shows the limit and the place in the text.
Written from my own reading, in full, of the material under `research-tree/build/teaching/context-tree/`:
the course notes 03, 04, 05, 06, 08, 09, 10, 22, 23, 24 (cited "N03 §5" = notes 03 section 5), the distributed slides
("S23"), the course project on a range-partitioned store ("TKV"), the two Deep Dive pages ("DD-shard", "DD-raft"), and
the three chapters of the operating-systems book ("OS21", "OS22", "OS23" with the book's own section numbers).
Not read: the buffer-pool slides (no text layer; the lecture's notes N04 were read instead). Nothing here is a
result table; no "X beat Y".

Every entry has the same four lines: **Does** (the function it serves in an engine), **Rests on** (the features of
the engine's world the mechanism needs in order to work: these are what a transfer to another field has to check),
**Cannot** (the limit, with the text's own counterexample), **Place**.

## 0. What the whole field is built on (read this first)

- **DB0.1 The reason any of it exists.** A disk-oriented engine exists "to manage databases that exceed the amount of
  memory available"; memory is fast, small and byte-addressable, disk is slow, large and block-addressable, and the
  two differ by orders of magnitude (L1 read = 1 s, SSD = 4.4 hours, HDD = 3.3 weeks). Everything else follows from
  that gap and from the further gap between random and sequential access on the slow device. **Rests on:** two media
  with a large, known cost ratio; a unit of transfer (the page) that is read back byte for byte. **Place:** N03 §1 to
  §3; OS21 opening.
- **DB0.2 Every size and every policy is derived from the medium and the workload, never fixed.** "Optimal database
  page size depends on the environment, database contents, and expected workload" (read-heavy: 1 MB and more;
  write-heavy: 4 to 16 KB). Node size: about 1 MB on hard drives, 10 KB on SSDs, 512 bytes in memory; point queries
  want small nodes, scans want large. The storage model follows the workload (rows for many small writes, columns for
  wide reads). The compaction strategy follows the workload. "If you know something about a workload, you can tailor
  policies to do better than the general-purpose ones" (OS22, reference CD85). **Place:** N03 §5; N08 §3.1; N06 §2;
  N05 §2; OS22 references; OS23 "the curse of generality".
- **DB0.3 What a miss costs decides whether cleverness pays.** Average access time = memory time + miss probability ×
  disk time. With a very dear miss "even a tiny miss rate will quickly dominate"; "if misses are not so costly, then
  of course the benefits possible with LRU are not nearly as important". With no locality in the workload every
  realistic policy performs the same and the hit rate is "exactly determined by the size of the cache"; when the
  whole workload fits, the policy does not matter at all. **Place:** OS22 §22.1, §22.6.
- **DB0.4 The engine sees every access and every miss.** A reference to a page that is not in memory is caught by the
  machinery (the present bit, the page fault) and served "transparently to the process"; the buffer pool is asked
  for a page by its id and knows whether it holds it. Nothing in the field works without this: replacement, pinning,
  prefetching, ghost lists and working sets all count accesses and misses. **Place:** OS21 §21.2, §21.3, §21.7;
  N04 §2.
- **DB0.5 Moves are lossless.** A page written out and read back is the same page. Compression "must be a lossless
  scheme because people do not like losing data. Any kind of lossy compression has to be performed at the application
  level". **Place:** N06 §3.
- **DB0.6 The engine holds knowledge of the future that the operating system lacks.** "The DBMS can almost always
  manage memory better than the OS. It can leverage the semantics about the query plan to make better decisions"
  (evictions, allocations, prefetching). The best possible replacement (evict what is needed furthest in the future)
  needs the future and serves only as the yardstick: "knowing what the optimal is lets you ... show how much
  improvement is still possible, and also when you can stop". **Place:** N04 §7; OS22 §22.2 with its tip.
- **DB0.7 There are two goals, not one.** Temporal control (which pages are in memory when) and spatial control
  ("keep pages that are used together often as physically close together as possible on disk"). The notes name the
  second and give one mechanism for it: order by the key of a clustered index. **Place:** N04 §1; N08 §2 "Clustered
  indexes".
- **DB0.8 The field holds many access methods, and says when each is the wrong one.** Hash tables "cannot support
  range scans nor partial key look-ups"; B+ trees serve order; filters answer "does the data exist" without locating
  it; skip lists and tries need no rebalancing; inverted indexes serve keyword search; vector indexes serve search by
  meaning, where "there is no correct answer". An index is "a replica of a subset of a table's attributes"; more
  indexes make lookups faster and cost storage and maintenance. **Place:** N08 §1; N09 §1 to §6.

## 1. Pages and files

- **DB1.1 Fixed-size pages behind an indirection.** Does: lets the upper layers ask for a page number while the
  storage manager maps it to a file and offset. Rests on: uniform units. Cannot: carry a value larger than a page
  (overflow pages; a short prefix kept inline with a pointer to the rest, so that a predicate can often be decided
  without fetching the whole value). Fixed size is chosen "to avoid the engineering overhead needed to support
  variable-sized pages" (deleting a variable page leaves a hole). Place: N03 §5, §10.
- **DB1.2 Slotted page, page directory, free-space map.** Does: variable-length records inside a fixed page; the
  directory knows where each page is and how much room it has. Cannot: avoid fragmentation under deletes and
  updates (gaps; an update that does not fit becomes delete plus insert elsewhere). Place: N03 §6, §7; N05 §1.
- **DB1.3 Large pages.** Does: fewer translations for a process that touches much memory. Cannot: avoid internal
  fragmentation ("a page that is large but sparsely used"); swapping works badly with them. The text's lesson is that
  one page size "is not the universal solution". Place: OS23, "Large page support".

## 2. The buffer pool and replacement

- **DB2.1 The pool: frames, page table, dirty flag, pin count.** Does: an in-memory cache of pages; a pinned page is
  never evicted; a dirty page must be written before its frame is reused. Rests on: DB0.4 and DB0.5, and on eviction
  being an act the pool can take on any single unpinned page at any moment. Cannot: run when every page is pinned
  ("an out-of-memory error will be thrown"). Place: N04 §2.
- **DB2.2 LRU and CLOCK.** Does: keeps recently used pages, on the heuristic of locality ("no hard-and-fast rule").
  Cannot: survive a large one-off scan (sequential flooding: "the most recently used page is often the best page to
  evict"); with a loop over 50 pages and room for 49 the hit rate is 0 % (Random does better); LRU ignores frequency,
  and frequency counting "ignores time and may accumulate stale pages". FIFO can get worse with more room (Belady's
  anomaly). Place: N04 §4; OS22 §22.3 to §22.8.
- **DB2.3 History of evicted pages: LRU-K, the old/young list, 2Q, ARC.** Does: separates pages seen once from pages
  seen again; a "ghost cache" remembers recent evictions so that a returning page is recognised; ARC moves a target
  between recency and frequency as the workload shifts; 2Q confines a cyclic large read to the inactive list. Rests
  on: the same page identity recurring, and DB0.4. Cannot: be judged from the notes in detail (they name LRU-K and
  ARC without their algorithms). Place: N04 §4; OS23 "The page cache".
- **DB2.4 A per-process limit with shared second-chance lists.** Does: a process over its resident-set size gives up
  its oldest page to a global clean or dirty list; if the process faults on it before the frame is reused it takes
  it back without a disk read. The larger the lists, the closer simple FIFO comes to LRU. Place: OS23, "Page
  replacement" (VAX/VMS).
- **DB2.5 Localisation and hints.** Does: evict per query; let the transaction tell the pool what matters. Place:
  N04 §4 "Alternatives".
- **DB2.6 Background writing and watermarks.** Does: a daemon frees pages when fewer than a low mark remain, until a
  high mark is reached; dirty pages are written in groups. "Do work in the background": grouping, less latency, work
  that turns out unnecessary is never done. Place: OS21 §21.6 with its tip; N04 "Dirty pages"; OS23 (demand
  zeroing, copy-on-write, "be lazy").
- **DB2.7 Prefetching, scan sharing, bypass, several pools.** Does: fetch ahead from the query plan; let two scans
  share one cursor; keep a large one-off read out of the pool altogether; give different kinds of data pools with
  their own policies. Cannot: prefetch without a "reasonable chance of success". Place: N04 §6; OS22 §22.10.
- **DB2.8 Thrashing and admission control.** When the working sets of what runs exceed memory "the system will
  constantly be paging". The answer is to run fewer things: "it is sometimes better to do less work well than to try
  to do everything at once poorly". And of the whole subject: "no matter how good your replacement algorithm was, if
  you were performing frequent replacements, your system became unbearably slow ... the best solution was ... buy
  more memory". The material names the working set in one sentence and gives no model of it. Place: OS22 §22.11,
  §22.12.

## 3. Log-structured storage and storage models

- **DB3.1 Log-structured merge.** Does: turns random writes into sequential ones: changes go to an in-memory table,
  then to immutable sorted files; a read checks the newest first and stops at the first hit; a summary per file (key
  range, a key filter) avoids opening files that cannot hold the key; compaction merges files keeping the newest
  change per key. Cannot: read fast (a missing key may touch every level), or avoid paying for compaction ("write
  amplification": one logical write, several physical). Two compaction shapes by workload: one level (insert-heavy,
  time-ordered queries) or levels (read-heavy). The trigger in both is size or overlap, not use. Place: N05 §2.
- **DB3.2 Row, column and hybrid layouts.** Does: put together on a page what a query reads together: whole records
  for single-record work, single attributes for wide scans, row groups with columns inside for both. "The storage
  model ... influences the design choices for the rest of the DBMS." Cannot: serve both workloads with one layout
  (hence two copies, or a delta store migrated in the background). Place: N06 §2, §6.
- **DB3.3 Compression.** Does: more useful data per fetch; decompression postponed as long as possible; schemes that
  let a query run on the compressed form (run-length after sorting, dictionary codes that keep order, deltas). A
  compressed page can carry a small log of changes so that it is not unpacked for each write. Cannot: be lossy
  (DB0.5); general-purpose compression is "oblivious to both the structure of the data, and how the query is
  planning to access" it; a bitmap per value explodes when values are many (40 MB of data became 53.75 GB). Place:
  N06 §3 to §5.
- **DB3.4 The catalog.** Does: the engine keeps data about its own data (what exists, statistics such as the maximum
  of an attribute) in itself. Place: N05 §4.

## 4. The B+ tree

- **DB4.1 What it is for.** "A self-balancing tree data structure that keeps data sorted and allows searches,
  sequential access, insertions, and deletions in O(log(n))", "optimized for disk-oriented DBMSs that read/write
  large blocks". Its product is a short, equal path from the root to any key and a walk along the leaves in key
  order. Rests on: a total order on keys; lookups by key or by a range of keys; far more keys than fit in memory.
  Cannot: narrow a search by anything that is not a leading part of the key ("a predicate on b alone generally cannot
  directly narrow the search range"). Place: N08 §2 with "Selection conditions".
- **DB4.2 Split and merge are upkeep, not the purpose.** A full node splits and a separator goes up; an underfull node
  borrows from a sibling, and only "if redistribution is not possible" merges. Both exist to keep the two invariants
  (balance, at least half full) under inserts and deletes. Rests on: nodes whose content can be divided at any key
  at the cost of copying entries. Place: N08 §2 "Insertion", "Deletion".
- **DB4.3 Merging is often not worth doing.** "Eager merging could lead to thrashing, where a lot of successive delete
  and insert operations lead to constant splits and merges"; merges can be batched; "some DBMSs leave underfilled
  nodes in place and periodically rebuild the tree". Place: N08 §3.2.
- **DB4.4 Inner keys are guide posts.** They route and need not exist in the leaves; only as much of a key is kept as
  routes correctly (suffix truncation); a prefix shared by a node's keys is stored once; equal keys are stored once
  with their values. Place: N08 §2, §4.3 to §4.5.
- **DB4.5 Buffered updates in inner nodes.** "Splitting and merging nodes can be expensive"; a write-optimised tree
  buffers changes in inner nodes and pushes them down in batches. The notes give it one sentence. Place: N08 §4.2.
- **DB4.6 Bulk loading and the fill factor.** Building from sorted leaves bottom-up avoids "constant split
  operations"; leaves are packed tight to save space or left with room "to allow for more inserts before a split is
  necessary". Rests on: knowing the keys before the build. Place: N08 §4.6.
- **DB4.7 Covering and partial indexes.** Extra attributes in the leaves answer a query from the index alone; an index
  over a subset costs less to keep. Place: N09 §7.

## 5. Other access methods and filters

- **DB5.1 Bloom filter.** Does: says "not present" for certain, "present" with a false-positive rate fixed by the
  bitmap size and the number of hash functions chosen at build; never a false negative. Cannot: delete (variants
  that count can), or locate anything. Place: N09 §1, §2.
- **DB5.2 Skip list.** Sorted, with levels chosen by coin flips; no rebalancing; deletion by marking, removed later in
  the background. Cannot: keep related keys close on the medium ("not disk/cache friendly"). Place: N09 §3.
- **DB5.3 Trie and radix tree.** Shape fixed by the keys, not by insertion order; no rebalancing; cost by key length.
  Compressing single-child paths loses the full key, so a hit must be checked against the record ("false positives
  may happen"). Place: N09 §4.
- **DB5.4 Inverted index.** A term maps to the list of records that hold it (its posting list). Built immutable, with
  new entries collected in a separate small structure and merged in the background. Place: N09 §5.
- **DB5.5 Vector index.** Search by nearness in meaning: cluster centres pointing to their members (look in the
  nearest cluster "and the groups nearby to improve accuracy"), or a graph of neighbours walked greedily, in several
  levels. Approximate by construction. Place: N09 §6.

## 6. Concurrency on the structure

- **DB6.1 Latches against locks.** A latch guards a structure for one short operation and has no deadlock handling; a
  lock guards content for a whole transaction and can be rolled back. Place: N10 §2; N04 §3.
- **DB6.2 Latch coupling and its optimistic form.** Take the child, release the parent if the child is "safe" (will
  not split or merge). The optimistic form assumes structure changes are rare, takes read latches down to the leaf,
  and restarts with write latches when wrong; "it works best when splits and merges are rare". A worker that cannot
  get a latch on a sibling aborts itself and retries, undoing from a private write-set. Rests on: operations that are
  short, cheap to abort and give the same result when repeated. Place: N10 §5.

## 7. The log and recovery

- **DB7.1 Steal and force.** No-steal with force is simple to recover and needs the whole write set in memory; steal
  with no-force performs best and needs both undo and redo. Shadow paging switches one root atomically and pays in
  copying, random writes and fragmentation. Place: N22 §2 to §5.
- **DB7.2 Write-ahead logging.** The record of a change reaches stable storage before the changed page; sequential;
  commits flushed in groups. What is logged matters: logging the operation instead of its effect is compact but
  "difficult to implement ... in a non-deterministic concurrency control scheme" and slow, "because you must
  re-execute every transaction". Rests on: redo being a deterministic re-application of recorded values. Place:
  N22 §6, §7.
- **DB7.3 Checkpoints.** Without them "the log file will grow forever" and recovery replays all of it. Too frequent
  degrades normal running; too rare lengthens recovery. A fuzzy checkpoint lets work continue and records what was
  active and dirty. Place: N22 §8; N23 §4.
- **DB7.4 Recovery in three passes.** Analysis from the last checkpoint; redo that repeats history exactly; undo of
  what never committed, each undo itself logged so that a second crash does not repeat it. Sequence numbers on the
  log, on every page and in the tables tie them together. Place: N23 §2, §5.
- **DB7.5 The log as a feed.** The same log lets other systems follow every change. Place: N22 "Change data capture".

## 8. Partitioning across machines

- **DB8.1 The aim of a partitioning.** "To maximize single-node transactions": work that touches one partition needs
  no coordination; work across partitions "requires expensive, difficult coordination". Place: N24 §4, §6.
- **DB8.2 Range against hash.** Ranges keep neighbours together and split or merge by changing metadata only; they
  suffer hot spots. Hashing spreads load and loses range scans. Consistent and rendezvous hashing move only a 1/n
  share of keys when a node joins. Place: DD-shard; N24 §4; S23 slides 25 to 27.
- **DB8.3 Logical partitions over a shared store.** A node is responsible for keys it does not itself store, so
  responsibility moves without moving data. Place: N24 §4; S23 slide 28.
- **DB8.4 Dynamic splitting with a control plane.** Split "based on size or load"; a partition map and a separate
  placement map; a control plane manages "boundaries, placement, replication, rebalancing". Place: S23 slide 27.
- **DB8.5 Split in a working store.** A checker measures each range on a tick and proposes a split key; ids come from
  the scheduler; one side keeps the old identity; every split raises an epoch carried by every request, and a request
  with an old epoch is refused; ranges report by heartbeat and the scheduler distrusts a report whose epoch is older
  than what it knows; a move is made only if the difference exceeds twice the size moved, so that it is not moved
  back; the scheduler's interval grows while it has nothing to do. Small sibling ranges are merged. Place: TKV parts
  B and C; DD-raft.
- **DB8.6 A central coordinator.** Has the whole view (deadlocks handled quickly) and is a bottleneck when many
  clients want the same partitions. Place: N24 §6.

## 9. What this material does not teach (so that nothing is credited to it)

Not in the files on this PC, noticed while reading: the working-set model and page-fault-frequency control (one
sentence in OS22); the algorithms of LRU-K and ARC; any analysis of the write-optimised tree (one sentence); the hash
table lecture the notes refer back to, so nothing on tables that grow without a stop-the-world rebuild; query
planning and cost estimation from statistics (the course's lectures on it were not fetched), so nothing on choosing a
plan under an accuracy or cost budget; multi-dimensional and spatial indexes; summaries kept in inner nodes beyond
the key range and filter of DB3.1; trees whose node size differs by level; how a range merge is carried out;
multi-version concurrency. A designer who needs one of these has to fetch it; the first design could not have rested
on them.
