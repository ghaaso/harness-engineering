
---

## Blood vessels: building in excess and removing

### S8a-14. Paths are made in excess where need passes a threshold, then each is put to a test of redundancy
- From: `ACC-P35`: P35-31 (lines 141 to 162), P35-37 (lines 154 to 158, 231 to 239, 263 to 264), P35-38 (lines 241
  to 259), P35-39 (lines 191 to 192, 266 to 271), P35-40 (lines 273 to 289), P35-42 (lines 295 to 308). `ACC-P36`:
  P36-11 (lines 77 to 81), P36-40 (lines 79 to 105, 143 to 145).
- In the field: an undersupplied region makes a growth factor; where it "exceeds a threshold" existing vessels put
  out sprouts "at randomly chosen locations, which elongate with randomized directions"; a sprout carries no flow
  and lives on the factor until it meets another vessel (P35-37). The result is a disordered mesh; then "an orderly
  progression of segment diameters along flow pathways" while "redundant segments shrink" and are removed (P35-31).
  "Stochastic angiogenesis inevitably gives rise to some vessels that are redundant", so "overabundant generation
  of new vessels is necessary so that the eventual network has adequate density"; the three processes "occur in
  parallel and not as separate processes" and "cannot be adequately understood if they are considered separately"
  (P35-40). **The test for removal:** "If the shrinking of a given vessel leads neither to local hypoxia nor to
  increased wall shear stress, then it receives no increasing growth stimulus and continues to shrink, eventually
  being pruned. This happens if the local oxygen needs in the vicinity of a given vessel can be met by other nearby
  vessels and if the vessel in question is not the unique flow source to other necessary segments"; for such a
  vessel "a positive feedback loop is set up"; for a needed one either signal gives "the resulting negative
  feedback loop" (`pries-secomb-physiology` lines 266 to 271) [opened]. Sizes, from a simulation in two dimensions:
  at 15 days sprouts, at 25 days most tissue supplied, at 75 days a settled network with the redundant vessels gone,
  its distributions "almost identical" to the observed one (P35-38). After a rise in demand there is "an overshoot
  in vascular density followed by a phase of pruning", and "hysteresis: the increase in vascular density generated
  during a period of higher demand is only partially reversed"; small fluctuations at steady demand "may be
  significant in allowing the network to adjust"; cells turn over in 30 to 300 days (P35-42). Growth is held between
  promoting and opposing factors (P36-11). The first network "contains a large number of redundant and
  nonfunctional vessels"; it is thinned in three ways: segment by segment with the cells kept, a whole bed by
  programmed death, and two vessels fused into one (P36-40) [account]. Conditions: a model's predictions, which
  "merit further experimental investigation"; flow is needed for the removal to run (S8a-15).
- In the kit: paths of work (a unit with its leaves, a prepared start, a second attempt) made in more number than
  will stay. As rules: a path is started where a signal of need passes a threshold; it is removed when the places
  it serves are served by a neighbour and nothing needed is fed through it alone.
