# Group new: batched work through levels

1 blocks, from: S7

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

