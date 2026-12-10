# Group new: the tree's own shape and upkeep

6 blocks, from: S7 S8b

### S7-7. The tree itself: its build, its size, its depth, the capacity of a leaf, summaries from the bottom up
- From: `FIELD-TREE-barnes-hut.md`: A9-056, A9-065. `ACC-P14`: P14-11, P14-12, P14-13, P14-14, P14-15, P14-19,
  P14-20, P14-23. `ACC-P15`: P15-14, P15-21. `ACC-P16`: P16-41, P16-42. `ACC-P17`: P17-7, P17-12, P17-13, P17-72,
  P17-74, P17-80, P17-81. `ACC-O6`: O6-2, O6-4, O6-5.
- In the field: bodies are inserted one at a time; a leaf that would pass m bodies becomes a cell with eight
  children; "the tree that finally results from this procedure is unique" whatever the order (P14-11) [account].
  **Laws of size** (Salmon ch. 2; P14-12 to P14-15) [account]: internal cells C_avg < c_m N/m, with c_1 = 0.50,
  c_2 = 0.52, c_5 = 0.63, c_20 = 0.78; expected terminal cells exactly 7 times the internal; depth about
  log_8(d_m N/m), d_1 = 5.2, d_3 = 4.0, d_20 = 5.2; a terminal cell holds "slightly fewer than m/2" on average;
  for a density that is not uniform, |S|/7 more cells and a depth term H that is 0 when uniform and 2.43 for a
  steep model, "considerably smaller" than the depth for N of 10^4 to 10^6. The bound is proved on curves computed
  over a finite range (P15-21). **Counted:** "only ~ 0.3 N internal nodes" for a nearly even distribution, "about
  ~ 0.65 N" when heavily clustered, against about N for a binary tree; "0.65 x 8 x 4 ~ 21 bytes per particle" for
  a fully threaded tree (`gadget2-springel2005/text.txt` lines 449 to 468) [opened]; 17.5 N words with
  quadrupoles (P15-14) [account]. Empty boxes are pruned, and the levels stay proportional to log N while the
  smallest spacing shrinks as a power of N (P17-12); a panel is split "only when it contains a certain minimum
  number of sources" and shrunk to what it holds (P17-7) [account]. **The capacity of a leaf from a ratio of
  costs:** a summary is worth making only for a group larger than q = T(body with summary)/T(body with body):
  "m = floor(q)"; "A smaller value of m would lead to the computation of useless multipole moments" (P14-23)
  [account]. In practice: leaves of 6 (P16-42); the exact sum kept where N1 N2 < 3, and for cell-body pairs up to
  128, cell-cell 16, a cell with itself 64, found "after some experiments" and said to depend "on the
  implementation details" (P16-41, eq. B.1) [account]. **Summaries from the bottom up:** a parent's comes from its
  children's "without re-examining each particle" (P17-13, Observation 1); moving a child's summary to the parent
  costs the same whatever the child holds, so below a cutoff the bodies are summed directly, the cutoff being
  T(translate)/T(one body), about 3 at order 2 (P14-20; the formula is partly garbled and the figure is the
  account's reading) [account]; the whole is linear in N. The dipole vanishes about the centre of mass, and a
  parent's quadrupole is built from its daughters' (P17-72). **Cost of the build:** O(N log N), small beside the
  walk: 0.26 s of about 13 s at N = 10^7 (P16-31, Table 2) [account]; 14 of 114 s in the round-2 texts (A9-065;
  the round-2 file was not opened). Other trees: joining nearest pairs keeps what is near together and gives
  "arbitrary node shapes, hard to estimate error" (P17-74), built "roughly ten times" slower (P14-8); the root
  box grows by doubling only and is never shrunk (O6-4); two bodies at one position stop the build (O6-5); the
  build is one pass: reclaim, size the root, insert, summarise, thread (O6-2) [account].
- In the kit: the tree over the code that the record's 9 (a) presupposes: how many nodes and levels a codebase of
  N items gives, at what size a node stops having a summary of its own, and how summaries are made.
- Law carried: N becomes the items of the map; m the items in a leaf; the nodes are fewer than c_m N/m and the
  levels about log_k(d_m N/m) for a fan-out of k. The constants are the oct-tree's; for another fan-out the same
  binomial law gives others, not computed here. The leaf's rule: no summary for a node whose full text costs no
  more than using its summary would: q = (tokens of the summary + what its misses cost) / (tokens of one item in
  full). The bottom-up rule: a parent's summary is a function of its children's summaries alone.
- Condition carried: a result that does not depend on order is met when a program cuts the tree from fixed
  borders, and is broken for a tree grown by arrival (S7-28). Composition from the children is met for lists
  (what a node offers outward is the union of its children's, less what is used only inside it) and broken for
  prose written by a model, which cannot be composed without reading below again; the build is then no longer
  linear. The bounds are for samples of a density; a codebase's tree is given, so its depth is counted, not
  derived.
- Size carried: for 10,000 items [mine, from Table 2.1]: m = 1 gives fewer than 5,000 internal nodes and a depth
  of 5.2; m = 20 gives fewer than 390 and a depth of log_8(5.2 x 500) = 3.8. The build is a program's and costs
  no tokens.
- Group: new: the tree's own shape and upkeep.
- Competes with, depends on: S7-27 and S7-28 form the nodes in other ways. S7-3 uses the depth.
- Opened: `gadget2-springel2005/text.txt` 448 to 473. The rest account only.

### S7-11. Keeping summaries current: build again, update, or compute on need
- From: `FIELD-TREE-barnes-hut.md`: A9-058, A9-071. `ACC-P15`: P15-5. `ACC-P16`: P16-34. `ACC-O6`: O6-3.
- In the field: the guide's code and Dehnen's build the tree again at every force calculation (O6-3 reuses the
  old cells through a free list). GADGET-2 updates in place: monopoles "allow simple dynamical tree updates that
  are consistent with the time integration scheme"; its forerunner "neglected the time variation of the
  quadrupole moments. This introduced a time asymmetry, which had the potential to introduce secular integration
  errors"; and where the range of steps is wide "the tree construction overhead would become dominant unless such
  dynamic tree update methods can be used" (`gadget2-springel2005/text.txt` lines 478 to 481) [opened]. **Law for
  a subset:** with N_a bodies due, the walk and the downward pass cost about N_a^0.87 for N_a above 10^4; for
  N_a/N below about 0.01 "the costs are almost completely dominated by the preparation phase, and hence
  independent of N_a"; bodies due are near each other, so in a cell "the fraction of active particles is either
  zero or large" (P16-34) [account]. **On need:** a bit per cell says whether its summary is current; summaries
  are computed "only when needed"; an insert below clears the bit; a parent is not composed from a child whose
  bit is clear (P15-5) [account]. How the update itself is done is in none of the accounts (list a, group 1).
- In the kit: after places land, which summaries are made again, and when.
- Law carried: the preparation of a round costs the same however few places are due once fewer than about 1 % of
  the items are; above that the walk rules. The share due becomes (places in work this round)/(items of the map).
- Condition carried: an update in place is exact only for the part of a summary that composes simply (the field's
  monopole; the kit's list part, S7-7). A thicker part updated late drifts one way, step after step (the field's
  "secular" error): a prose summary left stale errs the same way in every round. The bit is met by a program: a
  landing below a node clears it.
- Size carried: the field's: 1 %. In the kit: a job of 100 places on a map of 10,000 items stands at the field's
  turning point [mine]. A program's preparation costs no tokens, so the limit binds only where a summary or a
  prefix is read by a model (then S7-19 and S7-20 give the cost).
- Group: new: the tree's own shape and upkeep.
- Competes with, depends on: competes with S7-19 (changes held and merged in batches).
- Opened: `gadget2-springel2005/text.txt` 478 to 481. The rest account only.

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

### S8b-4. A state kept up by increments drifts; the correction has to arrive before half a spacing is lost
- From: A10-028 (G6), A10-024 (GC-F, its second case; supplement section 11), P22-2 (`burak-fiete-2009` lines 96 to
  123, 738 to 772), P22-3 (lines 200 to 215), P22-4 (lines 131 to 198), P22-8 (lines 400 to 410), P22-9 (lines 371
  to 398), P22-12 (lines 46 to 60, 594 to 635), P22-13 (lines 646 to 666), P22-20 (lines 62 to 126), P22-57
  (`touretzky-cmu15883-hc-gridcells` lines 30 to 56).
- In the field: position is not read; it is added up from the animal's own movement. "Integration can be
  decomposed into two elements: a memory that holds onto the state of the integrator, and a mechanism that
  correctly increments the state" (P22-8) [account]. The tests of a good integrator: error over the whole path
  under half a period, and flow of the pattern in a straight-line relation to the input over the whole range of
  inputs and in every direction (P22-3). Without noise: about 15 cm of error after 260 m and 20 minutes, against a
  period of 48 cm (P22-4) [account]. **Law, with noise:** the drift "appears diffusive": the mean squared drift is
  D x time, and D "decreases with network size and increases with the CV of neural spiking", as CV^2/N
  (`burak-fiete-2009` lines 364 to 374) [opened]; the state is lost "when it drives the network phase to drift by
  half the pattern period"; that takes "about 400 s in a periodic network with 10^4 neurons and CV = 1" and "the
  interval of accurate integration ... decreases linearly with decreasing network size" (lines 378 to 395)
  [opened]. Without outside cues: about 10 to 100 m and 1 to 10 minutes (P22-12) [account]. Noisy inputs that are
  unbiased average out over the network; a biased input does not: "Even if the network were a perfect integrator,
  errors in the input would produce an incorrect position estimate" (P22-13) [account]. Below a threshold of input
  the pattern does not move at all ("pinned"; under about 10 cm/s in one configuration, P22-6) [account]: a dead
  band, which errs in one direction. **The correction loop** (S8b-3) resets the phases from the read-out; the
  integrating stage "must be free of location biases", so what is expected is weighed in "a separate, readout
  stage" (`sreenivasan-fiete-2011-SI` lines 1083 to 1091) [opened]. With read-out fields every 10, 20 or 50 cm
  "the fidelity of integration decreases as readout cell density decreases"; at 50 cm the phases "have completely
  decohered ... by the time the simulated animal first encounters a readout cell's field" and nothing later is
  right; an expectation narrower than the spacing "forces the readout at a given time step to be identical to the
  one in the preceding time step" (lines 1274 to 1286) [opened]. Step sizes there: phase-noise SD 0.033 per 200 ms
  step (lines 1261 to 1262); uncorrected drift "as high as 131 cm" in 36 s in two dimensions (lines 1407 to 1409)
  [opened]. **Counter-case:** an integrator whose own reference slips half a cycle "in less than 10 cycles or about
  1 second" is "completely dependent on nearly continuous corrections" (P22-20) [account]. The integrator is one
  and does not change with the setting; the many maps hang off it: "accurate path integration on one map is hard.
  Doing it on multiple co-existing maps is much harder" (P22-57) [account].
- In the kit: every state that is kept up by adding changes and not by reading the whole again: the map and its
  summaries after each landed place, the ledger, a prefix that grows by appended text, a long worker's own picture
  of the code. As a rule: holding and incrementing are tested apart (does the state move when nothing landed; does
  every kind and size of landed change move it by exactly that change); a rebuild from the code itself is the
  landmark; it comes before the faults added since the last rebuild pass half of what the state's readers have to
  tell apart; what is expected of the code (a guess, a habit) is weighed where the state is read and never mixed
  into the adding.
- Law carried: with independent, unbiased faults of variance s^2 per increment, the squared error after n
  increments is n s^2, so the rebuild interval is at most (d/2s)^2 increments, d the spacing the readers need;
  averaging N independent carriers of the same state divides it by N; a biased fault (a kind of change the updater
  never registers) grows as n, not as its root. In counts [mine]: with a chance eps that one increment leaves the
  state wrong, it is clean after n increments with chance (1 - eps)^n. What each symbol becomes: time becomes n;
  the half period becomes the grain of the state's readers; the network's size becomes independent carriers. No
  counterpart: a smooth position; the kit's faults are discrete (an edge missing, a summary stale).
- Condition carried: unbiased increments: not known; the field's test carries as a measurement (plant one change
  of each kind and size and see whether the state moves by it). A landmark always at hand: met for state a program
  makes from the code (a rebuild costs program time and no tokens, so the interval can be every round and the
  limit does not bind there); not met for state a model made (a summary a model wrote, a worker's own picture, a
  prefix a model has read), where a rebuild costs its tokens again (Q3) and the interval is a quantity.
- Size carried: for illustration [mine]: eps = 1 % gives 37 % clean after 100 landed places and 90 % after 10;
  eps = 0.1 % gives 90 % after 100. eps is not measured for any updater of the kit.
- Group: new: the tree's own shape and upkeep (touches 8 and 9 (a))
- Competes with, depends on: the record's 9 (a) "summaries are updated, not rebuilt" (the Barnes-Hut field) and
  DB-D's held changes; group 8's "the record must be sufficient". Depends on S8b-3 and S8b-5.
- Opened: `burak-fiete-2009` lines 364 to 398; `sreenivasan-fiete-2011-SI` lines 1083 to 1091, 1250 to 1301, 1379
  to 1413.

### S8b-8. The tree of scales: the step between levels that needs the fewest units is e, and the minimum is flat
- From: A10-035 (G13), A10-036 (G14), A10-026 (G2), O6g-1 (Wei 2015, methods, `text.full.txt` lines 133 to 138),
  O6g-2 (lines 140 to 151), O6g-3 (lines 153 to 161), O6g-4 (lines 163 to 181), O6g-6 (lines 199, 206), O6g-9
  (lines 232 to 240), P22-43 (`moser-moser-2014-network-mechanisms-of-grid-cells` lines 208 to 218).
- In the field: the other reading of the same cells: each module refines the one above, like the digits of a
  number. **Law:** to resolve R = range over precision in base b takes N = b log_b R units, least at b = e
  (O6g-1). With a decoder that takes the single best cell at each level: least sum of the ratios at a fixed
  product; all ratios equal, r = R^(1/m), N = d r ln R / ln r, least at r = e (O6g-2); with whole numbers of
  levels r still tends to e as R grows (O6g-3); with the constraints written out (precision of the finest level,
  range of the coarsest, each period at least a multiple of the field width of the level above) every constraint
  binds, the ratio is the same at every level and "r = e, independent of d, c1, c2, L, and R" (O6g-4). The cost
  away from the best step is N_r/N_min = r/(e ln r), "independent of resolution", and the two decoders' minima
  "lie within each others' shallow basins" (O6g-6). **Sizes measured:** successive modules step by 1.42, "the
  square root of 2", in two dimensions (P22-43); 1.64 (six ratios, five rats) and 1.42 (24 ratios, 16 rats)
  (O6g-9); the main text's prediction for two dimensions is about 1.44 to 1.65 (A10-035, round 2) [all account].
  **Conditions:** R large, so that levels and units can be treated as continuous; the same density of cells at
  every level; a decoder that picks one winner per level; the ratios are not whole numbers in the animal.
- In the kit: the tree of summaries over the code (the record's 9 (a)): a reader goes down by reading the
  summaries of a node's r children and opening one. The units of the field are the summaries read on one way
  down. As a rule: with equal summaries, S = r ln R / ln r, least near three children a node and nearly as low
  from two to four.
- Law carried: S(r)/S(e) = r/(e ln r): 1.06 at 2, 1.005 at 3, 1.06 at 4, 1.14 at 5, 1.42 at 8, 2.12 at 16, 4.70 at
  50 [mine]. Where a level costs something fixed besides its summaries (a request of its own, c in units of one
  summary), S = (r + c) ln R / ln r and the least is where r (ln r - 1) = c: c = 0 gives e, 1.5 gives 4, 3 gives
  5, 8.6 gives 8 [mine: the field's law with one term added]. What each symbol becomes: d, the cells per unit of
  period, is the tokens of one summary; the winner-take-all decoder is a reader that opens one child. No
  counterpart: the field chooses its ratios freely; a code's own fan-outs (the files of a folder, the symbols of a
  file) are the problem's.
- Condition carried: equal cost per child at every level: not met as the code stands (a folder of 50 files next
  to one of 3); it can be approached only by levels a program adds or merges. One winner per level: holds while
  one child's summary rules the others out; where a worker needs several children the way down widens (S8b-9).
  Levels free of other cost: met where a program makes the walk (the record's "one walk per area gives the
  prefix"); not met where a model goes down request by request (Q13 a level).
- Size carried: for the record's own case of 10,000 symbols [mine]: 25.0 summaries at e, 25.2 at 3 (8.4 levels),
  26.6 at 4 (6.6 levels), 35.4 at 8 (4.4 levels; the record wrote "five levels, about 40"), 53 at 16. A node of 50
  children read flat costs 50; cut into two levels of about 7 it costs 14.
- Group: new: the tree's own shape and upkeep (touches 9 (a))
- Competes with, depends on: S8b-1 with S8b-10 (parts of like size with no order between them: correction, but no
  nearness); the Barnes-Hut opening rule of 9 (a) (which opens by estimated error, not one winner); S8a's supply
  tree (a tree that hands out work, with its own law of shape).
- Opened: account only (the new entries give the derivation in full; none is marked doubtful).

