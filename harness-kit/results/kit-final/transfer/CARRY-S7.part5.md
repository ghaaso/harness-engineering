
---

## (a) Entries not carried

Thirty-four entries, in six groups, each with its reason.

1. **Notes of what the old accounts had not read; not mechanisms.** A9-045, A9-046, A9-047, A9-048, A9-049,
   A9-072, A9-073, A9-074, A9-075. What became of each gap: the Salmon thesis, Dehnen 2002 and 2014, Barnes 2026,
   the short course, the block-step paper, the review, the two lecture sets and the guide's three C sources are
   now read (the five new tree-code accounts) and carried above; the ten database texts on disk are read
   (`ACC-P19-database.md`) and carried in S7-19 and S7-25 to S7-30. **Still not read by anyone:** how a tree is
   updated in place (GADGET-2's procedure; no new account gives it); GADGET-2's other sections (TreePM, its
   Peano-Hilbert division of work, its timings); control by page-fault frequency; the 1980 working-set paper (a
   scan with no text layer); the sizes of the round-2 database set (DB0 to DB8), which no account of this group
   holds. **Not had:** the 1986 paper and Salmon and Warren 1994.
2. **The form of the series itself.** P14-17, P14-18, P14-21, P14-27, P17-20, P17-21, O6-13: how the terms are
   written (traces, reduced tensors, softened forms), where a series is centred, how its translation is made
   cheaper (rotation, plane waves), and the arithmetic of the force sum. The kit's summaries are not series; what
   carries of these (a thicker summary costs more and errs less) is in S7-9 from the entries that state it.
3. **The field's own physics, and notes on its use.** P17-38 (softening the force at short range), P17-42 (a
   collision operator), P17-43 (moment equations that do not close), P17-51 (few bodies at very high precision),
   P17-52 (a grid in six dimensions), P17-53 (relativity), P16-36 (why collisional codes have not taken the
   method up), P17-22 (a list of applications). No counterpart was found, and a likeness is not carried.
4. **The machine's shape.** P14-42 (which processor goes on which side of a cut, by a Gray code), P17-54 (a
   hard-wired pipeline for the one simple kernel), P17-85 (message passing above, accelerators below). The kit's
   workers reach one dispatcher at one cost; the limit these relieve (distance between processors, the speed of
   one kernel) is the platform's and is not set by the kit.
5. **Structure beyond the product.** P17-67, P17-88: the same low rank used for inverses and factorisations. The
   kit asks for the product only (what a place needs of far code).
6. **Hash tables: growth and collisions.** P19-50, P19-52, P19-53, P19-55, P19-56: a full rebuild against growth
   by one bucket, and three ways of settling collisions. The limit they relieve (a pause to rebuild a table too
   large to rebuild) does not bind: a program's table at the kit's size is rebuilt in a time not worth counting
   [mine]. What carries of hashing is S7-30.