- Law carried: the test carries as two conditions a program can decide for a unit u: (i) every place under u has
  another unit that serves it; (ii) no needed unit is fed only through u. Removal is by the standing shrink of
  S8a-12; protection is by the two signals, unmet need and rising use. The field's reason for the excess is that
  placement is random. Where a program names the places from the map (the record's group 2, point 2) that reason
  is absent; where places are found during the work (the record's section 5, row 3) it is present [mine].
- Condition carried: growth, sizing and removal running together: the field says excess with weak removal gives a
  dense, disordered and badly supplied network (S8a-13, P35-43). A signal of need with a threshold: an area's
  waiting places. Flow during removal: a test of this kind cannot run on an idle tree.
- Size carried: settling took three times as long as first cover (75 days against 25) [mine, from the simulation's
  three dates]. The hysteresis has a counterpart with a price: a prefix kept loaded after a burst costs its keeping
  (Q4: it lapses five minutes after its last hit), so in the kit the added capacity reverses by itself unless paid
  for [mine].
- Group: 2.
- Competes with, depends on: the record's group 2 (every place prepared three to five times over; the unused one
  dropped at no cost) and group 4, point 6 (losers kept): list d, 4; S8a-12; S8a-15.
- Opened: `tree\vessels\pries-secomb-physiology\text.txt` lines 262 to 273.

### S8a-15. Which of two neighbours goes: the one whose flow has fallen against the other's; its material moves into the one that stays
- From: `ACC-P35`: P35-59 (lines 101 to 134, 1806 to 1809), P35-60 (lines 136 to 145, 501 to 505), P35-62 (lines 161
  to 180, 499 to 526), P35-64 (lines 182 to 200, 489 to 497, 599 to 610, 628 to 1073). `ACC-P36`: P36-41 (lines 109
  to 118), P36-43 (lines 141 to 196), P36-44 (lines 195 to 196, 389 to 390), P36-45 (lines 198 to 204), P36-46
  (lines 206 to 221), P36-47 (lines 223 to 240), P36-48 (lines 249 to 274), P36-49 (lines 276 to 280), P36-51 (lines
  325 to 334, 367 to 374), P36-52 (lines 336 to 383).
- In the field: removal starts with "a blood flow-driven selection of the regressing vascular branch" (P35-60).
  **Law of selection:** "it is not the magnitude but the gradients of blood flow that rule"; the threshold "seems
  variable and depends on relative levels on juxtaposed vessel segments" (P35-62). Sizes: in two computed events
  the removed vessel stood at 0.55 +/- 0.05 and 0.18 +/- 0.02 where the neighbour that stayed stood at 1 +/- 0.2
  and 1; removed vessels of another tissue at 0 to 1 and about 0 (`capillary-pruning-2020` Table 1, lines 385 to
  419) [opened; the rows opened do not show the unit, which the account gives as dyn/cm2]. **Order in time:** the
  two branches start with equal diameter and unequal flow; "a decrease in blood flow occurred before vessel
  stenosis in the pruned segment"; the difference grows "until there was no blood perfusion" (P36-48); flow
  "decreased irreversibly prior to the onset of regression" (P35-62). **What becomes of the loser:** its cells
  "migrate intraluminally from the regressing segment to the higher-flow adjacent vessel" and join it (P35-60);
  "95% of vessel pruning events in the mouse retina were not related to EC apoptosis but through EC rearrangement"
  (P36-43); death "is not essential to vessel pruning and cannot trigger" it (P36-45). Steps: "initial selection,
  stenosis, retraction and resolution" (P36-43), in one of two orders by whether the branch still carries flow
  (P36-46); the cells turn toward the vessel that stays, and show no direction in the one that goes (P36-49). Where:
  a rung "between two parallel primary vessels (H-type)" or one side of "a small local loop (O-type)"; the longer
  segment tends to go (P36-43, P36-44). Time: about 24 h for a segment; removed segments do not pile up (P35-60);
  events "in hours to a few days" (P35-59). Tests by intervention: flow kept through a segment "prevents" its
  removal; flow slowed everywhere blocks removal, which "recovers ... after drug withdrawal"; lower flow also
  leaves "an oversimplified" network (P36-48). The cells read the course in time and the slope in space of the
  signal, "not only its size" (P35-64). Gates: cover by neighbouring cells closes "a plasticity window", and
  without it there is "excessive vessel pruning" (P36-47); a factor made "at newly formed branch points" whose loss
  gives "excessive vessel pruning" (P36-51); a signal that sets "the sensitivity of ECs to shear stress", whose loss
  removes vessels at low flow (P36-52). A whole passing network goes another way: one death blocks the vessel and
  the standstill kills the rest (P36-41) [account]. Conditions: mouse retina and zebrafish; most values are
  computed, on assumed inlet pressures.
- In the kit: two parallel paths on the same places: two units over one set of leaves, two attempts at one place, a
  second start beside the first. As rules: the one whose use has fallen against its neighbour's is removed; what it
  holds goes to the one that stays; a new path is spared the test for a time.
- Law carried: the choice is by the ratio u_a / u_b of two neighbours, not by a level: remove a when the ratio has
  stayed below a threshold; the fall comes first and the removal follows it [mine: the field's rule with flow as
  use]. The loser's material is moved, not dropped and not kept apart. The two gates carry as settings: a time of
  grace at a new branching; a mark of maturity after which a path is no longer tested.
- Condition carried: flow while the test runs. Two paths side by side on the same leaves: a second start (the
  record's group 2) or variants (group 4) give that. Moving the loser's material breaks a condition of the record's
  groups 3 and 4: variants and looks that have not seen one another (list d, 3).
- Size carried: a ratio of 0.18 to 0.55 at removal, from two events; about a day for a removal; 95 % of removals by
  moving. A threshold for the kit has to be measured: the use of parallel paths before one stalls (list e, 7).
- Group: 4 (touches 2).
- Competes with, depends on: the record's group 4, point 6 (losers kept as spares), group 3, point 4 (discard and
  make again), group 2, point 4 (the lap rule: the first to pass is kept and the other cleared) and section 5, row
  1; S8a-14; S8a-16.
- Opened: `tree\vessels\capillary-pruning-2020\text.txt` lines 340 to 489.

### S8a-16. The busy conduit is doubled in place; two small ones under the highest flow are merged into one
- From: `ACC-P35`: P35-61 (lines 147 to 159), P35-63 (lines 528 to 551), P35-66 (lines 583 to 597, 1818 to 1819).
  `ACC-P36`: P36-42 (lines 120 to 139, 315 to 319).
- In the field: raised flow is "a prerequisite for initiation of capillary splitting aimed to restore blood flow
  and shear stress in the duplicated segments"; it happens only where there is flow (P35-63). Sizes: a sustained
  rise "between 50 and 60%" starts it; in one tissue the value "Prior to splitting" was 11.4 +/- 1.0 where the
  resting value was 5.6 +/- 0.8 (`capillary-pruning-2020` Table 1, lines 375 to 383, 479 to 485) [opened]; the
  first pillar across the vessel in "40 min to few hours", the whole division "in 3 days" (P35-61). It begins at
  spots of low shear inside a vessel of high flow, where the flow has risen sharply after a low: "sharp gradients
  ... promote capillary duplication" (P35-63). The reverse: "two small vessels fuse into one vessel with a larger
  diameter"; this "was restricted to the highest blood flow"; it "automatically select[s] the fused vessel segment
  according to the magnitude of blood flow velocity, which contributes to enlarging the vessel diameter and forming
  a tree-like structure"; the order of sizes stands by embryonic day 9.0 to 9.5, the first mesh at 8.5 (P36-42). Doubling and
  removal are "two different mechanisms ... coordinated in time and space" (P35-66) [account]. Conditions: how the
  raised flow starts the division "is far from being understood"; the two are "still often considered independent".
- In the kit: a unit whose load has risen and stayed up is made two side by side; two small neighbouring units
  where the flow is highest are made one larger. As rules: the trigger is a sustained rise, not a peak; a trunk is
  made by merging where flow is highest.
- Law carried: a unit split in two equal halves carries half the flow in each, so its load for its capacity halves
  [mine]. Read with the field's sizes: started at about twice the resting value in one tissue, the split brings
  each half back to about the resting value, which is what "aimed to restore" says. Merging is the same law run
  backwards at the place of highest flow, and is how a mesh of equals becomes a tree with a trunk.
- Condition carried: a rise that is sustained: the course in time is read (S8a-15, P35-64). Flow present. A unit
  that can be doubled in place: in the kit a second unit on the same prefix (Q5: whether a second request reads a
  prefix the first wrote, not exercised).
- Size carried: a sustained rise of 50 to 60 %; about twice the resting value before the split in one tissue; hours
  to three days. None can be computed for the kit.
- Group: 5 (touches 4).
- Competes with, depends on: the record's section 5, row 8 (the first move under overload: more capacity at the
  loaded stage, or stop starting) and its entry on cutting the slow pieces finer and running them first; S8a-12;
  S8a-15.
