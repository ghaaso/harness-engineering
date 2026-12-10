# Database engine engineering, part 2: account of packet P19 (reader P19, Opus, 2026-12-10)

Part 2 of `research-tree/build/units/kit-redo/FIELD-TREE-database.md` (part 1 read: its head, and searched for these
texts' keys; it names all ten of the on-disk texts below as unread, line 138-141). In the field's own terms only: no
judgment, no design, nothing carried over. Where part 1 already holds a mechanism, the entry keeps its name (DB-D,
DB3.1, the Five Minute Rule under DB0.3) and adds only what is new or different. Places are line ranges of the plain
copy (`text.txt` beside each original under `research-runs/kit-redo-2026-12-07/tree/database/<key>/`; X-193 under
`research-tree/build/teaching/context-tree/<key>/`).

| id | key | lines in plain copy | lines read | entries |
|---|---|---|---|---|
| X-148 | oneil1996-lsm-tree | 948 | 1-948 | 10 (P19-1 to P19-10) |
| X-133 | arge1996-buffer-tree-brics-rs-96-28 | 905 | 1-905 | 8 (P19-11 to P19-18) |
| X-138 | comer1979-ubiquitous-btree | 794 | 1-794 (scan; OCR, Table I and figures garbled) | 12 (P19-19 to P19-30) |
| X-144 | guttman1984-rtrees | 848 | 1-848 (scan; poor OCR, figures and section 2 formulas garbled, text readable) | 7 (P19-31 to P19-37) |
| X-142 | duke-cps216-index-notes-part2 | 214 | 1-214 (slides; little text, but a body: bullets of every slide) | 4 (P19-38 to P19-41) |
| X-143 | freiburg-infosys-multidim-indexing | 655 | 1-655 (slides) | 7 (P19-42 to P19-48) |
| X-193 | dgca3-cmu15445-f26-notes-07-hashtables | 267 | 1-267 | 8 (P19-49 to P19-56) |
| X-145 | itu-blg341-lecture14-spatial | 624 | 1-624 (slides) | 8 (P19-57 to P19-64) |
| X-131 | arge-buffer-tree-au-slides | 635 | 1-635 (slides; fraction bars lost) | 4 (P19-65 to P19-68) |
| X-139 | cornell-cs432-2006-spatialdb | 347 | 1-347 (slides; mostly the same chapter as X-143) | 2 (P19-69 to P19-70) |
| X-132 | arge-buffer-tree-dartmouth-handout | 87 | 1-87 | 3 (P19-71 to P19-73) |

Total: 11 texts, 6,324 lines, all read whole; 73 entries. No text lacked a body: the two flagged as scans (X-138, X-144) have OCR layers that are noisy but readable, and X-142, flagged "little text layer", holds its slide text. All plain copies are in a legacy 8-bit encoding; symbols (Theta, <=, epsilon, fraction bars, tau) are often lost, and each text section says which.


# X-148. O'Neil, Cheng, Gawlick, O'Neil 1996, the LSM-tree (oneil1996-lsm-tree)

## P19-1. The cost of access by data temperature, and the Five Minute Rule as its hot boundary (X-148 oneil1996-lsm-tree)
- What it is: a body of data of S MBytes read at H random pages per second costs either its disk media or its disk arms, whichever binds; memory buffering replaces disk arms once the access rate is high enough. Temperature H/S sorts data into cold (capacity-bound), warm (arm-bound, disks only partly filled) and hot (memory resident). "The temperature that is relevant involves the actual disk access rate, not the logical insert rate"; a method that batches lowers the effective temperature.
- Law: "COST-D = max(S.COSTd, H.COSTP)"; "COST-B = S.COSTm + S.COSTd"; "COST-TOT = min(max(S.COSTd, H.COSTP), S.COSTm + S.COSTd)"; "Tf = COSTd/COSTP" (freezing), "Tb = COSTm/COSTP" (boiling); Five Minute Rule reference interval: "(1/tau).COSTP = pagesize.COSTm", tau = 1/(pagesize.Tb) (lines 255-275, 314-319; the tau symbol is lost in the copy).
- Sizes: 1995 workstation: COSTm = $100/MByte, COSTd = $1/MByte, COSTP = $25/(IOs/sec), COST = $2.5/(IOs/sec), Tf = .04 IOs/(sec.MByte), Tb = 4 IOs/(sec.MByte), tau = 62.5 seconds/IO for a 4 KB page (line 310-319). The rule's interval was five minutes when defined in 1987, about 60 s in 1995, "expected to grow over the years as memory prices come down faster than disk arms" (lines 34-39). Random 4 KB read on SCSI-2: 9 ms seek, 5.5 ms rotation, 1.2 ms read = 16 ms; 64 contiguous pages 95 ms, about 1.5 ms/page; IBM 3380: 20 ms single page against 125 ms for 64 pages, about 2 ms/page; so COST/COSTP about 1/10 (lines 295-302). A 1 GByte SCSI-2 disk about $1000, peak 60-70 I/Os per second, nominal 40 to avoid long queues (lines 306-307). Example 3.1: Account table S = 10 GBytes, H = 2000 I/Os per second, T = 0.2, five times above freezing, data uses 1/5 of disk capacity (lines 321-325).
- Conditions: the formulas assume no data buffered for COST-D and buffers populated in advance for COST-B (lines 255-262); "it is straightforward to calculate the temperature of a database table when it is accessed uniformly" (line 289).
- Cannot do: none stated.
- Depends on: none in this text.
- Place: section 1 "The Five Minute Rule" and section 3.1 "The Disk Model", lines 33-39, 241-325; restated in section 6, lines 828-854.

## P19-2. The two-component LSM-tree and its rolling merge (DB3.1 LSM merge; X-148 oneil1996-lsm-tree)
- What it is: a memory-resident tree C0 takes every insert at no I/O cost; a disk-resident tree C1 (B-tree-like directory, nodes 100% full, single-page nodes packed into contiguous multi-page blocks) receives entries from C0 by a rolling merge whenever C0 nears its threshold size. A cursor circulates through equal key values of both: each step reads a C1 leaf from a buffered "emptying" block, merges in C0 entries, and writes new leaves to a "filling" block; a full filling block is written "to a new free area on disk", never over the old, so old blocks serve recovery. At the largest key the merge restarts from the smallest. Multi-page block I/O serves the merge and long range finds; single-page nodes serve exact-match finds "to minimize buffering requirements". The C0 tree need not be page-shaped: a (2-3) tree or AVL tree; entries leave C0 in a batch, not one at a time. Blocks are "totally freed up on the trailing edge of the rolling merge, so no extra I/O is involved" in reuse, unlike the Log-Structured File System, where partly freed blocks need a read and a write. Directory nodes are forced to disk when a directory block buffer fills, when the root splits, or at a checkpoint.
- Law: none stated as formula here (costs in P19-4).
- Sizes: multi-page blocks of 256 KBytes "envisioned" for nodes below the root; the root is one page (lines 111-112).
- Conditions: the C0 size is limited by the high cost of memory (line 104-105); before an entry reaches disk it is recovered from the log (lines 98-102).
- Cannot do: "a merge step is unlikely to result in a new node just as the old leaf node empties", so leftover entries and directory changes stay in buffers for a time (lines 137-140).
- Depends on: P19-8 (recovery), P19-7 (concurrency).
- Place: section 2 and 2.1, lines 79-180.

## P19-3. Finds across components, and where they can stop early (X-148 oneil1996-lsm-tree)
- What it is: a find searches C0, then C1, and in a tree of K+1 components each Ci, "in order to guarantee that all entries in the LSM-tree have been examined". It may stop early where unique values are guaranteed (e.g. distinct timestamps: complete on the first match) or where the criterion is a recent timestamp that cannot yet have migrated; entries inserted in the last tau_i seconds can be kept in Ci, so finds on recent values complete in C0, which then works as a memory buffer (e.g. indexes of short-term UNDO logs).
- Law: none stated.
- Sizes: finds in three or more components cost "typically ... one extra page I/O per disk component" (lines 438-439). In Example 3.4: two components, possibly one extra read over the B-tree's two I/Os; three components, "a few additional page reads"; buffering all directory nodes above leaf level in the three-component case brings the cost to $17,700, "still far less than the B-tree" (lines 612-620).
- Conditions: early stop needs uniqueness or a recency bound known from the way values are generated (lines 188-198).
- Cannot do: "indexed finds requiring immediate response will lose I/O efficiency in some cases" (lines 12-13); "Only finds that require immediate response remain relatively costly" (lines 70-71).
- Depends on: P19-2, P19-6.
- Place: section 2.2, lines 181-198; section 3.4, lines 612-620.

## P19-4. Insert cost against the B-tree: two batching effects (X-148 oneil1996-lsm-tree)
- What it is: a B-tree insert to a random leaf reads down De unbuffered pages and writes a dirty leaf, all random I/O; by the Five Minute Rule the leaf is not re-referenced for a second insert while buffered, so there is "no batching effect". The LSM-tree gains (a) multi-page block I/O, COST instead of COSTP, and (b) M entries from C0 merged into each C1 leaf during one read-and-write of it.
- Law: "(3.1) COSTB-ins = COSTP.(De + 1)"; "(3.2) M = (Sp/Se).(S0/(S0 + S1))"; "(3.3) COSTLSM-ins = 2.COST/M"; "(3.4) COSTLSM-ins/COSTB-ins = K1.(COST/COSTP).(1/M)", K1 = 2/(De + 1). Failure law: "if M < K1 . COST/COSTP, this could even cancel the batching effect of multi-page disk reads, so we would do better to use a normal B-tree" (lines 342-387).
- Sizes: De "typically about 2" for the Example 1.2 index (line 343); K1 about 0.67 (line 371); 16-byte entries, 250 per full 4 KB node; C0 = 1/25 of C1 gives about 10 new entries per C1 node (lines 228-230); typical S1 = 40.S0 and Sp/Se = 200 give M = 5 (line 361); product of the two ratios "nearly two orders of magnitude" (lines 373-374); Example 3.2: a ratio of 1/50 shrinks a 1 GByte index needing 10 GBytes of arms to 0.7 GBytes, and is fully realised only if the B-tree needed 35 GBytes of arms (lines 376-380). Example 1.2: 1000 inserts per second, 20 days of 8 hours, 16-byte entries: 576,000,000 entries, 9.2 GBytes, 2.3 million leaf pages, each page re-read about every 2300 s, adding 2000 I/Os per second and 50 disk arms, "doubling our disk requirements" (lines 59-64); a B-tree index raises total system cost "up to fifty percent" (line 7).
- Conditions: the B-tree formula assumes random insert positions; "insert-on-the-right" (ever-increasing keys) is "already ... quite efficiently handled by the B-tree" (lines 335-341); node splits ignored as insignificant (lines 344-345); the gain needs the index to be warm or hot as a B-tree (lines 374-375); the LSM-tree "can only reduce cost down to what is needed for disk capacity" (line 378-379).
- Cannot do: COST/COSTP "is a constant, and we can do nothing with the LSM-tree structure to have any effect on it" (line 231).
- Depends on: P19-1, P19-2.
- Place: section 3 opening and 3.2, lines 213-240, 327-387.

## P19-5. Deferred deletes, predicate deletes and long-latency finds as merge passengers (X-148 oneil1996-lsm-tree)
- What it is: a delete not found in C0 becomes a "delete node entry" placed at the key's position; it migrates out during merges and "annihilates the associated entry when it is encountered"; finds filter through delete entries, which lie in an earlier component than the entry. An update of an indexed value is a delete followed by an insert. A predicate delete (e.g. timestamps older than 20 days) drops matching entries when they become resident in the largest component during the normal merge. A long-latency find inserts a "find note entry" into C0 that collects RIDs as it migrates out, complete when it reaches the relevant region of the largest component; results wait "for the circulation period of the slowest cursor".
- Law: none stated.
- Sizes: 20-day predicate as the example (line 208).
- Conditions: operations "mergeable": inserts, deletes, updates, long-latency finds (line 329).
- Cannot do: updates that change indexed values are "unusual in any kind of applications" (line 205).
- Depends on: P19-2, P19-3.
- Place: section 2.3, lines 199-212.

## P19-6. Component sizes in a geometric progression, total cost, and how many components (X-148 oneil1996-lsm-tree)
- What it is: in a two-component tree M grows only by enlarging C0 against C1, which costs memory; a smaller C0 speeds the merge cursor, and at the limit of one entry "we would require a circulation through all multi-page blocks of C1 for each newly inserted entry". The canonical C0 size is where memory cost plus disk cost is least. Intermediate disk components (C1 ... CK-1) between C0 and CK lower the memory needed; each pair (Ci-1, Ci) runs its own asynchronous rolling merge whenever Ci-1 exceeds its threshold; an entry migrates through K merges.
- Law: Theorem 3.1: with fixed SK, R and S0, the merge I/O rate H is least when all ri = Si/Si-1 equal one r; "(3.5) S = S0 + r.S0 + r2.S0 + . . . + rK.S0"; "(3.6) H = (2R/Sp).(K . (1 + r) - 1/2)"; per-component merge I/O: reads of Ci-1 at R/Sp, reads of Ci at ri.R/Sp, writes (ri+1).R/Sp (eq. 3.7); the product of the ri is SK/S0, so r = (SK/S0)^(1/K). Theorem 3.2 (fixed total S, Lagrange multipliers): "rK-1 = rK + 1, rK-2 = rK-1 + 1/rK-1, ..." (proof omitted). Total cost "COSTtot = COSTm.S0 + max[COSTd.S1, COST.H]"; with s = COSTm.S0/(COSTd.S1) and t = 2.((R/Sp)/S1).(COST/COSTd)(COSTm/COSTd), "C ~ s + max(1, t/s)"; for t <= 1 the minimum lies on s = t (C = t + 1 < 2); for t >= 1 on s = t^(1/2), "(3.8) COSTmin = 2[(COSTm.S1)(2.COST.R/Sp)]^(1/2)": twice the geometric mean of the cost of memory for all data and the cost of disk for its merge I/O; cost goes as R^(1/2) against R for the B-tree (lines 388-571).
- Sizes: useful ri "fairly large, say 20 or more" (line 537). Example 3.3 (R = 16,000 bytes/s, 9.2 GBytes): B-tree $50,000 disk + $6,400 memory = $56,400 (70% full leaves, 180 entries per leaf, 16,000 directory pages, 64 MBytes); two-component LSM: S1 disk $9,200, H = 3700 pages/s, r = 460, C0 = 20 MBytes ($2,000), t = .22, plus 2 MBytes for merging blocks: $11,400; 460 pages read and written per C0 page merged, 3680 pages/s, 9.2 disks at 400 pages/s each, "10 times the nominal random I/O rate of 40" (lines 573-591). Example 3.4 (R x 10): B-tree $506,400, 491 of 500 GBytes unused; two-component LSM t = 2.2, $27,000 (13.5 GBytes disk, 135 MBytes memory, 4.3 GBytes unused), $27,200 with buffers, r = 68, 5450 pages/s; three-component r = 23, S0 = 17 MBytes, C1 400 MBytes, C2 9.2 GBytes, 1840 pages/s per merge, total 3680, $11,300 (lines 594-611). Adding components lowers S0 until r reaches e = 2.71... or the cold regime (lines 622-623).
- Conditions: Theorem 3.1 assumes entries are not deleted before CK, CK steady because deletes balance inserts, blocks striped across arms so minimising H minimises arm cost "in any range where disk arms rather than media capacity constitute the gating cost" (lines 446-454); s ~ formula assumes S0/S1 small (line 560); analysis counts inserts only (line 573).
- Cannot do: more components cost CPU for extra merges and memory for merge buffers "(which will actually swamp the memory cost of C0 in common cost regimes)", and immediate finds may visit every component; "three components are probably the most that will be seen in practice" (lines 624-627). Finds balanced against merge I/O, deletes before CK and retained entries are left as further work (lines 883-886).
- Depends on: P19-1, P19-4.
- Place: sections 3.3, 3.4, lines 381-627.

## P19-7. Concurrency during the rolling merge: node locks released at quantized instants (X-148 oneil1996-lsm-tree)
- What it is: three physical conflicts are mediated: a find must not read a disk node a merge is modifying; a find or insert in C0 must not touch the part a merge out to C1 is altering; the faster cursor of the merge out of Ci-1 must pass the slower cursor of the merge out of Ci without being blocked. Nodes are the lock unit: merge-updated nodes in write mode, find-read nodes in read mode; read locks are released once the leaf entries are scanned, write locks after each node merged from the larger component, which lets a long range find or a faster cursor pass. In the general case (entries retained in Ci-1) the cursor holds four nodes (inner and outer, emptying and filling), all possibly part full; locks are released "each time a node in the emptying block in the outer component has been completely depleted". The C0-to-C1 merge pre-calculates the C0 range, write-locks it in advance, deletes entries in a batch without rebalancing, and rebalances after; "one CPU should be totally dedicated to this task".
- Law: none stated.
- Sizes: none stated.
- Conditions: only "the lowest physical level of multi-level locking"; key-range locks, transactional isolation and phantoms are left to others (lines 668-670).
- Cannot do: a bypassed cursor's position "will be invalidated on its inner component, and provision must be made to reorient the cursor"; directory-level algorithms are left "for later work, after an implementation"; a formal correctness proof is left for later (lines 631-632, 689-695).
- Depends on: P19-2, P19-6.
- Place: section 4.1, lines 634-700.

## P19-8. Recovery from the transaction log and a checkpoint of the merge (X-148 oneil1996-lsm-tree)
- What it is: no special index log: the insert log records already written (all field values and the RID) are a logical base to rebuild lost C0 entries. A checkpoint at T0: finish merge steps in progress, hold new inserts, write C0 to a known disk place (inserts may then resume, merges stay deferred), flush dirty buffered nodes of disk components, write a checkpoint log with LSN0, the roots of all components, the positions of all merge cursors and the allocation state of multi-page blocks. On restart: load C0 and the merge blocks, replay logs after LSN0 into C0, restart the merges. Because merges write to new places, nothing the checkpoint points to is overwritten until a later checkpoint. Each block or directory node brought in to be emptied is assigned a new disk position at once and parent pointers corrected; directory nodes above buffered merge nodes are kept buffered so a checkpoint never waits for I/O to fix directories.
- Law: none stated.
- Sizes: about 64 pointers to correct per buffered block; checkpoints "only taken frequently enough to keep recovery time from growing beyond a few minutes", that is "a few minutes of I/O between checkpoints" (lines 738-740).
- Conditions: recovery must be built into the system recovery algorithm and may delay reclaiming History insert logs, "a minor consideration" (lines 706-708).
- Cannot do: "a possibly large pause while various disk writes take place during the checkpoint", softened by writing C0 first and resuming inserts (lines 726-729).
- Depends on: P19-2.
- Place: section 4.2, lines 701-740.

## P19-9. Continuum structures, and why deferred placement needs a guaranteed memory component (X-148 oneil1996-lsm-tree)
- What it is: a "Continuum Structure" places each new entry at once in its final key order among all present entries (B-trees and variants, SB-trees, Bounded Disorder files, extendible hashing). With random keys each insert lands on a random page of the whole index; the pages are too many to buffer economically, so an index that does not defer updates "will require at least two I/Os for each index insert". The LSM-tree's advantage rests on (1) a C0 that is guaranteed memory resident and (2) careful deferred placement so C0 does not grow without control. Structures that migrate entries between segments without guaranteeing a memory-resident first component degrade to two I/Os per insert: the Time-Split B-tree (split by key or by time, current nodes on disk, history on write-once storage); the MD/OD R-tree (a "Vacuum Cleaner Process" moves the oldest leaves to optical disk at a threshold; its simulation never went below two pages read per insert); the Differential File (overflow area merged "at some future point (not carefully specified)", Bloom filter to avoid double access); the selective deferred text index update (cache not part of the authoritative index).
- Law: Definition 5.1 (lines 753-754); "a Continuum Structure that does not defer updates will require at least two I/Os for each index insert, approximately the same as a B-tree" (lines 765-766).
- Sizes: 2.3 million pages, one insert per page about every 2,300 s at 1000 inserts/s; larger nodes (Bounded Disorder) give no advantage because reference frequency and memory cost rise together "and the two effects cancel" (lines 761-763); Differential File example: 10,000,000 records, 100 changes per hour (line 817); disk arm load reduced "as much as two orders of magnitude in certain situations" (line 773).
- Conditions: "If the assured memory residence of component C0 in the LSM-tree were not assured ... there would presumably be circumstances where the memory-resident property would deteriorate" (lines 776-778).
- Cannot do: none stated.
- Depends on: P19-1, P19-4.
- Place: section 5, lines 741-823.

## P19-10. The LSM-tree as an extended memory hierarchy, and the extensions named (X-148 oneil1996-lsm-tree)
- What it is: a B-tree with buffered directory nodes is already a hybrid of disk for most data and memory for popular data; the LSM-tree extends the hierarchy to more levels and adds merge I/O. For mergeable operations it pushes the cost of access "strongly towards that of cold data": data hot by logical insert rate is only warm by physical disk rate. Extensions: entries may hold whole records, clustering records by key, at the cost of a higher R; Escrow logs clustered first by transaction id, then re-inverted into a second LSM-tree by field id when the field is not in memory; keeping recent entries in Ci to build a time-key index with final migration to write-once storage (LHAM); offloading the LSM work to another CPU, with finds sent to it.
- Law: none stated.
- Sizes: cost figures restated: up to .04 I/Os/s/MByte cold at $1/MByte; 1 page I/O/s/MByte warm at $25/MByte; at least 4 I/Os/s/MByte hot at $100/MByte (lines 832-835); "twenty Escrow logs with a single TID" as an example (line 869).
- Conditions: the advantage holds for "applications that have a great preponderance of mergeable operations" (line 854).
- Cannot do: the distributed design "needs to be carefully thought out" (lines 890-891).
- Depends on: P19-1, P19-6.
- Place: section 6 and 6.1, lines 826-891.

# X-133. Arge 1996, "The buffer tree: a new technique for optimal I/O algorithms", BRICS RS-96-28 (arge1996-buffer-tree-brics-rs-96-28)

Copy note: the plain copy drops Theta signs and the numerator of fractions: "O( B logm n)" stands for O((1/B) log_m n), "14 m" for (1/4)m, "12 m" for (1/2)m, and "( m)" in section 7 for Theta(sqrt m). The entries below restore these only where the text's own wording fixes them, and say so.

## P19-11. The I/O model and why on-line trees are a factor B too slow for batched work (X-133 arge1996-buffer-tree-brics-rs-96-28)
- What it is: cost is counted only in I/Os, each a swap of B consecutive elements between internal and external memory; internal computation is free. Trees built for on-line use (answer each query at once, good worst case) cannot use a large internal memory; for an off-line problem only the total I/O matters, so amortized bounds and batched queries suffice.
- Law: n = N/B, m = M/B; M < N and 1 <= B <= M/2; external sorting takes Theta(n log_m n) I/Os, "log_m n = max{1, (log n)/(log m)}"; O((1/B) log_m n) per operation is the analogue of O(log2 N); a B-tree insert or delete costs O(log_B n), a range search O(log_B n + r); a B-tree as sweep structure gives O(N log_B n + r) against the optimal O(n log_m n + r), "slower than the optimal solution by a factor of B" (lines 49-67, 106-114).
- Sizes: M = 10^6 or 10^7, B = 10^3 elements; N = 10^10 to 10^12; up to D = 10^2 disks in arrays (lines 55-61); CPU speed rising 40-60% a year, disk transfer 7-10% (lines 38-39); "As B typically is on the order of thousands this factor is crucial in practice" (lines 111-112).
- Conditions: batched search means results come later and in parts; it suffices when "the sequence of operations ... does not depend on the results of the queries" (batched dynamic problems) (lines 97-100).
- Cannot do: on-line queries with immediate answers are outside the model's gains (lines 40-43, 106-108).
- Depends on: none.
- Place: sections 1, 1.1, 1.2, lines 35-124.

## P19-12. The transformation: super-nodes with buffers, lazy operations, linear-cost buffer emptying (X-133 arge1996-buffer-tree-brics-rs-96-28)
- What it is: binary nodes of an internal-memory tree are grouped into super-nodes of fan-out Theta(m), leaves into blocks, giving height O(log_m n); each super-node gets a buffer of Theta(m) blocks (leaves none). An operation is not carried down at once: a block of operations is collected, put in the root buffer, and a full buffer is pushed one level down ("buffer-emptying process"). Elements are time-stamped because one element can have several inserts and deletes in the tree; query results appear lazily during several emptyings.
- Law: "The main requirement ... is that we should be able to empty a buffer in O(m + r) I/O operations"; each block in node x's buffer holds O(height of x's subtree) credits; each update gets O((1/B) log_m n) credits, each query O((1/B) log_m n + r); "we touch each block a constant number of times on each level of the structure"; the argument holds for fan-out Theta(m^c), 0 < c <= 1; total buffers O(n/m) (lines 126-147).
- Sizes: none beyond the symbols.
- Conditions: emptying a buffer of x > m blocks must cost O(m + x) = O(x) (lines 145-146).
- Cannot do: rebalancing must be handled separately (line 143).
- Depends on: P19-11.
- Place: section 2, lines 125-147.