## (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| internal nodes of an oct-tree | about 0.3 N near-uniform, about 0.65 N clustered; about N for a binary tree | GADGET-2 lines 449 to 450 [opened] |
| a fully threaded tree | 0.65 x 8 x 4 ~ 21 bytes a particle | GADGET-2 line 468 [opened] |
| cells against leaf capacity | c_m = 0.50, 0.52, 0.55, 0.58, 0.63, 0.78 for m = 1, 2, 3, 4, 5, 20; terminal cells 7 times internal | Salmon Table 2.1, eq. 2.20 (P14-12, P14-14) |
| depth constants | d_m = 5.2, 4.1, 4.0, 4.1, 4.2, 5.2 for the same m | Salmon Table 2.1 (P14-14) |
| one body, one cell | 8 words, 19 words; 17.5 N words in all | Salmon 8.2.4 (P15-14) |
| uses per step, tree code at theta 0.8 | 15 to 35 N log2 N; the node-to-node method 1752 N; crossover put near N ~ 10^15 | Salmon lines 1149 to 1155 [opened] |
| uses per particle, GADGET-2's tests | 200 to 4,000 | A9-066 [account] |
| interaction lists at one-box separation | 3, 27, 189 in one, two, three dimensions; 875 with 125 near in the original 3-D form | P17-6, P17-11, P17-18, P17-19 |
| a leaf | about 100 points "often reasonable"; 6 in Dehnen 2002; shared-list groups of about 64 | P17-60; P16-42; Barnes 2026 line 2377 [opened] |
| exact sums kept below | pair counts 3 (before the test), 128 cell-body, 16 cell-cell, 64 within a cell | P16-41, eq. B.1 |
| limits in the guide's code | 32 levels at most; list space 0.75 x 216 x depth x theta^-2.5; overflow stops the run | O6-2, O6-9 |
| the shared list's cap | 20,000 particles and cells by default | Barnes 2026 line 2342 [opened] |
| safe opening angles | under 1/sqrt(3) (centre, Cartesian), under 1 (centre, L-infinity), any (edge), under 2/sqrt(3) (offset rule) | Salmon lines 5085 to 5129 [opened]; P16-3 |
| accuracy accepted | rms of a few 10^-7, maximum ten times (collisional); a few 10^-3 (collisionless); about 1 % at theta 1 with quadrupoles | P16-24; P16-45; P17-73 |
| the largest parallel runs of 1991 | 180,000 bodies, 512 processors of 512 kbytes, speed-up over 380, overhead under 35 % | P15-13, P15-22 |
| constants of that code | e ~ 0.006 s a body; c ~ 0.2 s a kbyte of copied data | P15-12; Salmon line 7061 [opened] |
| thread scaling of a node-to-node code | 80 % at 16 cores | P16-32 |
| exact sums | about 1 s a force evaluation at N = 10^4, over a week at 10^7 on one core; 20,000 bodies the practical serial limit | P17-39, P17-44 |
| block steps | the oscillation in 0.25 % of cases; three iterations needed, six used; an era costs under twice the memory and the CPU | Makino lines 162 to 166 [opened]; P17-33, P17-36 |
| two orders of the same steps | one's error grows four times slower at equal cost | GADGET-2 lines 1039, 1066 to 1067 [opened] |
| a planner's default weights | memory 400 times disk a tuple; sequential 4 times random; "no well-defined method" | N16 lines 91 to 93 [opened]; A9-005 |
| the Five Minute Rule's interval | 5 minutes (1987); about 100 s for 4 KB (1993); 62.5 s (1995) | LK lines 440 to 441 [opened]; P19-1 |
| prices of 1995 | memory $100 a MByte, disk $1 a MByte, $25 per random read a second; a block read costs a tenth of a random read per page | P19-1 |
| history kept for dropped pages | about 200 s, twice the rule's interval | LK lines 443 to 444 [opened] |
| LRU against LRU-2 | 140 pages against 60; 1,400 hot pages held at two thirds of the memory | LK lines 744, 868 to 871 [opened] |
| four policies at 1,048,576 pages, one trace | LRU 9.19 %, MQ 14.96 %, 2Q 17.88 %, ARC 20.00 % | ARC lines 4157 to 4160 [opened] |
| LRU-2's setting against cache size | 0.87 % and 4.07 % at 1,024 pages; 15.95 % and 9.03 % at 32,768 | ARC lines 575 to 615 [opened] |
| a B-epsilon tree | inserts 16 times cheaper, point reads at most twice, at eps 1/2 and B 1024; range reads 800 KB/s (4 KB nodes) against over 88 MB/s (4 MB nodes); flushes of at least 256 KB, fan-out 4 to 16 | BE lines 109 to 124, 156 to 170, 206 [opened] |
| an LSM tree | M about 5 typical; gain "nearly two orders of magnitude"; r = 460 with two parts, 23 with three; at most three parts in practice; costs $56,400 (B-tree) against $11,400 in the worked case | P19-4, P19-6 |
| a buffer tree | fan-out between m/4 and m; a buffer emptied at m/2 blocks; M of 10^6 to 10^7 and B of 10^3 | P19-11, P19-13 |
| a B-tree | order 50, a million records, 4 reads at worst; fill ln 2 ~ 69 % at random, two thirds with delayed splits | P19-21, P19-22, P19-28 |
| an R-tree | 50 entries a 1,024-byte page; least fill tried at a half, a third and 2; forced re-insertion of about 30 %; worse than a scan past about a dozen dimensions | P19-36, P19-37, P19-46, P19-47 |
| a static hash table | twice the slots of the expected items; a rebuild at twice the size | P19-50 |
| the host of 1987 | about twenty files open at once; 6 kbytes a node for one library routine | P15-33, P15-34 |

## (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