- Opened: `tree\vessels\capillary-pruning-2020\text.txt` lines 340 to 489.

---

## The folding of chromatin

### S8a-17. The base fold: contact falls as a power of the distance along the thread, and the power tells how the scales share
- From: `FIELD-TREE-chromatin.md`: A9-084 (CR-E, lines 59 to 64), A9-085 (CR-E, lines 64 to 66), A9-088 (CH1, line
  80). `ACC-P18`: P18-31 (lines 214 to 240), P18-41 (lines 153 to 169).
- In the field: where strands cannot pass through one another, a chain mixes "exceedingly" slowly and stays in "a
  non-equilibrium and long-lived hierarchically organized and unknotted, state", in which "continuous regions of the
  chromosome form compact spatial blobs", "at the scale below ~10 Mb". **Law:** "P(s)~s^−a" for contact and
  "R(s)∼s^v" for distance in space; "Interphase animal chromosomes typically yield a≈1-1.2 and v≈0.25-0.3, for
  s≈0.5-10Mb"; with the loop motor removed "P(s)~s−1.1 scaling from 10 Kb to 10Mb"; a chain free of the constraint
  gives "a≈1.5 and v≈0.5" (`dekker-mirny-2024` lines 342 to 351, 373 to 383) [opened; the decimal points of lines
  349 to 351 are damaged and are read by lines 375 and 379]. Dynamics: "a displacement of ~1 micron during ~24h";
  "about 40 minutes for a chromosomal region of 0.5 Mb to sample its conformations", while a region of about 2 Mb
  "didn't equilibrate in 40 minutes"; the measured exponent of motion, 0.35 to 0.5, is "hard to reconcile" with the
  0.2 to 0.4 this state should give; and "It remains to be seen whether such ... folding and chromosomal territories
  have any specific functional roles or simply represent a memory of the unentangled telophase state" (lines 353 to
  354, 388 to 404) [opened]. From the course notes: "A strong diagonal ... indicates that regions that are close
  together in 1D are also likely to interact in 3D" (P18-31); "the frequency decays with the inverse of the
  distance", put with the question "But is this true?", and a chain that bends freely beyond about 150 base pairs
  (P18-41) [account; the opened text answers the question with a between 1 and 1.2]. The old account's round-2
  figures (one cell in 100 at 100 kb; one in 1,000 to 10,000 at 1 Mb) come from texts that are not in this round's
  folder: looked for, not found, not carried.