## P19-13. The buffer tree: an (m/4, m)-tree with a buffer per node; emptying, annihilation, rebalancing (X-133 arge1996-buffer-tree-brics-rs-96-28)
- What it is: an update becomes an element (value, time stamp, insert-or-delete flag); B of them make a block put in the root buffer; at m/2 blocks the buffer is emptied. On an internal node: load the routing elements, then repeatedly load at most m/2 blocks, sort them (an insert and delete of the same element with fitting time stamps "annihilate"), partition to children's buffers keeping at most one non-full block per buffer, then recurse into children holding more than (1/2)m blocks. Leaf buffers are emptied only after all internal ones: sort the buffer, merge with the leaves removing matches, fill out with dummy blocks if fewer blocks than leaves, or insert extra blocks one at a time and rebalance by splits; then delete dummy blocks one at a time, emptying the buffer of each node v taking part in a fuse or share first. Invariant: when a leaf buffer runs full, every node on its path to the root has an empty buffer, so rebalancing never meets buffered elements. Leaf emptying is not recursive "to prevent different rebalancing operations from interfering with each other". Write (empty all and report sorted) empties every buffer top-down.
- Law: Theorem 1: N intermixed inserts and deletes cost O(n log_m n) I/Os, amortized O((1/B) log_m n) per operation (lines 248-249); rebalance operations in K updates on an (a, b)-tree are O(K/(b/2 - a)) for b > 2a, so O(n/m) here, total rebalancing O(n) (lines 268-277); Theorem 2: emptying all buffers and reporting sorted costs O(n) (line 297); Corollary 1: sort N elements in O(n log_m n) (line 299). Delete rebalance: s = ((b/2 - a) + 1)/2, t = (b/2 - a) + s - 1 (Figure 4, line 241).
- Sizes: a = m/4, b = m (line 151); root buffer emptied at m/2 blocks (line 154); emptying a buffer of o(m) blocks still costs O(m), since it distributes to Theta(m) children (lines 169-170).
- Conditions: the first I/O sorting algorithm "that does not need all the elements to be present by the start" (lines 80-81, 301).
- Cannot do: a simpler top-down balancing works if buffers in a subtree hold under half the elements of its leaves, so rebalancing "will never propagate"; "we have not been able to make this simpler strategy work when rangesearch operations ... are allowed" (lines 303-311).
- Depends on: P19-12.
- Place: section 3, Figures 1-5, lines 148-311.