| lines | the statement | what the accounts say | carried in |
|---|---|---|---|
| 889 to 893 | one walk serves every body of a cell; "about a factor of two faster" at fixed accuracy | **Contradicted as to cause.** The guide says shared lists "must be somewhat longer for a given accuracy" and the factor of two needed "faster evaluation of interactions, achieved largely via tighter coding" (lines 73 to 82) [opened]. The later form's own figures: 20 % more far uses, a few times the near ones, twice as accurate, at most about two at equal accuracy, slower for flat systems at large angles, a cap of 20,000 | S7-6 |
| 893 to 896 | a node is used unopened if its estimated error is below a share of the whole answer | Sharpened: the rule's law and its scale (last step, or a cheap first pass good to 15 %); two later forms; maximum errors cut more than 100-fold at equal cost; under the fixed rule 1 % of bodies at up to 1,000 times the median | S7-4 |
| 897 to 902 | the kit's side: an opening rule, one walk per area, the place's node always open | Sharpened: distance to the nearest member, not to the centre; a one-sided test on fixed attributes settles what an area is given before the round; three guards and a self-visit check | S7-2, S7-5, S7-14 |
| 903 to 905 | "five levels, about 40 summaries" for 10,000 symbols at fan-out 8 | The depth agrees (5.2). The 40 is the list of a pure tree distance. The field's list per level is F_oc = 29.3/theta^3 (29 to 150), which gives 150 to 780 [mine]; 6^d - 3^d at a fixed one-box separation | S7-3 |
| 906 to 908 | gravity's far pulls are small and smooth; code has no such law | Sharpened from inside the field: its fixed rule fails without bound too ("can completely destroy a simulation"), and the published tests had used cases that could not show it; and summaries fail at the top of the tree when what they must hold grows with the node (oscillatory kernels) | S7-2, S7-1 |
| 894, 901 | summaries are updated, not rebuilt; only changed nodes are remade | Sharpened: building again is 2 % of a full calculation; updating pays when under about 1 % is due; only the simply composed part updates exactly; on need, by a bit per node | S7-11 |
| 910 to 921 | a fixed store, allocated (9 (b)) | Sharpened: the interval a thing must be used within is a ratio of costs (S7-20); the count of prefixes that real work can keep alive (S7-23); where the queue is known the bound itself applies (S7-21) | S7-20 to S7-23 |
| 913 to 914 | "20.00 % hits against 9.19 %" | Sharpened: on the same row a tuned fixed policy reaches 17.88 %; the same fixed setting is best at one cache size and worst at another | S7-22 |
| 1197 to 1198 | changes held in inner nodes: "inserts 16 times cheaper for at most twice the reads" | Sharpened: the general law, O((1/B) log_m n) against O(log_B n), with its five conditions; the LSM's failure condition and least-cost form; a read before each write removes the gain | S7-19 |
| 1199 to 1200 | references within about 5 s count as one; history kept about 200 s | The 200 s is twice a ratio of prices that moved five-fold in eight years (opened). The 5 s was not found at the places opened and is not carried | S7-20, S7-21 |
| 1195 to 1197 | plan choice carried only as "the error grows with every level"; versions carried as a pointer | Added: orderings that need no estimate; the product of shares errs low; write skew and the test for it | S7-24, S7-25 |
| 1200 to 1201, 1211 | part 2 of the database account "is owed"; the tree-code account "is partial" | Both written since; what is still unread is in list (a), group 1 | list (a) |
| 311 to 320 | speed = 1/(s + (1 - s)/p), s the share in shared steps | Sharpened: the field splits the overhead into four parts with their own laws: copied data (falls as grain^(-2/3)), waiting ((log2 p)^2/grain), imbalance (grain^(-1/2)), messages (a tenth of the others) | S7-15 |
| 273 to 281 | more pieces than workers; a best piece size | A law on the other side: every overhead falls as the grain grows; there is a natural grain, what one item needs from outside | S7-15 |
| 211, 437 to 441 | how alike attempts fail is not known; layers multiply only if independent | A cause and a split: the part of the error that belongs to the cut falls as M^(-1/2) under redrawn cuts; the rest does not; repeats buy error as cost^(-1/2), opening as cost^(-1.4) | S7-16 |
| 715 to 724 | a tree of prefixes, ordered from the most shared text to the least | Sharpened: which summaries stand at which level (the interaction list), the linear total, the leaf's size as a balance; the root is hit most and lapses last | S7-10, S7-27 |
| 741 to 742 | a place equal to one already done is not run (keys from content) | Sharpened: a key from content finds exact repeats only | S7-30 |
| 1293, 1294, 1298 | section 5, rows 2, 3 and 7 | Row 2: a break-even interval and a count. Row 3: a round as an era with a length. Row 7: the amortised law and its conditions | S7-20, S7-23, S7-12, S7-19 |

