
## Accuracy by proofreading

Texts: X-008 (`arxiv-1504.02494-proofreading-thermodynamics`; B5 and O5-11 to O5-18) and
`arxiv-2111.01189-proofreading-energy-error` (B11). Both are theory: small networks solved at their steady state.
The text layer of the second is two columns printed line by line into each other; every quotation from it was
rejoined by reading.

### S6a-28. Looks multiply only with a driven, one-way step between them
- From: `FIELD-GENETICS.md` B5 items 1 and 4, B11 items 1 and 2 (A1-044, A1-047, A1-104, A1-105);
  `ACC-O5-genetics.md` O5-15, O5-16; X-008 lines 30 to 44, 111 to 119, 409 to 604;
  `arxiv-2111.01189-proofreading-energy-error` lines 64 to 116, 207 to 210.
- In the field: copying "could achieve unexpected fidelity by inserting a strongly irreversible step in the
  process" (X-008 lines 31 to 33), in agreement with the principle "that any logically irreversible manipulation
  of information must be accompanied by a corresponding entropy increase" (lines 34 to 37); such processes "take
  place far from thermodynamical equilibrium" (lines 43 to 44) [opened]. The scheme: the worker binds a candidate;
  at the stages between, it "can dissociate from the substrate by means of the proofreading pathway. This is more
  likely to happen if the substrate is the wrong one"; otherwise the last step completes and frees the worker
  (lines 111 to 119) [opened]. Laws: at balance the share of wrong product is exp(−Δ), Δ the difference in
  binding; "an error rate as low as" exp(−2Δ) "can be achieved within a nonequilibrium environment" (second text,
  lines 207 to 210) [opened]; the right item differs by "having more residence time" (lines 103 to 105) [opened],
  "through unbinding rather than binding" [account]. With one driven cycle "the minimum achievable error rate
  equals the square of that obtained by the" plain scheme (X-008 lines 492 to 494); with N driven cycles in a
  ladder, "ξmin ∼ e^−(N+1)γ" where the items differ in binding, and "ξmin ∼ e^−Nδ" where they differ in speed, in
  which case the network "needs at least two cycles" to beat the plain scheme (lines 541 to 548); "when the number
  of cycles increases, both the mean step time and the dissipation per step increase, for equal values of the
  discrimination constants and error rate ... the efficiency ... accordingly decreases" (lines 541 to 545); and "the
  minimum error rate is always achieved in the vanishing catalysis rate limit ... both the mean step time and the
  dissipation diverge approaching the minimum error rate" (lines 506 to 509) [account]. Sizes: at Δ = 3 the two
  limits are about 0.05 and 0.0025 [the account's arithmetic, checked]; in the figures the ladder's efficiency
  runs from 0 to 0.25 and the plain scheme's from 0.80 to 1 (X-008 lines 374 to 407, 563 to 604) [account].
  Condition: fuel held away from balance; leaving rates that differ; driven and final steps that are nearly
  one-way; equal forces for right and wrong.
- In the kit: n looks at a place in a row, each able to throw the product out, with a reset between them. The
  record sizes n as ln(e/e0)/ln(m) (group 3, point 2).
- Law carried [mine]: exp(−Δ) becomes m, the share one look misses; N + 1 looks give m^(N+1) only if between two
  looks there is a step that cannot run backwards (the second look is not fed by what let the product through the
  first) and each look acts by throwing out, not by a harder entry. The field adds two things to the record's
  count. (a) m^n is a floor reached only as the speed goes to nothing: at any real pace the error lies above it,
  and time and spend per accepted item rise without bound toward it. (b) every further look costs time and spend
  for all items, the right ones too, and lowers the share of the spend that ends in the product. No counterpart:
  fuel as a physical quantity; the nearest is the tokens of a look whose product is thrown out.
- Condition carried: a one-way step between looks: a choice (a failed product is discarded and made again, not
  mended in the same window: the record's group 3, point 3). Looks that act by rejecting: holds. Equal power of
  each look: not known (Q10).
- Size carried: m = 0.1 gives 0.1, 0.01 and 0.001 for one, two and three looks, as floors. The distance above the
  floor at a given pace cannot be computed for the kit; it would be read from faults found later against the time
  allowed per look.
- Group: 3 (point 2).
- Competes with, depends on: S6a-14 (looks that fall at random); S6a-29; S6a-30; list (d), row 8.
- Opened: X-008 lines 28 to 156; the second text, lines 96 to 117 and 200 to 300; the ladder and the squared
  error by the account only.

### S6a-29. The basin: driven too hard, the first look is skipped and the fuel buys nothing
- From: `FIELD-GENETICS.md` B11 items 3 to 7 and 10 (A1-106, A1-107, A1-108, A1-109, A1-110, A1-111);
  `arxiv-2111.01189-proofreading-energy-error` lines 233 to 299, 398 to 567, 596 to 624.
- In the field (one small network; every figure is of that model) [opened]: the error depends on how fast the
  driven step (k+2) is against the first leaving step (k−1). Leaving much faster: the value at balance. The two
  comparable and the cycle driven: "an abrupt fall in the error" to its floor, and a plateau (lines 290 to 293).
  The driven step much faster: "although the system is far from equilibrium, we do not obtain any improvement over
  the error rate near equilibrium" (lines 279 to 281). Against the drive the error is a basin (lines 252, 295).
  "error rate is not constant under the nonequilibrium condition but strongly depends on the relative strength
  between rate constants k−1 and k+2" (lines 267 to 270). The control is a concentration: the driven step's rate
  holds the fuel's concentration, so "we can also modify the error rate curve ... by controlling the
  concentration" (lines 274 to 278). Cost: on the way down "dissipation becomes nonzero and increases
  monotonically" (lines 441 to 443); it "is infinitesimally small till the minimum error is reached", then "a
  sharp and finite increase" (lines 545 to 550); driven further, "A simultaneous increase in both error and
  dissipation ... hints at the lack of trade-off" (lines 460 to 471); "the error value does not exclusively
  determine the dissipation" (lines 558 to 560). The best point: "optimal error rate for small and finite chemical
  work. The chemical work diverges rapidly for the strongly driven nonequilibrium regime having lower accuracy"
  (lines 521 to 524). A larger difference: the low error holds "for a much wider parameter space" of fuel (lines
  547 to 548) and the spend at the least error is greater (lines 553 to 555); a summary figure (mean spend times
  the relative spread of the error over the whole range of fuel) "decreases to a minimum value for" Δ = 9 "after
  having almost equal magnitude for" 3 and 6, and for 12 "is even higher than the value corresponding to" 3
  (lines 601 to 605); the gain per unit of Δ bends from exp(−2Δ) toward exp(−Δ) [account, B11 item 7]. Sizes of
  the model: binding 5, first leaving 50, product step 1, the two reverse steps 10^-3, Δ = 3, fuel from 10^-6 to
  10^6 (lines 222 to 227, 252 to 259). Limits: one driven step cannot go below exp(−2Δ); a deterministic steady
  state with two items.
- In the kit: the pace at which a worker moves on and builds on its own output, against the pace at which the
  first look can throw that output out. The record has this as group 3, point 5, and section 5, row 5.
- Law carried [mine]: let g be the rate of going on (one over the time before the next write builds on a product)
  and r the rate of the first look (one over the time it takes to reject). g far below r and no one-way step:
  one look's worth, m. g comparable to r with a one-way step: the floor m² and a plateau. g far above r: m again,
  at full spend. The control is a rate the dispatcher sets (how soon the next start is released), not a change of
  structure. The spend: almost nothing extra until the floor is reached, a sharp rise at the floor, and past the
  plateau more spend for a worse result. A look that misses less widens the range of pace over which the floor
  holds; and past a point a still sharper look costs more over the whole range than it returns (the model's best
  at 9 among 3, 6, 9 and 12).
- Condition carried: a one-way step, and a look that acts by rejecting, as in S6a-28. The width of the plateau in
  the kit depends on the spread of the look's time, which is not known.
- Size carried: none as a number: the model's rates are in its own units. The order carries: the first look's
  rate may not lie far below the rate of going on. To be measured: the look's time against the time to the next
  dependent write, per kind of place.
- Group: 3 (point 5; the record's section 5, row 5).
- Competes with, depends on: the next round started before this one ends (the record's E15; v2's D95); S6a-8
  (release at once).
- Opened: the second text, lines 200 to 300, 398 to 567 and 596 to 625.

### S6a-30. Which ways of telling right from wrong add up, and which do not
- From: `FIELD-GENETICS.md` B5 items 2, 3 and 5 (A1-045, A1-046, A1-048); `ACC-O5-genetics.md` O5-11, O5-14,
  O5-17, O5-18; X-008 lines 49 to 70, 148 to 192, 282 to 372, 551 to 722.
- In the field: two ways of telling. By binding: it "becomes more precise when the reaction takes place closer to
  equilibrium". By speed: it "becomes more precise when the reaction takes place faster" (X-008 lines 62 to 66)
  [opened]. One network "can work in several regimes, switching from one to another by just changing the distance
  from equilibrium" (lines 54 to 57) [opened]. The difference lies in the rates and not in the layout, "the
  network topology does not discriminate" (lines 174 to 178), and the last step does not tell the two apart
  (lines 188 to 192) [account]. Laws: in the plain scheme of one check the least error is 1/(e^max{δ,γ} + 1),
  about e^(−max{δ,γ}), γ the difference by binding and δ by speed (line 356; the fraction is flattened in the
  copy, and its two limits at lines 345 to 354 fix the reading); "there is no way of enhancing the discriminatory
  power of the model by combining the discrimination factors" (lines 357 to 359) [opened]. Where binding leads,
  the least error is at vanishing speed: "the mean step time diverges, the dissipation vanishes and the efficiency
  reaches unity" (lines 346 to 348); where speed leads, "the faster the process, the more discriminating it
  becomes, but this is accompanied by a larger dissipation" (lines 351 to 354) [opened]. "In the simple MM scheme,
  all the dissipated energy is spent to drive the process faster and not to proofread the outcome" (lines 367 to
  368) [opened]. With a proofreading exit: "ξmin ≃ e^−(max{γ,δ}+γ+δp)" (line 497); "although the discrimination
  factors of the first reaction pathway do not mix ..., those of the proofreading reaction do" (lines 499 to 501)
  [account]. An error that weakens the next step: if after a wrong product the worker tells apart less well (γw
  below γr), "ξmin ≃ ((1 + e^γw)/e^γw) e^(−γr)" (lines 631 to 641), and "the reduction of the network
  discriminatory power is small" (Figure 9) [account]. The conclusion: three demands at once (error under a
  threshold, duration, energy), and "a regime ... in which the introduction of a kinetic discrimination step
  improves both the speed and the efficiency of the process for a given discrimination rate" (lines 695 to 711)
  [account]. Sizes [mine, from the formulas]: γ = 3 gives 0.047; δ = 6 gives 0.0025; γ = 3, δ = 6 and δp = 6 give
  e^−15, about 3 in 10 million; γw = 2 against γr = 5 raises the floor about 1.13 times. Condition: two
  candidates; the standard models assume that "there is no correlation between successive steps. This is not
  always the case" (lines 148 to 154) [opened]; the mixed case of the last model is not solved (lines 625 to 628)
  [account].
- In the kit: what one look uses to tell right from wrong, and whether two criteria in one look count twice.
- Law carried [mine]: (a) two criteria applied at one exit count as the stronger alone and not as the product: a
  look's miss share is the smaller of the two, min(m1, m2). They multiply only when the second is applied at an
  exit of its own behind a one-way step (S6a-28). This sharpens the record's group 3, point 3: in the field the
  condition is the separate exit, not that the kind of fault is another. (b) The two ways answer to pace in
  opposite directions: telling by a difference that needs time to show (a thorough check) is best slow; telling
  by speed (right work gets through sooner) is best fast and costs more. S6a-22's limit on tries is telling by
  speed [my reading; no text joins the two]. (c) An error that lowers the power of the next check raises the floor
  by the factor (1 + e^−γw): small as long as the weakened check still tells well. (d) A spend that only makes the
  work go faster buys no accuracy in a scheme with one exit.
- Condition carried: (a) holds in the field for two physical ways acting on one step; whether two written
  criteria given to one model in one look behave so is not known and is cheap to try (list (e), item 7). (c) needs
  the weakened check to keep some power; in code a wrong shared helper can take the checks of later places to
  nothing, which lies outside the model.
- Size carried: the figures above are the model's. For the kit: none before Q10.
- Group: 3 (point 3).
- Competes with, depends on: one look with a long list of criteria against several looks with one each; S6a-22.
- Opened: X-008 lines 28 to 156 and 313 to 372; the rest by the account only.

### S6a-31. Three measures of a checked process, and the share of the spend that ends in the product
- From: `ACC-O5-genetics.md` O5-12, O5-13; X-008 lines 193 to 281.
- In the field [account]: the process is a jump process on the worker's states that settles to "a unique steady
  state" (lines 200 to 201). The error rate is the flow into wrong product over the whole flow, ξ = Jw/(Jw + Jr)
  (equation 3, lines 211 to 214); the mean time per step is τ = 1/(Jw + Jr) (equation 4, lines 215 to 220). The
  cost per step has three parts: what is lost for good, what is exchanged with the surroundings, and the order
  gained in the product: "the fewer errors occur, the more ordered is the final state" (lines 262 to 263). The
  efficiency is the third over the second, "a value lying between 0 and 1" (equation 11, lines 267 to 272). The
  last, one-way step is left out of the cost because such steps "do not take part in the discrimination itself"
  (lines 223 to 227). Every scheme is then drawn with the error as the free variable: time against error, cost
  against error, efficiency against error (lines 338 to 344) [opened]. Condition: the steady state only; "the
  transient initial" behaviour is not described (lines 201 to 203). Sizes: none.
- In the kit: per kind of place, three figures and one ratio: the share of landed places that are wrong; the
  time per landed place; the tokens per landed place; and, of the tokens spent on checking, the share that ended
  in fewer faults.
- Law carried [mine]: ξ becomes wrong places landed over places landed; τ becomes one over the rate of landing;
  the cost per step becomes tokens per landed place (Q7). The efficiency has a counterpart only as a ratio of
  counts the kit can make: faults removed per token of checking, against the same for the best scheme known.
  Entropy has none. The field's way of showing a scheme carries: the three curves against the error.
- Condition carried: a steady state: the long middle of a large job (the record's group 5 says the same of its
  laws). A job of a handful of places has none.
- Size carried: none.
- Group: new: measuring the result (the group named by S4a, S4b, S5b and S7; touches 3 and 6, point 2).
- Competes with, depends on: the record's target per job (group 6, point 2) is a floor per job; this is a rate in
  the steady state.
- Opened: X-008 lines 313 to 372; the definitions by the account only.

## Help with folding

Text: `mdpi-2025-catalyzing-protein-folding` (B8), a short research review.

### S6a-32. Holders and folders: a cheap first line that cannot finish, a costly second tier for a tenth
- From: `FIELD-GENETICS.md` B8 items 1, 3, 4, 7, 8 and 9 to 10 (A1-070, A1-072, A1-073, A1-076, A1-077, A1-078,
  A1-079); `mdpi-2025-catalyzing-protein-folding` lines 27 to 59, 114 to 162, 249 to 360, 395 to 447.
- In the field: a new chain must reach one working shape and on the way can clump with others or be destroyed
  (three fates) [account, lines 27 to 59]. Two classes of helper [opened]: those that use fuel "to actively
  promote protein folding", and those that do not, which "prevent off-pathway misfolding and aggregation by
  stabilizing unfolded or partially folded proteins" (lines 114 to 117), "a first line defense" (line 125), stored
  as "large inactive oligomers" that under stress "shift toward smaller species ... more competent for substrate
  binding" (lines 127 to 129). A holder cannot finish: release and refolding "does not occur spontaneously and
  instead requires the cooperation of ATP-dependent chaperones" (lines 129 to 131). The first folder binds an
  unfolded stretch, clamps on spending fuel and releases on exchange (lines 135 to 140); chains "that fail to fold
  efficiently through [this] cycling are often handed off to chaperonins", which "assist in the final folding of
  protein substrates that failed to reach native state" with the first alone (lines 140 to 145); the cage serves
  "approximately 10% of newly synthesized cytosolic proteins" (lines 161 to 162). The law of the grip (lines 292
  to 300): without fuel a helper "could bind too tightly ... and fail to release them, ... turning [it] into a
  holdase"; binding has to be "strong enough to prevent aggregation, as seen with apoflavodoxin (0.35 μM), yet weak
  enough to allow productive folding and timely release, as demonstrated with Im7 and SH3 (4.7 μM and 2.9 μM)";
  another helper binds the unfinished form of a client at 0.8 nM, and it does not fold, and the finished-type form
  at 80 nM, and it does (lines 264 to 268); "under conditions of excessively strong ... binding, the folding rate
  decreases" (lines 288 to 290); "folding while bound has typically been observed to slow down folding" (lines 255
  to 256). Release is built in: as the client buries its sticky parts the "affinity decreases ultimately leading
  to the release of the folded" client (lines 280 to 281). A generic holder: one plain polymer suppressed clumping
  "up to 300-fold more efficiently than GroEL by weight" and helped folding only "in a passive manner ... by
  collaborating with" the first folder (lines 305 to 309); "approximately 10% of the proteome relies on RNA to
  maintain solubility" (lines 311 to 312); in a screen of "over 300" sequences the structured ones showed "an order
  of magnitude greater efficiency in suppressing aggregation", and "their role is general rather than substrate
  specific" (lines 334 to 342); one structured form did speed folding, "approximately 3-fold", with the
  off-pathway form no longer seen (lines 401 to 402). Limits: the same helper speeds one client and slows another
  (lines 252 to 256); the generic holders "have also been observed to accelerate protein aggregation" (lines 442
  to 443) [opened].