- In the kit: how a worker's need for another place falls with the distance between the two along an ordering of the
  code (tokens along the file tree, or steps on the map). As a rule: the need falls as a power of the distance, and
  the power is measured, not assumed.
- Law carried: P(s) = K s^(-a). The share of all needs that falls between s and 2s goes as s^(1-a) [mine]. At a = 1
  every doubling of distance holds an equal share; at a = 1.5 each doubling holds 0.71 of the one before. For a tree
  over the code with fan-out b the share at level k goes as b^(k(1-a)). The field's two values are reference
  points: an order kept from a compact start and never mixed gives a near 1; a free chain gives 1.5.
- Condition carried: strands that cannot pass through each other: no counterpart; code can be moved anywhere, so the
  kit's power is whatever the code's history left. The law's range, below about 10 Mb, is the
  field's. The field's own caution carries: a contact is not a working interaction (S8a-19, S8a-24).
- Size carried: for illustration at b = 8: a = 1.1 gives each level up 0.81 of the level below; a = 1.5 gives 0.35
  [mine]. The power for code is the record's measurement 14 with a fit added (list e, 2).
- Group: 9 (d).
- Competes with, depends on: the record's group 9 (a) (a node opened by its estimated error) and S7-1, which notes
  that no entry gives a power law of need against distance for code: this field has one for its own thread, with
  two reference values; S8a-19; S8a-24.
- Opened: `tree\chromatin\dekker-mirny-2024\text.txt` lines 340 to 406.

### S8a-18. Packing by levels: a first level that takes any content at an even spacing; the middle levels are not fixed structures
- From: `ACC-P18`: P18-17 (lines 291 to 306, 487 to 493, 657 to 658), P18-21 (lines 485 to 520, 541 to 543), P18-22
  (lines 522 to 526, 672 to 673), P18-23 (lines 536 to 547, 599), P18-28 (lines 45 to 88), P18-29 (lines 49 to 55,
  124 to 127, 239 to 240), P18-37 (lines 1 to 5, 47 to 69), P18-48 (lines 264 to 305), P18-49 (lines 307 to 313).
- In the field: 2 m of thread in a nucleus about 6 micrometres across (P18-37); "a length-to-width ratio of more
  than 10 million to 1" (P18-17); "20 km of 20 μm thick thread in something the size of a tennis ball" (P18-28).
  First level: about 146 or 147 base pairs wound 1.65 or 1.67 times round a core of eight proteins, with a linker
  of about 50 base pairs (another text has about 80); the cores "can bind to virtually any sequence" (P18-21,
  P18-28, P18-48). Tails reach from one bead to the next, and marks on them change the fold above (P18-22). Second
  level: a coil of 30 nm seen in extracted material, which has "not yet been confirmed in vivo"; "the intermediate
  structures of DNA are not yet well characterized" (P18-23, P18-28). Above: units of about 1 Mb; each chromosome
  in its own territory, with "far more intra-chromosomal rather than inter-chromosomal interactions" (P18-23,
  P18-29). With the beads taken off, the thread loops out from a scaffold along the axis (P18-49) [account]. No law
  is stated. Conditions: the levels were found in extracted material; two of the texts' summaries are marked on the
  page as written by a language model, and figures from them are marked in the account.
- In the kit: the cutting and packing of the code or the record into what a worker is given. As a rule: the first
  level is a unit that takes any content at an even spacing and leaves a short open stretch between units.
