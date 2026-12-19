# CARRY-S7: the Barnes-Hut tree code and database engines, carried into the kit's terms

Session S7 of step 3 of the kit's final-design round (Fable), 10 December 2026, on the brief
`research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. His words (`KIT-FINAL-DESIGN-STATE.md` lines 7 to 21;
`KIT-REDO-STATE.md`, "His words for this round") outrank this file.

**Standing. Nothing here was run, built, simulated, fetched or tried. Nothing is designed, chosen, ranked or judged.**
Every size given for the kit is arithmetic on a field's law with numbers named in the line, and is marked. Where the
line says "for illustration" the numbers were chosen to show a law's shape and are not estimates of the kit.

**Accounts carried** (375 entries): the old accounts `FIELD-TREE-barnes-hut.md` and `FIELD-TREE-database.md` by the
rows of `STEP1-MAP.jsonl` (A9-001 to A9-049 database, A9-050 to A9-075 tree code: 75 rows); the new accounts
`ACC-P14-barnes-hut.md` (P14-1 to P14-43), `ACC-P15-barnes-hut.md` (P15-1 to P15-34), `ACC-P16-barnes-hut.md`
(P16-1 to P16-48), `ACC-P17-barnes-hut.md` (P17-1 to P17-88), `ACC-O6-barnes-hut.md` (O6-1 to O6-14) and
`ACC-P19-database.md` (P19-1 to P19-73): 300 entries. Each entry's source place is in its account; a "From" line
gives the entry ids and, where it matters, the place.

**Marks.** [opened] I opened the plain copy at the lines named, in this session. [account] taken from the account
entry; the place was not opened by me. [mine] my own arithmetic or inference, which no text states.

**The kit's quantities** are those of `TRANSFER.md` section 2: Q1 to Q14 and R1 to R3. Symbols used below for the
kit: P the tokens of a prefix; r and w the weight on the plan's meter of a token read from the cache and of a token
written to it, each against a fresh input token (Q3: not measured); n the places one prefix serves; T_L the time
after which a cache entry lapses without a hit (Q4: 5 minutes for helpers and workflow agents, read and not
exercised).

**The groups** are the ten of `TRANSFER.md` section 3. Three new ones are named here: *the tree's own shape and
upkeep* (S7-7, S7-11, S7-27, S7-28), *batched work through levels* (S7-19), *measuring the result* (S7-15, S7-17).

Contents: part 1 the tree code, S7-1 to S7-6 · part 2 the tree code, S7-7 to S7-13 · part 3 the tree code among
many workers and its errors, S7-14 to S7-18 · part 4 database engines, S7-19 to S7-30 · part 5 the five lists
(a) to (e).

---

## The Barnes-Hut tree code and its relatives

### S7-1. A summary stands for a far group, to an accuracy that is stated first
- From: `FIELD-TREE-barnes-hut.md`: A9-064. `ACC-P14`: P14-5, P14-16, P14-26, P14-28, P14-30, P14-31. `ACC-P17`:
  P17-1, P17-2, P17-3, P17-4, P17-10, P17-17, P17-55, P17-56, P17-65, P17-66, P17-69, P17-79, P17-84.
- In the field: the sources of a region are replaced, for every target far enough away, by a short series of p
  terms made once from the sources alone; the target brings only its own position. Work: P(M + N) in place of M N
  (P17-56, lines 64 to 93) [account]. **Law of the error:** after p terms about (b/d)^(p+1), b the region's radius
  and d the distance; (1/2)^p at a separation of one diameter (P17-10, line 1045); "completely unreliable for
  b/d > 1" (P14-32, eq. 6.2) [account]. **Its conditions, each stated by the field:** (i) an accuracy is stated
  first: "Once it is admitted that the result of a calculation is needed only to a certain accuracy, then
  approximations can be used", called "absolutely crucial" (P17-3, lines 184 to 191); (ii) contributions add: the
  potential is linear in the density, so space is cut into disjoint regions and their parts summed (P14-16,
  eq. 3.4); (iii) source and target separate: a form in which one variable "depends on both the source and the
  target locations" cannot "expand the field due to a large number of sources" (P17-17, line 1562); (iv) the
  kernel is smooth away from its source (P17-56); (v) the number of terms needed does not grow with the region:
  for oscillatory kernels "the interaction ranks ... depend on the size of the boxes involved and get prohibitively
  large at the higher levels of the tree", and the scheme "breaks down" past "a few dozen wave-lengths" (P17-65,
  lines 1176 to 1180) [account]. **What a guaranteed bound hides:** the worst case sits in one direction and "the
  typical value ... is much less than the maximum" (P14-29); for points drawn from a density the expected term is
  the density's own and the scatter falls as 1/N_eff (P14-30); a bound on the potential is not one on its
  gradient: the acceleration's carries a further (1 - b/d)^-1 and a factor near n, and for a uniform cube the
  first mean term is 7/480 for the potential and 7/96 for the acceleration: "analysis of the potential only can be
  misleading" (P14-28, P14-31) [account]. Where no series is at hand, a box's outside effect is carried by "a
  point distribution on [its] bounding circle. Distribution becomes expansion", for "smooth enough kernels"
  (P17-84, lines 216 to 228); such forms exist because re-deriving the operators for each kernel is "quite labor
  intense" (P17-66) [account].
- In the kit: the summary at a node of the tree over the code (group 9 (a)): a short text made once from the node
  alone, given in place of the node to every place far from it. As a rule: a node far from a place is given as its
  summary, and the place adds nothing to it.
- Law carried: the work law carries as a count: summaries are made once per node and read by every place that is
  far, in place of each place reading each far node. In the error law b becomes what lies under the node, d the
  place's distance from it along the map's edges, p the size of the summary. **The power law itself has no
  counterpart:** no entry says that what a place needs from far code falls as a power of distance. The shape of
  misses against distance is a measurement (list e, 2).
- Condition carried: (i) met by choice (the record's 9 (a) has "a set share"). (ii) broken: what a place needs of
  two far modules is not the sum of what it needs of each; one far item can be needed wholly. The problem's.
  (iii) met when the summary is made from the node alone (a program's list of what the node offers outward);
  broken for a summary written for one reader. (iv) not known. (v) not known, and it is the field's own failure
  case: if what far places can need from a node grows with the node's size, summaries grow without limit at the
  top of the tree and the scheme fails there first. Countable from the map: items used from outside, per node,
  against the node's size. The point-distribution form carries as a summary made of the node's real border items
  (the signatures other nodes use), which the map can list, and not of a description. The warning on bounds
  carries as stated: a bound on a quantity that is easy to bound says little about the quantity that is used.
- Size carried: the field's: (1/2)^p at one diameter. In the kit: none can be computed. To be measured: the share
  of misses against distance and against the size of the summary.
- Group: 9 (a).
- Competes with, depends on: depends on S7-2 (when a summary may be used) and S7-7 (the tree). Competes with
  S7-13's uniform coarse page for the far part.
- Opened: account only. (A9-064 names the round-2 mechanism; its added sentence was not opened and is not used.)

### S7-2. The opening rule: size over distance; where it fails without bound; the forms that cannot fail
- From: `FIELD-TREE-barnes-hut.md`: A9-050, A9-066, A9-067. `ACC-P14`: P14-29, P14-32, P14-34, P14-36, P14-37.
  `ACC-P16`: P16-3, P16-39. `ACC-P17`: P17-45, P17-70, P17-73, P17-82. `ACC-O6`: O6-7.
- In the field: a cell of size l at distance d is used unopened if d > l/theta. The critical radius is stored per
  cell when the cell is summarised, in one of four forms (`text-treeload.c.txt` lines 229 to 256) [opened]:
  theta = 0, always open; the 1986 rule, (l/theta)^2; Salmon and Warren's, (b_max/theta)^2 with b_max the largest
  distance from the centre of mass to a corner; the default, (l/theta + delta)^2 with delta the offset of the
  centre of mass from the geometric centre. **Law of the failure:** the error bound carries (d - b)^-1 for the
  potential and (d - b)^-2 for the acceleration: "the maximum possible error increases as an inverse power of the
  distance from the point to the boundary" (P14-34, eqs. 6.5 and 6.6). With distance taken to the centre of mass,
  "for any value of theta > 1/sqrt(3) ~ 0.58, there may be no distance at all between a test point and the
  boundary of a multipole approximated cell"; the errors "can completely destroy a simulation"; the case "actually
  arose in a 'real' simulation before we were aware of its existence, so it may not be 'solved' by asserting that
  it will not occur in practice" (P14-34, p. 149 to 154) [account]. The two published tests that had confirmed
  the rule's accuracy used galaxies colliding along an axis and one sphere, in which "the pathology does not
  arise" (same entry). **The forms that cannot fail** (Salmon 6.6, lines 5085 to 5129) [opened]: distance to the
  cell's edge, where the separation is "by construction, always greater than zero"; distance to the centre under
  the L-infinity metric with theta < 1; under the Cartesian metric with theta < 1/sqrt(3). The default rule above
  opens every cell holding the body for theta < 2/sqrt(3) ~ 1.16 (P16-3, line 261) [account]. For two nodes: well
  separated when |R| > (r_A,max + r_B,max)/theta, r_max a bound on any member's distance from the centre (P16-39,
  eqs. 9 and 10) [account]. **What safety costs**, in the field's unit F_oc (S7-3): at the safe bound F_oc is
  above 28 pi sqrt(3) (about 152) for the Cartesian centre rule, above 252 for Manhattan, above 56 for L-infinity,
  and 56 is "approximately the same overall speed as a BH OpeningCriterion with theta_BH ~ 0.8. Values of theta_BH
  that large exhibit the detonating galaxy pathology" [opened]. The regions of equal error "are not at all round.
  They follow, more-or-less, the shape of the cubical volume" (P14-29). The test runs about as often as the pair
  force, so it is a compare of squared distances with an early exit (P14-37). A rule that uses the cell's geometry
  and not its contents "is advantageous for parallelization" (P14-37, p. 166; S7-14). Typical accuracy: about 1 %
  on average at theta = 1 with quadrupoles, and "certain pathological configurations can give much larger errors"
  (P17-73); a review's wording: it "works well to keep the average force error low, but ... unbound errors can
  arise for rare, but astrophysically reasonable configurations" (P17-45, lines 167 to 169) [account]. The rule
  "can ... produce rather large worst-case force errors ... When getting very close or within the node, the error
  can even become unbounded" (`gadget2-springel2005/text.txt` lines 540 to 542) [opened].
- In the kit: the rule of 9 (a) that says, for a place and a node, summary or full text. As a rule the kit could
  follow: the node is opened when the distance from the place to the nearest member of the node is under the
  node's extent over theta; the distance is taken to the nearest member, never to where the node's weight sits.
- Law carried: l becomes the node's extent (the longest way from its border to a member, or its size in tokens),
  d the edge distance from the place to the node's nearest member, theta the one setting. The (d - b)^-2 law
  reads: what a miss costs grows without bound as the place nears the node's border, and no average shows it.
  No counterpart: the constants 1/sqrt(3), 2/sqrt(3) and 1, which are the geometry of a cube.
- Condition carried: the failure's condition is met in code: a large node whose used part sits at one corner next
  to the place (a big module of which one function is the place's direct neighbour) is the field's case. The
  remedy's condition is met if a program measures distance to the nearest member; the map holds the edges. Not
  known: theta for a given share of misses. The field's warning on tests carries: a test set in which the
  failing arrangement cannot occur confirms nothing about it.
- Size carried: the field's: the safe boxy rule at F_oc 56 runs at the speed at which the centre rule fails, and
  the centre rule made safe costs F_oc 152. In the kit: the list per level under the edge distance is a count
  from the map (S7-3).
- Group: 9 (a).
- Competes with, depends on: competes with S7-4 (opening by estimated error). Depends on S7-5 (guards). Feeds
  S7-14 (a rule on fixed attributes can be applied before the round).
- Opened: `text-treeload.c.txt` 229 to 256; Salmon 5085 to 5129; `gadget2-springel2005/text.txt` 540 to 551. The
  rest account only.

### S7-3. What the walk costs: the list at each level times the number of levels
- From: `ACC-P14`: P14-24, P14-25, P14-35. `ACC-P16`: P16-6. `ACC-P17`: P17-5, P17-6, P17-71. `ACC-O6`: O6-9.
- In the field: at each level a body uses the cells that lie where the cell itself need not be opened and its
  parent must be: the volume V_mid. F_oc = V_mid/V_cell "is the only characteristic of the OpeningCriterion which
  influences the total number of interactions computed" (P14-35) [account]. **Law:** body-cell uses
  <= F_oc N log_8(d_(m+1) N/(m+1)); body-body uses ~ b_m F_oc N m, b_1 = 0.52 to b_20 = 0.79 (P14-24, eqs. 4.63
  and 4.74; the second a conjecture) [account]. F_oc for the 1986 rule is (4 pi/3)(2/theta)^3 - (4 pi/3)(1/theta)^3
  (eq. 6.7), that is 29.3/theta^3 [mine]: 29 at theta 1, 57 at 0.8, 150 at 0.58. "Nint is approximately
  proportional to log8 N, with a constant of proportionality roughly of order 100, i.e., Foc" (Salmon line 6848)
  [opened]. Counted: 15 to 35 N log_2 N pair uses a step at theta 0.8 (P14-10); 200 to 4,000 uses a particle in
  the GADGET-2 tests (A9-066) [account]; time as theta^-2.5; time against N with slope 1.13 at theta 1.0 and 1.25
  at 0.4, where N log N alone gives 1.08 (P16-6) [account]. The guide's code sizes its lists ahead as
  0.75 x 216 x depth x theta^-2.5 and stops the run on overflow (O6-9) [account]. With a fixed separation of one
  box: at most 3 far panels a level in one dimension (P17-6, line 660), 27 in two and 189 in three (S7-10), which
  is 6^d - 3^d [mine]. Always the largest admissible panel: two series of the level above in place of four halve
  that part (P17-5). **Counter-example:** bodies clumped "exponentially closely" on a line force N(N - 1)/2 uses
  under any rule; "clearly contrived" (P14-24, p. 84); "Pathological particle distributions can generate much
  deeper trees" (P16-6, line 141). In d dimensions the counts keep their form with other constants, not given
  (P14-25) [account].
- In the kit: the number of summaries in a place's prefix, which is the size of 9 (a).
- Law carried: summaries for a place = (the list at each level) x (levels). Levels: S7-7. The list at a level is
  the set of nodes whose parent is opened for the place and which are not opened themselves. In space it is
  F_oc(theta, d). For code it has no geometric counterpart: it is the number of nodes at each level within the
  opening distance of the place along the map's edges, and a program counts it from the map.
- Condition carried: the bound holds for items "drawn independently from an underlying distribution", without
  clumping beyond limit. Code has clumps (one file used by half the repository). The counter-example's form in
  code is a chain of ever smaller nodes each next to the place. Cannot be known without the count.
- Size carried: the record's figure (`TRANSFER.md` lines 903 to 905), "five levels, about 40 summaries" for 10,000
  symbols at a fan-out of 8, is (fan-out - 1) x levels: the list of a pure tree distance, in which a place meets
  only the siblings of its ancestors. The depth agrees with the field's law: log_8(5.2 x 10,000) = 5.2 [mine,
  with d_1 of Salmon's Table 2.1]. The list per level does not: in a space with neighbours on every side the
  field's list is 29 to 150 a level (theta 1 to 0.58), which at 5.2 levels is 150 to 780 summaries [mine], 4 to
  20 times the record's 40. Which of the two a codebase is nearer to is the count of list e, 1.
- Group: 9 (a).
- Competes with, depends on: depends on S7-2 (theta) and S7-7 (levels).
- Opened: Salmon 6846 to 6856. The rest account only.

### S7-4. Opening by the error each use would add, set against the answer's own size
- From: `FIELD-TREE-barnes-hut.md`: A9-053. `ACC-P16`: P16-25, P16-26, P16-28, P16-29, P16-33, P16-40, P16-45.
  `ACC-P17`: P17-48.
- In the field: a geometric rule holds each node's relative error; the total is the sum of absolute errors, so
  the nodes of much mass rule it: "these interactions will dominate the total error of any body's acceleration"
  (P16-40). Under the simple rule (theta 0.4, p 8, N 10^7) the error is "monomodal, but very wide", with tails
  "containing only 1% of the particles but reaching up to 1000 times the median error" (P16-26, lines 977 to 981)
  [account]. Three remedies. (a) GADGET-2: a node of mass M and extent l at distance r is used if
  G M/r^2 x (l/r)^2 <= alpha |a|, "where |a| is the size of the total acceleration obtained in the last timestep";
  it "tries to limit the absolute force error introduced in each particle-node interaction by comparing a rough
  estimate of the truncation error with the size of the total expected force" (lines 482 to 486) [opened].
  Tolerances 0.0005 to 0.02 were set against angles 0.3 to 0.8: "At the same computational cost, the relative
  criterion always delivers somewhat more accurate forces", at the 99.9th and the 50th percentile, in one
  galaxy-collision model (lines 530 to 533) [opened]. At the first step there is no last value: the angle rule is
  used and the forces are computed again (lines 537 to 539) [opened]. (b) Dehnen 2002: the tolerance by mass,
  theta^(p+2)/(1 - theta)^2 = theta_min^(p+2)/(1 - theta_min)^2 x (M/M_tot)^(-1/3), so "theta propto M^(-1/15)
  for d = 3, p = 3": "a very weak decrease"; fewer errors at equal uses for N > 10^4, more so as N grows (P16-40,
  P16-45) [account]. (c) Dehnen 2014: accept if theta < 1 and E M_A/r^2 < eps x min_b{a_b}, E an estimate in O(p)
  steps from the source's multipole power and the sink's radius, which over-states by more than ten for "hardly
  any" use (P16-25, P16-28). **Result:** "remarkably narrow with a median error ~ eps as targeted, a steep
  truncation towards large errors, and a maximum error ~ 10 eps"; against the simple rule "maximum errors are more
  than 2 orders of magnitude smaller", "achieved without increasing the overall computational effort" (lines 1012
  to 1021) [account]. **Where the scale comes from:** the last step (free; needs a starter; brings "an artificial
  arrow of time"), or a first pass at the lowest order whose values have "rms relative errors of ~ 15%" at an
  effort "much smaller" than the main pass, after which the errors are "only very slightly worse" than with exact
  scales: "rough estimates should suffice" (P16-29) [account]. Named and not measured: an accuracy per sink; the
  lowest order that meets the rule, use by use (P16-33). The same form on meshes: a coarse solution first, then
  refinement where the estimated truncation error is highest (P17-48) [account].
- In the kit: 9 (a)'s opening rule made per place. As a rule: each place has an allowed share of misses; a node
  is opened where (what its summary leaves out) x (how much this place's work bears on it) passes that share of
  the place's whole outside need.
- Law carried: M becomes how much of the node the place's work uses (references from the place's area into the
  node); (l/r)^2 or E becomes what the summary leaves out, less with distance; |a| becomes the place's whole
  outside need; eps the allowed share of misses for the place. The two passes carry: a cheap pass that scores
  need to about 15 %, then the rule. No counterpart: the estimator's formula.
- Condition carried: the rule needs, per node, a number that bounds what its summary leaves out. For a summary
  made by a program this is countable (members not in it, references from outside to them). Force adds over
  nodes; need does not always (S7-1, ii): not met in general. A scale from the last job needs the place to have
  a past; a new place is the field's first step, where the fixed rule is used and the work done again.
- Size carried: the field's: tails of 1,000 times the median for 1 % of bodies under the fixed rule; the maximum
  cut more than 100-fold at equal cost; a scale good to 15 % is enough. In the kit: none can be computed. To be
  measured: misses per place under a fixed-distance rule, and their top 1 % (list e, 2).
- Group: 9 (a); 3 (group 3's point 1 gives the accuracy a place needs, which is this rule's eps).
- Competes with, depends on: competes with S7-2 (a fixed rule can be applied before anything of the round is
  known, S7-14; this one cannot without a scale) and with the record's allocation law in 9 (b).
- Opened: `gadget2-springel2005/text.txt` 482 to 486 and 530 to 551. The Dehnen entries account only.

### S7-5. Guards and self-checks of the walk
- From: `FIELD-TREE-barnes-hut.md`: A9-054. `ACC-P16`: P16-4. `ACC-O6`: O6-6, O6-11.
- In the field: (a) the node that holds the body is always opened: the error rule "may suffer such errors since
  one may in principle encounter a situation where a particle falls inside a node while still satisfying the
  cell-acceptance criterion"; so the body must lie outside "a box about 20% larger than the tree node",
  |r_k - c_k| > 0.6 l on an axis, which "robustly protects against ... pathologically large force errors while
  incurring an acceptably small increase in the average cost" (GADGET-2, lines 540 to 551) [opened]. (b) No
  touching: the guide's test also asks that the cell not adjoin the node being walked, the largest axis distance
  over 1.5 of its side (O6-11, lines 157 to 158) [account]. (c) Self-visit: "Any tree scan which correctly opens
  every cell containing particle p will necessarily visit p itself"; a flag is set when it does, and "a tree scan
  which fails this test triggers a fatal error" by default (P16-4) [account]. (d) At summary time: a centre of
  mass that lies outside its cell stops the run with "tree structure error" (O6-6) [account].
- In the kit: checks a program makes on every prefix before a request goes out: the place's own node is open;
  what adjoins the area is open; the prefix holds the place's own text (the self-visit); every item of a summary
  belongs to its node.
- Law carried: no law. 0.6 l becomes a margin of a fifth of the node's extent around it; 1.5 of a side becomes
  "direct neighbours are never given as summaries".
- Condition carried: all met: they are a program's checks on fixed data.
- Size carried: the field's: 20 %; 1.5; cost "acceptably small". In the kit: no tokens.
- Group: 9 (a); also 8 (its point 4: preconditions checked before every start).
- Competes with, depends on: depends on S7-2 and S7-4, whose failures these catch.
- Opened: `gadget2-springel2005/text.txt` 540 to 551. The rest account only.

### S7-6. One walk for a group of neighbours: the shared list, with its sizes
- From: `FIELD-TREE-barnes-hut.md`: A9-052. `ACC-P14`: P14-33. `ACC-P16`: P16-18, P16-19. `ACC-O6`: O6-10, O6-12.
- In the field: "neighboring bodies have similar interaction lists" (`text-treeguide.txt` line 52) [opened]. One
  scan of the tree keeps a list at each level; "the cost of this winnowing is spread over all bodies within" the
  cell (lines 58 to 71) [opened]. **The guide's account of the gain, in full:** codes "spend about half their time
  searching the tree ...; thus one might hope that a factor of two could be gained ... In practice, since the
  interaction lists so generated are not precisely tailor-made for individual bodies, they must be somewhat longer
  for a given accuracy. Thus to obtain the expected speed-up requires faster evaluation of interactions, achieved
  largely via tighter coding. Preliminary timing tests show that treecode is indeed about a factor of two faster
  than the BH86 code at a fixed level of accuracy"; it is "significantly more robust when presented with
  'perverse' mass distributions"; it "spends 90% to 95% of the time summing up interaction lists" (lines 73 to
  92) [opened]. **Barnes's 2026 form, with its sizes** (`barnes2026-treecode2/text.txt` lines 2240 to 2252 and
  2329 to 2385) [opened]: a group is a cell of at most N_share particles, N_share about 10^2; one scan finds what
  every member may use, a cell being opened if d < l/theta + delta + r_max (A1), r_max the group's radius. This
  "typically increases the number of particle-cell interactions computed by ~ 20 per cent, and the number of
  particle-particle interactions by a factor of a few". The particles that share a list average 0.28 N_share,
  "with little sensitivity" for N_share from 16 to 256. The total cost "has a broad minimum for intermediate
  values"; N_share about 64 "is a good choice" on one CPU, and "if the force summation is accelerated ..., the
  minimum CPU time will be reached for a larger" N_share. Speed: always faster for the spherical model; for the
  disc slower at theta above about 0.7. Accuracy: "about twice as accurate as the standard one" at any theta,
  from "better treatment of interactions on relatively short scales", the gain shrinking as theta grows. At equal
  accuracy the gain is "never much more than a factor of two" (P16-18, line 2515) [account]. **Its failure and
  the catch:** (A1) opens every cell within r_max of the group's centre; in "a steep, large-scale density
  gradient" this can "enclose an absurdly large number of particles"; the scan is aborted past a fixed list size
  (20,000 by default, "generous") and "simply processes the immediate descendents" of the group instead; aborts
  are likelier at small theta [opened]. The group test is one test for all members, from the group's boundary
  (P14-33) [account]. In the guide's code the list built at a level is inherited by everything below, and a
  subtree with nothing due is skipped (O6-10, O6-12) [account]. With S7-16's averaging the shared-list code is
  "consistently better" (P16-19) [account].
- In the kit: one prefix for all the places of an area (the record's 9 (a): "one walk per area gives the prefix
  that all places of the area share"; group 1's point 4).
- Law carried: the shared list is the tailor-made list times (1 + x), x about 0.2 for far items and a few for
  near ones, made by one walk in place of n. In the kit's cost: one prefix of L(1 + x) tokens written once and
  read n times from the cache costs w L(1 + x) + n r L(1 + x); n prefixes of L, each read fresh, cost n L. The
  shared one is cheaper when n > w(1 + x)/(1 - r(1 + x)) [mine]. N_share becomes the places per prefix; r_max the
  area's own spread on the map; the abort a cap on a prefix's tokens, at which the area is replaced by its
  children.
- Condition carried: "similar lists" becomes: the places of one area read nearly the same outside text. Not
  known; countable from past transcripts as the overlap of registered reads between places of one area (list e,
  2). "Summation accelerated, larger groups" becomes: the less a cached read weighs, the larger the area that
  pays. The guide's own caveat carries whole: the longer list is paid at every use, and the field's factor of two
  needed the summing made cheaper as well; in the kit the longer prefix is read at every request, so there is a
  gain in tokens only while r(1 + x) stays under 1.
- Size carried: the field's: 64 with a broad minimum; 0.28 N_share; +20 % far and a few times near; the cap at
  20,000; at most about 2 at equal accuracy; slower for flat systems at large theta. In the kit, for illustration
  only (w = 1.25 and r = 0.1 are numbers chosen to show the shape; Q3 is not measured): x = 0.2 gives n > 1.7;
  x = 1 gives n > 3.1; with r = 1 a shared prefix never pays in tokens.
- Group: 9 (a); 6 (its point 1 (a)); 1 (its point 4).
- Competes with, depends on: competes with a view per place (S7-4), with a new cut per variant (S7-16) and with
  the levels of S7-10. Group 4's variants over one prefix raise n.
- Opened: `text-treeguide.txt` 48 to 104; `barnes2026-treecode2/text.txt` 2240 to 2252 and 2329 to 2385.