- In the kit: tiers of help for a place that is not yet right: a program that holds it safe and cannot finish
  it; a first worker that tries in cycles; a stronger worker for what the first leaves.
- Law carried [mine]: (a) Tiers are sized by what the cheaper tier leaves: the cell's second tier takes a tenth.
  In the kit's quantities the share of places whose first worker fails within its tries is the load of the second
  tier (the record's group 6, 1 (b), the cascade of model strength, with a measured share in place of an assumed
  one). (b) Holding is cheap and finishing is dear: a generic holder is up to 300 times cheaper by weight than
  the finisher and does not finish; in the kit a place held by a program costs no tokens, and what is held still
  needs a worker. (c) The grip has a window: about ten times between the grip that holds without letting the
  client finish (0.35) and the grips under which it finishes while held (2.9 to 4.7), and a hundred times between
  0.8 and 80 in the second pair. The kit has no unit for the grip; the nearest is how much of a place's content a
  helper fixes in advance. (d) Release needs no signal: the helper's grip falls as the client comes right; in the
  kit the hold on a place ends when its check passes, with no step of handing back.
- Condition carried: a helper that tells the unfinished from the finished by a general mark: in the kit, the
  check. A working shape that is the stable one: no counterpart; a wrong place can be as stable as a right one.
- Size carried: a tenth for the second tier (the cell's); the kit's share is to be measured (Q8 per model). The
  window of the grip cannot be computed for the kit.
- Group: 7 (points 1 and 7; touches 6, 1 (b)).
- Competes with, depends on: few tries and discard (S6a-22); S6a-34; S6a-10; list (d), row 2.
- Opened: `mdpi-2025-catalyzing-protein-folding` lines 114 to 176, 199 to 360 and 395 to 447; item 1 by the
  account only.

### S6a-33. A dedicated tool for the one slow local step
- From: `FIELD-GENETICS.md` B8 item 2 (A1-071); `mdpi-2025-catalyzing-protein-folding` lines 73 to 106.
- In the field [opened]: "More than 99% of the peptide bonds between amino acid residues other than proline are
  in the trans configuration" (lines 74 to 75); for the one exceptional kind the flip between its two forms is
  "inherently slow" (line 79); in part-folded chains the wrong forms "often persist and block progression to the
  native state" (lines 80 to 81); they "do not interfere with the early stages of refolding" and the flip "often
  represents a rate-limiting step" (lines 87 to 90). Dedicated enzymes "catalyze slow proline isomerization steps
  (rate-limiting steps) and partner with major chaperone systems" (lines 104 to 105). Law: none as a formula.
  Size: over 99 % against one kind.
- In the kit: among the kinds of step in making a place, one kind is slow or wrong far more often than the rest;
  a tool made for that kind alone, working beside the general helpers.
- Law carried [mine]: where one kind of step sets the rate, the gain from a tool for it is bounded by that
  step's share of the time (the record's group 1 formula, with s the share of everything else). The text gives no
  formula.
