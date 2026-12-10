
---

## Database engines

The record carried this field in five pointers and one sentence of its own (`TRANSFER.md` lines 910 to 921 and
1195 to 1201); the last design carries nothing of it. Short names for the old account's texts: BE = Bender and
others 2015; LK = O'Neil, O'Neil and Weikum 1993; ARC = Megiddo and Modha 2003; WS = Denning 1968; N15, N16, N21 =
the course notes. Their plain copies are under `research-runs\kit-redo-2026-12-07\tree\database\`.

### S7-19. Changes held and moved down in batches
- From: `FIELD-TREE-database.md`: A9-016, A9-017, A9-018, A9-019, A9-020, A9-021, A9-022, A9-037, A9-043, A9-044.
  `ACC-P19`: P19-2, P19-3, P19-4, P19-5, P19-6, P19-9, P19-11, P19-12, P19-13, P19-14, P19-15, P19-16, P19-17,
  P19-18, P19-65, P19-66, P19-67, P19-68, P19-71, P19-72, P19-73.
- In the field: three structures and one idea. **(a) The reason** [account]: cost is counted in transfers of a
  block of B items, and work in memory is free (P19-11). A tree made to answer each request at once spends a
  transfer per item per level: "We can't exploit the inherent parallelism in the external-memory model ... simply
  because we only have a single element to insert" (P19-71). **(b) The buffer tree** [account]: every node of
  fan-out m has a buffer; operations are gathered into blocks, put at the root and pushed down one level when a
  buffer fills; "we touch each block a constant number of times on each level". **Law:** O((1/B) log_m n)
  amortised per operation against O(log_B n) at once, the on-line tree being "slower than the optimal solution by
  a factor of B", and "B typically is on the order of thousands" (P19-11, P19-12, P19-13; the plain copy drops
  the fraction, which the account restores from the text's wording). **Requirement:** emptying a buffer costs
  O(m + r), linear. **Conditions** (P19-65): only what was inserted is deleted; the work is off-line, so
  amortised cost is enough; queries are answered late, "postpone processing queries until there are sufficient
  many"; output in any order; a delete's time known at the insert. **Not:** "we will not immediately get the
  result of a search operation" (P19-16). Queries ride down with the updates, and an insert and a delete of one
  item "annihilate" (P19-13); a result is sent forward to the nodes that use it, so that "when one evaluates a
  particular vertex one has the values of its inputs in internal memory" (P19-15); the same buffers give a
  priority queue and batched range and segment searches (P19-14, P19-16, P19-17, P19-66 to P19-68); to spread
  evenly over several disks the fan-out is lowered to the square root of m (P19-18); rebalancing is paid by the
  gap between the least and the greatest fan-out (P19-72, P19-73). **(c) The B-epsilon tree:** a node keeps
  pivots and a buffer of messages; "batching messages divides the insertion cost by the batch size ... if
  B = 1024 and eps = 1/2, a B-eps-tree can perform inserts ... 16 times faster than a B-tree", and a point query
  "will require, at most, twice as many I/Os" (BE lines 109 to 124) [opened]. Nodes can be large: with 4 KB nodes
  on a disk of 5 ms seeks and 100 MB/s a range read gets "800 KB/s, less than 1% of the disk's potential
  bandwidth"; 4 MB nodes give "over 88 MB/s" (BE lines 150 to 170) [opened]. Updates run "orders of magnitude
  faster than point queries", so a read before each write takes the gain away (BE line 208; A9-020). **Not:**
  large deletes, renames and sequential writes "considerably worse" in the prototype (BE line 329) [opened].
  **(d) The LSM tree** [account]: a part in memory takes every insert; a rolling merge moves entries to disk, M of
  them for each leaf read and written. **Law:** cost against a B-tree = K1 (COST/COSTP)(1/M), with
  M = (S_p/S_e) S_0/(S_0 + S_1) and K1 about 0.67; **its failure:** "if M < K1 . COST/COSTP, this could even
  cancel the batching effect ..., so we would do better to use a normal B-tree" (P19-4). Sizes of the parts in a
  geometric progression, r = (S_K/S_0)^(1/K); least total cost 2 [(COSTm S_1)(2 COST R/S_p)]^(1/2), twice a
  geometric mean, rising as the square root of the insert rate where a B-tree's rises with the rate; "three
  components are probably the most that will be seen in practice" (P19-6). It needs a first part that is
  "guaranteed memory resident" and placement that is deferred with care; structures that defer without it fall
  back to two transfers an insert (P19-9). **Reads pay:** one more page per component (P19-3); "a range query
  must be done on every level", and pending messages can sit "in every level of the tree ..., defeating the
  purpose of adding Bloom filters" (BE lines 278 to 283) [opened]. Deletes and slow finds travel with the merge
  (P19-5).
- In the kit: three places. (1) What one request carries (the record's section 5, row 7): a request is the block
  transfer and its fixed cost is the read of the prefix. (2) Changes to summaries and prefixes after landings.
  (3) The record's own writes, which a program makes and which cost no tokens.
- Law carried: (1) per place, r P/B plus the place's own tokens when a request carries B places: the read of the
  prefix is divided by the batch. Through L levels of routing by a model, L/B requests a place in the stead of L.
  (2) the LSM's form: landed changes go to a delta that a program holds; the cached prefix is written again when
  the delta reaches a size. If each landing adds d tokens that later requests read at weight r, and writing the
  prefix again costs w P, the tokens per landing are about w P/k + r d k/2 for a rewrite every k landings, least
  at k* = sqrt(2 w P/(r d)) [mine; this is the lot-size form that the field's least cost has].
- Condition carried: (1) the five conditions. The job's places are known when the round starts (group 2, point
  5): met. Answers late and in any order: met for places that do not wait on each other, broken for a chain.
  Only what was issued is withdrawn: met. And the places of one request share its fate: one failure costs the
  block (row 7's second question). (2) needs the prefix untouched between rewrites (Q4) and the delta held by a
  program without fail; every request reads prefix and delta, which is the field's "search every level".
- Size carried: the field's: B about 10^3; 16 times at twice the reads; "nearly two orders of magnitude" (P19-4).
  In the kit, for illustration only (numbers chosen; Q3 not measured): P = 20,000, d = 200 and w/r = 12.5 give
  k* = 50 landings between rewrites. B is bounded by what one request can write and by the lapse: a batch that
  takes longer than T_L loses its prefix.
- Group: new: batched work through levels. It touches group 1 (point 4), group 7 and section 5, row 7.
- Competes with, depends on: competes with S7-11 (make again at once) and with group 4 (one place a request, so
  that selection is per place).
- Opened: BE 96 to 125 and 150 to 172, and its lines 208, 278 to 283 and 329 by search. The P19 entries account
  only.

### S7-20. Keeping by temperature: the Five Minute Rule
- From: `FIELD-TREE-database.md`: A9-038. `ACC-P19`: P19-1, P19-10.
- In the field: data of size S read at H pages a second costs the dearer of its disk space and its disk arms; in
  memory it costs memory: COST-TOT = min(max(S COSTd, H COSTP), S COSTm + S COSTd). Temperature is H/S; freezing
  at COSTd/COSTP and boiling at T_b = COSTm/COSTP; a page earns its place in memory if it is read again within
  tau = 1/(page size x T_b) (P19-1) [account]. The interval is a ratio of prices and moved with them: five
  minutes when stated in 1987; "an interarrival time ... of about 100 seconds" for a 4 Kbyte page in 1993 (LK
  lines 440 to 441) [opened]; 62.5 s at the prices of 1995 (P19-1). "The temperature that is relevant involves
  the actual disk access rate, not the logical insert rate": batching cools data (P19-1, P19-10). A planner's own
  weights, memory 400 times faster than disk a tuple, come with the warning "that there is no well-defined method
  for determining ideal values for these constants" (N16 lines 91 to 93) [opened].
- In the kit: Q4's lapse, and which prefixes are kept alive.
- Law carried: a prefix of P tokens kept alive costs r P for each interval T_L (one hit); let go, it costs w P at
  its next use. Keeping it alive pays when its next real use comes within tau* = T_L x w/r [mine]. Three
  temperatures of text: in a live prefix (r a read); prepared by a program and not cached (1 or w at use); not
  prepared, found by a model's reading (Q6's 13 to 39 tokens for each token taken in).
- Condition carried: needs w and r (Q3), and that a hit renews the entry (Q4: read, not exercised). The rule is a
  ratio of prices, which in its own field moved five-fold in eight years.
- Size carried: for illustration (numbers chosen): w/r = 12.5 and T_L = 5 minutes give tau* = 62 minutes. With r
  near 1, tau* is near T_L and nothing is worth keeping alive without real use.
- Group: 9 (b); the record's section 5, row 2.
- Competes with, depends on: depends on Q3. Feeds S7-21 (the length of history kept) and S7-23.
- Opened: LK 438 to 444; N16 91 to 93. The rest account only.

### S7-21. Frequent from rare: the last use but one; and the future where it is known
- From: `FIELD-TREE-database.md`: A9-023, A9-024, A9-025, A9-026, A9-039, A9-040, A9-041.
- In the field: a policy that looks at the last use keeps what was used once. LRU-K drops the page whose K-th
  last use is oldest; with K = 2 this is a measured interval between uses. Two constants. (i) Uses within a
  correlated period count as one: for those "we do not want to penalize or credit the page" (LK lines 399 to 404)
  [opened]; the old account's "about 5 s" was not found at the places opened and is not carried. (ii) History is
  kept for pages no longer held: "about twice" the Five Minute interval, "about 200 seconds ... a reasonable rule
  of thumb", to be raised where more memory is given (LK lines 440 to 446) [opened]. **Law:** its expected cost
  "with m memory buffers is less than that resulting from any other algorithm acting with m-1 buffers" (LK line
  618) [opened], for independent uses of fixed chance. **Sizes:** "LRU-1 requires approximately 140 pages ..., and
  so 2.3 = 140/60"; on a bank's trace "only about 1400 pages satisfy the criterion of the Five Minute Rule", and
  LRU-2 holds them "at a memory cost of only two thirds" of plain LRU's (LK lines 744 and 868 to 871) [opened].
  K above 2 adapts more slowly; the policy that knows the future (MIN) bounds every other (A9-026, A9-039)
  [account].
- In the kit: which prefixes stay loaded, and which entries a record keeps.
- Law carried: the prefix to drop is the one whose last use but one, by distinct places, is oldest; several
  requests of one place's attempts count as one use; the history of a lapsed prefix is kept for 2 tau* (S7-20).
  And where the future is known the bound itself applies: with the round's places fixed at its start (group 2,
  point 5) the ledger holds the coming uses of every prefix, so the one to drop is the one whose next queued use
  is farthest off [mine].
- Condition carried: independent uses: inside a round the kit knows more than the law assumes (the queue); across
  jobs it is not known.
- Size carried: the field's: 2.3 times; two thirds. In the kit: by replaying a past job's uses of prefixes, which
  is an estimate and not a test (list e, 4).
- Group: 9 (b).
- Competes with, depends on: competes with the record's allocation law (9 (b), from the immune field) and with
  S7-22 (list d, 8).
- Opened: LK 399 to 404, 438 to 446, 618, 744, 868 to 871.

### S7-22. The split between recent and frequent, moved by what was dropped
- From: `FIELD-TREE-database.md`: A9-027, A9-028, A9-029, A9-030.
- In the field: the directory holds twice the cache: pages seen once lately and pages seen twice or more; the
  cache holds the newest of each, and the rest are remembered without their data ("ghost" entries, ARC line 1224)
  [opened]. A request for a ghost of the first kind raises the share of the first kind by max(1, |B2|/|B1|); for
  a ghost of the second kind lowers it by max(1, |B1|/|B2|) (A9-027) [account]. A page reaches the frequent part
  only on a second request, so the policy "is scan-resistant: it allows one-time se[quential requests]" to pass
  without flushing it (ARC lines 78 and 291) [opened]; the share does "a 'random walk'" (line 211) [opened].
  **Why it adapts:** a fixed setting of LRU-2 that is best at one size is worst at another: 0.87 % against
  4.07 % with 1,024 pages, 15.95 % against 9.03 % with 32,768 (ARC Table II, lines 575 to 615) [opened]. **Size:**
  with 1,048,576 pages on a trace that mixes scans with random reads: LRU 9.19 %, MQ 14.96 %, 2Q 17.88 %, ARC
  20.00 % (lines 4157 to 4160; the table is run together in the copy and the columns are read by their order)
  [opened]. Not: on steady loads it stays a little under the best fixed split, and there is no proof that it
  settles (A9-030) [account].
- In the kit: a fixed number of live prefixes, split between those used by one place so far and those used by
  several. The ledger remembers the prefixes it dropped, and a request for one of them moves the split. A job
  that touches every area once (a rename across the codebase) is the scan: it does not push out the areas in
  steady use.
- Law carried: as stated; the cache size becomes the number of live prefixes the meter carries.
- Condition carried: the same thing asked for again within two caches' worth of requests: met inside a job;
  broken across jobs once the code has changed, since the prefix is then another text.
- Size carried: the field's: 2.2 times plain LRU and 12 % over the best of the tuned fixed policies at that size
  [mine, from the table's row]. In the kit: by replay (list e, 4).
- Group: 9 (b).
- Competes with, depends on: competes with S7-21 and the record's allocation law (list d, 8).
- Opened: ARC lines 78, 211, 291, 575 to 615, 1224, 4154 to 4160.

### S7-23. The working set, admission, thrashing
- From: `FIELD-TREE-database.md`: A9-031, A9-032, A9-033, A9-034, A9-035, A9-036, A9-042.
- In the field: the working set is the pages a process used in the last tau of its own time; its size rises with
  tau and is "concave downward" (WS line 285) [opened]. A page whose interval between uses is just over tau is in
  memory tau/(tau + 2T) of the time, T the time of a transfer: "should we wish to limit the drop to 50 percent,
  we should have to choose tau >= 2T" (WS lines 436 to 447; the signs are damaged in the copy and read from the
  sentence) [opened]. **Admission:** "a program will not be run unless there is space in memory for its working
  set" (line 520) [opened]. **Overcommitted:** "This phenomenon, known as 'thrashing,' can easily result in a
  large number of programs stalled in the page-wait state" (line 791) [opened]. "Paging is no substitute for real
  core" (line 208) [opened]. Loading ahead "could be futile" (lines 116 and 524) [opened]. A timer on each frame
  or sampled use bits find the set (A9-033) [account].
- In the kit: the record's 9 (b) has the sentence on admission. What is added: the law of tau, and what thrashing
  is on the meter.
- Law carried: tau becomes the lapse T_L, which the platform sets; T the time to write a prefix again. In time,
  tau >= 2T holds by two orders. The form that binds is in requests: the job's working set is the prefixes that
  get a hit within T_L; with p slots and t seconds a request at most p T_L/t requests fall in one lapse, so no
  more than that many prefixes can be kept alive by real work, and an area's prefix stays alive only while one
  of its places is served in each T_L [mine]. Past that, prefixes lapse and are written again, and the meter goes
  on writes to the cache: the page-wait state.
- Condition carried: met as arithmetic once Q4 is exercised.
- Size carried: for illustration (numbers chosen): p = 4, t = 30 s and T_L = 300 s give 40 requests a lapse:
  fewer than 40 live prefixes if each is read once, and 4 if each is to serve ten requests.
- Group: 9 (b); also 5 (its point 7: stop starting first).
- Competes with, depends on: competes with group 2's "load every named area ahead" (section 5, row 2). Depends on
  Q4.
- Opened: WS lines 116, 208, 285, 436 to 447, 520, 524, 791.

### S7-24. Choosing a plan under estimated cost
- From: `FIELD-TREE-database.md`: A9-001, A9-002, A9-003, A9-004, A9-005, A9-006, A9-007, A9-008, A9-009.
- In the field: three parts decide a plan: the rewrites, the search and the model of cost. Rewrites keep the
  result and look at no data: filter early, the most selective first, project early; they are applied until none
  matches. Rules that look at no data do for simple requests, and it "is nearly impossible to produce good plans
  for complex queries with inter-dependent" operators that way (N15 line 121) [opened]. The search keeps the
  cheapest plan for each intermediate result, or works down from the goal and drops any branch already dearer
  than the best whole plan; it stops on a limit of time, a threshold of cost, exhaustion or a count (A9-002,
  A9-003) [account]. The cost only has to rank plans. Estimates come from summaries kept in a catalogue and
  renewed on thresholds (A9-006) [account]. **The assumption:** "the selectivity of a conjunction of predicates
  is the product of their individual selectivities ... Since this product shrinks quickly as predicates are
  added, some systems diminish the weight of each additional predicate to reduce underestimation" (N16 lines 229
  to 235) [opened]. **Law of the error:** "the estimates get worse as the number of joins increases, and they are
  usually underestimates that can be off by several orders of magnitude" (N16 lines 280 to 281) [opened]. The
  old account's counter-example (ten makes, a hundred models) was not opened.
- In the kit: group 6's target, and any plan the kit works out from estimated pass shares and sizes.
- Law carried: (1) orderings that are right whatever the data need no estimate: the cheapest look that rejects
  most goes first (group 3's order of looks). (2) An estimate made by multiplying shares taken as independent
  errs low, and lower at each level. For the kit: a job's chance of coming back clean worked out as a product
  over places (group 3's point 1 uses e^(-eN)) understates joint passing where faults go together, and the catch
  of several looks worked out as a product of their misses overstates it where the misses go together (Q9, Q10).
  (3) A search for a plan stops on a budget.
- Condition carried: whether places' faults go together is not known for the kit; S7-16 records that the field
  next door found its errors going together at several levels.
- Size carried: the field's: several orders of magnitude at many joins. In the kit: none.
- Group: 6 (point 5); 3.
- Competes with, depends on: competes with a cut that needs no estimate (group 1).
- Opened: N15 line 121; N16 lines 91 to 93, 222 to 236, 254, 280 to 281. The rest account only.

### S7-25. Reading while others write: versions, locks held in pairs, and the fault that two sound writes make together
- From: `FIELD-TREE-database.md`: A9-010, A9-011, A9-012, A9-013, A9-014, A9-015. `ACC-P19`: P19-7, P19-29.
- In the field: a write makes a new version, and a reader "reads the newest version that existed when the
  transaction started"; "writers do not block readers and readers do not block writers" (N21 lines 18 to 20)
  [opened]. **Not:** "Write Skew Anomaly can occur ... when two concurrent transactions modify different objects
  resulting in non-serializable schedules. For example, if one transaction changes all white marbles to black and
  the other changes all black marbles to white"; the serializable form adds "runtime checks ..., with
  transactions that may cause anomalies being aborted and retried" (N21 lines 49 to 60) [opened]. Versions are
  reclaimed when no running reader can see them; if cleaning is left to those who pass, "The data will never be
  cleaned if it is not accessed" (line 151) [opened]. Grouping old versions by time since last access is
  "Expensive to maintain" without a read stamp (line 200). Indexes that point through a fixed logical id need
  only the map from id to place changed; with physical pointers every index is updated, "which can be very
  expensive" (line 233) [opened]. **The other way, by locks** [account]: a reader holds at most two nodes, a
  parent and its child; a writer reserves its path and locks, from the top, only where its change will spread;
  with nodes split on the way down "only one pair of nodes will ever be locked at a given time" (P19-29); a merge
  gives up its lock after each node, so that a reader or a faster merge can pass (P19-7).
- In the kit: the record's group 10. A worker's inputs, fixed when the round starts, are its snapshot (group 1,
  point 1). Write skew is the agents' "passes alone, fails together" under its older name, with the engine's
  test for it.
- Law carried: two writes clash in this way when each read what the other wrote. A pair of places whose
  registered reads reach into each other's written text, both ways, is the candidate, and one of the two is done
  again after the other. A program finds the pairs from the registered reads and the written sets; a pair without
  the dependence both ways needs no joint look for this fault. Names by fixed id: a summary that names things by
  an id that does not move is not made stale by a move.
- Condition carried: complete sets of reads: the shipped design's registered reads; a read that is not registered
  hides a pair. "Aborted and retried" takes the redo to be cheap: here one place.
- Size carried: none in the field. In the kit: the count of such pairs in a job, from past transcripts (list e,
  2).
- Group: 10; 3 (which pairs need a look at both).
- Competes with, depends on: competes with naming an owner before the write (group 10's remedies, which act
  before; this one finds after).
- Opened: N21 lines 18 to 20, 40 to 60, 151, 200, 233. The P19 entries account only.

### S7-26. Recovery from a log, and saved states that never wait
- From: `ACC-P19`: P19-8.
- In the field ([account]): the structure has no log of its own: the insert records already logged "are a logical
  base" from which the part in memory is rebuilt. A checkpoint writes the part in memory to a known place, then
  the roots and the positions of the merges; merges write "to a new free area on disk", so nothing a checkpoint
  points at is written over before a later one. Checkpoints are taken "only ... frequently enough to keep
  recovery time from growing beyond a few minutes". Cost: "a possibly large pause", made less by writing the part
  in memory first.
- In the kit: group 8: the ledger rebuilt from the appended record; the interval between saved states set by the
  replay one accepts.
- Law carried: time to recover is about the work since the last saved state. No size beyond "a few minutes".
- Condition carried: met in the shipped design (entries appended; proposals applied in copies).
- Size carried: none for the kit.
- Group: 8.
- Competes with, depends on: none found.
- Opened: account only.

### S7-27. The balanced index: fan-out, fill, changes on one path, the shortest separator
- From: `ACC-P19`: P19-19, P19-20, P19-21, P19-22, P19-23, P19-24, P19-25, P19-26, P19-27, P19-28, P19-30.
- In the field ([account]; Comer 1979, a scan with a noisy text layer): the cost is the count of blocks read; a
  find "never visits more than 1 + log_d n nodes"; "A B-tree of order 50 which indexes a file of one million
  records can be searched with only 4 disk accesses in the worst case" (P19-20, P19-21). Every node stays between
  half full and full; a change "restricts changes in the tree to a single path from a leaf to the root, so it
  cannot introduce 'runaway' overhead" (P19-20). Fill: ln 2, about 69 %, for keys arriving at random; two thirds
  held by moving entries to a neighbour before any split (P19-22, P19-28). All items stand in linked leaves, and
  the upper levels are only "a roadmap" (P19-24), so a separator need not be a real key: the shortest string that
  still parts two neighbours; shorter separators raise the fan-out and lower the height (P19-25, P19-27). Inside
  a node, any way of searching; some index levels can be dropped and the leaf guessed from the key, which "would
  pay off on the average" (P19-23). Under replacement of the least recently used "the most active nodes are those
  close to the root; these tend to stay in memory"; "At least, the root should remain" (P19-26). At loading, full
  nodes make the first inserts dear and half-full ones waste space; the catalogue of files is itself a file of
  the same form with an entry for itself, and local catalogues keep users off the master (P19-30). The best size
  of a node "depends critically on the characteristics of the system and the devices" (P19-21).
- In the kit: the tree of areas as an index into the code, and the tree of prefixes as its paths from root to
  leaf.
- Law carried: height = log_(fan-out)(areas). A prefix is a path: each level is read by every request under it,
  so the root is hit most and lapses last, which is the field's fact about the top levels, without any policy.
  Fill: areas between half a cap and the cap; a change of membership moves items between neighbours before any
  split and touches one path. Separators: an entry of an upper level holds only what parts its children for
  routing.
- Condition carried: one order on the keys. Code has several (path, calls, feature). For one chosen order the
  laws hold; for items that belong in two places, S7-28.
- Size carried: [mine] with a cap of 20,000 tokens an area and a fan-out of 8: 10,000 items of 200 tokens are
  2 M tokens, 100 full areas or 145 at 69 % fill, and log_8 145 = 2.4, so three levels.
- Group: new: the tree's own shape and upkeep.
- Competes with, depends on: competes with S7-7's tree cut by fixed halving (which has no fill to keep) and with
  S7-28.
- Opened: account only.

### S7-28. Items that belong to several regions: overlap, copies, or a region of their own; filter, then refine
- From: `ACC-P19`: P19-31, P19-32, P19-33, P19-34, P19-35, P19-36, P19-37, P19-38, P19-39, P19-42, P19-43, P19-44,
  P19-45, P19-46, P19-47, P19-48, P19-57, P19-58, P19-59, P19-60, P19-61, P19-62, P19-63, P19-64, P19-69, P19-70.
- In the field ([account]): objects with extent in several dimensions have no one order, and an index on one key
  serves one dimension (P19-31, P19-43, P19-57). **Three answers.** (a) Boxes that may overlap (the R-tree): a
  search follows every box that meets the query, so "more than one subtree under a node visited may need to be
  searched, hence it is not possible to guarantee good worst-case performance" (P19-33); "Primary performance
  factor: minimization of overlaps" (P19-62). A new entry goes where "least enlargement" is needed (P19-34); a
  full node is split for the least total area (P19-36). Measured: of three ways to split, the cheapest, linear
  one "proved to be as good as more expensive techniques"; search is "very insensitive" to the choice, "most
  combinations ... within 10% of the best" (P19-37). Putting orphans in again after a delete "incrementally
  refines the spatial structure of the tree, and prevents gradual deterioration" (P19-35); on overflow, take out
  "say, 30%" of the entries and put them in again before any split; such trees "are sensitive to the order of the
  insertion of data" (P19-38, P19-46, P19-62). (b) No overlap above the leaves (the R+-tree): one path for a
  search, and an object is entered in every leaf it touches: "Duplicate items in leaves, resulting in a bigger
  tree"; no node is sure to be half full (P19-39, P19-62). (c) Space cut by planes (k-d, K-D-B, quad trees, grid
  files, bricks with holes): no overlap and no copies, for points only; a split of an upper page "can cause a
  recursive splitting downward"; a quad tree's shape follows the order of arrival and can fall to a list (P19-44,
  P19-45, P19-59, P19-60, P19-61, P19-63). **A query in steps:** the index cuts down to candidates, a bounding
  shape removes false hits, then the real object is examined (P19-57); a closer bounding shape for the query
  removes more branches, at a cost in memory that is "Generally a win" (P19-69). **Limits:** "R-tree becomes
  worse than sequential scan for most datasets with more than a dozen dimensions"; nearest and farthest draw
  together, and "it is advisable to empirically test contrast" (P19-47, P19-70). One order over several
  attributes favours the first; interleaving their bits "(largely) preserves spatial clustering" (P19-48,
  P19-64). The families are sorted by whether they transform, cut without overlap, or allow overlap (P19-58).
  "none of these is a 'fits all' solution" (P19-42). A typical node holds 50 entries in a page of 1,024 bytes
  (P19-32, P19-36).
- In the kit: an item of code belongs at once to a file, to the cluster of its callers and to a feature, so areas
  cannot both partition the code and follow every relation. The record's group 1 has three treatments of items
  that span: a region of their own (its device i), read-only margins (copies), and boxes with reads across
  (overlap).
- Law carried: overlap: a look-up may need several areas, with no bound. Copies: one path, a larger whole, and a
  change to the item written into every copy. A region of its own: no overlap and no copy, and one more region,
  done first. Placing: a new item goes to the area whose border it enlarges least; an area over its cap is split
  by a cheap rule; on overflow the outer 30 % are placed again before any split. Look-up in three steps with a
  bounding summary that never leaves out a true member (S7-14's one-sided test; S7-29).
- Condition carried: "least enlargement" needs a measure of an area's border: the map's edges across it, which
  can be counted. The limit of a dozen dimensions bears on likeness by vectors (the record's 9 (c)): contrast is
  tested before nearest neighbours are relied on.
- Size carried: the field's: 10 %; 30 %; a dozen. In the kit: the share of items with edges into more than one
  area, counted from the map (list e, 1).
- Group: new: the tree's own shape and upkeep; also 1 (items that span) and 9 (c) (contrast).
- Competes with, depends on: the three answers compete with each other (list d, 5).
- Opened: account only.

### S7-29. One tree, four functions: what a summary has to guarantee
- From: `ACC-P19`: P19-40, P19-41.
- In the field ([account]): these trees are one tree of pairs (a predicate, a pointer), the predicate true of
  everything under the pointer. Four functions make an instance: Consistent(entry, query), "true if an object
  satisfying query might be found under entry"; Union(entries), a predicate that holds for all of them;
  Penalty, the cost of putting one entry under another; PickSplit. A search follows every pointer whose
  Consistent is true. Keys may be squeezed with loss so long as the predicate still holds for all below; control
  of concurrent use and recovery are written once for all instances.
- In the kit: the record's 9 (a) stated as requirements on a summary: it is a predicate true of all under its
  node; the opening test may wrongly say "might be here" and may never wrongly say "not here"; a parent's summary
  is the Union of its children's.
- Law carried: no numbers. The two requirements are the conditions under which a walk by summaries misses
  nothing.
- Condition carried: met by a list made by a program that over-reports; not guaranteed for a summary written by a
  model, which can leave something out.
- Size carried: none.
- Group: 9 (a).
- Competes with, depends on: depends on S7-7 (Union is its bottom-up rule) and S7-14 (the one-sided test).
- Opened: account only.

### S7-30. Finding the same thing again by its content; filters that cannot miss; clearing by a number
- From: `ACC-P19`: P19-49, P19-51, P19-54.
- In the field ([account]): a hash table finds a key in O(1) on average and O(n) at worst, with "no sequential
  access with respect to other keys" (P19-49): exact matches and nothing near. A filter before a chain "allows
  false positives but never false negatives" (P19-54). A removed entry leaves a tombstone so that later look-ups
  go on scanning; with a version number on the table and on each slot, raising the table's number empties every
  slot at once (P19-51).
- In the kit: the record's group 6, point 6 (keys made from content).
- Law carried: a key made from content finds exact repeats only; what is nearly the same is not found by it and
  needs the other path (9 (c)). A filter that cannot miss, set before a dear look. One generation number that
  makes every derived entry stale at once.
- Condition carried: met; a program's work, no tokens.
- Size carried: none.
- Group: 6 (point 6); 9 (c).
- Competes with, depends on: none found.
- Opened: account only.