## (d) New places where two mechanisms compete

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | a place's view | one prefix shared by the places of an area (S7-6) | a view made for each place by its own rule (S7-4) | n against w(1 + x)/(1 - r(1 + x)): the places per prefix, the extra length x, and Q3 |
| 2 | variants and looks | every variant over one cached prefix (group 6, point 1 (a)) | each over a cut drawn anew (S7-16) | the share of misses that belongs to the cut, and w |
| 3 | where accuracy is bought | more opening (error as cost^(-1.4), S7-9) or thicker summaries | repeated attempts (cost^(-1/2), S7-16; groups 3 and 4) | the kit's own two curves (list e, 6 and 7) |
| 4 | the size of an area | larger, since every overhead falls with grain (S7-15) | more and smaller pieces, for balance and small writes (groups 1 and 7) | copied tokens per place against items per area, from transcripts |
| 5 | items that span | a region of their own, done first (group 1) | copies in every region they touch, or regions that overlap (S7-28) | the share of items with edges into several areas; how often such an item changes |
| 6 | summaries after a landing | made again at once, or on need by a bit (S7-11) | held as a delta and merged every k landings (S7-19) | k* = sqrt(2 w P/(r d)); whether a model reads the summary at all |
| 7 | a law the work must keep | kept by construction (mutual pairs, S7-10) | left free, so that its breach measures the error (S7-17, e) | whether anything else measures that error |
| 8 | which prefixes stay loaded | the one with the farthest next queued use, where the queue is known (S7-21) | estimates from the past (S7-21, S7-22), or a share by frequency (the record's 9 (b)) | how much of the round's uses the ledger knows ahead |
| 9 | the opening rule | on fixed attributes, applied before the round, no false positives (S7-2, S7-14) | by estimated error against the place's need (S7-4) | whether a scale exists before the round, and the tail of misses under the fixed rule |
| 10 | the check | one check on the whole job | the distribution over places, with its outliers (S7-17, b) | whether single large faults pass the whole check: planted faults |
| 11 | the shape of shared text | levels, each inherited by all below (S7-10) | one list per area without levels (S7-6) | places in work per area per round, and whether the upper levels stay the same text (Q4, Q5) |
| 12 | dealing places to slots | blocks by estimated work, corrected by 0.75 of the last imbalance (S7-14) | places pulled by free slots (group 5, point 3); a cut by fixed borders (group 1) | how well a place's last cost foretells its next |

## (e) What would have to be measured, cheapest first

None was tried. Each needs the owner's word before it is tried.

1. **Counts from the map, by a program; no tokens.** Nodes and levels of the tree; for a chosen distance along the
   edges and a chosen threshold, the list at each level for a sample of places (the kit's F_oc); items used from
   outside per node against the node's size (S7-1, v); items with very many users (clumps, S7-3, S7-13); the
   share of items with edges into more than one area (S7-28).
2. **Counts from transcripts already on disk; no new run.** For the places of one area, the overlap of their
   registered reads (S7-6's condition); reads of something not given, by distance, and their top 1 % by place
   (S7-1, S7-4); the outside items one place read (N_int, S7-15); pairs of places that read each other's written
   text, both ways (S7-25); landings per area per job (S7-12).
3. **The split of overhead from the same transcripts.** Tokens beyond the fresh input and the output, sorted into
   copies, moved between workers, and time idle or waiting (S7-15).
4. **A replay of a past job's uses of prefixes** through the farthest-next-use rule, plain LRU, LRU-2 and ARC,
   and against tau* (S7-20 to S7-23). A replay is an estimate and not a test.
5. **The platform's weights and lapse** (Q3, Q4, Q5; already first in the record's section 6). They size S7-6,
   S7-19, S7-20 and S7-23.
6. **Misses against the size of a summary at fixed openness, and against openness at fixed size** (S7-9; S7-17,
   d, with e0 of Q8 as the level to get under). Needs runs.
7. **Misses of M attempts over one cut against M attempts over M cuts** (S7-16). Needs runs.