- Condition carried: the slow kind can be told from outside and acted on without touching the rest; in the kit
  that is a step a program can do.
- Size carried: over 99 % against one kind. For the kit the kinds of step, with their shares of the time and of
  the faults, are to be counted from transcripts (list (e), item 3).
- Group: 7 (touches 5: the bottleneck).
- Competes with, depends on: a stronger worker for the whole place (S6a-32).
- Opened: `mdpi-2025-catalyzing-protein-folding` lines 73 to 106.

### S6a-34. What the second tier does with a stuck item: keep it apart, undo part of it by force, narrow its space
- From: `FIELD-GENETICS.md` B8 item 6 (A1-075); `mdpi-2025-catalyzing-protein-folding` lines 177 to 238.
- In the field: four accounts of what the cage does; "Whether all four of these mechanisms are in fact relevant
  in cells is still unclear" (lines 235 to 236) [opened]. (1) Keeping apart: the cage "passively prevents
  misfolding, providing a protected, aggregation-free environment" (lines 183 to 198) [account]. (2) Undoing:
  helpers "repeatedly bind kinetically trapped client proteins, disrupt their incorrect structures randomly and
  release them, allowing multiple chances to find the path" (lines 202 to 205); for one client, "an initial slow
  passive unfolding ... upon capture ..., followed by a rapid ATP-driven forced unfolding" (lines 206 to 207); a
  ring that cannot enclose "still enhances the folding" of two clients, "explained by partial unfolding of these
  proteins on the open trans ring prior to their ejection" (lines 210 to 213); clients too large for the cage
  "bind ... and are directly ejected" (lines 208 to 210) [opened]. (3) Speeding: "a ten-fold acceleration" for one
  client and "a ten-fold increase in folding rate" for the last step of another while enclosed; the cause
  proposed is that confinement "reduces conformational entropy therefore effectively lowering the folding barrier"
  (lines 219 to 229) [opened]. (4) Promoting collapse, which "may not depend on the closed cavity" (lines 231 to
  234) [opened]. Law: none as a formula. Sizes: ten times, twice.
