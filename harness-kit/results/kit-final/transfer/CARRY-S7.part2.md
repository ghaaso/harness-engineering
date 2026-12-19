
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

### S7-8. The walk handed over as a flat list (threading)
- From: `FIELD-TREE-barnes-hut.md`: A9-055. `ACC-P16`: P16-5. `ACC-O6`: O6-1, O6-8.
- In the field: after the build "all that is needed for each internal node is the information which node would be
  the next one to look at in case the node needs to be opened, or alternatively, which is the next node in line";
  the eight child links are written over by these two and by the summary (`gadget2-springel2005/text.txt` lines
  462 to 468) [opened]. The walk is then a loop without a stack, on two links called More and Next (P16-5,
  Algorithm 1; O6-1, O6-8) [account], likened to a document whose page links "to a page which discusses the next
  topic" and optionally to "the present topic in more detail" (P16-5). **Its limit:** "Even with threading,
  scanning the tree is expensive ... these nodes are scattered in memory and are accessed in random order.
  Moreover, the sequence of operations is hard to predict, thwarting many of the optimizations attempted by
  modern compilers"; the remedy is S7-6's list, in which "everything is in a linear format" and fit for vector
  units, threads and special hardware (`barnes2026-treecode2/text.txt` lines 2241 to 2248) [opened].
- In the kit: the walk is done by a program and its result is a flat text in walk order. A model does not walk.
  Each summary carries the name under which its node is opened (More), and the order of the prefix is the order
  of Next.
- Law carried: the cost of reaching nodes one at a time in no foreseeable order. For a worker that is a model
  each opening is a request that reads its window again (R1), so a walk by a model costs about (nodes visited) x
  (window). The field gives no formula.
- Condition carried: met by choice.
- Size carried: the field's: half the time went to searching before, 90 to 95 % to summing after (S7-6). In the
  kit: Q6's ratio (13 to 39 tokens paid for each token taken in, measured on reading sessions) is the price of
  walking by requests [mine].
- Group: 9 (a), with R1.
- Competes with, depends on: depends on S7-6.
- Opened: `gadget2-springel2005/text.txt` 462 to 468; `barnes2026-treecode2/text.txt` 2240 to 2248.

### S7-9. Thin summaries at many nodes against thick summaries at few
- From: `FIELD-TREE-barnes-hut.md`: A9-051, A9-057, A9-068. `ACC-P14`: P14-22. `ACC-P16`: P16-2, P16-9, P16-22,
  P16-30, P16-48. `ACC-P17`: P17-62, P17-64.
- In the field: "Higher order typically allows larger cell-opening angles, i.e. for a desired accuracy fewer
  interactions need to be evaluated. This advantage is partially compensated by the increased complexity per
  evaluation and the higher tree construction and tree storage overhead, such that the performance as a function
  of multipole order forms a broad maximum, where the precise location of the optimum may depend sensitively on
  fine details of the software implementation" (`gadget2-springel2005/text.txt` lines 456 to 458) [opened]. The
  same page records three authors at three orders and this code going "deliberately ... back to monopole moments"
  for memory and for updates [opened]. **Costs:** a use costs p^4, or p^3 with reduced moments (P14-22); measured
  p^2.3 for p up to 10 (P16-22) [account]. **Laws:** error as theta^(3.3 +- 0.3) with quadrupoles and
  theta^(2.4 +- 0.3) without; time as theta^-2.5; so error as time^-1.4 (P16-9, with P16-6) [account]. Dropping
  quadrupoles: "the saving in computing time is relatively modest, while the additional errors incurred are quite
  large" (P16-2); the guide's sentence that quadrupoles improve accuracy "at a fairly modest computational cost"
  (A9-051) was not opened. With cost as p^2.3/theta^3 and each use aimed at one error, the cheapest angle is
  e^(-2.3/3) ~ 0.46, "independent of p" (P16-26, carried in S7-4). "maximal efficiency at given accuracy is
  obtained at a unique choice of (p, theta) ... low orders p are optimal for low accuracies, while high
  accuracies are most efficiently obtained with high orders, instead of an increasing number of interactions"
  (P16-48, line 712). At the best order "when reducing the error by a factor ten, the computational costs rise
  only by a factor ~ 1.5" (P16-30). "At theta ~ 1, the expansion order has little effect on the errors" (P16-25,
  carried in S7-4). Truncation: the error goes as alpha^P with alpha = 0.5469 in two dimensions, and "the global
  error is in most cases similar to the (worst case) local truncation error" (P17-62). In three dimensions the
  list grows from 27 to 189 and the terms from log(1/eps) to its square: the plain extension "performs quite
  poorly (especially at high accuracies)" (P17-64) [account].
