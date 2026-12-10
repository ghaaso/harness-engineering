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

### S7-14. The work cut by estimated load, and each worker given only the tree its region can need
- From: `FIELD-TREE-barnes-hut.md`: A9-069. `ACC-P14`: P14-38, P14-39, P14-40, P14-41, P14-43. `ACC-P15`: P15-1,
  P15-2, P15-3, P15-4, P15-6, P15-7, P15-8, P15-9, P15-22. `ACC-P17`: P17-75, P17-86, P17-87.
- In the field: "The basic problem in designing a parallel algorithm is the decision of 'who gets what data,
  when?'" (P15-22) [account]. Three steps: divide the bodies among processors; build in each a representation of
  the tree; each processor's bodies walk its own tree "exactly as in the sequential algorithm" (P14-38).
  **(1) The cut** [account]: space is halved again and again, each cut placed where the work below it is a share
  p of the whole, W(x_split) = p; a body's work is what it cost in the last step, good "to a few percent", so the
  cut is found no more finely than that; at the first step all bodies count alike (P14-39, P14-40). The work of
  building is not carried by the bodies, so p is corrected by the imbalance measured in the last step:
  p_new = p_old - l_old w, with w = 0.75 "chosen to prevent the percentile from oscillating", held to
  0.25 < p_new < 0.75, and back to the median when the directions of the cuts change (P14-41). The longest side
  is cut, and the direction changes only when another side is more than 20 % longer (P14-43, P15-1). Simpler
  forms: "order bodies as they would be encountered in a tree-walk, estimate the computational work required to
  calculate the force on each, and give each processor the job of computing forces for a contiguous block of
  bodies" (`text-treeguide.txt` lines 99 to 102) [opened]; leaves in the order of a space-filling curve with work
  sampled (P17-86); halves of equal count (P17-75). **(2) The locally essential tree** [account]: each processor
  holds only the part of the tree its region can need; without it "every processor would need to construct the
  entire BH tree" and large runs "would be impossible on distributed memory parallel computers" (P15-2). It is
  made in log2(N_proc) exchanges: queue what the other side may need, drop what this side never will and put a
  terminal summary cell in its place, exchange, merge (P15-4, P15-6, P15-9); five kinds of object and five flags
  keep this consistent (P15-8); the traffic is a few large blocks of fixed-size items (P15-7). "Sender decides
  what other processors need its parts, then sends these subsets" (P17-87). **(3) The test that decides**
  (Salmon 7.3, lines 5989 to 6067) [opened]: may any point of that region open this cell? "the correctness of the
  algorithm is assured if the DomainOpeningCriterion returns 'false-positives,' but no 'false-negatives'". A false
  positive leads "to unnecessary data communication, and memory usage"; after a false negative the processor
  "would try to inspect the descendants of the cell, which would not be available". The test has to answer
  before the cell is complete: "the geometry of the cell and the geometry of the domain are all that
  DomainOpeningCriterion can use". Under an opening rule that depends on the cell's contents this gives "a very
  large number of false-positives"; under an edge rule "there are no false-positive returns", because "the
  distance used by DomainOpeningCriterion is precisely the same as the distance used by the OpeningCriterion
  itself", and since a larger theta serves the same accuracy "the tree building overhead is much smaller ... both
  in terms of memory and cpu". **(4)** What is queued is sent "in [its] original form": an insert into something
  queued is made on a copy (P15-9) [account].
- In the kit: (1) how places are dealt to slots. (2) and (3) what a worker's prefix holds: the locally essential
  tree of its area, settled by a program before the round by a test that may give too much and may not give too
  little.
- Law carried: (1) W(x) = p, with p corrected by 0.75 times the last measured imbalance inside 0.25 to 0.75; the
  work of a place taken from the last job or round and trusted to a few per cent only. (3) A one-sided test on
  fixed attributes: for an area A and a node c, if any place of A could open c under the place's rule, c's
  children are given; otherwise c's summary. The cell's geometry becomes the map's facts about borders, fixed
  before the round; the cell's contents become what the round's work will change. This is the form of group 1's
  "neighbour's side given as fixed text" for the whole tree and not only for direct neighbours. (4) A summary
  that has been given out is not altered during the round.