- In the kit: three unlike things a second tier can do for a stuck place: keep it apart from the others while
  it is worked on; take apart some of what is wrong and let it be tried again; narrow what the worker may do.
- Law carried [mine]: (2) is a third way between mending in place and discarding: a part of the wrong structure,
  chosen at random, is taken apart, the item is released, and this is repeated; the field's evidence that the
  undoing and not the enclosure did the work is the open ring. (3) says that a narrowed space of options makes
  the last step faster, ten times for two clients. In the kit's quantities: the share of a failed attempt that is
  kept; the number of releases; the set of options given to the worker.
- Condition carried: the right form must be reachable from the part-undone state; whether a part of a failed
  attempt at a place is worth keeping is not known (list (e), item 10). The cage has a size limit; a place too
  large for one window cannot be enclosed, and the field's answer there is the partial undoing on the open ring.
- Size carried: ten times for two clients, in the field. None for the kit.
- Group: 7 (point 6; touches 4 and the record's section 5, row 4).
- Competes with, depends on: S6a-22 (few tries, then discard); S6a-32; S6a-26 (the stay is clocked).
- Opened: `mdpi-2025-catalyzing-protein-folding` lines 199 to 300.

## The response to overload, and responses that return to base

Texts: `mdpi-2024-heat-shock-response` (B9), a review written chiefly for disease, many of whose lines are printed
twice over each other; and the course page `libretexts-14-5-steady-state` (B7), which says its figures and notes
were made with a language model: only its own equations, constants and running text are used.

### S6a-35. Overload: the trigger is the damaged product, new starts stop first, and the sensor is held down by the helpers it raises
- From: `FIELD-GENETICS.md` B9 items 1 to 6, 10 and 11 to 13 (A1-080, A1-081, A1-082, A1-083, A1-084, A1-085,
  A1-090, A1-091); `mdpi-2024-heat-shock-response` lines 70 to 79, 135 to 149, 166 to 186, 261 to 264, 465 to
  467, 536 to 541.
- In the field [opened unless said]: causes of quite unlike kinds start one response (lines 70 to 75); what they
  share is damaged product, whose pile-up "appears to be the likely initiating event" (lines 143 to 144, printed
  twice over each other; read with the account). The first move: "protein transcription and translation are
  halted, possibly to reduce the burden of protein damage", while a small set of factors switch on the helper
  genes "until the cells are normalized" (lines 76 to 79). The switch: in yeast it is always bound, with a high
  resting level that "can be induced 10-15-fold by heat shock" (lines 136 to 138, part-legible). The loop: the
  switch "is negatively regulated by the chaperone proteins HSP70 and HSP90. This suggests a negative-feedback
  loop" (lines 166 to 168); the response is "feedback regulation, which includes the synthesis of newly
  synthesized HSPs and disposal of stress-induced unfolded proteins" (lines 145 to 147); blocking one helper
  family "results in induced expression of" another, "which negatively regulates the activity of" the switch
  (lines 536 to 537), and one inhibitor acts "without triggering the feedback increase" (line 541). Further marks
  tune the switch; taking one off, by an enzyme that depends on the cell's energy state, "results in the
  attenuation of transcription"; "The exact mechanism ... has not been fully elucidated" (lines 175 to 182). The
  helpers are there before the stress: one family "makes up 1-2% of cellular protein" in normal conditions (lines
  465 to 467). A first stress protects against a later one: more of the small helpers "increases
  thermotolerance" (lines 261 to 262). Limits [account]: the response buys time only (S6a-36); it cannot tell a
  cell worth saving, and it weakens with age. Law: a loop and no formula. The review does not state the titration
  in so many words (helpers drawn away to damaged product free the switch; helpers in surplus bind it again); it
  gives the halves at the places named. Sizes: 10 to 15 times; 1 to 2 %.
- In the kit: under overload, starting stops first; mending capacity is raised through a sensor that is nothing
  but that capacity's own idleness; the trigger is the pile of failed product, whatever caused it. The record has
  the order as group 5, point 7.
- Law carried [mine; a statement of the loop that the review's halves give]: let H be the mending capacity and D
  the damaged product waiting. The switch is on to the degree the helpers are busy and off when they are free:
  capacity is added while D exceeds what H clears, and the adding stops by itself when H has slack. No separate
  measure of load is needed and the response does not depend on the cause. In the kit's quantities D is the
  places that failed their check and wait, H the slots that remake or mend, and the signal is "no free slot of
  H". A standing reserve: 1 to 2 % of everything is kept as helpers at rest, and the response can raise the
  making of them 10 to 15 times (two figures from two organisms; their product, 10 to 30 %, is an illustration
  only).
- Condition carried: a helper that knows damaged product in general: in the kit, the check. Stopping starts at
  once: possible where the dispatcher is one program (the record's group 5, point 1). The text's own hedges
  carry: "possibly", "suggests".
- Size carried: a resting reserve of 1 to 2 % and a range of 10 to 15 times, in cells. For the kit the resting
  share of check and remake slots is a setting; the field's figure says where it sits in a cell.
- Group: 5 (points 7 and 8).
- Competes with, depends on: more capacity at the loaded stage first (the record's section 5, row 8); S6a-2 (the
  reserve inside units in work); S6a-38.
- Opened: `mdpi-2024-heat-shock-response` lines 68 to 186, 226 to 264, 460 to 468 and 532 to 542.

### S6a-36. Triage: mend, or mark for destruction by a counted and removable tag, or give up; recovery is a step of its own
- From: `FIELD-GENETICS.md` B9 items 7, 8 and 9 (A1-086, A1-087, A1-088, A1-089);
  `mdpi-2024-heat-shock-response` lines 226 to 237, 900 to 931, 1003 to 1011, 1027 to 1029.
- In the field [opened unless said]: the helper families divide the work (pulling chains out of clumps, binding
  and releasing, the cage, small holders stored as assemblies of 12 to 42 units) [account; the make-up of each
  family was read by the older reader and is not carried]. The mark for destruction: "A chain containing four or
  more ubiquitin moieties is often necessary for substrate recognition by" the destroying machine (lines 902 to
  904); three enzymes in series put it on (lines 910 to 912); marking "is reversible" through removers,
  "approximately 100" in humans, whose action "is highly specific" (lines 914 to 922); damaged products "are
  targeted by chaperone-bound" marking enzymes (lines 929 to 931): the helper that does not mend hands over to
  destruction. Triage: the helpers have "dual roles ... either promoting cell survival or contributing to cell
  death. The equilibrium between these two opposing processes is contingent upon the cell's ability to endure
  stress until it returns to its typical state" (lines 234 to 237); "prolonged exposure ... can lead to cellular
  damage and ultimately to cell death" (lines 229 to 230). Recovery: "While these cellular changes are adaptive
  in the short term, they require coordinated reversal after stress is removed to resume cellular activities"
  (lines 1007 to 1009); the marking system takes apart the stores made during the halt, which "enables the
  resumption of normal cellular activities ... upon recovery" (lines 907 to 910), and "primes the cell for
  recovery from stress by targeting specific proteins involved in several pathways downregulated during stress"
  (lines 1027 to 1029). Law: a threshold count before the step that cannot be undone. Sizes: four or more marks;
  three enzymes in a row; about 100 removers.
- In the kit: a failed place goes first to mending; what mending does not right is marked; destruction needs
  several marks and a mark can be taken off; work halted under overload is parked in stores that a separate step
  takes apart when the load has gone.
- Law carried [mine]: if one mark is false with chance f (a check that fails a right place) and marks err
  independently, a right place is destroyed with a chance of about f^4 at a threshold of four, against f at one.
  The removers make the count a balance of marking and unmarking, so a place under both sits in doubt and not in
  the destroyer. In the kit's quantities: failure marks per place before discard, and who may take a mark off.
  The price is the tokens spent on a wrong place while it gathers four marks.
- Condition carried: independent marks: Q9 and Q10, not known. "Often necessary" is the field's own hedge.
  Recovery as a step: a choice the kit can make.
- Size carried: four marks, against S6a-22's one to two tries: list (d), row 1.
- Group: 7 (the way out; touches 3 and 5, point 6).
- Competes with, depends on: S6a-22; S6a-34; the record's list of what is given up (group 5, point 6).
- Opened: `mdpi-2024-heat-shock-response` lines 226 to 264, 898 to 931 and 1003 to 1029.

### S6a-37. A response with a ceiling: the fixed pool; and a steady state that has to be paid for
- From: `FIELD-GENETICS.md` B7 items 1 and 3 (A1-062, A1-064); `libretexts-14-5-steady-state` lines 136 to 199.
- In the field [opened]: three shapes of response at the steady state. Made at a rate that follows the signal
  and removed in proportion to itself: dR/dt = k0 + k1 S − k2 R, so R = (k0 + k1 S)/k2, a straight line (lines 143
  to 155). With a fixed pool R_T switched on by the signal and off at a constant rate: dRp/dt = k1 S (R_T − Rp) −
  k2 Rp, so Rp = R_T S/(k2/k1 + S): "there is a limit on the response ... Increasing S further after saturation
  won't lead to more R" (lines 157 to 189). With several cooperating sites the curve is S-shaped (line 191).
  Inside a pathway the same part answers differently, since there the input "might not change at all as flux
  continues" (line 136). "A system that is in a steady state remains constant over time, but that constant state
  requires continual work"; such systems "are never at equilibrium"; "the organism may sacrifice efficiency for
  robustness" (lines 197 to 199). Sizes: none.
- In the kit: a stage with a fixed number of slots answers a rising load with a curve that flattens.
- Law carried: throughput = (slots x their rate) x S/(K + S), S the load offered and K = k2/k1 the load at which
  half the slots are busy [mine: R_T becomes the slots, k1 S the rate at which a free slot is taken, k2 the rate
  at which a busy one comes free]. Past a few times K, more load adds waiting and no output. It is the curve of
  the record's check slots (group 7, point 4) seen from the side of the load.
- Condition carried: a steady state: the long middle of a large job.
- Size carried: half the ceiling at S = K, nine tenths at S = 9K [mine]. K for the kit's stages comes from the
  time of a check against the rate of arrivals: from timings.
- Group: 5 (point 9; touches 7, point 4).
- Competes with, depends on: S6a-38.
- Opened: `libretexts-14-5-steady-state` lines 136 to 214.

### S6a-38. Small circuits that answer a change and then return to their base
- From: `FIELD-GENETICS.md` B7 items 2, 4, 5, 6 and 8 to 9 (A1-063, A1-065, A1-066, A1-067, A1-069);
  `libretexts-14-5-steady-state` lines 193 to 265.
- In the field [opened]: "The cell needs a way to turn off the response and return to a basal state, even when
  stimuli are constant or changing" (line 193); "All responses must be transient to avoid uncontrolled
  responses" (line 206). A search over the circuits of three parts asked for a strong first response, a return to
  the base, and a return that is "mostly parameter-independent" (lines 208 to 211): "Of over 16,000 models,
  several hundred met the criteria ... The most common motifs were the negative feedback loop and the incoherent
  feedforward system" (line 214). Feedback: the signal switches on the output A, A switches on an inhibitor B,
  and B switches A off: dA/dt = k1 S (1 − A) − k2 A B; dB/dt = k3 A (1 − B)/(K3 + 1 − B) − k4 B/(K4 + B). In the
  page's run the signal rises 5 times and the output "at most" 1.25 times; k1 = k2 = 200, k3 = 10, k4 = 4, K3 =
  K4 = 0.01; "This model works especially well with specific parameter values" (lines 228 to 243). Feed-forward:
  the signal makes the output and, on a second branch, the inhibitor of its making, which acts "with a bit of a
  time lag": dB/dt = k3 S (1 − B)/(K3 + 1 − B) − k4 B; the output shows "a sharp transient spike at each step in
  S, then relaxes almost all the way back", while the inhibitor "tracks S proportionally" and "never senses A at
  all" (lines 247 to 265); k1 = 10, k2 = 100, k3 = 0.1, k4 = 1, K3 = 0.001. Limits [account]: an adapted circuit
  reports a change and no longer the level; the feedback form returns well only for particular constants.
  Condition: a lag between the response and its brake.
- In the kit: a setting that is raised in answer to a change (more variants, more second starts, more check
  slots) and comes back to its base by itself. The record has the requirement as group 5, point 8.
- Law carried [mine]: two forms, each with what it needs. Feedback: the brake is driven by the output and must
  itself run near saturation (K3 and K4 a hundredth of its range); its rate of change then does not depend on its
  own level, which is what makes the return exact: it is the integrating form of control. Feed-forward: the brake
  is driven by the signal on a slower branch and must follow the signal in proportion; it needs no reading of the
  output. In the page's run a five-fold change of signal leaves a quarter more output: the standing change is cut
  16 times ((5 − 1)/(1.25 − 1)). In the kit's quantities the signal is the load or the rate of failures, the
  output is the raised setting, and the brake is a count a program keeps.
- Condition carried: a lag: in the kit a reading of the meter, or a rate taken over a window, gives one. A
  returned setting no longer says how large the standing load is; that has to be read elsewhere.
- Size carried: a few hundred of 16,000 forms return by themselves; 5 times against 1.25. For the kit there is
  nothing to compute; the forms are two.
- Group: 5 (point 8).
- Competes with, depends on: sizes recomputed from rates on every job (the record's section 5, row 9); S6a-35.
- Opened: `libretexts-14-5-steady-state` lines 136 to 214 and 227 to 290.

### S6a-39. A responder with a spent state
- From: `FIELD-GENETICS.md` B7 item 7 (A1-068); `libretexts-14-5-steady-state` lines 266 to 306.
- In the field [opened]: a part with three states: off (can be switched on), on (the response) and inactivated
  (cannot be switched on, and "slowly reverts" to off) (line 270). Type A: dAon/dt = k1 Input (1 − Aon − Ain) −
  k2 Aon; dAin/dt = k2 Aon; k1 = k2 = 1; as written "the inactivation step has no way back" (lines 278 to 288),
  and after the pulses the pool that can answer is near 0 (line 306). Type B: the signal is itself a binding
  partner and the rate depends on the signal less what is already bound; "once the occupied fraction exceeds the
  signal, the flux reverses" and "the responsive pool is essentially fully restored" (lines 296 to 306); k1 = k2
  = 4. Sizes: one membrane channel "has both fast (1-2 ms) and slow (100 ms) inactivation mechanisms. The fast
  one allows repetitive firing" (line 267). The page notes of its own run of Type A, which shows two extra small
  peaks: "We are unsure of the source of the discrepancy" (line 285).
- In the kit: an alarm, an armed second start or a helper that, having answered once, cannot answer again until
  it has been restored.
- Law carried [mine]: with a pool of answering units each spent by one use, the answer to the n-th of a train of
  signals is the pool that is left: nothing once the pool is used, unless there is a way back; the rate of the
  way back against the rate of the signals sets how many can be answered in a row (the fast shut-off is what lets
  the channel fire again and again; the slow one is 50 to 100 times slower). In the kit's quantities: second
  starts armed per place, and the time to arm one again; a prefix that has lapsed is a spent unit, and its way
  back is a new write.
- Condition carried: holds wherever a reserve is used up by firing (S6a-2) and has to be armed again. S6a-3
  forbids arming during a round: the reserve of a round is then of Type A.
- Size carried: 1 to 2 ms against 100 ms, in the field. For the kit the reserve per place per round is what was
  armed before the round.
- Group: 5 (touches 2).
- Competes with, depends on: S6a-3 (closure) against a reserve that has to last a whole round.
- Opened: `libretexts-14-5-steady-state` lines 227 to 306.

## The hand-over at the copying fork (the older account's list of details)

### S6a-40. The hold belongs to the work; a loader makes the change of worker; a mark on the hold calls a specialist
- From: `FIELD-GENETICS.md`, "Details that were in the earlier round's texts", bullets 1, 2 and 4 (A1-112,
  A1-113, A1-115); under `research-runs\kit-arch-2026-12-01\E\`: `jak-replication\text.txt` lines 41 to 42, 63,
  216; `jak-repair\text.txt` line 198; `bionumbers-copytime\text.txt` line 17.
- In the field [opened]: the first enzyme lays a short start and "is displaced ... after about 10 nucleotides
  have been added" (replication page, line 41); copying "must be 'handed off' to another polymerase to continue
  synthesis. The polymerase switching requires clamp loaders" (line 216). The loader brings the clamp to the
  work, "after which" the copying enzyme's parts "bind the clamp"; so held, the enzyme "can add ~1000 Nt/s and
  over 150 kb without falling off" (line 63). When the machine stalls at damage a mark is put on the clamp:
  "Monoubiquitination of PCNA enables recruitment of translesion DNA polymerases and bypass of damaged lesions";
  those specialists are error-prone and "tightly regulated to avoid the rampant introduction of mutations"
  (repair page, line 198). The commonest machine holds three copying enzymes and not two; the third "can
  sometimes be engaged in the lagging strand replication ... or in other cases ... be awaiting engagement"
  (copy-time page, line 17). That the two enzymes overlap on the clamp during the hand-over is the audit's
  reading of a figure (the page's Figure 7, line 42) that is not in the text layer [account]. Law: none as a
  formula. Sizes: about 10 units before the first hand-over; about 1,000 units a second; over 150,000 units on
  one hold; three enzymes a machine.
- In the kit: the state of the work is on the work (the record's group 8; D92); the change of worker is made by
  a program that sets the hold for the next worker; a stall puts a mark on the place that calls a specialist; a
  spare worker stands at the site.
- Law carried [mine]: the hand-over is made by the part that loads the hold, not by two workers agreeing. The
  first worker's stint is short and fixed (about 10 units) and the second's lasts as long as the hold (over
  150,000 units): 15,000 to 1. The specialist called by the mark is worse at the ordinary work, so the mark is
  put on only at a stall and the specialist's stint ends once the damage is passed. In the kit's quantities: the
  stint of a starter (a program that prepares the place) against that of the worker that writes it; the mark is a
  field of the place's record.
- Condition carried: a hold that stays on the work between workers: met by choice. In the record's counterpart
  of the clamp (its 4.1: the cached prefix of the site) the hold lapses five minutes after its last hit; the
  clamp does not lapse.
- Size carried: one spare worker for every two at work at a site (three against two); a starter's stint of
  about 10 units. For the kit nothing can be computed.
- Group: 8 (points 1 and 3).
- Competes with, depends on: a hand-over by message between workers (the record's group 10: talk between running
  workers does not carry); S6a-32.
- Opened: the five places named.