- In the kit: the tokens in one summary (p) against the number of nodes opened (theta).
- Law carried: tokens of a prefix = (list per level x levels) x (tokens per summary) + the opened text; for a
  wanted share of misses there is one cheapest pair. Loose targets: thin summaries. Tight targets: thicker
  summaries, not more opening. This needs two curves the kit does not have: misses against the size of a summary,
  and misses against openness. No counterpart: the exponents.
- Condition carried: "near theta = 1 the order has little effect" becomes: where nodes are used close to their
  border a thicker summary does not help and only opening does. The broad maximum carries as it stands: in the
  field the best order moved with details of the code, and three authors stood at three orders.
- Size carried: the field's: 1.5 times the cost for a tenth of the error at the best order; cheapest angle 0.46.
  In the kit: none. To be measured (list e, 6).
- Group: 9 (a).
- Competes with, depends on: competes with S7-2 and S7-4 (more opening) and with S7-16 (repeats); depends on
  S7-3.
- Opened: `gadget2-springel2005/text.txt` 454 to 459. The rest account only.

### S7-10. Group-to-group work: summaries passed up, exchanged at each level, passed down
- From: `ACC-P14`: P14-4, P14-6, P14-7, P14-8, P14-9, P14-10. `ACC-P16`: P16-20, P16-21, P16-31, P16-37, P16-38,
  P16-43, P16-46, P16-47. `ACC-P17`: P17-8, P17-11, P17-14, P17-15, P17-16, P17-18, P17-19, P17-46, P17-57,
  P17-58, P17-59, P17-60, P17-61, P17-63, P17-68, P17-76, P17-83.
