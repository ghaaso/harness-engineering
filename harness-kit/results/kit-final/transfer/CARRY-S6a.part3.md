
## Selection by rounds: the germinal centre, the repertoire and the second answer

Texts: the review `ora-germinal-centre-A` (B2), the two course pages `immune-kaiser-bcells` and
`immune-kaiser-memory` (B3), the course page `immune-kaiser-t4` (P01-18 to P01-25) and the simulation
`arxiv-qbio-0611046-gc-selection` (B10). **Every figure from the simulation is a result of a model** (a lattice in
two dimensions, 50 runs per setting); its authors call their two favoured mechanisms "propositions" (lines 622 to
624) [opened].

### S6a-18. The cycle: change in one zone, test in the other against a target that is not used up, most winners go round again
- From: `FIELD-GENETICS.md` B2 item 1 and item 3 (zone traffic), B3 item 3, B10 item 1 (recycling) (A1-015, A1-018,
  A1-033, A1-093); `ora-germinal-centre-A` lines 24 to 41, 187 to 190; `immune-kaiser-bcells` lines 17 to 18, 40;
  `arxiv-qbio-0611046-gc-selection` lines 220 to 268.
- In the field: two zones. In one the cells divide and their receptor genes are changed at a high rate; in the
  other they "have mostly left the cell cycle" and are tested against the target on display (review, lines 27 to
  34). "GC B cells undergo repeated rounds of mutation and selection, through a process of cyclic reentry" (lines
  36 to 37); many die and are cleared (lines 33 to 34) [opened]. The target is held and not used up: the presenting
  cells cannot engulf what they bind, so it "remain[s] on the surface" (B-cells page, line 17), and "The FDCs
  display the same antigens that activated the original B-lymphocyte"; good binders "are selected to survive", the
  others "undergo apoptosis" (line 40) [opened]. Sizes: "up to 50% of GC B cells move from the DZ to the LZ every
  4-6 hours", so the time between a change and its test "is probably very short" (review, lines 188 to 190)
  [opened]. Settings of the simulation (lines 220 to 268) [opened]: one division per 6 hours; a non-silent change
  "with probability 0.5" per division, one step at a time, "wider jumps are excluded"; a testing cell has "a
  lifetime of 10 hours ... within which they need to receive a rescue signal to avoid death"; a bound cell stays
  bound two hours; a selected cell takes 7 hours and then goes round again "with probability 0.8" or leaves as
  output "with probability 0.2", the same whatever its quality (the data "can be reproduced by assuming that this
  probability does not depend on receptor quality"). Law: no formula for the cycle; it is the frame of S6a-19 to
  S6a-25. Condition: a target on display and not consumed; a death path for the unselected; many rounds; a way
  out for output.
- In the kit: rounds for a hard place: near variants of the passing ones are made; each is tested against a check
  that exists before them and that they do not change; most that pass go round again and a share leaves as
  output. The record has the frame as group 4, point 5.
- Law carried [mine]: with a share x of the passing variants leaving per round and 1 − x going round, a passing
  line stays 1/x rounds on average: 5 at the field's 0.2. The record's "keeps the first attempt that passes" is
  x = 1. A change is tested within one round of being made (4 to 6 hours in a reaction of about three weeks): the
  counterpart is that no variant is changed twice between two tests. No counterpart: death as the default costs
  the cell a cell; in the kit a failed variant has cost its tokens once and is dropped by a program.
- Condition carried: a check that exists before the variants and that they cannot fit themselves to (the record's
  group 3, point 3): a choice, and the problem's where no check can be written. That the exit does not depend on
  quality is a setting of the model, not a finding about cells.
- Size carried: 0.8 and 0.2; five rounds; a test within one round. What x does to the faults found later in the
  kit's output is not known (Q8).
- Group: 4 (point 5).
- Competes with, depends on: the first that passes is kept (the record's section 5, row 1); list (d), row 5.
- Opened: `ora-germinal-centre-A` lines 24 to 205; `immune-kaiser-bcells` lines 11 to 40;
  `arxiv-qbio-0611046-gc-selection` lines 220 to 268.

### S6a-19. The reward is graded: a better passer gets more descendants, and the weaker passers are not removed
- From: `FIELD-GENETICS.md` B2 item 2, item 3 (seeding; binding strength rises) and item 4 (permissiveness)
  (A1-016, A1-017, A1-022, A1-023); `ora-germinal-centre-A` lines 74 to 95, 101 to 102, 123 to 150.
- In the field [opened]: cells compete "for T cell help based upon the amounts of antigen that they are able to
  gather"; a better receptor presents more and wins more of "a limiting number of" helpers (lines 124 to 128).
  Law: "the quality and/or quantity of T cell help received ... directly influences their subsequent proliferation
  rates, the rate at which they accrue somatic mutations, and the number of divisions that they will go through
  during their next DZ cycle. While the average number of divisions ... was calculated as being 3, anywhere between
  1 and 6 cycles was deemed possible" (lines 139 to 143). The reviewers: "pathways that preferentially expand high
  affinity cells without their directly repressing lower affinity cells might seem better suited when diversity
  generation is needed" (lines 149 to 150). Sizes: a centre is seeded by "50-200 clones" and "the threshold
  affinity requirement is very low" (lines 101 to 102); the mean binding strength rose between day 8 and day 16,
  and "this did not occur at the expense of retaining low or moderate affinity cells, and it did not cause a
  narrowing of clonal diversity"; "order of magnitude affinity differences" stayed even among close relatives
  (lines 88 to 93); one change was "enriched 20-fold" among cells just selected (lines 133 to 136). The low bar is
  on purpose: centres "should be relatively permissive ... so as to not severely restrict the pool of somatic
  variants from which more complex antibodies can develop" (lines 74 to 76), and the kept variety gives "pools
  ... from which recall or maturation towards similar but different antigens can occur" (lines 77 to 79).
- In the kit: the number of near variants a passing variant gets in the next round follows its score; a variant
  above a low bar stays in the pool whatever the others score.
- Law carried [mine]: descendants per selected variant = 2^d, d from 1 to 6 by its score and 3 on average: 2 to
  64, with 8 on average; the best gets 32 times the least. The share of the next round a variant holds is its 2^d
  over the sum. Nothing is taken from the weak directly; they shrink as a share. In the kit's quantities d is the
  number of doublings of a variant's budget of near variants, and the score is the count of checks passed (the
  record's 4.1, B2). No counterpart: a variant's own rate of change rising with its score.
- Condition carried: needs a score with more than two values; a check that only passes or fails gives d one
  value and the law falls back to S6a-18. Whether a place's checks can be graded is the problem's for some places
  and a choice for others.
- Size carried: 1 to 6 doublings; a low bar; 50 to 200 founders a pool. For the record's small numbers of variants
  (2 to 9 a place) six doublings exceed the pool: the range that fits is 1 to about 3 [mine].
- Group: 4 (points 5 and 7).
- Competes with, depends on: winners expanded and losers dropped (v2's lane 3); the allocation law of the record's
  group 4, point 7 (that one spreads attempts over places; this one over the variants of one place); S6a-21.
- Opened: `ora-germinal-centre-A` lines 24 to 205.

### S6a-20. Islands: pools kept apart take different courses from like starts
- From: `FIELD-GENETICS.md` B2 item 3 (take-over), item 4 (islands) and item 7 (A1-020, A1-024, A1-029);
  `ora-germinal-centre-A` lines 26 to 27, 96 to 121, 151 to 168.
- In the field [opened]: "individual lymphoid organs can contain a few or dozens of these isolated B cell
  clusters" (lines 26 to 27); "Little clonal exchange occurs between GCs" (line 96); "The physical separation of
  individual GCs most likely contributes to the overall diversity of the response by supporting 'islands' of
  clonal evolution" (lines 155 to 156). Their courses differ: "some foci becoming dominated by single clones while
  others remained highly diverse" (lines 104 to 105); where one clone took over it could be fast, ">50% clonally
  dominated by 9 days ... and >80% by day 11" (lines 106 to 107). Chance has a part: "affinity alone was not
  sufficient to cause clonal bursts because identical clones that carried the same affinity conferring mutations
  were also found in non-bursting GCs from the same lymph nodes" (lines 110 to 112). Later the pools meet through
  their product: antibody from one centre "can travel via circulation to reach other GCs" and changes their
  selection (lines 158 to 168); how many output cells one centre makes "is not yet known" (lines 163 to 164). Law:
  none as a formula. Sizes: as quoted; 50 to 200 founders each.
- In the kit: several pools of variants for one place, none seeing the others during the rounds; late, the
  product of one is used as a harder test or as a start in the others.
- Law carried [mine]: with K pools from like starts the outcome is a draw per pool: some settle on one line, some
  stay mixed, and the same variant wins in one pool and not in another. The spread across pools is then itself a
  reading of how much of an outcome is chance: it is the record's Q9 (how alike attempts fail) seen from outside.
  The text gives no formula.
- Condition carried: separation is a choice in the kit (other prefixes, other models; the record's group 4,
  point 3). Whether pools of one model differ at all is Q9, not known.
- Size carried: a few to dozens of pools; 50 to 200 founders; take-over in 9 to 11 days of a reaction of about
  21. For the kit nothing can be computed before Q9.
- Group: 4 (points 3 and 5).
- Competes with, depends on: one pool with every variant before one selector; S6a-23.
- Opened: `ora-germinal-centre-A` lines 24 to 205.

### S6a-21. The record of the last test is wiped before the next test
- From: `FIELD-GENETICS.md` B2 item 4, third bullet (A1-025); `ora-germinal-centre-A` lines 187 to 205.
- In the field [opened]: before a cell returns to be tested, what it displays from the round before is
  "specifically and rapidly targeted for proteolytic degradation", and on return the process is reversed. "In
  theory, by reducing the chances of ... carry-over following SHM, such a pathway could aid diversity generation
  and maintenance ... by allowing new somatic variants to be screened during each LZ selection stage for their
  ability to still bind antigen (as opposed to screening for an increase in antigen binding)" (lines 190 to 202).
  The text's own words are "In theory" and "could". Law: the test of each round is absolute, not relative to the
  last result. Sizes: none.
- In the kit: the selector of a round sees the variant and the check and nothing of what the variant's parent
  scored. The record has this as the destroyed record of group 3, point 3.
- Law carried [mine]: with the old result wiped, a variant that has lost what its parent had fails at once,
  whatever the parent passed; with it kept, a pass can be inherited for a round. The round asks "does it pass",
  not "is it better than before".
- Condition carried: a choice the kit can make. It gives up the comparison with the parent, which S6a-19's
  graded reward does not need (that uses the present score).
- Size carried: none.
- Group: 3 (point 3).
- Competes with, depends on: a judge that compares a variant with its earlier version (the tournament of the
  record's A1).
- Opened: `ora-germinal-centre-A` lines 24 to 205.

### S6a-22. Few tries inside a fixed lifetime are what makes a test select
- From: `FIELD-GENETICS.md` B10 item 1 (the clock; the landscape), items 5 and 6, items 10 and 11 (A1-092, A1-094,
  A1-098, A1-099, A1-103); `arxiv-qbio-0611046-gc-selection` lines 239 to 256, 430 to 461, 621 to 682.
- In the field (the simulation) [opened]: a testing cell dies after 10 hours unless rescued; each try at binding
  succeeds with a chance "proportional to the antibody-antigen affinity"; a cell that fails waits before its next
  try (lines 239 to 250). Law: "Any mechanism that limits the total number of encounters will lower the
  probability of a successful interaction within a CC lifetime and will favour higher affinity clones because they
  have a higher chance of binding successfully in an early attempt" (lines 433 to 435). Sizes: with a wait of 6
  minutes "the total number of encounters is considerable"; "a refractory time as low as 0.5 hours is sufficient
  to induce affinity maturation of extent similar to that with site competition but for a wide range of" site
  numbers; "A refractory time of 4 hours leads to rather efficient affinity maturation (60-70% of all output
  cells are of high affinity)" (lines 439 to 445). Making every try harder is the weaker lever: "such a general
  reduction in the binding probability also strongly reduces the selection probability for high affinity clones.
  These are little affected by a reduction in the number of encounters since they will bind with high probability
  on their first or second trial" (lines 452 to 455); the two together bring the needed wait to "15-30 minutes"
  (lines 680 to 682). Condition: death as the default inside a fixed time; a chance per try that rises with
  quality; a smooth fall of quality with distance from the best, "The only critical assumption" (lines 656 to
  665); founders that bind with chance 0.04 [account] and a best that binds with chance 1 (lines 472 to 473).
  Limits: two dimensions, so no "quantitative comparison" with measurement (lines 642 to 643); a wait of 4 hours
  "appears to be unlikely" in the body (line 680).
- In the kit: a place gets few tries at its check inside a fixed time and is then discarded. The record has the
  rule and a formula for it in group 3, point 4.
- Law carried [mine; the older account's statement of the paper's argument]: a candidate whose chance per try is p
  survives n tries with chance 1 − (1 − p)^n. The field's sizes give n: about 100 tries at a 6-minute wait in 10
  hours, 20 at half an hour, 5 at two hours, 2 to 3 at four hours. For the model's founders (0.04), a middling
  candidate (0.3, the model's line for "high affinity") and the best (1), survival is 0.98, 1.00 and 1 at 100
  tries; 0.56, 1.00 and 1 at 20; 0.18, 0.83 and 1 at 5; 0.08 to 0.12, 0.51 to 0.66 and 1 at 2 to 3. The best is
  favoured over the founders 1.02 times at 100 tries, 1.8 times at 20, 5.4 times at 5 and 9 to 13 times at 2 to 3.
  In the kit's quantities p is the pass share per try of an attempt (the record's a and b, for attempts made on a
  right and on a wrong understanding) and n the tries allowed. How many tries can be afforded follows from how
  far apart a and b lie: at the field's 25 to 1 selection lasts to about 20 tries; at the record's illustration
  (0.8 against 0.2) the ratio is 4 at one try, 2.7 at two and 1.5 at five.
- Condition carried: a clock on every attempt with discard as the default: a choice. A pass share that rises with
  rightness: Q8 counted by tries, not known. The smooth landscape (near variants of a good one are good) is the
  model's critical assumption and is not known for code.
- Size carried: 2 to 3 tries for the strong effect and about 20 for the weak one, at a gap of 25 to 1. For the kit
  the gap is the first thing to measure (list (e)).
- Group: 3 (point 4).
- Competes with, depends on: back to its worker for a computed number of passes (the record's section 5, row 4);
  S6a-36 (a counted number of marks before discard); S6a-34 (a forced undoing and another chance).
- Opened: `arxiv-qbio-0611046-gc-selection` lines 220 to 268, 386 to 607, 621 to 682.

### S6a-23. A scarce second judge that takes the best of those present, with a deadline
- From: `FIELD-GENETICS.md` B10 items 7 and 8 (A1-100, A1-101); `arxiv-qbio-0611046-gc-selection` lines 566 to
  607.
- In the field (the simulation) [opened]: after passing the first test a cell must also get a helper's signal.
  "While T cells can bind to several B cells simultaneously, they can only polarize to one ..., which we assume to
  be the CC that has previously bound antigen with highest affinity"; the signal must be held "for a minimum time"
  (2 hours), and a cell bound for longer than a second time (2.1 hours) without it dies (lines 569 to 575, 592 to
  593). Law: selection is "only slightly enhanced ... if 5-10% of all GC cells are antigen-specific T cells"; it
  "is strongest (60-70% of all output cells are of high affinity) when only about 0.5-1% of all GC cells ... can
  rescue a given antigen presenting CC" (lines 576 to 584). The deadline: "a small increase ... from 2.1 to 4
  hours already reduces affinity maturation to a level comparable to site competition" (lines 601 to 603). It is
  "robust to large variations in antigen availability ... since the simulations were performed in a regime where
  antigen acquisition and interactions with FDCs are uncompetitive" (lines 587 to 589); with a longer wait after a
  failed first test it is "more robust against changes in the T cell density" (lines 605 to 607). The older
  account adds the measurement the model agrees with, that a 400-fold lower amount of target does not stop the
  improvement, and that there was then no direct evidence for the mechanism [account; lines 697 to 739 not
  opened]; the review of S6a-19, ten years later, describes competition "for access to T cell help" (its line
  128) [opened].
- In the kit: a second judge behind the first check, with room for one candidate at a time, that takes the best
  among those waiting and lets the rest lapse at a deadline.
- Law carried [mine]: three settings carry with their sizes. Scarcity: one judge per 100 to 200 members of the
  pool selects strongly; one per 10 to 20 hardly at all. A deadline barely above the time the judge needs: 2.1
  hours against 2, a margin of 5 %; at twice the judge's time the effect is gone. And the judge compares only
  those present together, so candidates have to arrive in batches. In the kit's quantities: J judge slots against
  C candidates waiting, and a limit on the wait as a multiple of one judgment's time. With the record's 2 to 9
  variants a place, a judge for one place has too few before it to be scarce; the field's ratio is reached only by
  a judge shared across many places.
- Condition carried: a judge able to rank what is before it: of a model judge the record notes that it repeats
  its own choice in 88 % of comparisons (its group 3). Access to the first check is not what is competed for: met
  where checks are run by programs with slots to spare.
- Size carried: 0.5 to 1 % against 5 to 10 %; 2.1 hours against 2 and against 4; 60 to 70 % good output in the
  model.
- Group: 3 (touches 4; the record's section 5, row 1).
- Competes with, depends on: the first that passes is kept; a tournament of all (the record's A1); S6a-22.
- Opened: `arxiv-qbio-0611046-gc-selection` lines 386 to 607; `ora-germinal-centre-A` lines 24 to 205.

### S6a-24. Pressures that do not select: a scarce place at the test, a target that runs down, the product hiding the target
- From: `FIELD-GENETICS.md` B10 items 2, 3, 4 and 9 (A1-095, A1-096, A1-097, A1-102);
  `arxiv-qbio-0611046-gc-selection` lines 386 to 429, 462 to 565, 625 to 635.
- In the field (the simulation) [opened]: (1) Few places at the display: within the measured range of site
  numbers (48 to 144, line 398) the output is "less than 50% high affinity output cells", "rather low compared to
  other selection mechanisms ... and not robust to changes in the number of accessible sites" (lines 396 to 401).
  (2) A target that is used up: the pressure does rise as it runs out, but "the initial abundance of antigen and
  the inferred low selection pressure ... results in the production of a large number of low affinity output cells
  before antigen consumption can increase the selection pressure" (lines 488 to 491); above 80 portions per site
  consumption never bites, and with less "the GC reaction declines early, before high affinity clones are found"
  (lines 492 to 496); it "does not improve affinity maturation over site competition alone" (lines 519 to 520).
  (3) The product masks the target: the pressure rises early (with 40 portions per site "only 25% of the antigen
  is used ... but free antigen is kept in the limiting regime throughout", lines 545 to 548); "A small
  improvement" (line 541), few output cells, and "not robust to a substantial (10-fold) decrease in the antibody
  production rate, which is more realistic than the rate assumed" (lines 563 to 565; the rate assumed was 100 a
  second per output cell, against a measured most of 2,000 outside the centre, lines 532 to 539). Time course:
  with the rule of S6a-22 the share of good cells rises early; with consumption it rises late (the caption of
  Figure 3, lines 502 to 510). Law: a pressure that comes from a resource running down arrives after the poor
  output has left.
- In the kit: three ways of making a round hard that the field's model found weak: check slots fewer than
  candidates; a budget that shrinks as the job goes on; landed results making the test harder for what follows.
- Law carried [mine]: where output leaves from the first round on (S6a-18), a pressure that grows with time acts
  on the late output only, and the early output has the quality of no selection. The counterpart of (2) is a token
  budget per place that tightens as the window is used; of (1), scarce check slots; of (3), the record's group 3,
  point 7 (a fault seen once is written into every later look), which in the field's model helped a little and
  hung on a rate ten times the realistic one.
- Condition carried: all three are settings of a model with a smooth landscape; none is measured for code.
- Size carried: under 50 % good output for (1), against 60 to 70 % for S6a-22 and S6a-23, in the model. Not
  computable for the kit.
- Group: 4 (touches 3).
- Competes with, depends on: S6a-22, S6a-23; list (d), row 6.
- Opened: `arxiv-qbio-0611046-gc-selection` lines 386 to 607 and 621 to 682.

### S6a-25. Hard targets need several steps through passing intermediates; the disqualified are kept inert
- From: `FIELD-GENETICS.md` B2 item 3 (single-substitution gains; hard targets), item 4 (burst mode) and item 5
  (A1-019, A1-021, A1-027, A1-028); `ora-germinal-centre-A` lines 47 to 76, 118 to 121, 264 to 285.
- In the field [opened]: in the simple test systems "relatively large affinity increases (1-2 log) are conferred
  via just single amino acid substitutions" (lines 49 to 50), and the best variants quickly replace their
  neighbours (lines 47 to 48). Real targets are often not so: cells need "to pass through multiple low or moderate
  affinity intermediate steps en route" (line 60); one protective antibody "needed to accumulate a minimum of
  seven specific mutations in two regions", from a founder whose binding was "below detection" (lines 65 to 68);
  others need "very large numbers" (lines 72 to 73). Hence the low bar of S6a-19 (lines 74 to 76). An idea, not a
  finding: "whether bursting involves a period of clonal expansion without additional somatic hypermutation is an
  appealing idea ... as this might provide a means for increasing a population prior to risking changing the
  specificity further" (lines 118 to 120). The disqualified are kept: cells that bind the body's own material
  stay in the pool switched off and can be "redeem[ed]" by changes away from that binding (lines 266 to 274);
  "about 5%" of human B cells carry one such element (lines 276 to 278); "the majority of unmutated germline
  ancestors" of the hardest-won antibodies are of this kind (lines 282 to 283). Law: none as a formula.
- In the kit: a place whose right form needs several changes that pass the full check only together; and variants
  that fail one disqualifying check.
- Law carried [mine]: if the right form is s changes away and only the whole passes, a selector that keeps
  passers only cannot climb: every intermediate fails. The field's device is a bar low enough for intermediates
  together with S6a-19's graded reward; it needs a check that scores partial progress. At the model's rate of
  S6a-18 (a change with chance 0.5 per division and 3 divisions a round, about 1.5 changes a round) seven
  specific changes take five rounds at the very least; about 9 changes are seen in output cells [account, B10
  item 1]. The idea of the burst reads: copy a winner several times before any copy is changed. The kept
  disqualified read: a variant that fails one disqualifying check is kept, inert, as a start for further change.
- Condition carried: a graded check, as in S6a-19. That the intermediates on the way to a right form score above
  the bar is the smooth-landscape assumption again; not known for code.
- Size carried: one step where it is easy (10 to 100 times better at once); seven or more where it is hard; 5 %
  of the pool held inert.
- Group: 4 (touches 7: the held place).
- Competes with, depends on: selection by pass or fail (the record's group 4, point 4); the record's "winners
  never written over" (its A1) agrees with the idea of the burst.
- Opened: `ora-germinal-centre-A` lines 24 to 205 and 262 to 286.

### S6a-26. A phase ended by its own clock, not by a signal that the work is done
- From: `FIELD-GENETICS.md` B2 item 4, fourth bullet, and B8 item 5 (A1-026, A1-074); `ora-germinal-centre-A` lines
  176 to 186; `mdpi-2025-catalyzing-protein-folding` lines 159 to 176.
- In the field [opened]: cells held in one zone still "transition between DZ and LZ states at almost normal
  rates", "leading to the proposal that GC B cell behavior is controlled at least in part by an intrinsic cellular
  program that involves a 'timer' like component"; the change of state "correlates with (and presumably
  determines) cell movement ... but is not caused by it" (lines 178 to 182). The folding cage: a chain is enclosed
  and "is free to fold in a protected environment for the duration ATP hydrolysis, typically involving hydrolyzing
  7 ATP molecules ... Upon ATP hydrolysis, ADP and GroES release, and the folded protein exits the cavity" (lines
  167 to 172); the cage serves "approximately 10% of newly synthesized cytosolic proteins" (lines 161 to 162). Law:
  the length of the phase is set by the holder's clock. Sizes: 7 units of fuel a stay; two rings of seven units;
  no time in seconds in the text. With S6a-22's lifetime of 10 hours and S6a-23's 2.1 hours these are three
  clocks of one kind.
- In the kit: a pass of a worker ends at a set budget of time or tokens, whether or not the place is finished;
  what comes out is checked, and the unfinished goes round again (S6a-34). The record has the end of a pass by a
  law in group 7, point 3.
- Law carried [mine]: the time in a phase is a constant of the holder and does not depend on the item. So an item
  that does not finish can never keep the hold, and the cost of a stay is known before it starts (7 units). In the
  kit's quantities: the request's cap on output and on time is the clock, and the cost of a pass is the prefix
  plus the cap.
- Condition carried: met by choice (a cap per request is an ordinary setting of the platform). The field's clock
  does not release a finished item sooner: the fast items pay for the fixed stay too.
- Size carried: a fixed 7 units a stay in the field. For the kit the cap per kind of place comes from the record's
  group 7, point 3; it cannot be computed before the spread of times is measured.
- Group: 7 (point 3).
- Competes with, depends on: a gate that opens when every condition holds (S6a-6, S6a-7); list (d), row 9.
- Opened: `ora-germinal-centre-A` lines 24 to 205; `mdpi-2025-catalyzing-protein-folding` lines 114 to 176.

### S6a-27. A wide standing set, a start only on several independent signals, and a faster second answer
- From: `FIELD-GENETICS.md` B3 items 1, 2, 4 and 5 (A1-031, A1-032, A1-034, A1-035); `ACC-P01-genetics.md` P01-18,
  P01-19, P01-20, P01-22; `immune-kaiser-bcells` lines 11 to 22; `immune-kaiser-memory` lines 4 to 14;
  `immune-kaiser-t4` lines 35 to 40, 76, 91 to 93.
- In the field: (i) The standing set: "the body produces 10^7 or more distinct clones of B-lymphocytes ... there is
  bound to be at least one that has an epitope-binding site able to fit, at least to some degree, any antigen";
  each cell carries "over 100,000 identical molecules" of its one receptor (B-cells page, lines 11 to 12)
  [opened]. Search is by brief contact: unactivated helper cells bind presenting cells "transiently", which
  "allows time ... to sample large numbers" of displayed targets, and those not activated "exit the lymph node ...
  and eventually re-enter the bloodstream" (T4 page, lines 36, 39) [account]. (ii) The start: "The first signal
  ... occurs when BCRs ... bind epitopes ... A second signal is also needed", given by a mark that another system
  has put on the target (B-cells page, line 20) [opened]; and for most targets the cell "must interact with
  effector T4-lymphocytes" (line 15) [opened], which were themselves started separately, by three signals in order
  from one kind of presenting cell: recognition, a second signal "that promotes survival", then signalling
  molecules that drive growth (T4 page, line 39) [account]; other presenting cells "do not activate naive" cells
  (line 76) [account]. (iii) Growth: "a clone of thousands of identical T4-lymphocytes after several days", kept in
  the node until they have matured (T4 page, lines 39 to 40) [account]. (iv) The second answer: "The primary
  response to a new antigen generally peaks at 5-10 days ... the secondary anamnestic response peaks in only 1-3
  days", with more product for longer (memory page, lines 5 to 9) [opened]; memory cells of both kinds come from
  the same activation (T4 page, lines 40, 93) [account]. Limits [opened]: for targets that need no helper "there
  is usually no anamnestic response" (line 12); "Memory is better in preventing systemic infections than ...
  mucosal infections because infections limited to the mucous membranes generally do not provide enough time"
  (line 14). Law: a conjunction of signals from separate sources; no formula.
- In the kit: (i) is the record's group 4, with its finding that the width answers a very small chance per try.
  (ii) The costly growth of a line of work starts only when two signals from separate systems agree and a
  coordinator that was itself started independently on the same target confirms. (iv) A remembered answer to a
  kind of place met before.
- Law carried [mine]: (ii) if the signals err independently with chances f1, f2 and f3, a false start has the
  chance f1 x f2 x f3. The field makes them independent by taking each from another system (the cell's own
  receptor, a mark put on by a second system, a helper started by a third kind of cell): this is the record's
  table of independence (group 3, point 3) with a fixed order. (iv) The second answer peaks at 1 to 3 days
  against 5 to 10: between 1.7 and 10 times sooner, about 4 at the middles. It pays only where the event lasts
  longer than the stored cells need to grow.
- Condition carried: independence of the signals: a choice for signals made by programs, and Q9 for signals from
  one model. For memory: a job long enough for the memory to be loaded and adapted; a job over in minutes is the
  field's failing case. The record's group 4, point 9 holds the opposite risk (the remembered answer holding back
  the fresh one).
- Size carried: two signals and a confirmation; three signals for the confirmer; thousands of copies after
  several days; a second answer about 4 times sooner. The standing set's 10^7 is not needed where the chance per
  try is large [record].
- Group: 4 (touches 3, point 3, and 4, point 9).
- Competes with, depends on: excess starts as the routine (the record's group 4) against a start held until
  signals agree; list (d), row 11.
- Opened: `immune-kaiser-bcells` lines 11 to 40; `immune-kaiser-memory` lines 4 to 14; the T4 page by the account
  only.