- Condition carried: (3) is met if the opening rule uses fixed attributes (S7-2's edge form). A rule by content
  (S7-4) cannot be applied ahead without many false positives; the field uses each, for different work.
  One-sidedness: the kit's map is said to over-report, and a miss shows as a registered read of something not
  given. (1) rests on the next step resembling the last ("if any body's local particle density fluctuates
  rapidly then the time-step is much too large", P14-40): a job's second round resembles its first only if its
  places are of one kind. Not known.
- Size carried: the field's: w = 0.75; 0.25 to 0.75; 20 %; a few per cent. In the kit: the law of how much a
  worker must hold is in S7-15.
- Group: 1 (the cut, the margin) and 9 (a).
- Competes with, depends on: a cut by estimated work competes with group 1's cut by fixed equal borders (which
  needs no estimate); blocks dealt ahead compete with places pulled by free slots (group 5, point 3). Depends on
  S7-2.
- Opened: Salmon 5989 to 6067; `text-treeguide.txt` 94 to 102. The rest account only.

### S7-15. Overhead as a sum of parts, and the grain a worker needs
- From: `ACC-P15`: P15-10, P15-11, P15-12, P15-13, P15-15, P15-16, P15-17, P15-18, P15-19, P15-20, P15-30.
  `ACC-P16`: P16-32. `ACC-O6`: O6-14.
- In the field: the time of a step is that of the slowest processor. The overhead f = 1/E - 1 is a sum,
  f = f_imbal + f_cplx + f_comm + f_wait, each part a time over T_intrinsic = T_oneproc/N_proc (P15-10, eqs. 8.1
  to 8.16) [account]. T_oneproc cannot be run at the large sizes; it is built from a phase that is the same in
  parallel (the force evaluation after the build: "exactly identical" interactions and "absolutely no
  synchronization or communication") plus e N, e about 0.006 s (P15-12). Memory is split the same way: copies of
  the code, copied data, imbalance (P15-11). **Findings.** "Most of the overhead is due to processor
  synchronization and redundant calculations" (P14-10); communication is "about a factor of 10 smaller than
  other overheads" (P15-18) [account]. The cost of the parallel form is the copied data: "Tcplx = c Mcopy,
  c ~ 0.2 (sec/kbyte)", the three kinds of model falling on one line; "adding more processors of a fixed size
  will lead to a degradation of performance which grows very slowly (logarithmically) ... overhead decreases
  rapidly (as the -2/3 power) as a function of grain size" (Salmon, lines 7055 to 7113) [opened]. Waiting: "fwait
  will increase as the square of the logarithm of Nproc, but if the grain size increases with the number of
  processors fixed, then fwait will drop as the inverse of Ngrain", "if that trend continues to hold" (lines 7255
  to 7294) [opened]. Imbalance: "within a factor of a few times" a power of N_grain, "the best that one can hope
  for", since "Load balance can only be achieved by transferring discrete bodies"; the exponent is not legible in
  the copy and -1/2, the counting error of N_grain whole items, is the reading (lines 7413 to 7421) [opened];
  small above a grain of 100. **The natural grain:** a body uses N_int others, "approximately proportional to
  log8 N, with a constant of proportionality roughly of order 100"; memory M = m_a N_grain (1 + (N_int/N_grain)^(1/3))^3;
  "the 'natural' grain size for the algorithm is simply the value of Nint"; and of this model: its assumptions
  "are grossly inaccurate", it "is a very poor model", "Its sole utility is to motivate the existence of a
  natural grain-size" (lines 6846 to 6913) [opened]. Fitted instead: copied memory per body falls with a
  logarithmic slope of -2/3 in N_grain/(N_int log2 N_proc), "must be regarded as conjecture" (lines 6920 to 6930)
  [opened]. **The whole:** on 512 processors overhead under 35 % and a speed-up over 380; taking all overhead
  away would make the program "only ... about 35% faster"; the algorithm "has probably reached the point of
  diminishing returns" (P15-13, P15-20). Elsewhere: 25 of 32 (P15-30); 80 % at 16 cores, from synchronisation
  points "Most of [which] are not algorithmically required, but allow for a much easier implementation" (P16-32).
  "Testing on 8 or 64 processors often failed to illustrate the difficulties" of several hundred (P15-13). The
  guide's code counts its own phases, lists and interactions (O6-14) [account].
- In the kit: the measures efficiency and token count given parts. Per job, what is spent beyond one worker
  doing the same work once, split into: slots idle while the slowest finishes; work that exists only because of
  the cut (copies of prefixes, summaries, what is read again); what is moved between workers; waiting at shared
  steps.
- Law carried: f is the sum of the parts over T_intrinsic. T_intrinsic becomes the job's fresh tokens and output
  under no cut, which is the floor of group 6, point 2. M_copy becomes the tokens a worker reads that another
  worker also reads. The field found copied data and waiting to be the overhead and messages a tenth of either;
  R1 and Q6 say the same of sessions, where the window read again is the copied data. N_grain becomes the items
  of an area; N_int the outside items one place needs. The memory law reads: prefix ~ (the area's own text) x
  (1 + (N_int/N_grain)^(1/3))^3.
- Condition carried: a yardstick that is the same under any cut: the kit has one in the output tokens of landed
  places. The cube-root law is for three dimensions and, by its author, a poor model; it carries only as the
  existence of a natural grain and its meaning: an area smaller than what one of its places needs from outside
  is mostly copies. The imbalance law is for blocks dealt ahead, not for places pulled one at a time.
- Size carried: with the law as it stands [mine]: an area the size of N_int holds 8 times its own text; 8 N_int,
  3.4 times; 64 N_int, 1.95 times. The floor of imbalance for n places dealt to a slot, n^(-1/2): 50 % at 4, 10 %
  at 100 [mine]. N_int for code is not known (list e, 2).
- Group: new: measuring the result. It touches group 1 (the share s of its speed formula is these four parts)
  and group 6, point 2.
- Competes with, depends on: "larger grain lowers every overhead" competes with group 1's "more pieces than
  slots" and group 7's small pieces (list d, 4).
- Opened: Salmon 6846 to 6930, 7055 to 7113, 7255 to 7294, 7412 to 7421. The rest account only.

### S7-16. Errors that go together: what a redrawn cut removes and what it cannot
- From: `ACC-P16`: P16-1, P16-7, P16-8, P16-10, P16-11, P16-13, P16-14, P16-15, P16-16, P16-17.
- In the field (all [account]; Barnes 2026): "tree-code force errors are not statistically independent": the
  errors of the cells acting on one body go together, and so do those of neighbouring bodies, which "interact
  with similar sets of cells" (P16-7). A body's error is a walk "dominated by [its] largest steps"; the rule
  bounds each cell's relative error and "there is no corresponding bound on the absolute error". The net force on
  a whole system, which in truth is nothing, is "roughly an order of magnitude greater than [its] uncorrelated
  counterpart" sqrt(N) m da (P16-10); the net torque likewise for flattened systems (P16-11). Accuracy depends on
  where the system sits in the tree, with "sweet spots" and sweet orientations (P16-8). **The remedy:** the
  root's orientation, scale and offset drawn anew at random at every step. **Law:** "the error for a given
  particle may be split into two parts: a random part which depends on the tree CS, and a systematic part which
  is independent of the tree CS. Averaging suppresses the random part by a factor of Navg^(-1/2), but has no
  effect on the systematic part" (P16-13). **Sizes:** over 256 trees the errors are "about an order of magnitude
  smaller" for spheres and only 2 to 2.5 times for a disc and a group; "If systematic errors are comparable to
  random ones then tree averaging will provide limited benefits". **Condition:** it "depends critically on
  randomizing R, S, and T, with no correlation between timesteps. Holding these quantities fixed provides no
  benefit; it simply replaces one preferred CS with another" (P16-1). **Law of cost:** "CPU time is proportional
  to the number of averages, so errors scale like tcpu^(-1/2) at best. In contrast, changing theta yields errors
  which scale roughly as tcpu^(-1.4)", so it is "an inefficient way to improve force calculations for static
  systems" and offers "no advantages for a single force calculation; rather, the advantages accrue over multiple
  force calculations" (P16-15). In a run with one random tree a step the error of each step is no smaller and the
  energy is kept "by an order of magnitude" better, because the errors "decorrelate ... from one time-step to the
  next"; angular momentum to one part in 10^4 against 0.1 % (P16-16; preliminary, eight models). What stays:
  systems without symmetry keep a net force however many trees are averaged, since a cell's pull on a body and
  the body's on the cell are not equal (P16-14). "a general strategy in numerical calculation: don't reuse a
  single approximation if alternatives exist" (P16-17).
- In the kit: Q9 (how alike attempts fail) given a cause and a split: misses that come from the cut and the
  summaries a worker was given are shared by every worker given the same ones.
- Law carried: looks or variants made over cuts drawn independently lower the part of an additive error that
  belongs to the cut as M^(-1/2); the part common to any cut of the kind (what no summary of that thickness
  holds) stays. For looks that pass or fail, group 3's law of multiplying misses holds for the cut's part only.
  Cost: a repeat costs a whole attempt for a square-root gain, and a wider opening buys error as cost^(-1.4):
  the field's order is opening first, repeats after.
- Condition carried: draws that do not go together between repeats. The kit can draw another grouping of files
  into areas, another order, another offset; a prefix used again gives none of this. Over many jobs on one
  codebase the field's running case applies: a fixed cut repeats its misses job after job at the same places,
  and a cut drawn anew for each job spreads them; the gain there is in what builds up in the codebase and not in
  one job. Not known: the share of misses that belongs to the cut.
- Size carried: the field's: tenfold where the random part rules, 2 to 2.5 where it does not. In the kit: the
  split is a measurement: the misses of M attempts over one cut against M attempts over M cuts (list e, 7).
- Group: 3 and 4 (Q9).
- Competes with, depends on: a cut per variant is a prefix per variant, a write to the cache each time, against
  group 6's point 1 (a) and S7-6 (list d, 2). Competes with S7-9 and S7-4 for where accuracy is bought (list d,
  3).
- Opened: account only.

### S7-17. How the field measures accuracy
- From: `ACC-P15`: P15-23, P15-25, P15-26, P15-27, P15-28. `ACC-P16`: P16-12, P16-23, P16-24, P16-27, P16-44.
- In the field (all [account]): (a) A reference by the exact method: direct sums in double precision, and on a
  part where the whole is too dear (2^18 of 2^22 bodies), over five realisations of each case (P16-12). (b) The
  whole distribution and not a mean: "a single large force error has hardly any effect on the energy conservation
  but may seriously affect the validity of the simulation ... it is certainly better to consider the whole
  distribution of acceleration errors and pay particular attention to large-error outliers, than merely monitor
  an average"; the energy error is "an average over many force errors", about eta eps/sqrt(N) (P16-23). (c) The
  level to aim at is read off accepted practice by measuring it: rms of a few 10^-7 and a maximum ten times that
  (P16-24). (d) Two errors, of estimation (the bodies are a sample) and of approximation: "it is sufficient to
  reduce [the approximation error] well below the level of the estimation error"; at theta = 0.9 it adds "less
  than one per cent"; yet "the distribution of approximation errors is not normal, and the rms error ... may well
  underestimate the danger of using large theta", so no more than 0.7 is advised (P16-44). (e) A quantity kept by
  construction stops measuring: with forces that obey the third law exactly, momentum "does not reflect the true
  accumulated force errors", while otherwise its drift "is somewhat indicative of the accumulated effect"
  (P16-27; the entry's other part, where a series is centred, has no counterpart). (f) Paired runs: "the same
  set" of random numbers for every model, so that "systematic changes which would otherwise be overwhelmed by the
  random nature of the initial perturbations" show, and the same object is compared one to one (P15-23). (g) One
  thing at three resolutions, with agreement "on the scales on which all three resolutions are expected to be
  accurate"; contaminated objects left out by a stated rule (P15-25). (h) Errors sorted into kinds, each
  estimated "by varying each of these separately"; only the difference between realisations "causes a
  significant change"; the largest and smallest over all runs are drawn, and "The true value is expected to lie
  between these curves" (P15-28). (i) A trend given with its chance of arising from nothing (77 % from 43
  unrelated points) and read as "not to claim that such correlations do not exist" (P15-26). (j) Two tests "not
  completely independent", where "passing of the first test does not automatically guarantee passing of the
  second" (P15-27).
- In the kit: group 3's proof test and the counts of Q8 and Q10; and the comparison of the kit's versions that
  his words of 10 December name.
- Law carried: (d) carries as a rule of size: the misses caused by what a worker was not given are brought well
  under the fault share of a worker given everything (e0 of Q8) and no further, since below that the tokens buy
  nothing; and the mean of the misses understates the danger when their distribution has a tail (S7-4). (b): a
  check on the whole job (the suite passes) is the field's energy: one large fault at one place hardly moves it.
  (a): the reference is a worker with the whole context, on a sample of places. (f): two forms of the kit are
  compared on the same jobs and the same places.
- Condition carried: (f) is broken in part: a model's draw cannot be held fixed (the record's group 1: "a model's
  output differs from run to run"); the job, the places and the checks can be. (d) needs e0 measured. (e) is met
  wherever a check is satisfied by construction (a test the writer saw and fitted); the record's group 3, point
  3, says the same from another field.
- Size carried: the field's: under 1 % of the total at theta 0.9; the 99.99th percentile about ten times the rms
  where there are no tails (P16-30). In the kit: none before Q8.
- Group: new: measuring the result. It touches group 3.
- Competes with, depends on: (e) competes with S7-10's mutual pairs, which keep a law by construction (list d,
  7).