- In the field: work between a body and a node scales as N log N "because all particles were 'accessed' at every
  level" (P17-16, line 1400); work between nodes as N: "The methods which allow nodes to interact have a scaling
  behavior of O(N) ... Generally, node-node interactions are extremely complex" (P14-9) [account]. **The
  mechanism, in five steps** (P17-61) [account]: summaries of the leaves; parents' from their children's, finer to
  coarser; each box takes in, as one incoming summary, the outgoing summaries of its interaction list, which is
  the boxes of its own level that do not touch it and whose parents touch its parent; coarser to finer, each
  child adds its parent's incoming summary, moved to its own centre; at the leaf the incoming summary is
  evaluated and the near neighbours are done directly. "The trick is to organize the computation so that each
  conversion happens at its appropriate length-scale" (P17-59). The far field of a leaf is "the union of the
  interaction lists of the box and of all its ancestors" (P17-61). One conversion "replaces many" body-to-node
  uses "because it accounts for all sink positions within the sink cell", and the approach "is beneficial only if
  the forces for a large fraction of the sinks within a cell are to be computed simultaneously" (P16-20)
  [account]. **Sizes:** the list is 27 boxes in two dimensions and 189 in three, or 875 with 125 near when
  second neighbours count as near (P17-11, P17-18, P17-19; P14-6). One level alone: best with N^(2/3) boxes,
  giving N^(4/3) (P17-58). The occupancy of a leaf balances the terms: the count is N p + 29 (N/s) p^2 + N p +
  9 N s in two dimensions, and "Choosing s = p, this yields 40 N p"; in three, 189 (N/s) p^4 + 2 N p^2 + 27 N s,
  about 150 N p^2 at s = 2 p^2 (P17-16, P17-19; both formulas are garbled in the plain copy and the readings are
  fixed by their stated sums [mine]); "about 100 points per box is often reasonable" (P17-60) [account]. The
  adaptive form is one walk over pairs from the root with itself, splitting "the larger of the two" (P16-21,
  P16-43); taken mutually, both nodes are "sink and source simultaneously" and the third law holds "by
  construction" (P16-37) [account]. **Measured:** force time "very well fit by the power-law propto
  N^(0.929 +- 0.001)" (`dehnen2002.utf8.txt` line 657) [opened]; N^0.87 at relative errors of 10^-7, with the
  conversions taking 11.4 of about 13 s at N = 10^7 (P16-31); ten times and more faster than a tree code (P16-47)
  [account]. **Against it, in the field's own record:** "The asymptotic rates, O(N log N) vs. O(N), do not tell
  the whole story. Based on Greengard's estimate of 1752 N pair interactions per time-step, and our empirical
  observation that the BH algorithm with theta = 0.8 requires approximately 15-35 N log2 N ..., the asymptotic
  regime in which Greengard's algorithm is expected to be superior is near N ~ 10^15 ... the exact value of the
  crossover point depends exponentially on the precise constants ... The turnover point can be changed by many
  orders of magnitude by relatively small adjustments in parameters or algorithms" (Salmon, lines 1149 to 1155)
  [opened]. Eleven years on, "the FMM in its traditional form cannot compete with the tree code" in this use,
  and a form with an adjustable angle and mutual pairs did (`dehnen2002.utf8.txt` line 19) [opened]. A review of
  2008: the O(N) claim "seems implementation dependent and has been debated" (P17-46). The tree code's "firm
  distinction between the force calculation and the tree construction phase makes effective parallelization much
  easier", and the node-to-node methods "require considerably more bookkeeping" with load balance "considerably
  harder" (Salmon, lines 1146 to 1148) [opened]. **Catches:** the conversion needs more terms than the plain
  far-field use for the same accuracy, (3/4)^p against (sqrt(3)/3)^p (P17-19); "it is another matter entirely to
  write a code that actually achieves high practical performance" (P17-68); a variant that moves whole clumps
  gives no tides between two of them unless both are divided (P14-7) [account].
- In the kit: the tree of prefixes of the record's group 6, point 1 (a) ("what all need at the root, what an area
  needs below it, the place last"). This mechanism is the rule for what stands at which level: at an area's level
  of the prefix stand the summaries of its interaction list, the nodes that are far for this area and were near
  for its parent; everything farther already stands in the parent's level; the full text of direct neighbours
  stands at the leaf.
- Law carried: the tokens of all prefixes together go as N and not as N log N, because a far summary is held
  once, at the highest level whose whole area may use it unopened, and is inherited below. The list at a level is
  counted from the map (S7-3). The size of a leaf: with s items in a leaf the cost has the field's form
  A N/s + B N s, least at s = sqrt(A/B) [mine], A and B the kit's token costs of the list part and of the near
  part per item.
- Condition carried: "a large fraction of the sinks within a cell ... computed simultaneously" becomes: many
  places of an area in work in one round. Met in a wide job; broken in a job of a handful of places, where the
  walk per place of S7-2 to S7-4 is the field's form. The shared levels must be the same text for every area
  below them (Q4, Q5), which holds only if summaries stay fixed through the round (S7-11, S7-19). The constants:
  the field's own lesson is that they decide, by many orders, and nobody has them for the kit.
- Size carried: the field's: N^0.87 to N^0.93; 27 and 189; about 100 to a leaf. In the kit: none can be computed.
- Group: 6 (point 1 (a)) and 9 (a).
- Competes with, depends on: competes with a walk per place and with S7-6's one list per area without levels.
  Depends on S7-7.
- Opened: Salmon 1140 to 1155; `dehnen2002.utf8.txt` lines 19 and 657. The rest account only.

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