- Law carried: none; the texts state none. What carries with its sizes is the make-up: a first level that is
  regular and blind to content (the record's group 1: "a rule that cuts without reading the content"); a top level
  that is firm (each thread apart from the others); and between them no fixed structure, only the odds of S8a-17,
  S8a-19 and S8a-22.
- Condition carried: a unit that binds anything: a program's cut does. The field's first level leaves the content
  readable only after unwinding; the record's summaries are made to be read as they are: no counterpart there.
- Size carried: of each repeat about three quarters is wound and a quarter open (146 of 196), or about two thirds
  by the other text's linker (147 of 227) [mine].
- Group: 9 (d) (touches 1).
- Competes with, depends on: S7's group on the shape of the tree over the code; S8a-21 (the same thread cut into a
  gapless row of loops); the record's group 1, point 2.
- Opened: account only.

### S8a-19. A border made by contact added inside it, not by a wall
- From: `FIELD-TREE-chromatin.md`: A9-078 (CR-B, lines 38 to 43), A9-090 (CH3, line 82), A9-091 (CH4, line 83).
  `ACC-P18`: P18-2 (lines 77 to 116), P18-4 (lines 136 to 153, 281 to 286), P18-5 (lines 155 to 162), P18-6 (lines
  164 to 172), P18-38 (lines 72 to 89).
- In the field: "By forming ∼100–200 kb loops, extrusion ... increases the contact frequency between all regions on
  the same chromosome", most "for loci separated by <3 Mb"; "Because loops are unlikely to get formed across TAD
  borders (depending on the permeability of CTCF barriers ...), the contact frequency within TADs is increased more
  than between TADs". The raised contact inside a domain "is caused by different positions of individual extruded
  loops in different cells and at different times, rather than caused by a fixed loop between two CTCF borders.
  Simulations show that a fixed loop does not increase contact frequency within a loop interior, nor insulates"
  (`mirny-dekker-2021` lines 206 to 216) [opened]. Sizes: "around 2–4-fold" more contact inside than between
  neighbouring domains (P18-2) [account]; the old account has two to three times from the 2021 text, a phrase
  looked for at the lines opened and not found there. The two ends of a "loop" seen in the map are "in detectable
  proximity (<200–300 nm) in merely 10% of cells" (line 173) [opened]; two barrier sites 0.5 Mb apart "form a
  stable interaction only about once per day" (`dekker-mirny-2024` line 402) [opened]. In single cells there are
  "widespread 'violations'" of the borders, which are the base contacts that the motor "does little to prevent"
  (P18-4). Barriers stop a motor coming from one side only, and let some through; that alone gives stripes, corner
  peaks and "the often-noted nested appearance ... without hierarchical spatial folding" (P18-5). What does not
  make a domain, each with its counterexample: attraction between kinds (it must also give a pattern far from the
  diagonal); a bond between the two border sites (a stable loop, no gain inside); borders that are stiffer or
  thicker (no insulation beyond their own size) (P18-6). Domains and the groups by kind "span comparable length
  scales, overlap, and coexist" (P18-2); they line up with one-dimensional marks (P18-38) [account]. The old
  account's round-2 figures for A9-090 and A9-091 (75.9 % of borders kept between two species; 2 or 370 genes
  changed on sudden loss; a loop cutting outside contact by about 30 %) were not opened and are not carried.
- In the kit: the border of a box, as it shows in what workers read. As a rule: a border is the edge of where a walk
  that assembles a worker's view adds reads; reads across it are fewer, not none.
- Law carried: reads(i, j) = base(s) + added(i, j), where the added part crosses a barrier only by the barrier's
  leak q; inside over across = (base + added) / (base + q added) [mine: the field's account written as a sum]. The
  record's 9 (d) has the border as odds and the ratio as a thing to measure; this gives how such a border is made,
  what does not make one, and that a table summed over runs shows a border which single runs cross often.
- Condition carried: a walk with turnover that stops at marked points from one side (S8a-20): a choice. That a
  nested look in the table needs no tree: carries as a caution on reading the table.
- Size carried: with q small, the field's 2 to 4 means the added part is 1 to 3 times the base [mine]. The ratio for
  code is the record's measurement 14, after the correction of S8a-24.
- Group: 9 (d).
- Competes with, depends on: the record's group 1 (fixed borders with a margin; a read across a border as "the
  measure of whether the margin was wide enough"): a border of this kind leaves the base reads across it standing
  (list c); S8a-20; S8a-22 (the other organiser, on the same scales).
- Opened: `tree\chromatin\mirny-dekker-2021\text.txt` lines 165 to 232; `tree\chromatin\dekker-mirny-2024\text.txt`
  lines 340 to 406.
