# CARRY-S8b: grid cells, hippocampus and cortex, the mushroom body, the immune repertoire, the dentate gyrus and CA3, carried into the kit's terms

Session S8b of step 3 of the kit's final-design round (Fable), 10 December 2026, on the brief
`research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. His words (`KIT-FINAL-DESIGN-STATE.md` lines 7 to 21;
`KIT-REDO-STATE.md`, "His words for this round") outrank this file.

**Standing. Nothing here was run, built, simulated, fetched or tried. Nothing is designed, chosen, ranked or judged.**
Every size given for the kit is arithmetic on a field's law with numbers named in the line, and is marked. Where a
line says "for illustration" the numbers were chosen to show a law's shape and are not estimates of the kit.

**Accounts carried** (298 entries). The five old accounts by the rows of `STEP1-MAP.jsonl` (144 rows, 27 of them
notes of what was not read or not had): `FIELD-TREE-dentate-ca3.md` A10-001 to A10-018, `FIELD-TREE-grid-cells.md`
A10-019 to A10-046, `FIELD-TREE-hippocampus-cortex.md` A10-047 to A10-083, `FIELD-TREE-mushroom-body.md` A10-084 to
A10-102, `FIELD-TREE-immune.md` A9-106 to A9-147. The six new accounts (154 entries): `ACC-P22-grid-cells.md` P22-1
to P22-65; `ACC-O6-grid-cells.md` O6-1 to O6-11, written here as **O6g-1 to O6g-11**; `ACC-P29-hippocampus-cortex.md`
P29-1 to P29-43; `ACC-O6-mushroom-body.md` O6-1 to O6-14, written here as **O6m-1 to O6m-14** (the two O6 files use
the same numbers); `ACC-P32-immune.md` P32-1 to P32-11 and `ACC-P33-immune.md` P33-1 to P33-10. The last two are
partial: their readers were stopped by the platform's safety check after the first of five texts each. What they
wrote is carried; nothing beyond it was opened for those two. An old row is named by its map id with the account's
own name in brackets, for example A10-019 (GC-A).

**Marks.** [opened] I opened the plain copy at the lines named, in this session. [account] taken from the account
entry; the place was not opened by me. [mine] my own arithmetic or inference, which no text states.

**How the five fields are read.** As five models of one thing: a store of very many items that has to be indexed
(grid cells: an address made of a few small parts; a tree of scales), kept apart (the dentate gyrus and the
mushroom body: a wide, sparse recoding), recalled from a part (CA3), filled and thinned under a fixed budget (the
immune repertoire) and moved from a fast store into a slow one (hippocampus and cortex). In the kit the store is
the map of the code with its summaries, the record of the job, what is kept between jobs, and the text put in front
of a worker.

**The kit's quantities** are those of `TRANSFER.md` section 2 (Q1 to Q14, R1 to R3). Symbols used below for the kit:
R the number of items a store has to tell apart (places, symbols, records); r the children of a node of a tree over
them and S the summaries read on one way down; n the number of increments (landed changes) since a state was last
rebuilt from the code; eps the chance that one increment leaves that state wrong; N_parts the independent parts of
a key or of a check; q the pass share of a first attempt (Q8); m the share one look misses (Q10); B a budget in
tokens.

**The groups** are the ten of `TRANSFER.md` section 3. New groups already named by earlier sessions are used where
they fit: *the tree's own shape and upkeep* (S7), *invalidation and reuse* (S1, S5b), *locating* (S1, S4b, S5b).
No new group is named in this file: S7's group is used for two mechanisms (S8b-4, S8b-8); the other two names
appear only as groups a mechanism touches.

Contents: part 1 grid cells, S8b-1 to S8b-10 · part 2 the mushroom body and the dentate gyrus with CA3 · part 3
hippocampus and cortex · part 4 the immune repertoire · part 5 the five lists (a) to (e).

---

## Grid cells: an address made of a few small parts, kept up by increments

### S8b-1. A large range named by a few periodic parts: what the code holds and what it gives away
- From: A10-019 (GC-A; the supplement of Sreenivasan and Fiete 2011, section 4.3.1), A10-029 (G7), A10-032 (G10),
  P22-64 (`touretzky-cmu15883-hc-gridcells` lines 316 to 334), O6g-10 (Wei 2015, appendix 1, lines 1 to 38).
- In the field: N networks each hold the phase of the position inside their own period; no network knows the
  whole. **Law:** the phases together could name a range R = period x (1/Delta)^N, "which grows exponentially with
  N", Delta the phase uncertainty of one network, scaling as M^(-1/2D) for M neurons a network
  (`sreenivasan-fiete-2011-SI` lines 410 to 416) [opened]. Only R_l = period x (1/Delta)^(kN), 0 < k < 1, is used;
  the information against a single-peaked code of the same neurons is then (R_l/period)^2 = (1/Delta)^(2kN)
  (equations 17, 18, lines 405 to 425) and the error ratio Delta^(kN) x sqrt(N/N_l), N_l about kN (equation 21,
  lines 453 to 465) [opened; the symbols are lost in the copy and are read as the account reads them]. "Some of
  the potential for local coding precision is given away for global error-correction" (line 452) [opened].
  **Condition:** "the exponential advantage of the GPC holds strictly for" R_l far above the period; at R_l near
  the period it is a set of single-peaked curves with a classical code's information (lines 430 to 441) [opened];
  several different periods; noise independent per network. **Sizes:** k about 1/2 in the paper's first figure
  (line 429) [opened]; twelve lattices of 30 to 74 cm separate about 2,000 m at 6 cm (A10-029, round 2) [account];
  "room for at least a dozen" grids (P22-64) [account]. The range can be pushed past the largest period at a price
  in cells: with four modules at ratio 2.7, period over bump width 9.1 leaves "substantial ambiguity" over three
  largest periods either side, 30 resolves it, and cells per module grow with that quotient (O6g-10) [account]:
  3.3 times the cells for a range six times the largest period [mine: 30/9.1].
- In the kit: a key that picks one of R items out of N_parts independent parts, each with 1/Delta values that can
  be told apart. As a rule: where a part is made by a program it has no noise, 1/Delta is 2 to the number of its
  bits and the law is ordinary place-value capacity; the record's 9 (e) says so. Where a part is a model's answer
  to a coarse question (which area, which file, which kind of change), the law says how many independent coarse
  answers single out one item, and that using only a share k of what they could name leaves the rest for
  correcting wrong answers (S8b-2).
- Law carried: N_parts = ln R / (k ln(1/Delta)). N becomes the number of independent parts or looks; 1/Delta the
  answers one look tells apart reliably (for a model: not measured); k the share of the code's room that is used;
  M, the neurons of one network, becomes the repeats of one look, whose precision grows only as the square root of
  their number. No counterpart: a position on a line with a local precision; items of code have no metric.
- Condition carried: independence of the parts: met by programs; for a model's looks it is Q9, not known. R far
  above the values of one part: met (thousands of places against a handful of answers).
- Size carried: for illustration [mine]: R = 10,000 symbols and 8 answers a look: 4.4 looks at k = 1 (no room for
  correction; this is the five levels of the record's 9 (a)), 8.9 looks at k = 1/2.
- Group: 9 (e) (touches 3 and 9 (a))
- Competes with, depends on: S8b-8 (a place-value tree: order is visible, no correction), S8b-10, the tags of 9 (c)
  (S8b-11); depends on S8b-3 for the price of reading the key back.
- Opened: `sreenivasan-fiete-2011-SI` lines 399 to 473.

### S8b-2. Valid codes stand apart: an error is removed only while it is under half the spacing
- From: A10-020 (GC-B; supplement sections 7 and 11), A10-021 (GC-C; sections 1 and 9.2).
- In the field: the used range traces separate lines through the cube of phases. **Law:** "the minimum distance
  separating the coding lines in the phase hypercube, scales with N as" the square root of N (lines 814 to 818)
  [opened]; an error is corrected up to half that distance; past it "subsequent readouts are almost always wrong
  because the total error amplitude has exceeded dmin/2" (lines 1279 to 1280) [opened]. That the lines are well
  spaced is assumed, not derived [account]. **Repeated use:** pixel values put through "20 iterations of noise
  addition, with each iteration followed by decoding": with the single-peaked code "badly degraded", with the grid
  code "close to the original"; "the importance of near-exact error removal for iterative or recursive noisy
  computation" (lines 70 to 79) [opened]. Sizes of that case: range 256, 18 periods of 10 to 78 units, 50 neurons a
  network, phase-noise SD 0.1 [account].
- In the kit: a state that passes through many hands (a place going round the redo loop, a record read and written
  by a chain of workers, a summary made from summaries) against the set of states that satisfy every constraint a
  program can compute (it builds, the types agree, the place's tests pass, the signature table matches). As a
  rule: each hand-over maps the state back onto the nearest valid one before the next worker adds to it; the
  number of independent constraints sets how far apart valid states stand; a fault that has grown past half that
  spacing is "corrected" onto a wrong valid state and stays (S8b-5).
- Law carried: spacing grows as sqrt(N_parts) of independent constraints; removable while the accumulated fault is
  under half of it. No counterpart: a Euclidean distance between states of code; what can be counted in the kit is
  how many constraints a wrong state breaks.
- Condition carried: independent constraints (group 3's table of independence); a decoder that knows the valid
  set (S8b-3). Well-spaced valid states: cannot be known; in the field it is an assumption too.
- Size carried: for illustration [mine]: twenty hand-overs, each adding a fault with chance 5 %: with no removal
  0.95^20 = 36 % arrive clean; with removal that misses a tenth of the faults, 0.995^20 = 90 %.
- Group: 3 (touches 8 and 9 (e))
- Competes with, depends on: the record's group 3, point 4 (few tries, then discard: a discard is a reset to a
  valid state made from the work); depends on S8b-3.
- Opened: `sreenivasan-fiete-2011-SI` lines 62 to 80, 800 to 830, 1274 to 1280.

### S8b-3. Reading the code back needs a table as long as the range, and that table bounds the gain
- From: A10-022 (GC-D; supplement sections 5, 6, 8), A10-023 (GC-E; sections 9.1, 9.2), A10-033 (G11), A10-024
  (GC-F; sections 10, 12, 13).
- In the field: read-out cells, each tied by learning to the phases of one location, sum the networks' agreement;
  the most active one is the best estimate up to the spacing of the cells, and it resets the phases (A10-022)
  [account]. **Law:** with one read-out cell per h of range, N_r = R_l/h, and those cells counted on the other
  side, the error ratio is about period x (N M + N_r)/(R_l x M) (equation 46) and at a fixed information rate
  tends to period/(M h) (equation 48): the code "does not now display an exponential advantage" (lines 982 to 1014)
  [opened]. I checked the reading of equation 46 against the text's own figures: 50 x 3,600/(30,000 x 50) = 0.12
  and 50 x 15,000/(30,000 x 1,000) = 0.025 [mine]. **Sizes:** range 300 m, 12 networks of 30 to 74 cm, 3,000
  read-out cells at 10 cm: 1/10 at M = 50, 1/40 to 1/50 at M = 1,000 to 10,000, 1/100 with the read-out not counted
  (lines 1023 to 1039) [opened]. The authors hold the read-out to be "a common cost to both" codes, since it also
  carries the priors (lines 1093 to 1103), and say the one-cell-per-place read-out "is likely not the optimal
  decoder in terms of number of neurons" (lines 1105 to 1109) [opened]. **How it degrades:** read-out cells that
  each stand for several places (4 cells per 10 cm bin drawn from a pool of 3,000; 549 in use): "significantly
  worse" with 12 networks, "attributable to the decline in the uniqueness of the ensemble code", restored with 15
  networks and periods spaced 8 cm (lines 1165 to 1196) [opened]; 5 % of the weights deleted and 2 % jitter: median
  error 34 cm after 900 cm, "virtually identical" (lines 1364 to 1377) [opened]; in two dimensions 9 networks are
  right at every read-out for 36 s, 5 networks are worse and are restored by a prior (lines 1401 to 1413) [opened].
- In the kit: whatever makes keys short, turning a key back into its item needs an index with one entry per item
  at the grain wanted: the map's table of places, the ledger. As a rule: the index is held by a program, which
  pays no tokens for its length; where a model holds it (an index laid out in a prefix) the cost is linear in the
  number of items and the compactness of the key buys nothing.
- Law carried: entries = R/h, R the items and h the grain; gain of the compact key bounded by (precision of one
  part x grain) once the index is counted. An entry that stands for several items lowers uniqueness and is paid
  for in more parts (the field: 15 for 12, a quarter more).
- Condition carried: an index entry per item: met by the map for what syntax can name; not met for what the map
  cannot name (links made at run time; the record's section 9, question 1).
- Size carried: for illustration [mine]: 10,000 symbols at one line each of about 12 tokens are 120,000 tokens in
  a prefix: more than the windows the record measured readers at (Q6). Robustness: the field's loop loses nothing
  at 5 % of entries missing, because each item is supported by many parts; whether a kit index has that support
  is a property of how many independent parts name an item (S8b-1).
- Group: 9 (e) (touches 9 (a) and 6)
- Competes with, depends on: S8b-8 (a tree needs no table of length R in front of the reader); *locating* (S1, S4b,
  S5b).
- Opened: `sreenivasan-fiete-2011-SI` lines 940 to 1050, 1075 to 1112, 1162 to 1200, 1360 to 1413.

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

### S8b-5. Faults that leave the set of valid states die out; faults that move inside it stay and wander
- From: P22-7 (`burak-fiete-2009` lines 275 to 369), P22-10 (lines 441 to 467), P22-14 (lines 668 to 687), P22-16
  (lines 358 to 369, 669 to 685), P22-18 (lines 500 to 590, 735 to 753), P22-40
  (`moser-moser-2014-network-mechanisms-of-grid-cells` lines 161 to 169).
- In the field: the steady states of the network form a trough of equal energy along the shifts of the pattern.
  A deformation off the trough (a stretch, a missing bump, noise) decays "over a few hundred milliseconds or
  less"; a push along it stays, "even if the inputs are small": that is how the sum is held (P22-7) [account].
  Every flat direction that is not meant is a channel of loss: in the sheet with free edges turning is flat too,
  and "rotations are the more severe source of noise-driven decoherence": **law** mean squared turn = D_rot x
  time, D_rot as CV^2; **sizes** lost in about 85 s at CV = 1 and about 680 s at CV = 1/sqrt 8, against about
  400 s for shifting alone in the closed sheet (P22-10, P22-9) [account]. Uneven connections change the trough
  itself: the state "can become pinned at particular phases" (P22-14); "static noise in the recurrent connectivity
  is known to result in unwanted drift", with remedies proposed and "yet to be worked out" (P22-40) [account]. The
  trough is fixed by who is connected to whom, not by where the cells lie (P22-16). The tests that tell one shared
  state from many separate ones: the relations between cells stay the same over days; a push off the trough is
  undone by the network; a push along it moves every cell alike (P22-18) [account]. Condition: the energy picture
  is exact only without the shift mechanism; with it, it is the authors' assumption (P22-7).
- In the kit: the set of states of the code that pass every check a program runs. A landing line that admits only
  such states removes every fault that breaks a check, at once, and no fault that does not; a change that is wrong
  and passes is carried forward by all later work. As a rule: the directions in which the code can move without
  failing a check are listed (this is Q10 by kind of fault); the time to loss is set by the freest of them, not
  by how noisy the workers are; a fault of the checks themselves (a stale test, a wrong expected value) moves the
  valid set and pins the work to a wrong place.
- Law carried: in a checked direction a fault lives one check interval; in an unchecked one the error grows as
  D x n. What each symbol becomes: the trough is what the checks leave free; D_rot against D_trans is the unmeant
  free direction against the meant one. No counterpart: relaxation in time (a program's check rejects at once).
- Condition carried: checks that are the same at every landing (the field: connections held fixed): met where
  the checks exist before the round (group 4, point 4). Which directions are free: Q10, not measured.
- Size carried: the field's one figure for an unmeant free direction: loss 4.7 times sooner (85 s against 400 s)
  at the same noise [mine: 400/85]. Nothing can be computed for the kit before Q10.
- Group: 3 (touches 8)
- Competes with, depends on: the record's group 3, point 2 (a program's check "misses nothing of the kinds of
  fault it tests and everything else"); S8b-4.
- Opened: account only (the diffusion law of P22-9 was opened for S8b-4).

### S8b-6. At an edge: keep the coupling whole and fade what is asked
- From: P22-5 (`burak-fiete-2009` lines 191 to 288, 833 to 842), P22-6 (lines 227 to 273, 293 to 300).
- In the field: a sheet with free edges has to re-form its pattern at the edge as the pattern flows. Ending
  connections and drive abruptly distorts the edge, and edge distortions "globally destroy the possibility of
  generating grid-like SN responses for any neuron, including those in the interior". Fading the connections
  makes a band of uniform activity at the edge. What works: the connections kept the same everywhere and only the
  outside drive tapered to zero. **Law:** "boundary effects scale as the ratio of network periphery to network
  area"; the taper has to be gradual "compared to the spacing between activity blobs". **Sizes:** tapers over 64,
  32 and 16 cells at 128 cells a side, the sharper the more the pattern sticks; 256 a side with the middle taper
  does better; "we were unable to construct an aperiodic network substantially smaller than 10^4 neurons which
  performs comparably well"; a sheet with edges is "upper-bounded in [its] performance by the corresponding
  periodic network" (P22-5, P22-6, P22-12) [account]. Condition: "requires attention to details and tuning".
- In the kit: the border of a piece cut out of the code (group 1, device (ii): the neighbour's side as fixed
  text). The three endings of the sheet, in the kit's terms: nothing beyond the border given and work asked up to
  it (abrupt); the neighbour's side given thinned while work is still asked up to the border (faded coupling); the
  neighbour's side given whole near the border while what the piece is asked to change falls off toward it, the
  border items themselves belonging to the spanning piece (faded drive). As a rule the field supports the third
  and says of the first that its fault is not confined to the border.
- Law carried: the share of a piece that is border falls as the piece grows, as border over content. For code the
  exponent is not known: it is how fast the count of spanning items grows with the size of a piece. The margin's
  width is measured against the reach of one dependency (the field: the taper against the spacing of the bumps).
- Condition carried: a piece large against its border: the problem's, per repository; cannot be known before
  the record's measurements 14 and 15 (reads across a border; the share of changes that span).
- Size carried: none can be computed. The field's own: a taper over a quarter of the sheet's side worked, one
  over an eighth stuck [account: 32 and 16 of 128].
- Group: 1
- Competes with, depends on: the record's group 1, piece size (many small pieces have more border per content);
  9 (d) borders as odds.
- Opened: account only.

### S8b-7. Modules: fixed relations inside, free shifts between, and a fresh code for every setting
- From: A10-025 (G1), A10-027 (G3, G4, G5), A10-037 (G15), P22-15 (`burak-fiete-2009` lines 689 to 709), P22-31
  (`moser-2015` lines 250 to 278), P22-32 (lines 276 to 287), P22-33 (lines 289 to 305), P22-34 (lines 307 to 313),
  P22-36 (`moser-moser-2014-network-mechanisms-of-grid-cells` lines 63 to 75), P22-42 (lines 181 to 207), P22-45
  (lines 228 to 241), P22-60 (`touretzky-cmu15883-hc-gridcells` lines 177 to 196).
- In the field: the cells fall into a few modules. Inside one, every cell has the same scale and direction and
  the cells keep their offsets to each other in every surrounding: "absolute parameter values ... are set uniquely
  for each environment ... but within local cell clusters, relative differences between cells tend to be
  preserved"; this gives "a representation of distances, directions and geometric relationships that can be read
  out similarly in all environments" (P22-36). Between modules nothing is fixed: squeezing the box left the
  smallest module as it was and rescaled the larger ones (P22-33, P22-45). The code downstream draws on several
  modules, so independent shifts give it an unrelated pattern for each setting: **law** the settings that can be
  told apart are the product of the modules' states, "10,000 combinations ... with only four modules of 10
  possible values each"; "independent realignment in four or fewer modules is sufficient to generate complete or
  global remapping" (P22-34). In the downstream store the overlap of the active sets in two settings "is not
  larger than expected by chance" (P22-31). Resetting only some modules gives a partly changed code (P22-60).
  **Why discrete:** the match between movement and the shift of the pattern "can probably only be maintained if
  the grid network has a common grid scale and grid orientation" (P22-42). **Sizes:** four modules found in most
  animals, "probably less than 10"; 10^3 to 10^4 cells a network, "and correspondingly few different grids",
  against what capacity alone would favour (P22-15) [all account]. Condition: the modules shift independently;
  that the downstream change needs this "is only a hypothesis" (P22-34).
- In the kit: text and keys that serve many jobs on one code. As a rule: what is the same in every job (the
  relations inside an area: who uses what) is made once, kept as it is and read alike by every job; what differs
  by job is a small separate part; the key of (item, job) is made from independent parts so that two jobs never
  share a key by accident. For a cached prefix this is the order of the record's group 6, 1 (a): the part that
  does not change with the job first, the job's part after it.
- Law carried: distinct settings = the product of the parts' values; reuse across settings holds for exactly what
  is invariant across them. Capacity has no weight in the kit: one hash made by a program already names more
  settings than exist (the record's 9 (e)). What carries is the split into fixed relations and a per-setting part.
- Condition carried: independent parts: met by construction. An invariant part exists: met within a job for the
  base text; across jobs only while the code under it has not changed (*invalidation and reuse*) and, for a
  cached prefix, only inside the cache's life (Q4: five minutes, or an hour).
- Size carried: none to compute; the field's "four parts are enough" answers a limit the kit does not have.
- Group: 6 (touches 9 (e))
- Competes with, depends on: S8b-13 and S8b-14 (the dentate's separate key for each stored item: the same end,
  uncorrelated codes, reached by widening and thinning); group 6, point 6.
- Opened: account only.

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

### S8b-9. Levels pooled as noisy evidence: a smaller step, and what the loss of each level does
- From: O6g-5 (Wei 2015, methods, lines 183 to 206), O6g-7 (lines 208 to 210), O6g-8 (lines 212 to 230), O6g-11
  (appendix 1, lines 38 to 91), P22-30 (`moser-2015` lines 215 to 246).
- In the field: a decoder that pools all levels instead of picking winners. Each level alone is a row of bumps of
  width sigma at spacing lambda, the same answer at every repeat; the coarser levels have to kill the repeats.
  **Law:** each level sharpens the estimate by a factor rho, which rises with a narrower bump and falls with the
  weight of the neighbouring repeats: "the second factor describes the ambiguity from multiple peaks" (O6g-8);
  cells are c x the sum of lambda/sigma, at a fixed product of the rho; the best step is 2.3 in one dimension and
  the best spacing 9.1 bump widths; in two dimensions cells go as (lambda/sigma)^2 and the best spacing is about
  5.3 (O6g-5, O6g-7). It is smaller than e "in order to suppress side lobes"; at the optimum the nearest repeat
  has 1.3 x 10^-3 of the weight of the true peak (O6g-8). The width of one level's bump falls as one over the
  square root of the density of cells "where the grid cells have independent noise"; with correlated noise it
  "may scale substantially slower" (O6g-5; the root signs are lost in the copy and restored from the words by the
  account's reader). **Loss of a level** (a simple model, not tested): in the tree of scales losing the finest
  level widens the answer and losing the coarsest adds answers at other places (the appendix's closing sentence
  says the opposite of its own earlier one for the coarsest; both as printed); with levels of like size "lesioning
  any grid module leads to ... several place fields" (O6g-11). A place is singled out because the levels "cancel
  each other except at the central peak"; two kinds of input that are "coherent and redundant" can stand in for
  each other (P22-30) [all account].
- In the kit: finding an item from several cues of unlike grain, each of which alone fits many places (a name
  that occurs in forty files; an area that holds two hundred symbols), where the cues come from a score or from a
  model and are not exact. As a rule: a fine cue is used only after a coarser one has cut the candidates to fewer
  than the fine cue's repeats; the step between successive cues is taken smaller when the cues are noisy; which
  cue is missing tells how the search fails: without the fine one the answer is near and wide, without the coarse
  one it is sharp and in the wrong place.
- Law carried: a cue of repeat distance lambda helps only where the candidates left by the cues before it span
  less than lambda (the field: lambda^2 far above sigma^2 plus the earlier spread squared). Precision from
  repeated independent looks grows as the square root of their number, slower if they err alike. No counterpart:
  bumps on a line; the best step 2.3 and the spacing 9.1 belong to that geometry and are not carried as numbers.
- Condition carried: independent noise between cues and between repeats: Q9, not known.
- Size carried: the direction only: noisier cues, smaller step, more levels than S8b-8 gives. The field's pair is
  2.3 against 2.7 at the cost ratio of S8b-8 (r/(e ln r) = 1.016 at 2.3 [mine]).
- Group: 9 (c) (touches 9 (a); *locating*)
- Competes with, depends on: S8b-8 (one winner per level); S8b-11 (the tag that keeps likeness: one look, no
  levels).
- Opened: account only.

### S8b-10. Parts with no carry between them: what splits and what needs the whole
- From: A10-030 (G8), A10-031 (G9), P22-46 to P22-56 (`rns-rome-lecture6-2023`, slides 3 to 33, lines 21 to 666).
- In the field: (the arithmetic the grid code is likened to; a lecture on residue number systems) a number is held
  as its remainders by several moduli. **Laws:** with pairwise coprime moduli every number below M = the product
  of the moduli has one representation; with moduli that share a factor two numbers share one (with 2, 4, 6 both
  0 and 12 read 0, 0, 0) (P22-47). Adding, subtracting and multiplying are done part by part and "do not require
  carries between digits"; "the execution time is determined by the largest module" (P22-49, P22-53). "A large
  number of small moduli is desirable" for speed, at the price of "more units, one for each module", and of a
  conversion that is "a sequential procedure whose number of steps depend on the number of modules" (P22-49).
  The parts are best alike in size (P22-51). What does not split: "comparison in RNS is a difficult operation,
  because RNS is not positional or weighted": that one number "is almost twice" another "is far from apparent"
  from their parts; sign, overflow and division likewise (P22-46, P22-54). Order is recovered by converting to a
  weighted form, lowest part first, one modulus at a time (P22-55); turning the parts back into the number "has
  been one of the major impediments" (P22-56). The scheme pays "in which the number of additions and
  multiplications is much greater than invocations of magnitude comparison, overflow detection, division"
  (P22-46). **Sizes:** a range of 100,000 takes 17 bits whole; the parts 15, 13, 11, 8, 7 cover 120,120 in 18
  bits with no part wider than 4 bits; 32, 31, 15, 7 cover 104,160 in 17 bits (P22-50, P22-51) [all account; the
  slides' formulas for the weighted form and for the remainder theorem are not legible in the copy]. Inside a
  part carries remain (P22-52).
- In the kit: a job cut into pieces, with the same law as the record's group 1 seen in arithmetic. As a rule: the
  frequent operation (writing and checking one piece) is one that splits; the elapsed time of a round is that of
  its slowest piece, so pieces are made alike; the operations that need the whole (the whole check, deciding which
  of two whole results is better, knowing that the job is done) are few and are paid for by a walk over the
  pieces; the cut is sound only if no two pieces overlap in what they decide, else two different wholes look the
  same in every piece.
- Law carried: T_round = the largest t_i, not their sum; T_join grows with the number of pieces when the join
  goes one piece at a time, and does not when each piece's weight in the whole is worked out beforehand (the
  remainder theorem's form; in the kit, what the spanning piece settles first); splitting pays in proportion to
  (piece operations)/(whole operations). The parts say whether two results are equal part by part and nothing
  about which is larger: from pieces that each pass, the order of two whole variants cannot be read.
- Condition carried: pairwise independence of the pieces: the problem's, and where it fails it fails as the field
  says ("passes alone, fails together", the record's group 3). Few whole operations per piece operation: met by
  count in a job of many places.
- Size carried: the field's: five parts bring the width of one operation from 17 bits to 4 for one bit more of
  representation [mine: 18 against 17]. For the kit none: the share of a job that needs the whole is Q12, not
  measured.
- Group: 1 (touches 3)
- Competes with, depends on: S8b-8 (a place-value tree shows order and carries between levels); the record's
  section 5, row 6 (how passed places are joined).
- Opened: account only.