### S7-12. Each part at its own pace: steps in powers of two, eras, a step that changes by two at most
- From: `FIELD-TREE-barnes-hut.md`: A9-059, A9-061. `ACC-P16`: P16-35. `ACC-P17`: P17-23, P17-24, P17-25, P17-26,
  P17-27, P17-28, P17-29, P17-30, P17-31, P17-32, P17-33, P17-34, P17-35, P17-36, P17-37.
- In the field: one adaptive step shared by all "can correctly follow a close encounter, but ... all the other
  particles of the system are evolved on the timescale of the encounter, which may be several orders of magnitude
  smaller than the global timescale, resulting essentially in a freezing of the system" (P17-37) [account]. So
  each body has its own step, held to blocks: the step at level n is the largest divided by 2^(n-1)
  (`makino-etal2006-blocktimesteps/text.txt` lines 102 to 105; printed "tn = 2n-1 t1" with "t1 ... the maximum
  time step length") [opened]; many bodies then share a step and all positions are predicted "only once per block
  time step" (P17-23). One criterion for the step: tau <= eta ||T||^(-1/4) from the tidal field (P16-35)
  [account]. **Two ways it goes wrong.** (a) A step held to blocks and chosen by iterating a smooth criterion need
  not settle: with h = 0.502 falling at 0.01 the iterates go 0.5, 0.25, 0.5 without end; this holds for
  0.50125 < h < 0.5025, "about one quarter of one percent of the time ... far too frequent to be negligible"
  (lines 118 to 166) [opened]; taking the smaller of the two costs a third force calculation and is still not
  symmetric (P17-27). (b) Trying the largest aligned step first can jump 1,024-fold over what had forced the
  small steps (P17-28) [account]. **The scheme that works** (P17-29) [account]: a step changes by a factor of two
  at most in either direction; it grows only at even times; "The direction of consideration is always from larger
  to smaller, never from smaller to larger"; condition: a criterion strict enough that a factor of two will do.
  **Eras:** a body's step depends on others' futures, "a circular dependence"; it is cut by a longest step, after
  which all are level; inside the era a first pass stores every state and later passes use them (P17-31, P17-32);
  "at least three iterations were necessary", six used; with an era near "the harmonic mean of the time steps of
  all particles" the memory is "less than twice" and the CPU "less than a factor two" more (P17-33, P17-36)
  [account]. **Result:** a drift linear in time becomes one as its square root; the gain "grows with N, as
  N^(2/3)"; at N = 100 "the same effect could be achieved in a computationally cheaper way by reducing the step
  size by a factor of 10"; over 10^7 crossing times it is "a factor of roughly 10^3.5" (lines 374 to 401; the
  exponents' signs are read from "N 1/3", "N 4/3", "N 2/3") [opened]. **Limits:** steps of one's own are not
  formally symplectic (A9-061) [account]; of two orders of the same steps one's error "grows four times slower
  ..., despite being of equal computational cost" (`gadget2-springel2005/text.txt` lines 1039 and 1066 to 1067)
  [opened]. "The reason that our scheme is somewhat complicated is purely empirical: all else failed" (P17-36).
- In the kit: how often each area's view (its prefix, its neighbours' summaries) is made anew, and how long a
  round is.
- Law carried: (1) one shared rate set by the busiest area holds every worker to that area's pace. (2) Rates in
  powers of two under a longest interval, so that many areas renew together and one preparation serves them.
  (3) A setting held to steps and worked out again from its own outcome can alternate without end: it moves one
  step at a time, grows only at aligned points, and is tested downward. (4) A round is an era: every area level
  at its end and nothing from after it needed; with its length near the harmonic mean of the areas' own
  intervals the stores and the work are each under twice. The step becomes an area's interval of renewal; the
  criterion h becomes the landings per unit of time in and next to the area. No counterpart: time symmetry, the
  energy integral, the N^(2/3) law.