## P19-14. External priority queue: empty the leftmost path, keep the smallest in memory (X-133 arge1996-buffer-tree-brics-rs-96-28)
- What it is: the smallest element may sit in a buffer on the leftmost path, so a deletemin empties every buffer from the root to the leftmost leaf; then at least (1/4)m.B smallest elements are in the leftmost leaf's children; they are taken into internal memory and the next (1/4)m.B deletemins need no I/O; inserts and deletes are checked against them in memory.
- Law: emptying the path costs O(m log_m n) amortized (line 316); Theorem 3: N insert, delete and deletemin operations cost O(n log_m n), O((1/B) log_m n) amortized each (lines 320-321).
- Sizes: m/4 blocks of internal memory hold the minimal elements (line 322); can work with "as little as" (1/4)m^(1/c) blocks by lowering fan-out and buffer size to Theta(m^(1/c)) (lines 322-324; fraction restored from the copy's "41m1/c").
- Conditions: none stated beyond the above.
- Cannot do: none stated.
- Depends on: P19-13.
- Place: section 4, lines 312-324.

## P19-15. Time-forward processing by a priority queue: sending results forward to later nodes (X-133 arge1996-buffer-tree-brics-rs-96-28)
- What it is: a bounded fan-in circuit in external memory, topologically sorted (every edge (v, w) has v < w), is evaluated in order; when v is evaluated a copy of its result is inserted in the priority queue with priority w for every edge (v, w); the inputs of the next node are obtained by deletemins. The point is that "when one evaluates a particular vertex one has the values of its inputs in internal memory".
- Law: O(n log_m n) I/Os, from Theorem 3; the earlier technique needed "m/2 log(M/2) >= 2 log(2N/M)" (comparison sign lost in the copy), and the new one has no constraint on m; list ranking and the graph algorithms built on it lose the constraint too (lines 333-341).
- Sizes: node functions take at most M/2 inputs (line 331); N = nodes plus edges (line 333).
- Conditions: the circuit must be topologically sorted (lines 329-331).
- Cannot do: none stated.
- Depends on: P19-14.
- Place: section 4.1, lines 327-341.

## P19-16. Batched range search: query elements travel down with updates; time order representation (X-133 arge1996-buffer-tree-brics-rs-96-28)
- What it is: a range search [x1, x2] becomes a time-stamped element inserted like an update; at a node where x1 and x2 fall in different subtrees it splits once into two, and subtrees wholly inside the interval are reported. Reporting a subtree means emptying all its buffers in O(na) for its live blocks, the deleted part paid by the delete elements. A set is in "time order representation" when all deletes are older than all range searches, which are older than all inserts, each group sorted by x. Time order can be interchanged with reports: d, s, i matching gives "i is in s" and removes i and d. Lemma 1: under M elements of a buffer are put in that form with reports in O(m + r); Lemma 2: two sets in the form, S2 older, merge in O((|S1| + |S2|)/B + r) by four merges (d1 with i2, d1 with s2 keeping an "active" list of range searches on disk except the B newest, s1 with i2, then the groups); Lemma 3: all buffers of a subtree with n leaves emptied into the form in O(n + r), because "every level of the tree contains more nodes than all levels above it put together". The node's emptying separates "old" (fewer than M, all earlier) and "new" elements (just pushed from the parent); hits are accumulated and written a block at a time.
- Law: Theorem 4: N intermixed inserts, deletes and range searches cost O(n log_m n + r), r.B the number reported (lines 558-559); removing all delete elements costs O(n) extra, "adding O(1/B)" to a delete (lines 362-364); Corollary 2: orthogonal line segment intersection in O(n log_m n + r) (line 607), optimal by the Omega(N log2 N + R) comparison bound (lines 608-609).
- Sizes: none beyond the symbols.
- Conditions: "we only try to delete elements from a buffer tree which were previously inserted", natural in a batched dynamic setting (lines 368-369); buffers below an emptying node are non-full because emptying is top-down (line 523).
- Cannot do: answers are batched: "we will not immediately get the result of a search operation" and parts come at different times (lines 97-98).
- Depends on: P19-13.
- Place: section 5, Figures 6-8, lines 344-609.

## P19-17. External segment tree: multislab lists, and a delete time given at insert (X-133 arge1996-buffer-tree-brics-rs-96-28)
- What it is: grouping nodes into super-nodes fails here because a segment sits in O(log2 N) nodes; instead a perfectly balanced base tree of branching factor sqrt(m) (figure: "sqrt m nodes") over the endpoints; each node has a buffer and a list per "multislab" (contiguous range of its slabs); a segment spanning whole slabs (long) is stored in the list of the largest multislab it spans, its ends passed down as at most two synthetic short segments; short segments go down; a segment is stored in at most two lists per level. Deletes are replaced by a delete time given at insert; stabbing queries are elements in the buffers; emptying stores long segments, reports stabbings while removing expired segments, then distributes.
- Law: base tree built in O(n) from sorted endpoints (lines 666-668); Theorem 5: N inserts and stabbing queries in O(n log_m n + r) (lines 672-673); emptying uses O(m) per memory load because the multislab lists number O(m); each segment carries O(1/B) credits for its own deletion; final emptying bounded by O(n log_m n + r) since lists holding segments are at most O(n log_m n) (lines 688-770). Corollaries 3, 4: batched range searching and pairwise rectangle intersection in O(n log_m n + r) (lines 783-787).
- Sizes: the number of multislabs per node is printed "m/2 - m/2" with its radicals lost (lines 624, 626), O(m) in the proof (line 691); at most one block of segments per leaf (line 630).
- Conditions: endpoints known in advance and distinct, m divides n (line 623, 663); "our structure can only be used to solve batched dynamic problems" (lines 663-665).
- Cannot do: no delete operation (line 662).
- Depends on: P19-12.
- Place: section 6, Figures 9-10, lines 610-789.

## P19-18. Parallel disks: three paradigms and a lower fan-out to distribute evenly (X-133 arge1996-buffer-tree-brics-rs-96-28)
- What it is: disk striping moves D heads together and acts as one disk with block size DB; it is "often the method of choice in practice" but not optimal for large D. The structures use only distribution, merging and sorting; merging and sorting have D-disk optimal forms, and optimal distribution exists only when done O(sqrt m)-wise, so buffer tree fan-out and buffer size go to Theta(sqrt m), and the segment tree's fan-out to m^(1/4), which "does not change the asymptotic I/O bounds" and lowers the number of multislab lists (the copy reads "decreases the number of multislab lists to m", radical lost). Footnote: the leaf sort could be avoided by distributing in sorted order.
- Law: striped sorting O(n/D log_(m/D) n) against optimal O(n/D log_m n), "a linear speedup in the number of disk" (lines 797-798); assumption "4DB <= M - M^(1/2+beta) for some 0 < beta < 1/2" (signs lost in the copy; lines 799, 815-816).
- Sizes: none beyond the symbols.
- Conditions: the assumption above is called "non-restrictive in practice" (line 799).
- Cannot do: striping "does not in theory achieve asymptotic optimality when D is very large" (line 793).
- Depends on: P19-13, P19-17.
- Place: section 7, lines 790-816; conclusion lines 817-827 (structures not yet implemented; "small constants" believed, not measured).

# X-138. Comer 1979, "The ubiquitous B-tree", ACM Computing Surveys 11(2) (comer1979-ubiquitous-btree)

Copy note: a scan with an OCR layer; the figures and Table I are garbled, formulas partly (e.g. "1/~full", "lOqd"). Values below are those the copy lets one read; doubtful ones are marked.

## P19-19. An index over a file, and the count of secondary-storage accesses as the cost (X-138 comer1979-ubiquitous-btree)
- What it is: an index, like labels on drawers and folders, directs the searcher to the small part of a file holding the item; a large index gets its own index, and so on, giving a hierarchy. Keys are unique, too many to hold in main memory, and ordered. Operations: insert, delete, find, next (sequential in key order). Because devices transfer a fixed amount per read, total time is "linearly related to the number of reads", so the number of secondary-storage accesses is the cost measure; less important: processing time in memory, storage utilization, index-to-data space ratio.
- Law: none stated beyond the above.
- Sizes: none stated.
- Conditions: "no single scheme can be optimum for all applications" (line 52); natural hierarchies (last names) "do not always produce the best performance" (lines 32, 50).
- Cannot do: none stated.
- Depends on: none.
- Place: Introduction, "Operations on a File", lines 10-99.

## P19-20. The B-tree of order d: balance kept by split, redistribution and concatenation on one path (X-138 comer1979-ubiquitous-btree)
- What it is: each node holds between d and 2d keys and up to 2d + 1 pointers (root may hold fewer), so each node is at least half full; all leaves at the same depth. Insert: find the leaf, insert; a full node of 2d + 1 keys splits, the smallest d to one node, the largest d to another, the middle promoted to the parent as separator; splits may propagate; "a B-tree only increases in height because of a split at the root". Delete: a non-leaf key is swapped with the next key in order (leftmost leaf of the right subtree); a leaf below d keys underflows; rather than borrow one key, the keys of two neighbours are divided evenly ("lowering the cost of successive deletions from the same node"); with fewer than 2d keys between them the two are concatenated with the separator, which may propagate upward; concatenating the root's children lowers the height by one. Balancing "restricts changes in the tree to a single path from a leaf to the root, so it cannot introduce 'runaway' overhead", and uses extra storage to lower balancing cost.
- Law: a find "never visits more than 1 + log_d n nodes" (line 157); redistribution needs at least 2d keys between the two neighbours, else concatenation (line 232).
- Sizes: example of order 2: 2 to 4 keys per node (lines 169-170, 212).
- Conditions: redistribution "requires at least two accesses to secondary storage" (line 230).
- Cannot do: none stated.
- Depends on: P19-19.
- Place: section 1, lines 101-283.

## P19-21. Cost of find, insert, delete and next, and what limits node size (X-138 comer1979-ubiquitous-btree)
- What it is: with at least d descendants per non-root node the height grows as the logarithm of the file size; insert and delete may climb back up and "at most" double the cost. A larger branch factor lowers all costs, but hardware bounds the data per access, the hidden constant grows with the transfer size, and track size must be fitted, so "optimum node size depends critically on the characteristics of the system and the devices". Sequential processing in a plain B-tree is poor: a preorder walk must stack h = log_d(n + 1) nodes in memory, and a next may need a path of several nodes (smallest key needs log_d n accesses).
- Law: nodes at depths 0, 1, 2, ... at least 2, 2d, 2d^2, ...; "2d^h <= n + 1", so "h <= log_d((n + 1)/2)" (lines 289-311, symbols partly garbled); insert and delete proportional to log_d n in the worst case (line 380); in the decision-tree (comparison) model no asymptotically faster retrieval exists, though the model rules out hashing (lines 316-317, 377).
- Sizes: "A B-tree of order 50 which indexes a file of one million records can be searched with only 4 disk accesses in the worst case"; simple techniques lower it to 3, the average less (lines 314-315). Table I (worst-case nodes retrieved; columns 10^3 to 10^7 records), as far as the garbled copy can be read: node size 10: 3, 4, 5, 6, 7 (one stray mark); 50: 2, 3, 3, 4, 4; 100: 2, 2, 3, 3, 4; 150: 2, 2, 3, 3, 4 (lines 327-375).
- Conditions: Bayer and McCreight's node-size guidelines rest on rotational delay, transfer rate and key size, and "Their experiments verify that the model's optimal values perform well in practice" (lines 385-387).
- Cannot do: the text gives no node-size numbers of its own (lines 381-387).
- Depends on: P19-20.
- Place: section 2, lines 284-394.

## P19-22. Delayed splitting: redistribution on overflow, and the B*-tree at two-thirds full (X-138 comer1979-ubiquitous-btree)
- What it is: as underflow is met by redistribution, overflow can be met by moving keys into a neighbour, splitting only when two neighbours fill. Knuth's B*-tree: every node at least 2/3 full; insertion redistributes locally until 2 siblings are full, then divides the 2 into 3, each 2/3 full. Higher utilization also lowers the height and so speeds search.
- Law: utilization "at least 66%" (line 437).
- Sizes: 2/3 against 1/2 full (line 435).
- Conditions: "requiring only moderate adjustment of the maintenance algorithms" (line 437).
- Cannot do: "Perhaps the most misused term in B-tree literature is B*-tree" (the name is also used for the B+-tree) (lines 435, 439-440).
- Depends on: P19-20.
- Place: section 3 opening and "B*-Trees", lines 395-414, 434-440.

## P19-23. Searching inside a node, and estimating the leaf to drop index levels (X-138 comer1979-ubiquitous-btree)
- What it is: once a node is read, the descendant pointer can be found by binary search instead of linear lookup; binary search for large nodes, sequential for small; any internal search technique may be used (Maruyama and Smith's "square root search"). Ghosh and Senko's interpolation: eliminate some index levels just above the leaves; the search ends with several candidate leaves and picks one by an "estimate" from the key value and the key distribution, falling back to a sequential search when wrong; "Although some estimates might miss, the method would pay off on the average". Knuth's varying order per depth (no pointers in leaves, a different shape for the seldom-full root).
- Law: none stated.
- Sizes: none stated.
- Conditions: varying order's "Maintenance costs ... seem rather high compared to the benefits, especially since secondary storage is both inexpensive and well suited to fixed length nodes" (lines 424-432).
- Cannot do: none stated.
- Depends on: P19-20.
- Place: section 3, lines 415-432.

## P19-24. The B+-tree: an index part and a linked sequence set (X-138 comer1979-ubiquitous-btree)
- What it is: all keys sit in the leaves; the upper levels, a B-tree, are only "a roadmap"; leaves are linked left to right as the "sequence set". Index and leaf nodes may differ in format and size. A find always continues to a leaf (on an equal index key it follows the nearest right pointer). A leaf split promotes a copy of the key and keeps the key in the right leaf. A delete removes the key from its leaf only; while the leaf stays at least half full the index is unchanged, and a deleted key's copy still serves as a separator.
- Law: next costs "at most 1 access"; in a sequential pass "no node will be accessed more than once, so space for only 1 node need be available in main memory" (lines 462-464); logarithmic cost by key kept.
- Sizes: none stated.
- Conditions: underflow still needs redistribution or concatenation, which may change index values (line 457).
- Cannot do: none stated.
- Depends on: P19-20, P19-21.
- Place: "B+-Trees", lines 442-464, Figures 13-14.

## P19-25. Prefix B+-tree: the shortest separator that still divides (DB-9 node summaries, prefix and suffix truncation; X-138 comer1979-ubiquitous-btree)
- What it is: since the index only guides, a separator need not be a real key: between "computer" and "electronic" any of "elec", "e" or "d" serves; the shortest is used. Shorter separators put more keys per node, raise the branching factor, lower the height, so they "decrease access time as well as save space". The rule: the shortest unique prefix of the key against its neighbour. Where that saves nothing ("programmer" / "programmers"), Bayer and Unterauer scan "a small neighborhood of keys to obtain a good pair for the separation"; uneven nodes from this do "not affect the overall costs".
- Law: none stated beyond the rule.
- Sizes: none stated.
- Conditions: keys that are character strings (line 467).
- Cannot do: the prefix rule "does not perform well" when a key is a prefix-extension of its neighbour (lines 508-510).
- Depends on: P19-24.
- Place: "Prefix B+-Trees", lines 465-511, Figure 15.

## P19-26. Virtual B-trees: one node per page under demand paging, LRU keeps the top levels in memory (X-138 comer1979-ubiquitous-btree)
- What it is: each node is mapped to one page of virtual memory; the program treats the tree as in memory and the paging hardware brings in missing nodes. Under LRU replacement "the most active nodes are those close to the root; these tend to stay in memory"; Bayer and McCreight and Knuth suggest LRU for B-tree nodes even without paging hardware; "At least, the root should remain in main memory since it is accessed for each search". Advantages: fast hardware transfers, memory protection isolating users, frequently used parts kept in memory. Security outside the system needs encipherment, of "relatively high cost unless implemented via hardware", with minor changes to maintenance if done "on the fly" (lines 625-629).
- Law: none stated.
- Sizes: none stated.
- Conditions: careful allocation so a node maps to exactly one page (line 518).
- Cannot do: none stated.
- Depends on: P19-20.
- Place: "Virtual B-Trees", lines 512-526; "Security", lines 625-629.

## P19-27. Compressing keys and pointers, and variable-length entries (X-138 comer1979-ubiquitous-btree)
- What it is: pointers stored as base plus displacement (base once per node, an offset per pointer), suited to virtual B-trees with large addresses; keys or separators compressed by standard redundancy removal, front (prefix) and rear (suffix). Both raise node capacity and lower retrieval cost, traded against CPU time to search a read node: "complicated compression algorithms may not always be cost effective". Variable-length entries (from the data or from compression): McCreight shows "promoting shorter keys during an insertion produces a tree with better storage utilization and faster access times".
- Law: none stated.
- Sizes: none stated.
- Conditions: see the CPU trade above (lines 557-559).
- Cannot do: none stated.
- Depends on: P19-25.
- Place: "Compression", "Variable Length Entries", lines 527-563, Figure 16.

## P19-28. Small-node forms and theoretical results: binary B-trees, 2-3 trees, expected utilization, fingers, top-down splitting (X-138 comer1979-ubiquitous-btree)
- What it is: the Binary B-tree is a B-tree of order 1 in linked form, a right pointer meaning sibling or descendant by one bit; logarithmic cost holds if never two sibling links in a row (rotations); the symmetric form contains AVL trees. A 2-3 tree is a B-tree of order 1: "impractical for external storage, but quite appropriate for an internal data structure"; optimal 2-3 trees are built in linear time from sorted keys (extends to any order). Guibas et al.: fingers pointing at localities of interest, moved as activity moves. Guibas and Sedgewick: "no upward splitting is ever required" if nearly full nodes are split on the way down.
- Law: binary B-tree: log n steps, the rightmost path needs "twice as many nodes to be accessed as the leftmost" (line 575); expected storage utilization of B-trees from uniform random keys "ln 2", about 69% (Yao, lines 589-591); an item within p locations of a finger is updated in log_d p time (line 592).
- Sizes: 69% (line 591).
- Conditions: Yao's result assumes uniformly distributed keys (line 589).
- Cannot do: top-down splitting costs "a slight decrease in storage utilization and a corresponding increase in access time" (lines 623-624).
- Depends on: P19-20.
- Place: "Binary B-Trees", "2-3 Trees and Theoretical Results", lines 564-595.

## P19-29. Concurrent access: lock coupling for readers, reservations for updaters (X-138 comer1979-ubiquitous-btree)
- What it is: finds go top-down, inserts and deletes need bottom-up access, so processes can interfere. Giving one process the whole tree "diminish[es] the advantages of B-trees" (Held and Stonebraker). Bayer and Schkolnick: a reader locks a node once read and releases the ancestor on moving down, so "readers lock at most two nodes at any time". An updater leaves a reservation on each node it passes (readable, not reservable twice), converts reservations to absolute locks top-down where its change will propagate, cancels the rest, changes only locked nodes, then releases. Reserving a whole path blocks other updaters, while most updates touch only levels near a leaf, and reserving too few may force a restart from the root; a parameterized generalized protocol trades the two. With top-down splitting "only one pair of nodes will ever be locked at a given time".
- Law: none stated.
- Sizes: two nodes per reader (line 606).
- Conditions: locking protocols "enforced by a supervisor process" (line 604).
- Cannot do: none stated.
- Depends on: P19-20, P19-28.
- Place: section 4, lines 596-624.

## P19-30. VSAM: a B+-tree access method fitted to the device, with its own catalog in the same format (X-138 comer1979-ubiquitous-btree)
- What it is: index and sequence set as a B+-tree; leaves ("control intervals") hold the data records and are the unit of one I/O; the control intervals under one sequence-set node ("control area") must fit on one disk cylinder, and the sequence-set node is put on the same cylinder and replicated around one track to cut seek and rotational latency; pointers base/displacement, keys compressed both ways, index records replicable, index on a separate device for concurrent index and data access, index optionally a virtual B-tree. One data format throughout: the master catalog of all VSAM files is itself a VSAM file holding an entry for itself; to avoid contention on it, users define local catalogs entered in the master, so later references skip the master: a multilevel tree-structured catalog. Entry-sequenced files need no index. At load the user chooses free space: 100% full nodes make the first inserts expensive, 50% wastes storage for a stable file.
- Law: none stated.
- Sizes: guaranteed 50% storage utilization; no periodic reorganization (line 634, 712-713).
- Conditions: control interval size bounded by the largest hardware transfer (lines 639-641).
- Cannot do: "the reader is warned that we have only given a quick overview" (line 685).
- Depends on: P19-24, P19-27.
- Place: section 5 and Summary, lines 630-721, Figures 18-21.

# X-144. Guttman 1984, "R-trees: a dynamic index structure for spatial searching", SIGMOD (guttman1984-rtrees)

Copy note: a scan with a poor OCR layer ("mdex" for index, "1s" for is); the text is readable, the formulas of section 2 and all figures are garbled. Figure values below are only those printed in the running text.

## P19-31. Why one-dimensional and point indexes do not serve objects of non-zero size (X-144 guttman1984-rtrees)
- What it is: spatial objects cover regions in several dimensions; the common query is all objects in an area. Hash tables need exact matches, but a range search is required; B-trees and ISAM order keys in one dimension. Cell methods fix cell boundaries in advance, so are "not good for dynamic structures"; quad trees and k-d trees "do not take paging of secondary memory into account"; K-D-B trees are paged "but are useful only for point data"; index intervals "cannot be used in multiple dimensions"; corner stitching assumes homogeneous primary memory and is not efficient for random searches in very large collections; grid files map each object to a point in a higher-dimensional space.
- Law: none stated.
- Sizes: example query: all counties with land within 20 miles of a point (line 13).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: section 1, lines 11-66.

## P19-32. The R-tree: a height-balanced tree of bounding rectangles (X-144 guttman1984-rtrees)
- What it is: leaves hold (I, tuple-identifier), I the n-dimensional bounding box of the object (closed intervals per dimension, an endpoint may be infinite); non-leaf entries hold (I, child-pointer), I the smallest rectangle covering all rectangles in the child. Nodes are disk pages; inserts and deletes interleave with searches, "no periodic reorganization". Properties: every leaf and non-leaf node holds between m and M entries unless it is the root; I is the smallest containing rectangle; the root has at least two children unless a leaf; all leaves on the same level. Rectangles of siblings may overlap.
- Law: m <= M/2 (line 99, garbled "ml- 2"); height of a tree of N records "at most" log_m N - 1 rounded up, maximum nodes a sum of N/m^i terms plus 1 (lines 135-140, garbled); "Worst-case space utilization for all nodes except the root is m/M" (lines 140-143).
- Sizes: "If nodes have more than 3 or 4 entries the tree is very wide, and almost all the space is used for leaf nodes containing index records" (line 144).
- Conditions: nodes "tend to have more than m entries", lowering height and raising utilization (lines 143-144).
- Cannot do: none stated here (see P19-33).
- Depends on: none.
- Place: section 2, lines 67-145.

## P19-33. Search may descend several subtrees, so no worst-case guarantee (X-144 guttman1984-rtrees)
- What it is: from the root, every entry whose rectangle overlaps the search rectangle S is followed; at a leaf every overlapping entry qualifies. Other searches (objects wholly inside an area, objects containing an area, range deletion) are "straightforward variations"; a search for a known entry is FindLeaf.
- Law: Algorithm Search, steps S1-S2 (lines 207-211).
- Sizes: none stated.
- Conditions: "with most kinds of data the update algorithms will maintain the tree in a form that allows the search algorithm to eliminate irrelevant regions of the indexed space" (lines 150-152).
- Cannot do: "more than one subtree under a node visited may need to be searched, hence it is not possible to guarantee good worst-case performance" (lines 150-151).
- Depends on: P19-32.
- Place: section 3.1, lines 147-211; section 3.4, lines 301-305.

## P19-34. Insertion: choose the subtree needing least enlargement, adjust covering rectangles upward (X-144 guttman1984-rtrees)
- What it is: ChooseLeaf descends from the root taking at each node the entry whose rectangle "needs least enlargement to include" the new one, ties to the smallest area; the entry is installed or the leaf split (SplitNode); AdjustTree climbs to the root tightening each parent's covering rectangle and adding an entry for a split partner, splitting the parent when full; a root split makes a new root. The least-enlargement rule is the same criterion as the split's least total area.
- Law: Algorithms Insert I1-I4, ChooseLeaf CL1-CL4, AdjustTree AT1-AT5 (lines 218-259).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P19-32, P19-36.
- Place: section 3.2, lines 213-265; section 3.5, lines 341-342.

## P19-35. Deletion by condensing and re-inserting orphans; update as delete and re-insert (X-144 guttman1984-rtrees)
- What it is: FindLeaf may follow several overlapping subtrees to the leaf holding the entry; after removal CondenseTree climbs: a node with fewer than m entries is removed from its parent and set aside, covering rectangles shrink where possible; all entries of removed nodes are re-inserted, those of higher-level nodes at their own level so leaves stay on one level; a root with one child is replaced by it. Re-insertion was chosen over B-tree-style merging (merge with the sibling whose area grows least, or distribute among siblings, both of which can split nodes) because it reuses Insert, the pages needed "usually will be the same ones visited during the preceding search", and "reinsertion incrementally refines the spatial structure of the tree, and prevents gradual deterioration that might occur if each entry were located permanently under the same parent node". An update that changes a rectangle is delete, update, re-insert.
- Law: Algorithms Delete D1-D4, FindLeaf FL1-FL2, CondenseTree CT1-CT6 (lines 268-293).
- Sizes: none stated.
- Conditions: stricter fill makes nodes under-full more often and with more entries, and re-insertion "sometimes causes nodes to split" (lines 485-487).
- Cannot do: "there is no adjacency in the B-tree sense" (line 295).
- Depends on: P19-34.
- Place: sections 3.3-3.4, lines 267-305.

## P19-36. Node splitting: minimise the total area of the two covering rectangles; exhaustive, quadratic and linear forms (X-144 guttman1984-rtrees)
- What it is: M + 1 entries are divided so that it is "as unlikely as possible that both new nodes will need to be examined on subsequent searches", i.e. the total area of the two covering rectangles is minimised. Exhaustive: every grouping. Quadratic: PickSeeds takes the pair that would waste most area together; PickNext repeatedly takes the entry with the greatest difference between the enlargements of the two groups and adds it to the group needing least enlargement (ties: smaller area, then fewer entries); when one group needs all the rest to reach m, they are assigned. Linear: LinearPickSeeds takes, along each dimension, the entry with the highest low side and the one with the lowest high side, normalises their separation by the width of the whole set, picks the most extreme pair; PickNext takes any remaining entry.
- Law: exhaustive: "approximately 2^(M-1)" groupings (line 356, garbled); quadratic seeds: "d = area(J) - area(E1 I) - area(E2 I)" (line 394); quadratic cost "quadratic in M and linear in the number of dimensions"; linear "linear in M and in the number of dimensions" (lines 379, 418).
- Sizes: "a reasonable value of M is 50": a 2-D rectangle as four 4-byte numbers plus a 4-byte pointer = 20 bytes per entry, a 1024-byte page about 50 entries (line 376, footnote line 391).
- Conditions: the exhaustive form "was too slow to use with large node sizes" (lines 376-377).
- Cannot do: the quadratic form "is not guaranteed to find one with the smallest area possible" (line 379).
- Depends on: P19-32.
- Place: section 3.5, lines 307-437, Figure 3.1.

## P19-37. Measured costs: page size, fill requirement and split algorithm (X-144 guttman1984-rtrees)
- What it is: tests in C on a Vax 11/780 to check practicality, choose M and m, and compare split algorithms, on two-dimensional VLSI layout data (RISC-II): build by inserts, time inserts of the last 10%, run 100 random searches each retrieving about 5% of the data, then delete every tenth record.
- Law: none stated (measurements).
- Sizes: page sizes 128, 256, 512, 1024, 2048 bytes with M = 6, (12, 25 not legible), 50, 102 (lines 447-469); m tested at M/2, M/3 and 2 (line 472); cell CENTRAL 1057 rectangles; size series 1057, 2236 (2238 in the text), 3295, 4559 rectangles (lines 478, 592-594). Exhaustive split cost "increases exponentially with page size"; linear fastest, its CPU time "hardly increased with page size", so splitting is a small part of insert cost (lines 479-484); delete cost "strongly affected by the minimum node fill requirement" (line 485); search "very insensitive" to split algorithm and fill: exhaustive slightly better, "most combinations ... within 10% of the best" (lines 552-553); least dense index about 50% more space than the most dense; 1/2-full and 1/3-full within 15% (line 555); series with 1024-byte pages (M = 50), linear m = 2 and quadratic m = M/3: two levels at 1057 records, three above; quadratic insert cost nearly constant except a lump where height grows; deletes: linear no splits, quadratic 1 to 6 splits (lines 600-608); "insert and delete cost is independent of tree width but is affected by tree height"; searches retrieving 3% to 6%: CPU per qualifying record "less than 150 microseconds" (lines 618-644); space about 40 bytes per item for Linear-2, 33 for Quadratic-1/3, against 20 bytes per index record alone (lines 646-648).
- Conditions: "Because the samples were composed in different ways using varying data, performance results do not scale perfectly" (lines 598-599); delete curves rough because node eliminations "occur randomly and infrequently" (line 487).
- Cannot do: only two-dimensional data tested (line 472); conclusions: 1024-byte pages give good M; "The linear node-split algorithm proved to be as good as more expensive techniques"; smaller nodes should serve as a main-memory index (lines 736-741).
- Depends on: P19-36.
- Place: sections 4 and 5, lines 441-741, Figures 4.1-4.10.

# X-142. Duke CPS 216 indexing notes part II, 2003 (duke-cps216-index-notes-part2)

Copy note: lecture slides; the plain copy holds the slide text (bullets, no diagrams), 214 lines. Its R-tree insert and split slides (lines 12-118) restate Guttman (P19-34, P19-36) and add only that a split "could propagate all the way up to the root" (line 101); not entered again.

## P19-38. R*-tree: other split criteria and forced re-insertion (X-142 duke-cps216-index-notes-part2)
- What it is: the R-tree "always tries to minimize the area of bounding boxes", and its quadratic split "encourages small seeds and possibly long and narrow bounding boxes". The R*-tree (Beckmann et al., SIGMOD 1990) adds criteria: minimise overlap between bounding boxes, minimise the margin (perimeter) of a box; and forced reinserts: "When a node overflows, reinsert 'outer' entries", which "may be picked up by other nodes, thus saving a split".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P19-36.
- Place: slide 8, lines 119-128.

## P19-39. R+-tree: no overlap in inner nodes, paid for by multi-path insertion and duplicates (X-142 duke-cps216-index-notes-part2)
- What it is: in an R-tree "Regions may overlap" so "Search may go down many paths". In the R+-tree (Sellis et al., VLDB 1987) regions in non-leaf nodes do not overlap and "Search only goes down one path", "But an insertion must now go down many paths!": R is inserted into every leaf whose box overlaps it, giving "Duplicate items in leaves, resulting in a bigger tree".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: see the costs above.
- Depends on: P19-33.
- Place: slide 9, lines 130-137; the lookup problem, slide 4, lines 35-55.

## P19-40. GiST: one balanced tree of (predicate, pointer) pairs, specialised by four methods (X-142 duke-cps216-index-notes-part2)
- What it is: specialised index trees repeat code ("most trees are very similar") and their "Concurrency control and recovery [are] especially tricky to get right"; extensible B- and R-trees allow only a user compare() function. GiST: a balanced tree of (p, ptr) pairs, p a key predicate holding for all objects below ptr; the user defines only the predicates, through Consistent(entry, query) ("true if an object satisfying query might be found under entry"), Union(entries) (a predicate holding for all below), Penalty(entry1, entry2) (cost of inserting entry2 under entry1), PickSplit(M+1 entries) into two sets each of at least kM; concurrency control and recovery are built in. Search follows every pointer where Consistent is true; Insert descends along the least increase in Penalty, splits by PickSplit if the leaf is full, propagates with Union; Delete propagates with Union, and on underflow borrows or coalesces B-tree style if keys are ordered, otherwise re-inserts the node's entries and deletes the node.
- Law: every node between kM and M entries, "k must be no more than 1/2" (the copy has a lost glyph; line 155), root at least two children, all leaves on one level (lines 152-156).
- Sizes: none stated.
- Conditions: ordered keys also need a Compare(entry, entry) (line 189).
- Cannot do: none stated.
- Depends on: none in this text; generalises P19-20, P19-32.
- Place: slides 11-14, lines 143-178.

## P19-41. GiST instances and key compression, lossless or lossy (X-142 duke-cps216-index-notes-part2)
- What it is: over integers (B+-tree), keys are ranges [x, y): Consistent(entry, [a, b)) is "x < b and y > a"; Union is [min xi, max yi); Penalty "max(y2 - y1, 0) + max(x1 - x2, 0), except boundary cases"; PickSplit sorts and splits evenly. Without compression a range would be stored per key, so Compress keeps x, Decompress restores [x, y) from the next entry's start: "This compression is lossless: Decompress(Compress(e)) = e". Over boxes (R-tree) the same four methods on boxes. Over sets (RD-tree): Consistent tests intersection; Compress/Decompress by "bloomfilters, rangesets, etc.", where Decompress(Compress(set)) may not equal the set.
- Law: the formulas quoted above (lines 181-199).
- Sizes: none stated.
- Conditions: the B+-tree compression assumes "next entry starts with y, except boundary cases" (lines 196-198).
- Cannot do: lossy compression for sets (line 209; the relation sign is lost in the copy, shown "?").
- Depends on: P19-40.
- Place: slides 15-18, lines 180-209.

# X-143. Freiburg, Systems Infrastructure for Data Science, lecture 3 "Multidimensional indexing", WS 2012/13 (freiburg-infosys-multidim-indexing)

Copy note: lecture slides, text only; the figures (search and split examples, balanced k-d construction) carry no text.

## P19-42. Kinds of spatial data and query, and which applications use which (X-143 freiburg-infosys-multidim-indexing)
- What it is: point data (no area: raster pixels, feature vectors from images, text, time series) and region data (extent with location and boundary, stored as "vector data" approximations: line segments, polygons). Three query types: spatial range (all regions overlapping or contained in a range), k-nearest-neighbour ("Results must be ordered by proximity"), spatial join (condition on regions and proximity, often self-joins, "expensive to evaluate", more so with region data). A relation with k fields is a set of k-dimensional points. GIS: 2- and 3-dimensional data, all query types; CAD/CAM: point and range data, range and join queries most common; multimedia: high-dimensional feature vectors, nearest-neighbour queries most common.
- Law: none stated.
- Sizes: examples: salaries $50K-$60K and ages 40-50; cities within 100 km; 10 nearest cities; pairs of cities within 200 km (lines 76-103).
- Conditions: none stated.
- Cannot do: of the two dozen structures listed (quad tree 1974 to A-tree 2000), "none of these is a 'fits all' solution" (lines 129-137).
- Depends on: none.
- Place: slides 3-12, lines 6-137.

## P19-43. One-dimensional indexes asked a multi-dimensional question: index intersection and the composite key's asymmetry (X-143 freiburg-infosys-multidim-indexing)
- What it is: two B+-trees, one per attribute, can scan only one at a time, "both of them produce many false hits"; index intersection scans both for rids and intersects the lists, "(expensive!)" (IBM DB2 IXAND). A composite key <age, sal> "linearize[s] the 2-dimensional space": the major attribute dominates; the second can still discard non-qualifying tuples before fetching data pages. Query cases: age < 12, the B+-tree beats a multi-dimensional index; sal < 20, the B+-tree cannot be used; age < 12 AND sal < 20, it uses only age and "performs badly if most tuples satisfy age < 12"; "If almost all data entries are to be retrieved in age order, then the multi-dim spatial index is likely to be slower". Wanted: an index symmetric in its dimensions, clustering by "nearness", dynamic under updates, useful for the queries; "Keeping track of entries and maintaining a balanced index structure presents a challenge".
- Law: none stated.
- Sizes: example entries <11, 80>, <12, 10>, <12, 20>, <13, 70> (lines 193-250).
- Conditions: as in the query cases above.
- Cannot do: "B+-trees can answer one-dimensional queries only" (line 281).
- Depends on: P19-42.
- Place: slides 13-18, lines 145-284.

## P19-44. Point quad tree: each point splits space into 2^k regions; shape follows insertion order (X-143 freiburg-infosys-multidim-indexing)
- What it is: a 2^k-ary tree; each point partitions its region into 2^k disjoint regions, each pointing to a refining node or null. Insertion traverses as a search to a null partition and puts there a node partitioned by the new point; range queries may follow several children. Symmetric in all dimensions; answers point and region queries.
- Law: none stated.
- Sizes: k = 2 example (line 292).
- Conditions: none stated.
- Cannot do: "this procedure does not keep the tree balanced"; shape depends on insertion order and "in the worst case degenerates into a linked list"; null pointers "space inefficient (particularly for large k)"; only point data; "designed for main memory" (lines 320, 349-354).
- Depends on: none.
- Place: slides 19-24, lines 292-354.

## P19-45. k-d tree and K-D-B tree: one dimension per level, then pages; region-page splits cascade downward (X-143 freiburg-infosys-multidim-indexing)
- What it is: the k-d tree keeps the tree binary, partitioning at level l along a discriminator dimension d_l, "Typically: round robin"; it keeps the quad tree's good properties with better space use; a balanced k-d tree can be built for a given point set, or re-built to rebalance ("For a limited number of points and in-memory processing, this may be sufficient"). The K-D-B tree makes each node a page, organised inside like a k-d tree; search recurses into every region of a page that intersects the query; insert adds an entry if room, else splits, kept balanced like a B+-tree. Point-page split: choose a dimension i and coordinate x_i so neither side is overfull, move points by p_i < x_i or >= x_i, replace the parent's entry with two, which may overflow the parent. Region-page split: regions crossing the split line must be split too, "This can cause a recursive splitting downward in the tree".
- Law: none stated.
- Sizes: none stated.
- Conditions: partitions are always rectangular and never intersect (lines 475-476).
- Cannot do: no region data, and "K-D-B Trees (like k-d trees) won't handle deletes dynamically", because of those two partition rules (lines 472-476).
- Depends on: P19-44.
- Place: slides 25-34, lines 362-476.

## P19-46. R-tree as taught here, with the forced-reinsert share and the cost of deletion (P19-32 to P19-38 named; X-143 freiburg-infosys-multidim-indexing)
- What it is: the R-tree drops the disjointness requirement; nodes hold <region, pageID> or <region, rid> with the minimum bounding rectangle; between d and 2d entries except the root; point and region data; search may descend several children ("in contrast, a B+-tree equality search goes to just one leaf"). Insert: choose a leaf minimising enlargement, split a full node evenly, splits may reach the root, adjust ancestor regions. Delete: an underflowing node (fewer than d) is deleted whole and its entries re-inserted, which "may lead to a recursive deletion of n's parent", so "Deletion, therefore, is a rather expensive task in an R-tree". R*-tree: on overflow, instead of splitting, "Remove some (say, 30% of the) entries and reinsert them", possibly avoiding a split; it minimises box perimeters rather than areas during insertion. R+-tree: insert into several leaves, single search path "at cost of redundancy".
- Law: none stated.
- Sizes: forced reinsert of "say, 30%" of the entries (line 563).
- Conditions: exhaustive split search "is infeasible" (line 538).
- Cannot do: see the deletion cost above.
- Depends on: P19-45.
- Place: slides 35-42, lines 484-571.

## P19-47. The curse of dimensionality: past about a dozen dimensions trees lose to a scan (X-143 freiburg-infosys-multidim-indexing)
- What it is: high-dimensional data are usually sparse points (feature vectors) queried by nearest neighbour. As dimensionality grows, contrast (ratio of nearest to farthest distances) usually decreases, so "'nearest neighbor' is not meaningful"; all the techniques "become ineffective"; the fallback is "sequential scanning and approximation/compression".
- Law: none stated.
- Sizes: "R-tree becomes worse than sequential scan for most datasets with more than a dozen dimensions" (line 583); for k = 100 a point quad tree node has 2^100, about 10^30 partitions, almost all empty "Even with billions of data points" (line 595); a search cube covering 95% of the range along each dimension (line 596; the figure's result is not in the copy).
- Conditions: "In any given data set, it is advisable to empirically test contrast" (line 585).
- Cannot do: see above.
- Depends on: P19-44, P19-46.
- Place: slides 43-44 and summary, lines 579-598, 647-648.

## P19-48. Bit interleaving (Z-order) so a B+-tree indexes several dimensions (X-143 freiburg-infosys-multidim-indexing)
- What it is: concatenated fields make a B+-tree asymmetric; interleaving the bits of a and b makes it "more symmetric". Both linearise the value space; interleaving gives the Z-order, which "(largely) preserves spatial clustering". A B+-tree indexes the Z-codes; each leaf is an interval of Z-space, which is a region of the data space; a query region Q touches "only those leaf pages that intersect with Q".
- Law: none stated.
- Sizes: none stated.
- Conditions: "(largely)": clustering is not fully preserved (line 619).
- Cannot do: none stated.
- Depends on: P19-43.
- Place: slides 45-47, lines 606-631.

# X-193. CMU 15-445/645 fall 2026, lecture note 07, hash tables (dgca3-cmu15445-f26-notes-07-hashtables)

Copy note: course note, text complete; its diagrams (extendible and linear hashing states) are not in the copy.

## P19-49. A hash table's two parts: the function's speed against collisions, the scheme's size against collision work (X-193 dgca3-cmu15445-f26-notes-07-hashtables)
- What it is: DBMS data structures serve internal metadata (page tables, page directories), core storage, temporary structures (hash tables for joins) and table indexes; two design decisions: data organization (layout against access pattern: poor sequential access may still suit a disk-based system "where sequential performance is more crucial") and concurrency. A hash table maps keys to values with no order among keys. The hash function maps a large key space to slots: a constant function is fast with constant collisions, a "perfect" one collision-free but "too slow to compute"; "The best solution lies somewhere in between". The scheme handles collisions, trading a larger table against extra operations. The DBMS does not need cryptographic hashes, only speed and collision rate; "The current state-of-the-art hash function is Facebook XXHash3".
- Law: average O(1) per operation, O(n) worst case, O(n) storage; "even with O(1) operation complexity on average, there are constant factor optimizations which are important" (lines 37-40).
- Sizes: none stated.
- Conditions: output deterministic (lines 61-63).
- Cannot do: "There is no sequential access with respect to other keys" (lines 40-42).
- Depends on: none.
- Place: sections 1-3, lines 9-70.

## P19-50. Static hashing: a size fixed in advance, and a full rebuild to grow (DB-6 hash tables that grow without a stop-the-world rebuild; X-193 dgca3-cmu15445-f26-notes-07-hashtables)
- What it is: the table size is fixed and known before; running out of space means rebuilding a larger table "from scratch, which is very expensive". The usual assumptions (count known and fixed, unique keys, a perfect function) "usually do not hold in reality".
- Law: none stated.
- Sizes: the new table "Typically ... twice the size of the original"; "Typically, we use twice the number of slots as the number of expected elements" (lines 74-79).
- Conditions: see the assumptions (lines 81-85).
- Cannot do: grow without a rebuild (lines 74-76, 188-189).
- Depends on: P19-49.
- Place: section 4, lines 72-87.

## P19-51. Linear probing: scan forward to a free slot; tombstones for deletes; slot versions to clear (X-193 dgca3-cmu15445-f26-notes-07-hashtables)
- What it is: a circular buffer of slots; insert on collision scans to the next open slot, wrapping around; lookup scans from the hashed slot until the key, an empty slot or a full circle, so slots store key and value. Deleting by emptying a slot would hide entries placed beyond it: either a "tombstone" that tells lookups to keep scanning (insertions may reuse it), the most common, or shifting entries back, only those originally shifted, "rarely implemented in practice as it is extremely expensive when we have a large number of keys". Fixed-length keys and values sit in the table pages (optionally with the hash, for faster comparison); variable-length ones go to a separate temporary table, the hash table holding hash and record id. Non-unique keys: a separate linked list of values per key, or, more common, the same key stored several times. Optimizations: tables specialised by key type or size (short strings inline, long ones by pointer or hash); empty and tombstone metadata in a packed bitmap in the page header or a separate table; a version counter per table and slot, so incrementing the table's version clears it ("A slot can be treated as empty if there is a mismatch between the slot version and table version").
- Law: none stated.
- Sizes: none stated.
- Conditions: "typically the fastest"; less memory than chaining (no pointers) and better cache behaviour from contiguous access (lines 91-93).
- Cannot do: "it can suffer from primary clustering when the load factor becomes high" (line 94).
- Depends on: P19-50.
- Place: section 4.1, lines 89-151.

## P19-52. Robin Hood hashing: the key that has probed farther takes the slot (X-193 dgca3-cmu15445-f26-notes-07-hashtables)
- What it is: a variant of linear probing that evens out probe distances so long lookup sequences are reduced: while probing, at each slot compare the probe distance of the resident key with one's own; "If we've been probing for longer, then we displace the other key and let it keep probing". Lookup and deletion as in linear probing.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P19-51.
- Place: section 4.2, lines 153-162.

## P19-53. Cuckoo hashing: several hash functions, eviction on insert, rebuild on a cycle (X-193 dgca3-cmu15445-f26-notes-07-hashtables)
- What it is: several tables (or, in practice, several functions into one table), the same algorithm with different seeds. Insert takes a table with a free slot (random choice, or by load factor); if none, evict an entry (typically from a random table) and rehash it into another table; "In rare cases, we may end up in a cycle", met by rebuilding with new seeds (less common) or larger tables (more common).
- Law: "guarantees O(1) lookups and deletions, but insertions may be more expensive" (line 176); the professor's note: "as hashing may not always be O(1), cuckoo hashing lookups and deletions may cost more than O(1)" (lines 183-184).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: see the cycle case above.
- Depends on: P19-49.
- Place: section 4.3, lines 164-184.

## P19-54. Chained hashing, with a filter per bucket chain (X-193 dgca3-cmu15445-f26-notes-07-hashtables)
- What it is: dynamic schemes "resize the hash table on demand without needing to rebuild the entire table", in ways that favour reads or writes. Chained hashing, the most common: a linked list of buckets per slot; colliding keys are appended; lookup hashes to the slot and scans its list. Each bucket pointer may keep a filter (e.g. a Bloom filter) so a lookup skips the scan when the filter says the key is absent; "It allows false positives but never false negatives".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: chains grow without bound (implied by section 5.2's motive, line 206).
- Depends on: P19-49.
- Place: sections 5, 5.1, lines 186-202.

## P19-55. Extendible hashing: split only the full bucket; double only the directory (X-193 dgca3-cmu15445-f26-notes-07-hashtables)
- What it is: buckets are split instead of chains growing; several directory slots may point to one bucket. A global bit count gives the most significant hash bits examined to find a bucket; each bucket keeps a local bit count. When a bucket is full the DBMS increments its count, splits it in two and redistributes its entries; if the local count exceeds the global one, the global count is incremented and the slot array doubled. "the DBMS only has to move data within the buckets of the split chain; all other buckets remain untouched."
- Law: the rule just stated (lines 226-228).
- Sizes: example: inserting 10111... and 10100... raises the bucket's count from 2 to 3 and the global count with it (lines 230-232).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P19-54.
- Place: section 5.2, lines 204-232.

## P19-56. Linear hashing: a split pointer splits buckets in turn, whichever overflowed (X-193 dgca3-cmu15445-f26-notes-07-hashtables)
- What it is: on an overflow, add a slot and a new hash function, split the bucket under the split pointer (not necessarily the one that overflowed) by rehashing its keys with the new function, and advance the pointer; when the pointer passes the last slot of the original table, drop the old function and reset the pointer. Lookup applies the first hash; if it lands above the split pointer (already split), apply the second. A deletion that empties the bucket below the pointer removes it and moves the pointer back, shrinking the table. "The key advantage of linear hashing is that the table grows or shrinks incrementally, avoiding the high cost of a full rebuild."
- Law: the rule just stated (lines 241-265).
- Sizes: example: inserting 17 overflows; slot 4 and hash2 added; bucket 0's 8 and 12 rehashed; lookup of 20 needs hash2 (lines 251-262).
- Conditions: "The overflow criterion is left up to the implementation" (line 238).
- Cannot do: none stated.
- Depends on: P19-54.
- Place: section 5.3, lines 234-265.

# X-145. ITU BLG 341, lecture 14 "Indexing spatial data" (Kurt 2004) (itu-blg341-lecture14-spatial)

Copy note: slides; headings are doubled letters in the copy ("IInnttrroodduuccttiioonn"); figures (kd-tree, K-D-B, hB-tree, R-tree, R+-tree, grid file) carry only labels.

## P19-57. Multi-step spatial query processing: filter by approximation, then refine (X-145 itu-blg341-lecture14-spatial)
- What it is: conventional DBMSs cannot serve spatial data well: large volumes with complex structure, complex operators (intersection, adjacency, containment), and no natural spatial order, so sort-merge cannot be used. Operations on real geometry are expensive, so a simpler approximation is used, a minimum bounding rectangle or circle: intersect the MBRs first, and only if they intersect, the objects. Three steps: (1) the spatial index prunes the search space to candidates; (2) approximations filter away some false hits; (3) the actual objects are examined. This "can effectively reduce the number of pages accessed, the number of data to be fetched and tested and the computation time". Query types: spatial selection (point, range/window) and spatial join.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: slides 406-408, lines 7-48.

## P19-58. A taxonomy of spatial indexes: transform, cut without overlap, or allow overlap (X-145 itu-blg341-lecture14-spatial)
- What it is: (1) transformation: parameter-space indexing maps an object of n vertices in k dimensions to a point in nk dimensions (a rectangle (x1, y1), (x2, y2) becomes a 4-dimensional point); or mapping to a single attribute by numbering equal grid cells along a space-filling curve (Hilbert, z-ordering, snake curve). (2) Non-overlapping native space: object duplication or object clipping. (3) Overlapping native space: partition the data space hierarchically into smaller subspaces, allowing bounding subspaces to overlap, where "The overlapping minimization is very important"; families: binary-tree (kd-tree, LSD-tree), B-tree (K-D-B-tree, R-tree, R*-tree, TV-tree, X-tree), hashing (grid files, BANG files), space-filling (z-ordering, filter-tree).
- Law: n vertices in k dimensions to a point in nk dimensions (line 58).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P19-57.
- Place: slides 409-411, lines 56-80.

## P19-59. The kd-tree's node rule, and the cost of deleting an inner node (P19-45 named; X-145 itu-blg341-lecture14-spatial)
- What it is: a node both represents a data point and directs search; its discriminator names the attribute deciding the branch: if it is the jth attribute, every node in LOSON(P) has a smaller jth attribute than P, every node in HISON(P) a greater or equal one. Deleting an inner node Q is complicated: "One of the nodes in the subtree whose root is Q must replace Q"; a non-homogeneous kd-tree was proposed to lower deletion cost.
- Law: the LOSON/HISON rule (lines 106-108).
- Sizes: example points A(40,60), B(10,75), C(25,15), D(30,90), E(70,20), F(80,70) in a 100 x 100 space (lines 128-142, partly garbled).
- Conditions: none stated.
- Cannot do: see deletion above.
- Depends on: none.
- Place: slides 412-415, lines 88-155.

## P19-60. K-D-B-tree splits: point pages split upward, region pages downward into sparse pages (P19-45 named; X-145 itu-blg341-lecture14-spatial)
- What it is: a kd-tree and B-tree combined: region pages of <region, page-ID>, point pages of <point, record-ID>; "perfectly height-balanced" but with "poorer storage efficiency". A full point page splits into two with "almost the same number of data points"; this may split the parent region page, propagating upward. A full region page splits into two with almost equal entries; "The split may propagate downward", and "The downward propagation may cause low storage utilization".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: see storage utilisation above.
- Depends on: P19-59.
- Place: slides 416-419, lines 161-211.

## P19-61. hB-tree: holey bricks described by a kd-tree inside index nodes (X-145 itu-blg341-lecture14-spatial)
- What it is: in the K-D-B-tree "The split of one index node can cause descendant nodes to be split as well", creating sparse index nodes. The holey brick B-tree lets regions be non-rectangular: a holey brick is a brick from which a smaller brick has been removed, represented by a kd-tree in the internal node (two kd-tree leaves may reference one holey brick region). Height-balanced, data nodes plus index nodes.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: "The cost of node splitting and node deletion are expensive"; "The multiple references to data nodes may cause a path to be traversed more than once" (line 315). Advantages: no sparse nodes; search time and storage reduced by the kd-tree (line 314).
- Depends on: P19-60.
- Place: slides 420-423, lines 214-315.

## P19-62. R-tree family as taught here: overlap as the main performance factor, insertion order, R+ fill (P19-32 to P19-39 named; X-145 itu-blg341-lecture14-spatial)
- What it is: leaf entries <MBR, object-ID>, index entries <MBR, child-pointer>; search descends subtrees whose MBR intersects the query rectangle, tests leaf MBRs, then the objects; operators intersect, contain, within, distance. "Primary performance factor: minimization of overlaps between MBRs of index nodes => determined by the splitting algorithm". Insertion by least enlargement, ties to smallest area; deletion re-inserts the entries of an underflowing node from the root. R*-tree: "Minimization of both coverage and overlap is crucial"; "Dynamic hierarchical spatial indexes are sensitive to the order of the insertion of data", hence forced reinsertion on overflow. R+-tree, "A compromise between the R-tree and the K-D-B-tree": internal entries do not overlap, an object id may sit in several leaves, nodes are "not guaranteed to be at least half filled"; disjoint MBRs avoid multiple paths for point queries.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: R+-tree: no half-full guarantee (line 446).
- Depends on: P19-58.
- Place: slides 424-431, lines 321-504.

## P19-63. Grid file: linear scales, a directory, and storage regions split by a hyperplane (X-145 itu-blg341-lecture14-spatial)
- What it is: dynamic hashing for multi-attribute point data: k linear scales plus a k-dimensional grid directory (an array). A data page may hold objects of several grid cells if their union is a rectangle (a "storage region"). When a data page is full: if its storage region covers more than one cell the split is simple; otherwise a new (k-1)-dimensional hyperplane cuts the region in two, objects go to the old and a new page; "Other storage regions: unaffected". Deletion: when the joint occupancy of two or more adjacent storage regions falls below a threshold, their pages merge, by a neighbour system or a buddy system.
- Law: none stated.
- Sizes: none stated (the threshold is not given).
- Conditions: "Each grid need not contain at least m objects" (line 517).
- Cannot do: none stated.
- Depends on: P19-58.
- Place: slides 432-436, lines 510-575.

## P19-64. Space-filling curves: a one-dimensional location key indexed by a B+-tree (P19-48 named; X-145 itu-blg341-lecture14-spatial)
- What it is: number each grid cell by a mapping function (Peano-Hilbert, z-ordering, gray-ordering) to get a one-dimensional locational key, then index objects by a B+-tree on that key. Z-ordering example: a child's key from its parent's.
- Law: "k = k' + 5^(m-h) if k is the SW son of k'; k' + 2*5^(m-h) NW; k' + 3*5^(m-h) SE; k' + 4*5^(m-h) NE" (lines 609-617; the exponent is read from "5m-h"; m and h are not defined in the copy).
- Sizes: example keys 1100, 1110-1114, 1200, 1300, 1400 (lines 596-605).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P19-58.
- Place: slides 437-438, lines 583-619.

# X-131. Buffer trees slides, Aarhus external-memory course, 2003 (arge-buffer-tree-au-slides)

Copy note: slides on Arge's WADS 1995 paper; the plain copy keeps the bullets but loses most fraction bars and set symbols ("O( 1B logM/B NB )" is O((1/B) log_(M/B)(N/B)); "14 mB" is (1/4)mB). The structure and bounds repeat X-133 (P19-12 to P19-17, there in n and m); entries below hold only what the slides add or state differently.

## P19-65. The five conditions that let an on-line internal structure become a batched external one (P19-12 named; X-131 arge-buffer-tree-au-slides)
- What it is: the slides name the "Assumptions for buffer trees", read off the range and segment trees of plane sweeps: (1) only inserted elements are deleted, so Delete need not check presence; (2) the applications are off-line, so amortized performance suffices; (3) queries can be answered lazily, "postpone processing queries until there are sufficient many queries to be handled simultaneously"; (4) output can come in any order (batched queries); (5) a segment's deletion time is known at insertion, so no explicit delete is needed. The "General transformation": on-line internal = batched external.
- Law: none stated.
- Sizes: internal-memory range trees: updates O(log2 N), reports O(log2 N + R); B-trees in I/Os: O(log_B N) and O(log_B N + R/B); the sweep with B-trees costs O(Sort(N) + N log_B N + R/B) I/Os (lines 77-93); segment tree: create O(N log2 N), insert and delete O(log2 N), report O(log2 N + R), an interval stored at O(log N) nodes (lines 127-140).
- Conditions: the endpoints come from a fixed set S of size N + 1 (segment trees, line 133).
- Cannot do: none stated.
- Depends on: none.
- Place: slides 4-10, lines 45-184.

## P19-66. Priority queue on the buffer tree: a min-buffer in memory and a relaxed leftmost path (P19-14 named; X-131 arge-buffer-tree-au-slides)
- What it is: operations Insert and DeleteMin; an internal-memory min-buffer holds the (1/4)mB smallest elements; "Allow nodes on leftmost path to have degree between 1 and m", so "rebalancing only requires node splittings"; emptying the buffers on the leftmost path leaves the two leftmost leaves with at least mB/4 elements (relation sign lost in the copy).
- Law: Insert and DeleteMin "amortized O((1/B) log_(M/B)(N/B)) I/Os" (line 270).
- Sizes: (1/4)mB elements in the min-buffer (line 266).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P19-13.
- Place: slide 13, lines 264-290.

## P19-67. Rebalancing with forced emptying of the sibling, and what bounds the total (P19-13, P19-16 named; X-131 arge-buffer-tree-au-slides)
- What it is: insert-only emptying: distribute to children, recurse on children holding more than m blocks, sort leaf buffers and merge with leaf blocks, then rebalance by splitting bottom-up "(buffers are now empty)"; optimal sorting by emptying all buffers top-down. In the batched range tree, rebalancing is as in (a, b)-trees "except that buffers must be empty. For Fusion and Sharing a forced buffer emptying on the sibling is required, causing O(m) additional I/Os". Emptying a buffer on overflow keeps the invariant that information goes to children in time order representation: load the first m blocks and make them TOR, merge with the parent's part, find subtrees wholly spanned by a Report, empty those (merge deletes, answer the spanning reports, merge inserts), distribute the rest. Emptying all buffers: make each TOR, then merge layer by layer top-down; "since layer sizes increase geometrically, #I/Os dominated by size of lowest level"; "The tree should be rebalanced afterwards".
- Law: O(n/m) buffer-empty operations per internal level, each O(m) I/Os, "in total O(Sort(N)) I/Os" (lines 224-240); at most O(n/m) rebalancing steps, so O(n) additional I/Os (lines 426-427); "Total #I/Os Bounded by generated output O(R/B), and O(1/B) I/O for each level an operation is moved down" (line 429); TOR of a buffer of O(M) elements in O((M + R)/B), merge in O((|S1| + |S2| + R)/B), empty all buffers in O((N + R)/B) (lines 317, 346, 386); batched range and segment trees: updates O((1/N) Sort(N)), queries O((1/N) Sort(N) + R/B) amortized (lines 431-435, 480-484); segment tree buffer emptying O(m + R/B): load O(m), store long segments O(m), report O(R/B), push down O(m) (lines 469-474).
- Sizes: none beyond the symbols.
- Conditions: only inserted elements are deleted (line 295).
- Cannot do: none stated.
- Depends on: P19-65, P19-66.
- Place: slides 12-23, lines 215-484.

## P19-68. Composing sweeps: rectangle intersection from two batched problems plus duplicate removal (P19-16, P19-17 named; X-131 arge-buffer-tree-au-slides)
- What it is: pairwise rectangle intersection = orthogonal line segment intersection on the 4N rectangle sides (crossing edges) + batched range searching on N rectangles and N upper-left corners (containment) + duplicate removal; "Trick Only generate one intersection between two rectangles". Each sweep sorts by x, sweeps with a batched structure (range tree for segments, segment tree for rectangles' y-intervals), turns endpoints into inserts and deletes and vertical segments or points into batched reports.
- Law: each sweep O(Sort(N) + R/B) I/Os: sort Sort(N), sweep O(N/B), updates O((1/B) log_(M/B)(N/B)), reports the same plus R/B (lines 488-553); rectangle intersection O(Sort(N) + R/B) (line 579); internal-memory sweep O(N log2 N + R) (lines 73, 123).
- Sizes: example output (A, B) (B, C) (B, F) (D, E) (D, F) (line 21).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P19-67.
- Place: slides 2-8 and 24-27, lines 6-166, 488-632.

# X-139. Cornell CS 432, spatial data management slides, 2006 (Ramakrishnan and Gehrke ch. 28) (cornell-cs432-2006-spatialdb)

Copy note: slides; text complete, figures label-only. Slides 2-8, 10-13, 15-17 and 19 hold the same material as X-143 (from the same textbook chapter: P19-42, P19-43, P19-46, P19-47) and Guttman (P19-32 to P19-36); entries below hold only what is added.

## P19-69. Approximating the query by a convex polygon instead of a box (X-139 cornell-cs432-2006-spatialdb)
- What it is: boxes are kept in the R-tree because they are compact, but the query region can be approximated more accurately by a convex polygon; this "Will reduce overlap with nodes in tree, and reduce the number of nodes fetched by avoiding some branches altogether". The polygon-box overlap test costs more than box intersection, "but it is a main-memory cost, and can actually be done quite efficiently. Generally a win."
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P19-33.
- Place: slide 14, lines 239-244; slide 21, lines 334-340.

## P19-70. R-tree fill parameter, where it works, and GiST as templates beside a special B+-tree (P19-32, P19-40 named; X-139 cornell-cs432-2006-spatialdb)
- What it is: an R-tree leaf entry is "Alternative (2)" (key plus rid) with a box as key; nodes can be kept 50% full except the root, and a parameter m <= 50% guarantees every node at least m% full. The R-tree "Overall, works quite well for 2 and 3 D datasets"; R+ and R* "widely used"; "widely used in GIS systems". GiST abstracts the "tree" nature of B+-trees and R-tree variants; "Striking similarities in insert/delete/search and even concurrency control algorithms make it possible to provide 'templates'"; but "B+ trees are so important (and simple enough to allow further specialization) that they are implemented specially in all DBMSs"; GiST is the alternative for other tree indexes in an object-relational system. Requirements met by the R-tree: spatial location, range not only point queries (hash indexes give only point queries), graceful inserts and deletes, non-point data.
- Law: m <= 50% (line 180).
- Sizes: 2 and 3 dimensions (line 332); example query 50 < age < 55 AND 80K < sal < 90K (line 131).
- Conditions: for high-dimensional data, "unless data has good 'contrast', nearest-neighbor may not be well-separated" (lines 321-322).
- Cannot do: none stated beyond the high-dimensional limit (P19-47).
- Depends on: P19-69.
- Place: slides 8, 10, 18, 20, 21, lines 137-180, 288-332.

# X-132. "Buffer trees", Dartmouth CS 473 lecture 2 handout, fall 2002 (arge-buffer-tree-dartmouth-handout)

Copy note: course handout, text complete (87 lines); Theta and relation signs lost ("deg(v')  b/2"). It teaches the insert-only buffer tree of X-133; entries below hold what it states differently or adds.

## P19-71. Why inserting one element at a time cannot sort externally, and the buffer that fixes it (P19-12 named; X-132 arge-buffer-tree-dartmouth-handout)
- What it is: a B-tree finds a rank in O(log_B n), optimal in the external comparison model, so sorting by N single insertions is not optimal: each insertion spends an I/O loading the root's pivot block "finding the rank of a single element"; "We can't exploit the inherent parallelism in the external-memory model ... simply because we only have a single element to insert". With a whole block of elements, one I/O loads the pivots and ranks the block, but then no full blocks remain to pass to children; so each node gets a buffer of elements bound for its subtree, pushed down when full "using a small number of I/Os". The buffered instructions (inserts, deletes, queries) need not run at once, but "the data structure should eventually give the same answer to any buffered queries as a traditional B-tree undergoing the same sequence of operations".
- Law: none beyond O(log_B n) (line 8).
- Sizes: buffer of m blocks per internal node, holding up to M instructions; leaves hold Theta(B) items, Theta(n) leaves (lines 51-52).
- Conditions: the lazy structuring "has been used in other contexts before" (line 16).
- Cannot do: deletions and queries are "a little more complicated" and not covered (line 55).
- Depends on: none.
- Place: sections 2, 2.2 opening, lines 7-17, 51-57.

## P19-72. (a, b)-tree rebalancing paid for by the gap b/2 - a (P19-13 named; X-132 arge-buffer-tree-dartmouth-handout)
- What it is: an (a, b)-tree with 2a < b: root 2 to b children, other internal nodes a to b, leaves at one depth, data in leaves, a node of degree k holds k - 1 pivots. Insert adds a leaf; a node above b children splits in two halves, which may propagate to the root. Delete removes a leaf; a node below a children shares with an adjacent sibling having more than b/2 children (degrees made equal or off by one) or else fuses with it, which may propagate up. "any node created by a rebalance operation ... must lose or gain at least b/2 - a children before another rebalance operation becomes necessary", so with a constant margin the rebalance cost is amortized over past updates and "dominated by the search time".
- Law: search O(log_a N) (line 23); the margin condition "b >= (2 + epsilon)a for some constant epsilon" (relation and epsilon lost in the copy, line 48).
- Sizes: a = m/4, b = m in the buffer tree (line 19).
- Conditions: the margin above.
- Cannot do: none stated.
- Depends on: none.
- Place: section 2.1, lines 18-49.

## P19-73. Insert-only buffer emptying and its accounting, including leaf parents (P19-13 named; X-132 arge-buffer-tree-dartmouth-handout)
- What it is: new items gather in a block in memory; every B insertions the block is sorted and written to the root buffer; when the root buffer has more than m blocks (after every M + B insertions) it is emptied: read the first M items, sort them, merge with the rest (already sorted), distribute to children's buffers keeping at most one non-full block each, recurse on children holding more than M items. A parent of k leaves (k <= m) empties differently: merge its buffer with its leaves' items, write the first k blocks into the leaves, add the rest as new leaves one at a time, splitting v and possibly ancestors above m leaves; "whenever we split a node, its buffer is empty". Sorting: insert all, clear the buffers, traverse.
- Law: emptying a buffer of X items costs O(m + X/B), so O(X/B) when X > M, amortized O(1/B) per insertion; a leaf-parent costs O(X/B + k) = O(X/B + m); N insertions cause at most O(n/m) splits, each O(m), total O(n), i.e. O(1/B) per insertion; total amortized insertion cost O((log_m n)/B): "each node on the path from the root to a leaf in the final tree charges O(1/B) I/Os for maintaining its buffer, and the whole tree charges O(1/B) for keeping itself balanced"; sorting O(n log_m n), clearing and traversal O(n) (lines 69-84).
- Sizes: none beyond the symbols.
- Conditions: "Even if X < M, we still need O(m) I/Os to distribute the contents of buffer to the m children" (lines 70-71).
- Cannot do: none stated.
- Depends on: P19-71, P19-72.
- Place: sections 2.2-2.3, lines 50-84.