- Opened: account only.

### S7-18. Many workers writing into one record through a host that only serves
- From: `ACC-P15`: P15-31, P15-32, P15-33, P15-34.
- In the field (all [account]; Salmon's appendix F): where a host program controls the parallel machine, a change
  "often requires separate but coordinated changes to both the node program and the host program. The necessary
  coordination is a rich source of minor bugs". Turned round: the parallel program asks, and the host "does
  nothing more than read requests from the cube, act on them and return appropriate responses", "unchanged from
  one application to the next". **Rules:** a call made by all is made "with identical arguments"; data that
  differ go through calls of their own, delivered "in order of increasing processor number"; in the form without
  lock-step each node keeps its own offset into a file, so that "the order of the data in output files does not
  depend on tiny variations in processor speed"; in append mode nothing is lost and "each record in the file must
  usually be tagged to indicate its originator". **Limits:** about twenty files open at once; the host can be
  swamped "if every node were to simultaneously request the same resource". **Cost:** "increased code size in
  node programs", about 6 kbytes a node for one library routine: "it is not any slower to perform inherently
  sequential tasks simultaneously in many processors, [but] a copy of the code must reside in each processor".
- In the kit: the dispatcher and the record as a fixed service, and the workers' entries in it.
- Law carried: no law. The rules: what every worker says alike is said once; an entry is placed by the place it
  belongs to and not by when it arrived; an appended entry carries its origin.
- Condition carried: met in the shipped design (one program; workers propose). The cost carries: common
  instructions stand in every worker's prefix and are read at every request; this is the "code copies" term of
  S7-15's memory split.
- Size carried: the field's: 6 kbytes of 512 a node, about 1 %, for one routine [mine]. In the kit: (the common
  part of a prefix) x (requests) x r.
- Group: 8; also 5 (its point 1).
- Competes with, depends on: depends on S7-15 for the count of the copies.
- Opened: account only.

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