- Condition carried: (3) holds for any sizing the kit works out again in steps (variants per place, the size of a
  piece, the model's tier); the quarter of one per cent is the example's. (4) meets the record's group 2, point 5
  (preparation closed during a round) and gives the round a length. Whether areas' own rates differ by orders,
  which is what makes (1) bind, is not known; countable from transcripts as landings per area per job.
- Size carried: the field's: two per change; an era's cost under twice; 0.25 %. In the kit [mine]: Q4's lapse is
  a floor under the longest interval that is of use for a prefix a model reads: an area renewed less often than
  every T_L pays a write to the cache at each renewal in any case.
- Group: 5; also 2 (point 5) and the record's section 5, row 3.
- Competes with, depends on: competes with adding found work at once (section 5, row 3).
- Opened: `makino-etal2006-blocktimesteps/text.txt` 100 to 168 and 374 to 401; `gadget2-springel2005/text.txt`
  1039 and 1066 to 1067. The rest account only.

### S7-13. A part with another law of distance gets a method of its own
- From: `FIELD-TREE-barnes-hut.md`: A9-060, A9-062, A9-063, A9-070. `ACC-P14`: P14-1, P14-2, P14-3. `ACC-P15`:
  P15-24, P15-29. `ACC-P17`: P17-9, P17-39, P17-40, P17-41, P17-44, P17-47, P17-49, P17-50, P17-77, P17-78.
- In the field: "Lots of problems can be partitioned as: A 'coarse' problem that captures long-range effects; A
  'fine' problem that handles local effects" (P17-78) [account]. **The forms.** The far force on a mesh costs as
  N and is blind below "a few mesh spacings" (P14-2, P17-47; "excellent agreement on large scales, but not on
  small scales", P15-29). The near part summed directly: under strong clustering it slows "significantly ... to
  O(N^2)" (P17-50; P14-3). The far part on a long step for all and the near part on short steps of its own
  (A9-060, A9-070) [account]. A correction that is "negligibly small" near and large far: done inside the main
  walk it led "to roughly a doubling of the computational cost"; it is now done "in a separate tree walk", opened
  coarsely where it is small (`gadget2-springel2005/text.txt` lines 577 to 581) [opened]. The same tree answers
  another question under another test: for neighbour search a node is opened on "any geometric overlap" with the
  search region, and each node stores "the maximum SPH smoothing length occuring among all particles represented
  by the node" so that no pair is lost (lines 554 to 560) [opened]. **By regime:** exact sums for N under a few
  times 10^4 or where exactness is the point: about 1 s per force evaluation at N = 10^4 and "more than a week"
  at 10^7 on one core (P17-39; P14-1), and in parallel "load imbalances may saturate the gain" (P17-44); a
  statistical description where relaxation is slow, 6N + 1 dimensions to 6 + 1 (P17-41); a fitted basis, the most
  accurate at fixed resources "provided that the set of basis function is appropriately selected. This limits in
  practice a general application" (P17-49); "the most appropriate technique to use depends on the specific
  context" (P17-40) [account]. Where the kernel dies off fast no tree is used: one even mesh and the nearest
  (2n + 1)^2 boxes, error about e^(-n^2/4); it "performs worst when sources are uniformly distributed" (P17-9).
  Two methods in sequence, handed over at the point where the first stops being valid (P15-24) [account].
- In the kit: text whose bearing does not fall with distance (conventions, build rules, the request) does not go
  through the opening rule; it has a pass and a place of its own, the root of the prefix. And the reverse: one
  even, coarse page of the whole codebase serves the far part for every place at one cost.
- Law carried: a part with another law of distance that is handled inside the main rule doubles the cost; apart,
  it is opened only where it is large. The coarse page's limit: nothing finer than a few of its cells can be read
  from it. The near part grows toward the square where the code is clumped (a hub next to everything): there the
  near list itself needs the tree.
- Condition carried: a program can tell the two kinds of text apart (rule files, configuration, the request):
  met. Clumping is counted from the map (items with very many users).
- Size carried: the field's: a doubling avoided. In the kit: none.
- Group: 9 (a) (the record's "own pass") and 6 (point 1 (a): the root).
- Competes with, depends on: competes with S7-1 for the far part.
- Opened: `gadget2-springel2005/text.txt` 553 to 560 and 571 to 581. The rest account only.
