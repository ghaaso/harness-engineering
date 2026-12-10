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

---

## The mushroom body and the dentate gyrus with CA3: keeping items apart, and finding one from a part

### S8b-11. The tag that keeps likeness: widen at random, keep the strongest few
- From: A10-084 (MB-A; the 2017 supplement of Dasgupta, Stevens and Navlakha; the 2026 connectome test), A10-094
  (M5), A10-089 (M1), A10-091 (M2, the hash side), A10-098 (M9).
- In the field: d input channels x; m cells in a wide layer, each summing a random tenth of the channels (y = Mx,
  M of zeros and ones with a share p of ones); one inhibitory neuron leaves the k largest and silences the rest;
  the tag is those k cells. **Law** (Lemma 1): the expected squared distance between two tags is
  m p [(1 - p)|x - x'|^2 + p (sum of (x - x'))^2] (`dasgupta-2017-supp-caltech` lines 124 to 136) [opened]. "In
  the fly, the second (bias) term ... [is about] 0, because x and x' have roughly the same total activation
  level"; then the projection "preserves" distances (lines 138 to 143) [opened]. How tight: "it is always
  sufficient to take m = O(d), and ... this upper bound is also necessary for sparse x. For x closer to uniform,
  m = O(1) is sufficient"; the governing quotient of norms runs from 1/d (spread evenly) to 1 (one channel) and
  is about 6/d for inputs drawn from one exponential distribution (lines 172 to 205) [opened; Lemma 2's bound is
  garbled in the copy]. The keeping of the top k has no proof in the text [account]. **Sizes:** about 50
  channels, about 2,000 cells (1,761 to 2,406 measured), 5.0 to 6.05 inputs a cell, 5 % active (92 of 1,886)
  [account]; "each KC samples from roughly 10% of the PNs (6 out of 50)"; with 1 % "likely more sensitive to
  noise", with 50 % "no improvement" (lines 347 to 352) [opened]. **What it reaches and where it stops:** it
  "beats k Gaussian projections at short hash lengths (3.1x in AP@200 on MNIST at k = 4)"; "that advantage is per
  active cell, not per operation: Gaussian projections given the same projection arithmetic retrieve better on
  every dataset and at every input dimension tested" (`connectome-test-2610.09114` lines 15 to 20) [opened]; the
  lead shrinks as k grows and on two of four data sets is gone from k of 8 to 16 [account]. It gives near
  neighbours, not exact ones; it does not learn; it makes the tag and no bucket: the binning that turns tags into
  a quick look-up is outside the paper, and without it a million items gave about 860,000 distinct codes (A10-098)
  [account].
- In the kit: a tag made by a program for each place, each entry of the record and each earlier job, from its
  features (the symbols it uses, the files it touches, the kind of change), so that like cases can be found. As a
  rule: every feature vector is brought to the same total before it is tagged; the wide layer has about as many
  units as there are features, or more; a short list of the strongest units is kept.
- Law carried: expected squared distance of two tags = m p (1 - p) x squared distance of the two normalised
  feature vectors. m becomes the width of the tag layer, p the share of features one unit draws on, k the units
  kept. The second term is zero only when all vectors have the same total: without the normalising step a longer
  place reads as a more distant one.
- Condition carried: equal totals: met by a program's normalising. A wide layer of order d: needed here, since a
  place uses few of the many possible features (the sparse case). The lead per active unit: it counts in the kit
  only where the kept units are what is paid for (a tag written into a prompt, at tokens a unit; a tag stored per
  item under a fixed budget); where a program compares tags and nothing is paid per unit, the texts' dense
  projections retrieve better. A bucket step: not needed while a program can scan every tag, which holds at the
  kit's sizes (thousands to hundreds of thousands of items) [mine].
- Size carried: the field's 3.1 times at four kept units, falling with the number kept. For the kit nothing is
  measured; this repository's one embeddings test gave a null for one form (the record's line 931).
- Group: 9 (c) (touches *locating*)
- Competes with, depends on: S8b-13 (a key that separates destroys the likeness this tag keeps); S8b-9; the map's
  exact edges. Depends on S8b-12 for what the tag can tell apart at all.
- Opened: `dasgupta-2017-supp-caltech` lines 120 to 215, 344 to 357; `connectome-test-2610.09114` lines 8 to 36.

### S8b-12. What a widened layer can tell apart: bounded by the independent inputs, lowered by what cells share
- From: A10-090 (M2), A10-085 (MB-B), A10-086 (MB-C), A10-092 (M3), A10-093 (M4), A10-097 (M8), O6m-1
  (Litwin-Kumar 2017, methods, `text.full.txt` lines 1147 to 1158), O6m-2 (lines 1160 to 1204), O6m-3 (lines 1206
  to 1236), O6m-5 (lines 1319 to 1359), O6m-6 (lines 1361 to 1391), O6m-7 (lines 1393 to 1472), O6m-8 (lines 1474
  to 1500), O6m-9 (lines 1502 to 1537), O6m-10 (lines 1539 to 1571), O6m-11 (lines 1573 to 1604), O6m-12 (lines
  1606 to 1664).
- In the field: what the wide layer buys is dimension: the number of independent directions in its activity,
  (trace of the covariance)^2 over the trace of its square (O6m-3). **Laws:** with N channels, M cells and K
  inputs a cell of equal weight, two cells share on average K^2/N inputs and that correlates them:
  dim = 1/(1/M + (1/N)(1 + (K - 1)^2/N)), and for M far above N it is N/(1 + (K - 1)^2/N) (O6m-7). One inhibitory
  term in proportion to the summed input, at the balance point alpha = K/N, removes the shared mean:
  dim = 1/(1/M + 1/N) (O6m-8). Weights of unequal size lower it through the term
  (1/M)(1 + (1/K)(<w^4>/<w^2>^2 - 1)) (O6m-9, O6m-10); unequal weights onto the inhibitory neuron leave a
  correlation that no setting removes (O6m-11). The chance that all M cells draw different sets of inputs is
  R!/((R - M)! R^M) with R the number of ways to choose K of N (O6m-1). **Sizes:** the gain in dimension stops
  growing at 10 to 50 times as many cells as inputs (the fly about 40); best 4 to 8 inputs a cell at a fixed
  total of connections (A10-090, round 2) [account]. **Conditions:** inputs of zero mean and uncorrelated, "the
  case we analyze"; input wiring not trained (with supervised learning of the input weights the best number of
  inputs changes: A10-090; O6m-6 is that comparison's method). Before measuring, each connection is scaled by the
  inverse of its channel's running standard deviation and each cell's threshold is moved until the cell is
  active a target tenth of the time (1,000 presentations, rates 0.01; O6m-5). **In the animal:** the measured
  pairing of channels to cells "gives no consistent retrieval advantage over degree-preserving rewiring:
  retrieval is slightly lower (median -1.6%)" (`connectome-test-2610.09114` lines 21 to 23) [opened]; fan-out is
  skewed (up to 473 cells for one channel "against a mean near 195"), and at equal connections "even fan-out
  raises AP in all 7 hemispheres (+3.9% to +6.4% ...), whereas even inputs per cell lowers it in all 7 (-4.2% to
  -1.1% ...)"; this shows "that more even fan-out would retrieve better at equal cost in this model, not that the
  skew is a biological cost" (lines 346 to 354) [opened]. **The brake:** one neuron excited by all the cells and
  inhibiting them in proportion holds the active share at 5 to 10 %; under about a tenth, the response varies
  more from trial to trial (A10-093); the share returns after four days of forced inhibition, and not after a
  total loss of inhibition (A10-097) [account].
- In the kit: how many kinds a set of program-made tags can separate. As a rule: that number is at most the
  number of independent raw features; widening the tag layer past a few tens of times that number adds nothing;
  what all items share is subtracted before tagging; features are scaled to equal spread; each unit draws on a
  few features; every feature feeds the same number of units.
- Law carried: after the common part is removed, dim = 1/(1/M + 1/N): 0.5 N at M = N, 0.91 N at M = 10 N,
  0.976 N at M = 40 N [mine]. Without removing it, at the fly's N = 50 and K = 6: N/(1 + 25/50) = 0.67 N [mine].
  All sets distinct at N = 50, K = 6, M = 2,000: about 0.88 [mine: exp(-M^2/2R), R = 15,890,700]. N becomes the
  raw features of a place, M the tag units, K the features one unit draws on.
- Condition carried: independent, zero-mean features: not met as code stands (names occur together), so N is the
  count after decorrelating, smaller than the count of features and not known. Untrained wiring: met.
- Size carried: the arithmetic above; the field's 10 to 50 times as the width past which nothing is gained.
- Group: 9 (c)
- Competes with, depends on: S8b-18 (how many stored lessons a read-out over these tags can hold); S8b-15.
- Opened: `connectome-test-2610.09114` lines 8 to 36, 336 to 356; the new account's derivations account only.

### S8b-13. Separation: a wide, sparse recoding makes like inputs unlike, and stages multiply it
- From: A10-001 (DC-A; O'Reilly and McClelland 1994), A10-002 (DC-B), A10-007 (DG1), A10-013 (DG9), P22-21
  (`moser-2015` lines 86 to 106).
- In the field: each unit of the next layer counts its hits from the active inputs; only the units in the upper
  tail of that count stay active. For a second, overlapping input the count shifts in proportion to the overlap
  while the cut sits in the thin tail, so the two outputs overlap less than the two inputs did. **Law:** the
  sparser the output, the more it separates. **Sizes:** activity 6.25 % in the entorhinal cortex (200,000 units),
  0.39 % in the dentate gyrus (850,000 units, fan-in 4,006), 2.42 % in CA3 (160,000 units, fan-in 4,003 from the
  cortex and 64 from the dentate) (`oreilly-mcclelland-1994`, Table 1, lines 311 to 317) [opened]; fan-in matters
  little once large ("not much difference between 4,000 and 20,000", line 637) [opened]. **Stages compound:** an
  input overlap of 90 % becomes 50 %, then 8 %, then 0.45 % over successive such layers (A10-002) [account].
  **Cannot:** a cue that is slightly wrong is treated as another item: "90% signal and only 10% noise" comes out
  under 50 % like the original (line 798, A10-001) [account]. Completion does not compound over stages; it
  worsens (S8b-14). In the store downstream "the combination of cells that were active at each location ... was
  unique", and neighbouring cells are no more alike than distant ones (P22-21) [account]. Conditions: activity
  held down by inhibition; wiring diffuse and random.
- In the kit: the key under which an entry is stored (a result kept for reuse, a record entry, a prepared start).
  A program's hash is the far end of this law: any difference gives an unrelated key, and a cue that is slightly
  off finds nothing. As a rule the field gives a setting between the tag of S8b-11 (likeness kept) and the hash
  (likeness destroyed): the thinner the active share and the more stages, the less of the inputs' likeness is
  left: one stage halves a nine-tenths likeness, two leave a twelfth, three leave a two-hundredth.
- Law carried: output likeness as a falling function of input likeness, steeper with a thinner active share; n
  stages apply it n times. The active share becomes the k of the tag over its width; stages become tagging the
  tag. No counterpart for the hit count's exact distribution unless the tag is built the same way (random draws,
  top k).
- Condition carried: random diffuse wiring and a fixed active share: met by construction in a program.
- Size carried: the field's chain 90, 50, 8, 0.45 % [account]. For the record's group 6, point 6 (a place equal
  to one already done is not run): equality by hash reuses nothing at 99 % likeness; a key with one stage of
  this kind would still show such a pair as like. What share of a job's places are near-equal and not equal is
  not measured.
- Group: 9 (c) (touches 6, point 6, and *invalidation and reuse*)
- Competes with, depends on: S8b-11 (the same input, the opposite aim); S8b-7; S8b-14.
- Opened: `oreilly-mcclelland-1994` lines 309 to 326, 637 to 642.

### S8b-14. Two paths: separate when storing, complete when recalling
- From: A10-005 (DC-E), A10-009 (DG3), A10-002 (DC-B, the direct path).
- In the field: the store gets its input twice: through the separating stage and straight from the cortex.
  "Without this [direct] input, the gains in pattern separation from the two layers of processing could be lost
  in worse pattern completion performance" (`oreilly-mcclelland-1994` lines 1098 to 1103) [opened]. The two uses
  differ in their input, "completion is driven by a partial cue, while separation works on full input patterns",
  so the balance can set itself: a partial input fails to drive the sparse, strongly inhibited separating stage
  at all, and recall then runs on the direct path alone ("Mossy For Separation Only", lines 1114 to 1166)
  [opened]. A second variant holds the separating path's weights fixed: "since learning reduces pattern
  separation, fixing the mossy weights should have the effect of increasing pattern separation", at no cost to
  completion (lines 1168 to 1178) [opened]. **Sizes:** the purely two-stage system gives the best trade between
  the two but needs a learning rate of "around 2.6" against "around .1" with the direct path alone, and "the more
  weights are changed in the system, the more likely it is that existing memories will experience interference";
  the two variants together trade best, and separation-only-through-the-first-stage needs the lower rates (lines
  1182 to 1195) [opened]. Standing: an analytical model of the feed-forward paths; no recording.
- In the kit: writing to a store and reading from it go by different paths. As a rule: at storing the whole item
  is there, and it is filed under a separating key that a program computes and never changes; at recall only a
  part is there (a cue from the work in hand), and the look-up goes by likeness over the raw features, not
  through the key; whether an input is whole or a part decides the path, with no controller.
- Law carried: recall through a separating stage fails in proportion to how much that stage separates (S8b-13:
  a cue 90 % right arrives under 50 % like); a key function that changes with use moves the stored keys, which
  is the field's interference. The learning rate has no counterpart where nothing is learned.
- Condition carried: a whole item at storing and a part at recall: met by how the kit's stores are used (a
  finished place is stored; an unfinished one asks).
- Size carried: the field's 26 times more learning for a system with no direct path [mine: 2.6/0.1]; in the
  kit's terms that is the extra work recall takes when it has to pass the separating key, which a program's
  exact key makes not larger but impossible (a part of an item has another hash).
- Group: 9 (c) (touches 8: how the record is found again)
- Competes with, depends on: S8b-13, S8b-11, S8b-16.
- Opened: `oreilly-mcclelland-1994` lines 1098 to 1195.

### S8b-15. In a top-few selection the input with the larger spread decides, not the one with the larger mean
- From: A10-003 (DC-C), A10-008 (DG2).
- In the field: a CA3 cell sums a broad input (thousands of weak connections) and a narrow one (a few dozen
  strong ones); only the cells in the upper tail of the sum fire. **Law:** "the distribution that has the
  greatest variance will be the one that contributes the most to the tails of the summed distribution,
  regardless of its mean relative to the other distribution" (`oreilly-mcclelland-1994` lines 678 to 682)
  [opened]. **Sizes:** mean hits about 244 from the broad input against 0.23 from the narrow one, "over 1,000
  times"; standard deviations 15 against 0.76 at an input overlap of a quarter; "a mossy fiber strength of
  around 20 would equalize the variances"; a strength of 10 already acts, above about 15 the result is more
  separated than the first stage itself, and 50 "gives the same degree of pattern separation as a system having
  only mossy fiber inputs" although the mean still favours the broad input (lines 663 to 708) [opened]. 52 to 87
  strong connections a cell (line 685) [opened]. A narrow input drawn from a pool of about 1,000 units or more
  behaves like a diffuse one (A10-003) [account].
- In the kit: any choice of the top few from a score that adds two sources: which places are opened, which
  stored cases are shown to a worker, which variants go round again. As a rule: a rare, exact signal (the map
  says this symbol is used here) decides who is in the top few over a broad, weak one (the texts are alike) as
  soon as its weight times its spread reaches the other's spread; the two means do not enter.
- Law carried: say in the top few goes as weight x standard deviation of each source over the candidates; equal
  say at weight = (spread of the broad source)/(spread of the rare one). The field's quotient was 15/0.76, about
  20.
- Condition carried: a hard cut that keeps a fixed few: met wherever a prefix has room for k items. Independent
  sources: not known.
- Size carried: none before the two spreads are computed over real candidates; a program can compute them from
  the scores with no model call.
- Group: 9 (c) (touches *locating*)
- Competes with, depends on: S8b-11, S8b-9; the opening rule of 9 (a).
- Opened: `oreilly-mcclelland-1994` lines 643 to 720.

### S8b-16. Recall from a part is bought with separation; a weakening term sets the likeness at which one turns into the other
- From: A10-004 (DC-D), A10-010 (DG4), A10-012 (DG6).
- In the field: strengthening the connections of an item's active inputs makes a part of it recall the whole,
  and by the same step makes a like item fall onto it: with strengthening alone, completion gained is separation
  lost, one for one (A10-004) [account]. If the connections from the inputs that were silent are weakened at the
  same time, "separation occurs for patterns with overlap lower than the threshold, and completion occurs above
  the threshold. When both increase and decrease learning have the same rate parameter, the threshold is at
  around 50% input overlap, but it is possible to move this threshold up or down by using different" rates
  (`oreilly-mcclelland-1994` lines 986 to 996) [opened]. A sparser layer loses more in completion than it gains
  in separation (A10-012) [account]. **Cannot:** repeated strengthening and weakening with sparse activity
  "would go to zero" for all weights unless bounded above zero; remedies untested (lines 1380 to 1389 by the
  account) [account]. It needs a weakening of connections whose own input was silent, "still the subject of some
  debate" (lines 1000 to 1003) [opened].
- In the kit: the decision, for a cue that resembles a stored item, between "this is that item" (the stored
  answer is used) and "this is a new item" (it is worked and stored anew): the reuse of a finished place, the
  recall of an earlier job's lesson. As a rule: there is one threshold of likeness; shared features count for,
  unshared features count against, and the two weights place the threshold.
- Law carried: with equal weight for and against, the switch is at half the features shared; the quotient of the
  two weights moves it. Every gain in recall from smaller parts is paid in distinct items being taken for one
  another. No counterpart for the collapse of all weights: a program's threshold does not learn.
- Condition carried: a likeness that can be counted between a cue and a stored item: met for features a program
  extracts.
- Size carried: the field's one figure, a half. Where the kit's threshold lies is a quantity to measure: the
  share of wrong reuses against the share of missed reuses at each setting.
- Group: 9 (c) (touches *invalidation and reuse* and 6, point 6)
- Competes with, depends on: the exact-equality rule of the record's group 6, point 6 (a threshold of one);
  S8b-13; S8b-17.
- Opened: `oreilly-mcclelland-1994` lines 984 to 1010.

### S8b-17. A store recalled by likeness holds a bounded number of items; past it recalls blend into what was never stored
- From: A10-006 (DC-F; Krotov and Hopfield 2016; Scholarpedia, "Hopfield network"), A10-011 (DG5).
- In the field: a memory that settles from a cue onto the nearest stored pattern. **Law:** with pairwise
  interactions and random patterns the most it holds is "of the order of" 0.14 N for N units; "if one tries to
  store more patterns, several neighboring memories in the configuration space will merge together producing a
  ground state ... which has nothing to do with any of the stored memories"; with the correlations between the
  stored patterns removed, N (`krotov-hopfield-2016` lines 97 to 104) [opened]. With a sharper energy, each
  memory's pull rising as the n-th power of its match: capacity alpha_n N^(n-1), and for recall with no errors
  N^(n-1)/(2 (2n - 3)!! ln N) (lines 178 to 194) [opened]; with an exponential energy, exponential in N
  [account]. **Sizes:** at N = 100 the error-free formula gives 11, 360 and 7,240 for n = 2, 3, 4, and a store of
  2,000 fails at the first two and works at the third (A10-006) [account; the three figures follow from the
  formula: 100/9.2, 10^4/27.6, 10^6/138, mine]. A sharp energy makes each memory a whole-item prototype; a soft
  one makes memories of shared features. **Cannot:** the count for correlated patterns "might be different" and
  is not given. In CA3: 10,000 recurrent connections a cell (A10-011) [account].
- In the kit: a look-up that answers with a weighted mix of the stored items near the cue (an averaged vector, a
  learned index, a summary made from several recalled cases). As a rule: such a look-up over N independent
  features holds about 0.14 N items before its answers are blends; the sharper the match is weighted toward the
  single best item, the more it holds; a program that returns the one nearest stored item, unmixed, is the sharp
  end, where this limit does not bind.
- Law carried: items held = 0.14 N (soft, pairwise) rising to the order of N^(n-1) with the sharpness n. N is
  the number of independent features (S8b-12). No text read says that a model reading several recalled cases
  side by side mixes them by this law; that is not carried.
- Condition carried: random, uncorrelated items: not met (places of one code are alike), and for that case the
  texts give no count.
- Size carried: for illustration [mine]: 50 independent features, soft match: 7 items; 100: 14.
- Group: 9 (c) (touches 9 (b): how many entries a store keeps)
- Competes with, depends on: S8b-16; S8b-25 and S8b-33 (what is kept at all).
- Opened: `krotov-hopfield-2016` lines 96 to 106, 178 to 196.

### S8b-18. A sparse tag lets one case be learned without changing the others; how many lessons one read-out holds
- From: A10-087 (MB-D), A10-095 (M6), O6m-4 (Litwin-Kumar 2017, methods, lines 1238 to 1317).
- In the field: learning changes only the connections that are active. The input channels fire for most odours,
  so learning there would change most other odours' answers; "only" the tag cells' connections "can be modified",
  and tags that barely overlap let one odour's change stand alone (A10-087; `dasgupta-2017-supp-caltech` line
  380) [account]. **Laws:** Marr's rule: stored events x active share of the input layer x active share of the
  output layer stays under 1 (A10-095) [account]. For a read-out that adds up what it has stored (Hebbian), the
  noise is the overlap between the stored patterns' tags, and signal to noise = dimension x (1 - Delta)^2 / P,
  with P the stored patterns and Delta the distance of the test pattern from the stored one, scaled (O6m-4)
  [account]. **Sizes:** one output cell with 200,000 inputs learned 60 to 70 patterns at 1 % false alarms, in a
  course's simulation (A10-095) [account]. Conditions: random, uncorrelated patterns; P large; the same active
  share in training and test.
- In the kit: lessons kept between jobs and filed under tags (what went wrong at places of this kind; which
  check caught it). As a rule: a new lesson changes only what is filed under the units active for its case, so
  tags of unlike cases share few units; the number of lessons one adding read-out holds at a given reliability
  is the dimension of the tags over the signal to noise wanted.
- Law carried: P_max = dim x (1 - Delta)^2 / (signal to noise wanted), dim at most the independent features
  (S8b-12); and Marr's bound P < 1/(a_in x a_out).
- Condition carried: uncorrelated cases: not met; the count is then lower by an amount the texts do not give.
- Size carried: for illustration [mine]: 50 independent features and a signal to noise of 9 (three standard
  deviations): about 5 lessons a read-out; active shares of 5 % on both sides: under 400 by Marr's rule.
- Group: 9 (c) (touches 4, point 9)
- Competes with, depends on: S8b-17; S8b-33 (lessons that grow less the more is held); an exact key per lesson
  (no overlap, no interference, and no carrying over to like cases).
- Opened: account only.

### S8b-19. A read-out of newness from counts on the tag
- From: A10-088 (MB-E), A10-096 (M7).
- In the field: an output cell whose connections from the tag cells are weakened by every stored item answers
  less to what is like the stored. **Law** (the test's stand-in for it): "after storing n items, cell j's output
  weight is w_j = 1 - c_j/n with c_j the number of stored items that activated it, and a query's novelty is the
  mean w_j over its k active cells" (`connectome-test-2610.09114` lines 387 to 391) [opened]. **Sizes:** 4,000
  stored images, 94 active cells (5 %): area under the curve 0.741; 3,000 stored odour mixtures, 92 active cells:
  0.560; one such filter per class as a ten-class classifier: 0.700; "this analysis is exploratory" (lines 393
  to 406) [opened]. In the animal's circuit one output cell reads about 350 cells of which a stimulus activates
  about 20, and familiarity wears off in about an hour (A10-096) [account]. **Cannot:** tell "similar and long
  ago" from "dissimilar and recent" (A10-088) [account].
- In the kit: a count, kept by a program on each tag unit, of the stored cases that activated it; the newness of
  a place or of a join is one minus the mean count share over its tag. As a rule it says whether a case is of a
  kind seen before.
- Law carried: newness = mean over the k kept units of (1 - c_j/n). n becomes the cases stored, c_j the cases
  that lit unit j.
- Condition carried: tags as in S8b-11. A decay with time, if added, brings the field's confusion of old with
  unlike.
- Size carried: the field's 0.741 and 0.560: a new item scores above a familiar one in 74 % and 56 % of pairs
  [mine: what the area means]. The record's 9 (c) already holds these two figures; nothing is added to them.
- Group: 9 (c)
- Competes with, depends on: S8b-11; the surprise signal of S8b-29 (a check that fails where a pass was expected
  is another read-out of newness, exact and late).
- Opened: `connectome-test-2610.09114` lines 382 to 412.

---

## Hippocampus and cortex: a fast store, a slow store, and what passes from one to the other

Sources of the old account opened here: Rasch and Born 2013 (`rasch-born-2013`), Olafsdottir, Bush and Barry 2018
(`olafsdottir-2018`), Sutton and Barto 2018 (`sutton-barto-cmu`, chapters 14 and 15). The new account P29 (Huelin
Gorriz 2023, Igloi 2015, Squire 2015) was read whole by its reader and is taken as [account]. In the kit the fast
store is the record of the job in hand; the slow store is what stands between jobs (the map's conventions, rules a
program applies, lessons, the text at the root of a prefix).

### S8b-20. Two stores with opposite settings: one takes an item whole at once, the other learns it by small interleaved steps
- From: A10-060 (HC1), A10-061 (HC2), A10-047 (HP-A), A10-054 (HP-H), A10-053 (HP-G), A10-073 (HC14), P29-1
  (`pmc10710481` lines 26 to 43), P29-15 (lines 27 to 33), P29-25 (`squire-2015-memory-consolidation` lines 66 to
  103, 357 to 361, 506 to 514), P29-26 (lines 97 to 103, 346 to 351), P29-39 (lines 447 to 461), P29-43 (lines 477
  to 504), P22-22 (`moser-2015` lines 108 to 120), P22-27 (lines 166 to 176).
- In the field: an episode is taken in once by the fast store, which binds its parts (the place together with
  "events that take place or took place there", P22-22); in rest and sleep it is run again, compressed, and each
  run changes the slow store a little. "Training of the neocortex by the hippocampus (termed 'interleaved'
  training) allows new information to be assimilated into neocortical networks with a minimum of interference";
  in the simulations "rapid learning of new information, which was inconsistent with prior knowledge, was shown to
  cause interference and disrupt previously established representations ('catastrophic interference')" (P29-26)
  [account]. **Law** (one unit, an outcome that comes two times in three): a step size of 1 holds only the last
  outcome, 0.005 settles on the rate, 0.1 wavers between (A10-060, round 2) [account]. **Sizes:** a replay event
  lasts 100 to 300 ms; "firing patterns observed during waking are replayed at a much faster (10–20 times) rate"
  (`rasch-born-2013` line 590) [opened], 7 to 10 times (P29-39), 6 to 7 times in the prefrontal cortex, which
  follows the hippocampus by about 40 ms (lines 600 to 603) [opened]; "30% of hippocampal neurons increase their
  firing rate" in a ripple (P29-39). The slow store's own change is "slow, occurring across weeks, months, or
  even longer" (P29-25). **It is not a transfer:** "information is encoded in the neocortex as well as in
  hippocampus at the time of learning"; the fast store "guides a process by which cortical modules are gradually
  bound together" (P29-25); the cortex also replays with no hippocampal part (A10-073); a cortical trace switched
  on from outside is enough to express the memory (P29-43, a proof of principle). **The bottleneck:**
  consolidation "is a time-limited process", so items are ranked and some are left to be forgotten (P29-1).
  Conditions: stillness, no movement rhythm; the causal evidence is the loss of learning when ripples are
  interrupted (P29-15, A10-054); "direct disruption of memory reactivations ... has not yet been demonstrated"
  (`rasch-born-2013` lines 634 to 635) [opened].
- In the kit: the record of one job against the standing store. As a rule: a finding of one job is written whole
  and at once into the job's record and is not written at full weight into the standing store; it reaches the
  standing store by repeated small updates in idle time, taken together with what is already there; the standing
  store is also written directly during the job, weakly (S8b-22: the mark).
- Law carried: estimate <- estimate + a (case - estimate): a = 1 for the job's record, a small a for a standing
  figure (a pass share per kind of place, a habit's confidence); the standing figure settles over about 1/a
  cases (200 at 0.005) [mine]. Interference: a store that is rewritten as a whole at each update (a text of
  conventions that a model re-summarises) is in the field's sense a learner with a large step, and loses old
  items when a new one is added without the old ones being presented again; a table of separate entries kept by a
  program has no such loss, and there the interleaving is not needed.
- Condition carried: idle time in which the record can be gone over: met between jobs; its cost is tokens where a
  model does the going over (S8b-25). An offline period inside the cache's life (Q4): not met for anything a
  model has to re-read after five minutes or an hour.
- Size carried: the three step sizes; compression of 7 to 20 as the field's quotient of doing against re-running.
  For the kit, a program's re-run of a record costs no tokens and has no such quotient; a model's re-run costs
  its window again (Q6).
- Group: 9 (f) (touches 8)
- Competes with, depends on: the record's group 8 (state outside the worker: one record, sufficient); S8b-23
  (when the slow store may be fast); S8b-28.
- Opened: `rasch-born-2013` lines 586 to 609, 624 to 635.

### S8b-21. What is gone over again: the count of re-runs made while still at work, raised by newness
- From: A10-050 (HP-D), A10-062 (HC3), A10-069 (HC10), A10-070 (HC11), P29-2 (`pmc10710481` lines 89 to 108),
  P29-3 (lines 109 to 128), P29-5 (lines 137 to 160, 436 to 455), P29-6 (lines 162 to 181), P29-7 (lines 182 to
  223, 457 to 467), P29-8 (lines 225 to 235), P29-9 (lines 251 to 258), P29-11 (lines 266 to 273).
- In the field: not every trace is replayed alike. **Sizes** (four rats, 19 sessions, two new tracks a day): more
  laps, more sleep replay of that track: 0.0310 against 0.0185 events a second for 16 laps against 1 to 8
  (P29-2); more familiar, less: 0.0265 against 0.0366 on re-exposure (P29-3). **Law, as found:** the one
  quantity that follows both is the cumulative number of replay events of that track made awake, during pauses
  on it: it explains 0.554 of the variance of the later sleep replay rate (n = 76), against 0.347 for time on
  the track, 0.390 for the number of theta sequences and 0.219 for the rate of awake replay (P29-7); it holds
  cell by cell in 18 of 19 and 16 of 19 sessions (P29-8). The count is rate times time: the rate rises with
  newness (it follows how much the map of the track changed between visits, R2 = 0.273, P29-6), the time with
  repetition; so "longer duration or more repetitive experiences can still lead to more sleep replay" where
  newness or reward is lower (P29-9). Which trace runs at a given moment "is likely a stochastic process" whose
  odds the slow store shifts: what the cortex is doing just before predicts what the hippocampus replays
  (P29-11, a proposal with cited evidence). A formal rule exists only by simulation in small worlds: priority =
  gain x need (A10-069, round 2) [account]. **Counter-cases:** replay also "preferentially represented portions
  of the maze that were not currently in use and which had not been recently visited", and paths the animals
  "were incentivised to avoid" (`olafsdottir-2018` lines 276 to 280) [opened]. **Cannot:** repetition, total time
  and time at rest "were largely interdependent" in the design and reward came with every lap (P29-2); "the
  mechanisms underlying this selection process are unclear" (`rasch-born-2013` line 515) [opened]; no text gives
  a count of traces replayed against traces dropped.
- In the kit: which entries of a job's record are gone over in idle time (checked again, summarised, moved into
  the standing store). As a rule: an entry's priority is the number of times it was read or used again while
  the job ran; that count is higher for an entry that changed the map and for one that stayed in use long; the
  standing store's own state (what the next jobs are expected to touch) shifts the odds.
- Law carried: priority_i = (re-reads a minute) x (minutes in use), counted during the job. The kit already
  counts registered reads (the record's v2 D98); the count costs no tokens. No counterpart: gain x need as a
  computed worth; no text gives it in numbers outside small worlds.
- Condition carried: a count kept per entry while the job runs: a choice of the kit. That the count predicts
  what is worth keeping: in the field a correlation over 19 sessions; in the kit not known.
- Size carried: the field's 0.554: the count explains a little over half of what is replayed. Nothing for the
  kit.
- Group: 9 (f) (touches 9 (b))
- Competes with, depends on: S8b-22 (a mark set by word or by result); S8b-32 (shares by frequency of need);
  S8b-25.
- Opened: `olafsdottir-2018` lines 274 to 302; `rasch-born-2013` lines 484 to 523.

### S8b-22. The mark for keeping: apart from the item, set at the time or afterwards, and gone within a day
- From: A10-052 (HP-F), A10-068 (HC9), P29-1 (`pmc10710481` lines 26 to 43), P29-10 (lines 258 to 265), P29-16
  (`pmc4721959` lines 86 to 91, 181 to 190, 226 to 228), P29-17 (lines 186 to 190, 282 to 289), P29-19 (lines 173
  to 179), P29-22 (lines 357 to 361, 1017 to 1032), P29-23 (lines 886 to 889, 906 to 909, 992 to 1009), P29-37
  (`squire-2015-memory-consolidation` lines 408 to 418, 430 to 435), P22-25 (`moser-2015` lines 148 to 155).
- In the field: what is consolidated is decided by a mark that is not the item. It can be set afterwards: a
  reward promised "after learning (and before sleep)" for one of two equally trained sequences gave that one the
  larger gain; being told of a later test gave the larger benefit, and only then did recall follow slow-wave
  activity; "in all of these experiments, the expectancy about the later relevance of the memories was induced
  after the encoding phase" (`rasch-born-2013` lines 503 to 510) [opened]. It can be set at the time: cell groups
  that fired while two regions' rhythms were coupled "showed a distinctly increased probability to be
  reactivated" (lines 517 to 518) [opened]; a reward signal at learning "would seal a 'relevance tag'" that sleep
  then uses (P29-22, "a descriptive model"); marks in the cortex set at encoding "direct" the later rewiring, and
  their size "was related to how readily the new information would later be expressed" (P29-37). Attention, "and
  not merely general arousal", decides which new maps are kept stable (P22-25). **Sizes:** in people the
  selection by reward shows only late: no interaction the same afternoon, an interaction at three months (the
  sleep group remembered high-reward items better, p = 0.006; the wake group did not, p = 0.80) (P29-16); the
  gain for rewarded items followed the count of slow spindles in a 90-minute nap, R = 0.69, and not for the
  others (P29-17). **The mark fades:** it degrades over 24 hours faster than the item (A10-068, round 2); "if
  sleep does not occur within the 24-h period ... any saliency bias in memory is permanently lost, even with two
  nights of recovery sleep" (P29-1) [account]. **Cannot:** whether a late mark works as an early one "remains to
  be investigated" (lines 519 to 521) [opened]; a rival reading, that keeping simply follows how strongly an
  item was first taken in, is answered in one study by a split that found no effect of strength (P29-23); the
  proposed route for a late mark, a waking re-run of the old task when the news arrives, is untested (P29-10).
- In the kit: a field on a record entry that says "keep" or "move into the standing store", separate from the
  entry's content. As a rule: it can be written when the entry is made (by the result that came with it: the
  check it helped to pass) or later (by the owner's word, by a later job that needed it); a mark that is not
  acted on in the next idle period lapses; the entry itself outlives its mark.
- Law carried: none in numbers. The rule's three parts (separate, settable after the event, shorter-lived than
  the item) are carried as conditions on the form of the record.
- Condition carried: an idle period soon after the mark: in the field within 24 hours; in the kit the period
  after a job. Whether late marks select as well as early ones: open in the field, not known in the kit.
- Size carried: the field's 24 hours as the life of a mark against months for the item; in people the effect of
  the mark is seen at three months and not the same day, so a test of the kit's marks made at once would in the
  field's terms show nothing.
- Group: 9 (f)
- Competes with, depends on: S8b-21 (priority from counts needs no mark); S8b-29 (a surprise is a mark made by
  a result).
- Opened: `rasch-born-2013` lines 484 to 523.

### S8b-23. How fast the slow store takes a new item is set by how well it fits what is already there
- From: A10-064 (HC5), P29-33 (`squire-2015-memory-consolidation` lines 324 to 361, 511 to 512), P29-26 (lines 97
  to 103), P22-23 (`moser-2015` lines 122 to 136).
- In the field: rats first learned a frame of what food is where; "schema learning [was] slow, ∼6 weeks"; after
  it, new pairs seen once needed the fast store for hours, not weeks: a lesion three hours after left memory
  poor, one two days after left it good (P29-33). **Law**, as the model's authors revised it: "neocortical
  learning is characterized, not so much as fast or slow, but as dependent on prior knowledge. If the information
  to be learned is consistent with prior knowledge, neocortical learning can be more rapid" (P29-26); "the time
  course of consolidation is not fixed" (P29-33). In the fast store itself a new surrounding is first laid onto
  a frame "drawn from a set of preexisting maps": 10 of 12 cells had their place at once, others "took several
  minutes" (P22-23) [all account]. Conditions: the frame was itself learned with the fast store; consistent items
  only; the usual animal studies use animals with no prior learning, and their time courses may mislead (P29-33).
- In the kit: a finding that fits a frame the standing store already has (a convention recorded, a known kind of
  place with its rule) against one that fits none. As a rule: the first is filed in the standing store after one
  or two cases; the second stays in the job's record, whole, until enough like cases have come to make a frame;
  nothing that contradicts the standing store is written into it quickly (S8b-20's interference).
- Law carried: cases needed before filing falls with fit: from about 1/a (S8b-20) with no frame to one or two
  with a frame.
- Condition carried: a measure of fit a program can compute (the case matches a stored kind above the threshold
  of S8b-16): a choice of the kit; its error is that threshold's.
- Size carried: the field's six weeks against two days, 21 times [mine: 42/2]. In jobs: not known.
- Group: 9 (f)
- Competes with, depends on: S8b-16, S8b-24, S8b-36 (a remembered frame applied to a case it no longer fits).
- Opened: account only.

### S8b-24. What the slow store keeps is the spread of the cases, not the last case; the general form can state a false particular
- From: A10-063 (HC4), A10-072 (HC13), P29-34 (`squire-2015-memory-consolidation` lines 362 to 381), P29-35
  (lines 383 to 400).
- In the field: mice learned a goal that moved each day. Tested 1 day after 8 days of training they searched
  the most recent location; tested after 30 days they searched by the "cumulative statistical distribution of
  training experience across days": the quadrant used twice as often was searched twice as often (P29-35).
  The power to tell the training setting from a new one "diminishes over the course of a month" (P29-34). After
  sleep more than twice as many people found a hidden rule (A10-063, round 2). The price: the general form
  asserts particulars that are false (A10-072, round 2; no size) [all account]. **Two readings, undecided:** an
  active drawing-out of the pattern, or many fading traces whose leftovers add up "even in the absence of a
  specific pattern extraction process" (P29-35); whether detail too consolidates, only more slowly, is the
  text's own untested question (P29-34).
- In the kit: what a standing entry holds about a kind of place after many jobs. As a rule: it holds rates over
  the cases (how often this kind passed at the first try, which fault came how often), and the job's record
  holds the last case in full; a worker that needs the particular is given the record, and one that needs the
  expectation is given the standing entry.
- Law carried: by the second reading no mechanism of drawing-out is needed: a sum of decaying traces already
  gives the spread: entry <- entry x (decay) + case. This is the step law of S8b-20 seen over many cases.
- Condition carried: cases that recur by kind: the same condition as memory across jobs (S8b-33: few kinds at a
  time).
- Size carried: the field's 1 day against 30 days for the turn from the last case to the spread.
- Group: 9 (f)
- Competes with, depends on: S8b-23; the record's group 8, point 1 (what a too coarse record loses is what
  holds across many places).
- Opened: account only.

### S8b-25. Going over the record is a fixed amount: a cue moves it and does not add to it; each pass lowers an item's turn
- From: A10-051 (HP-E), A10-071 (HC12), A10-049 (HP-C), A10-056 (HP-J), A10-074 (HC15), P29-4 (`pmc10710481`
  lines 114 to 124), P29-12 (lines 274 to 279), P29-24 (`pmc4721959` lines 119 to 133), P29-38
  (`squire-2015-memory-consolidation` lines 437 to 445), P29-39 (lines 447 to 461), P29-40 (lines 463 to 465).
- In the field: "global and unselective strengthening would inevitably produce a system overflow"
  (`rasch-born-2013` line 488) [opened]. Sounds tied to one side of a track, played in sleep, biased which cells
  replayed; "cueing did not increase the overall number of reactivations, suggesting a capacity-limiting
  mechanism" (line 657) [opened]; it "biased replay toward the cued content at the cost of the noncued content"
  (P29-40) [account]. **Time course:** "most prominent within the first 20–40 min of sleep or rest after learning
  and decays later" (lines 590 to 591) [opened]; between two tracks the difference in replay stays constant
  while both rates fall with a like slope (P29-4). **Self-limiting, as proposed:** "the more a memory replays,
  the more its replay rate is decreased, effectively de-prioritizing a memory that has sufficiently replayed"
  (P29-12). **Push and pull:** replay strengthens the traces that matter; a general scaling-down weakens the rest
  "to improve the signal-to-noise ratio" (P29-38, P29-24). The amount is regulated: more ripples follow their
  disruption only "after a significant learning period" (P29-39) [account]. For what has become familiar, one
  reading is that another sleep stage "may help erasing episodic memory information once it becomes familiar"
  (lines 615 to 616) [opened]; what becomes of the fast trace is otherwise open (A10-074). **Cannot:** the size
  of the budget is in no text read.
- In the kit: the work done on a job's record in idle time (re-checking, summarising, moving into the standing
  store) and, wider, the store of the record's 9 (b). As a rule: it has a fixed budget per idle period; a cue
  (the owner's word, a failed check, a mark) changes the split and not the total; an entry's turn falls with
  every pass it has had, so the budget moves on by itself; all entries not gone over are weakened a little each
  period; an entry that has reached the standing store is dropped from the fast one.
- Law carried: sum of b_i = B, fixed; a cue to i moves an amount to it from the others; the turn of i falls with
  the passes it has had; all weights x (1 - d) each period. B has no value in the field.
- Condition carried: a budget that can be held fixed: met (it is tokens, and R3's width says what a period
  affords). The record's 9 (b) has the first clause; the falling turn and the general weakening are added here.
- Size carried: the field's 20 to 40 minutes of strongest replay after two hours or less of learning. B in
  tokens: a choice inside the meter; nothing to compute.
- Group: 9 (b) (touches 9 (f))
- Competes with, depends on: S8b-32 (how a fixed budget is shared by frequency of need); S8b-17 (how many items
  a store holds); S8b-21.
- Opened: `rasch-born-2013` lines 484 to 490, 586 to 660.

### S8b-26. Re-running while at work serves the choice in hand; re-running at rest serves the store
- From: A10-055 (HP-I), A10-066 (HC7), A10-067 (HC8), P29-18 (`pmc4721959` lines 217 to 230, 291 to 295), P29-30
  (`squire-2015-memory-consolidation` lines 226 to 248), P29-41 (lines 467 to 471), P22-28 (`moser-2015` lines 178
  to 192).
- In the field: "when animals actively engage in a task, such as at a decision point, replay becomes task
  focused": forward paths from where the animal is; "accurate spatial choices tended to be preceded by forward
  replay focused on the animal's current position"; when the animal lingers, replay turns to paths "in both
  forward and reverse directions that were distributed across the apparatus ... suggestive of consolidation";
  "'Offline replay' ... is likely to consist almost entirely of consolidative replay. 'Online replay' ... will
  be mixed" (`olafsdottir-2018` lines 285 to 300) [opened]. Many replay events ran from the present place to the
  goal, and the animal then took that path; this needs "previous experience with the environment and the rules
  of the task" (P22-28). Replay-like activity runs "whenever the hippocampus is not otherwise engaged in encoding
  activity" (P29-30). Replay joins parts that were met apart and shows a part seen but not walked (A10-066); in
  people a nap raised the linking of items never shown together, with the reaction times of direct recall
  (P29-18) [account]. Standing: a hypothesis; the same review says the distinction "is not particularly useful"
  where replay simply fetches what the present choice needs (lines 297 to 298) [opened].
- In the kit: reading the record again at two moments. As a rule: at a decision in the job (which place next,
  which variant) what is fetched is local and forward (what this choice touches and what follows from it); in
  idle time what is gone over is spread over the whole record and serves the standing store; whenever a worker
  or a slot is not taking in new work it falls to the second; going over joins entries that were made apart
  into one that no single step produced.
- Law carried: none in numbers. The switch is the state of engagement, not a controller.
- Condition carried: a record already built and rules already known (the field: the forward kind needs an
  established map): met after the map is made, not in the first minutes of a job on unknown code.
- Size carried: none.
- Group: 9 (f)
- Competes with, depends on: the record's group 8, point 6 (what a model derives from several workers' outputs
  is the weakest kind of statement: the joining of entries is of that kind); S8b-25.
- Opened: `olafsdottir-2018` lines 274 to 302.

### S8b-27. The planner and the habit: which of two ways of deciding acts, and what the habit cannot see
- From: A10-057 (HP-K), A10-077 (section 6, the finisher's question).
- In the field: one way of deciding chains a learned model of what leads to what; the other has stored what to
  do in each state and changes only by meeting that state again, "possibly many times" (A10-057) [account].
  **Law** (Daw, Niv and Dayan, as the textbook gives it): "Each process proposes an action, and the action chosen
  for execution is the one proposed by the process judged to be the more trustworthy of the two as determined by
  measures of confidence that are maintained throughout learning. Early in learning the planning process ... is
  more trustworthy because it chains together short-term predictions which can become accurate with less
  experience ... But with continued experience, the model-free process becomes more trustworthy because planning
  is prone to making mistakes due to model inaccuracies and short-cuts necessary to make planning feasible, such
  as various forms of 'tree-pruning'" (`sutton-barto-cmu`, chapter 14, lines 1474 to 1485) [opened]. **Sizes:**
  rats trained to 100 rewarded presses stopped pressing when the reward was made worthless; rats trained to 500
  did not: "devaluation had little effect on their lever-pressing; in fact, if anything, it made it more
  vigorous" (lines 1450 to 1466) [opened]. The model can be learned with no reward at all (A10-057). "Other ideas
  have been proposed for how animals arbitrate" (lines 1485 to 1488) [opened].
- In the kit: for a kind of place, either a worker plans the change from the map (a model request) or a program
  applies a stored rule (a habit: a codemod, a template, a kept answer). As a rule: both are scored on the same
  cases; the one with the higher measured confidence for that kind acts; a habit is blind to a change in what is
  wanted, so a change of the request or of the code under it sends its kinds back to planning (S8b-29 is the
  signal).
- Law carried: act by the larger of two confidences, each kept per kind and updated by outcomes; planning's
  errors grow with the depth of the chain and with pruning, the habit's fall with the number of cases met. The
  count at which they cross is per kind and is measured, not read.
- Condition carried: enough repeats of a kind for a habit to be scored: the same sparsity condition as S8b-33.
  A confidence that is calibrated: not known for a model's plan.
- Size carried: the field's 100 against 500 repeats for the turn to habit, in one task. The record's 9 (f) holds
  this pair; the arbitration law above is given here in the text's own words.
- Group: 9 (f)
- Competes with, depends on: the record's published-systems A3 (a model's steps that come out the same every
  time are a program); group 6, 1 (b) (the cascade of model strength: a habit is the cheapest level of it).
- Opened: `sutton-barto-cmu/text-ch14.txt` lines 1440 to 1492.

### S8b-28. The fast copy has to be kept until the slow store holds the item
- From: A10-076 (HC17), P29-27 (`squire-2015-memory-consolidation` lines 108 to 123), P29-31 (lines 257 to 322),
  P29-32 (lines 307 to 322).
- In the field: damage to the fast store loses what was learned lately and spares what is old. **Sizes:** in
  people with damage limited to the hippocampus the loss reaches back "just a few years"; with wider damage,
  decades (P29-27). In animals: fear of a setting learned 28 days before the lesion kept, 1 day before lost;
  problems learned 12 weeks before remembered better than those just before; "remote memory can be better than
  recent memory after a lesion" is the accepted sign (P29-31). Switching the fast store off for 7 days after
  learning, with learning and recall untouched, caused loss in one study and not in another (P29-32). With a
  frame in place the period is two days (S8b-23). **Cannot:** the gradient is not always found, in particular not
  for finding one's way; "there is presently uncertainty about both the time course of the gradients and the
  factors that mediate them" (P29-31) [all account].
- In the kit: how long a job's record (and anything else that exists once: a worker's proposal, a cached read)
  is kept. As a rule: it is kept until what it holds has been moved into the standing store or marked as not
  wanted; a record deleted, or a cache entry lapsed, before that loses exactly the newest findings.
- Law carried: retention time of the fast copy >= the time the slow store takes for that item; that time is
  short for an item that fits a frame and long for one that does not (S8b-23).
- Condition carried: a slow store that can say what it already holds: a choice of the kit (a key per moved
  entry).
- Size carried: the field's periods (two days with a frame; weeks in animals, years in people without). In the
  kit the two given lives are the cache's five minutes and one hour (Q4): anything a later job needs from a
  model-read prefix is lost at that line unless it was written down by a program first [mine].
- Group: 8 (touches 9 (f) and *invalidation and reuse*)
- Competes with, depends on: S8b-25 (drop from the fast store what has been moved); S8b-23.
- Opened: account only.

### S8b-29. The surprise signal: one broadcast number, the outcome against what was expected
- From: A10-058 (HP-L).
- In the field: a reinforcement signal is not the reward: "the reinforcement signal at time t is the TD error":
  the reward plus the (discounted) value of the new state minus the value of the old (`sutton-barto-cmu`,
  chapter 15, lines 177 to 182) [opened; the Greek letters are lost in the copy]. Such errors "signal
  discrepancies between current and earlier expectations of reward over the long-term" (lines 195 to 200)
  [opened]. The cells that carry it answer an unexpected reward, stop answering a reward once it is predicted,
  answer instead "the earliest predictors of" it, and fall "below baseline if a reward ... is omitted" (lines
  637 to 638, by the search) [opened in part]. **Sizes:** one such cell "makes roughly 500,000 synaptic contacts"
  (line 414), 100 to 1,000 times a typical cell's (A10-058) [account]. **Cannot:** "it is unlikely that a unitary
  master reward signal ... exists" (lines 172 to 175) [opened]; when a reward comes early the predicted dip does
  not follow; the signal may be a vector (A10-058) [account].
- In the kit: one number per checked place: the check's result minus the pass share expected for that kind of
  place (Q8). As a rule: nothing is updated where the result is as expected; where a pass was expected and the
  check failed, the number is negative and it is sent to every part that keeps an expectation about that kind
  (the habit's confidence of S8b-27, the standing entry of S8b-24, the allocation of S8b-32); the signal moves
  to the earliest step that predicts the result, so that a kind known to fail is caught where it is recognised
  and not where it fails.
- Law carried: delta = result + expected worth of what follows - expected worth before. The result becomes pass
  or fail; the worths become the expected pass shares held per kind. No counterpart is needed for the discount.
- Condition carried: an expectation held per kind before the check runs: not met until Q8 is measured per kind.
  One signal for all receivers: met by a program that writes it once to the record.
- Size carried: none; the field's width of broadcast (one sender, half a million receivers) is its own.
- Group: 9 (f) (touches 5, point 8: a setting that returns to its base)
- Competes with, depends on: S8b-19 (newness read from the tag, early and inexact); S8b-22; S8b-27.
- Opened: `sutton-barto-cmu/text-ch15.txt` lines 172 to 204.

---

## The immune repertoire: a store of fixed size that is filled blindly, screened, shared out and updated

Sources of the old account opened here: Frank 2002, chapters 4 and 6 (`frank2002-book`); Mayer and others 2015,
appendices (`mayer2015-arxiv`); Mayer and others 2019 (`mayer2019-pnas`). The new accounts P32 (Mozeika and others
2019, a draft; one text of five read) and P33 (one lecture of five read) are partial and are taken as [account].
No laboratory procedure is written. In the kit the store is what is kept between jobs and held ready in a job:
lessons, rules, checks, loaded prefixes.

### S8b-30. One entry answers many cases: the law of count, and what breadth costs
- From: A9-106 (IR-A, a match rests on a few positions), A9-107 (IR-A, breadth and strength), A9-108 (IR-A, the
  law of count), A9-109 (IR-A, not predictable), A9-129 (IM1).
- In the field: there are far more possible targets than cells. **Law:** T(p) x N = P(t) x T, "because both
  sides describe the total number of recognition specificities", so F(p) = P(t)/N: "the frequency of T cell
  clones responding to a particular peptide equals the frequency of presented peptides stimulating a particular
  T cell clone" (`frank2002-book` lines 2128 to 2143) [opened]. **Sizes:** N about 20^9 x 10^-2 = 5 x 10^9
  presentable pieces; with 10^8 cells, each unique and each piece met by one cell, a receptor must still bind
  at least 50 pieces, "a gross underestimate": "the magnitude of the recognition problem demands some
  degeneracy"; with the measured F(p) of about 10^-4, one receptor binds about 5 x 10^5 pieces, and binds "a
  second, randomly chosen epitope" with that same chance (lines 2156 to 2181) [opened]. A match rests on about
  5 of the 15 positions in contact; one change among them cuts binding by 10^2 to 10^3 (A9-106). How many
  targets an entry is seen to match depends on its strength and on how demanding the conditions are; under
  demanding conditions the weak binder is the more selective, and the order can reverse (A9-107). A match
  cannot be predicted from structure (A9-109) [account].
- In the kit: a standing store of E entries (lessons, rules, checks) against N kinds of case, each case to be
  met by c entries. As a rule: breadth is not a defect of an entry but what the count forces; an entry matches
  on a few features; the same breadth makes it match cases it was not made for at the rate P/N.
- Law carried: E x P = c x N: P the kinds one entry matches. The chance that an entry fires on a kind it has no
  bearing on is the same P/N that makes it cover its own.
- Condition carried: matching by a few features: a choice of the kit. A count of N: not known for kinds of place
  or of fault in a real repository.
- Size carried: for illustration [mine]: 10,000 kinds, 200 entries, 2 entries wanted per kind: each entry has to
  match 100 kinds, and on any one kind 2 entries fire, wanted or not.
- Group: 9 (b) (touches 4)
- Competes with, depends on: S8b-13 (a separating key makes P = 1); S8b-32 (how the E entries are shared out);
  S8b-34 (a second signal is what tells a wanted firing from an unwanted one).
- Opened: `frank2002-book` lines 2128 to 2185.

### S8b-31. Two layers: a standing layer that is broad and weak, and a narrow strong one made on demand; many weak entries add up
- From: A9-110 (IR-B), P32-6 (`arxiv-1910.13357-antibody-repertoire-least-damage` lines 340 to 393, 609 to 625).
- In the field: before any meeting there is a layer that binds almost anything a little: in one person never
  exposed, "86% of the IgM clones bound" a virus protein, at "about an order of magnitude lower" strength than
  a matured antibody; in that study they "did not inhibit in vitro infection" (`frank2002-book` lines 1720 to
  1728) [opened], while in mice the broad layer lowered early pathogen levels 10 to 100 times: its worth "is
  disputed between two studies" (A9-110) [account]. The strong layer is made later and is narrow: an early
  response that "spanned the entire" 100-long segment, a later one "focused on a single epitope" of four
  positions (lines 3094 to 3097) [opened]; one matured case reached 30,000 times the strength through nine
  changes (A9-110). **Law** (a model, a draft): with M kinds of entry each of strength of order 1/M, what is left
  of the target is A(0)/(1 + B), B the mean over the kinds of strength x amount released; so "it is possible to
  reduce target antigen without requiring affinity-matured antibodies ... if a sufficient number of weaker
  binders are available" (P32-6) [account].
- In the kit: checks and looks in two layers. As a rule: a standing layer of many cheap, general ones that each
  catch a little of everything, present before the job; and a narrow one made for the place in hand (a test
  written for it), which takes time and covers one thing.
- Law carried: faults left = A(0)/(1 + B), B the sum of (catch strength x use) over the weak layer. This is a
  saturating law in the total effort (a half left at B = 1, a tenth at B = 9), unlike the record's group 3 law
  for independent looks (m to the power n). Which of the two holds for a set of looks is whether they are
  independent chances to reject (the power law) or overlapping pulls on one pool of faults (this one) [mine].
- Condition carried: a well-mixed pool at balance (the model's): each look sees every fault with its own
  strength. Not known for looks by one model (Q9).
- Size carried: the field's 86 % of the standing layer touching a new target, at a tenth of the strength; for
  the kit nothing before Q10.
- Group: 3 (touches 4)
- Competes with, depends on: the record's group 3, points 2 and 3 (the count of independent looks); S8b-34;
  S8b-39.
- Opened: `frank2002-book` lines 1716 to 1729, 3089 to 3097.

### S8b-32. Sharing out a fixed store: equal marginal saving, a share flatter than the need, nothing for the rare, and a local rule that gets there
- From: A9-120 (IR-F, equal marginal saving), A9-121 (IR-F, no cross-reactivity), A9-122 (IR-F, with
  cross-reactivity), A9-123 (IR-F, the Gaussian case), A9-124 (IR-G), A9-130 (IM2), A9-131 (IM3), A9-132 (IM4).
- In the field: (a model) the wait for the first recognition of a target is exponential in how well it is
  covered (`mayer2015-arxiv`, appendix A, lines 482 to 513) [opened]; the cost is convex in the repertoire, so
  there is one best one (appendix B). **Laws:** at the best one, "all partial derivatives of the cost with
  respect to the receptor probabilities should thus be equal to the same value", and for a type that is absent
  the derivative is the smaller gain (appendix D, lines 612 to 631) [opened]; with no overlap between types the
  solution is P_r = max{h_r(-lambda/Q_r), 0} (lines 672 to 685) [opened]; for harm growing as the wait to the
  power alpha the share goes as the need to the power 1/(1 + alpha) (main text, lines 162 to 165) [opened]:
  "steeper cost functions imply more flattened distributions"; for harm that levels off, "a square root as for
  linear cost, but with a cut-off at low probabilities ... because there is little benefit to having receptors
  recognizing rare" targets (lines 195 to 205) [opened]. With overlap between types it is the coverage that
  follows the formula, and the store itself comes out as separate peaks about one match-width apart, for every
  shape of match tried and with correlated need (captions of figures 6, 8, 9, lines 507 to 515, 653 to 662, 707
  to 715) [opened]. In the Gaussian case the store's spread squared is (1 + alpha) x (spread of need)^2 - (match
  width)^2, and past a match width of (spread of need) x sqrt(1 + alpha) a single type is best (A9-123)
  [account]. **No planner:** each type growing in proportion to the stimulation it gets and dying at one common
  rate, dN_r/dt = N_r [sum over targets of need x availability x match - d], has the best store as its stable
  state provided the availability falls with coverage as the marginal saving does; for scale-free availability
  the cost "always decreases with time" and the end is "the global minimum" (appendices F and G, lines 922 to
  974) [opened]. **Conditions:** a fixed need; no forbidden set; independent meetings; alpha is a quotient of two
  growth rates and is not measured; the time to get there is not given.
- In the kit: every fixed budget spent on being ready: which prefixes are kept loaded, which lessons and checks
  are kept, how idle-time work is split (S8b-25). As a rule: budget goes where the last unit saves most, until
  the savings are equal; shares are flatter than the frequency of need when waiting gets costlier the longer it
  lasts; when a miss costs a bounded amount, kinds under a cut-off get none; entries that answer like cases are
  kept about one match-width apart; and a rule per entry, with no computation over the whole, reaches the same
  split: each entry's weight grows by (need it answers x how unmet that need is) and all shrink at one rate.
- Law carried: b_i proportional to f_i^(1/(1 + alpha)) above the cut-off; b_i = 0 below it. Per entry:
  w_r <- w_r + w_r (sum over kinds of f x unmet x match - d). f is how often a kind is needed; alpha how the
  cost of a miss grows with the wait; d the common shrink rate, which fixes the common marginal value.
- Condition carried: a fixed need: not met across changes of the code (S8b-33 is the changing case). The form
  of the cost of a miss: for a prefix it is one cold read, bounded, so the cut-off form applies (the record's
  9 (b) says so); for a lesson whose absence lets a fault through it grows with the size of the job (group 3,
  point 1), and the flatter form applies.
- Size carried: for illustration [mine]: needs of 64, 25, 9 and 2 % at alpha = 1 get 46, 29, 17 and 8 % of the
  budget. The cut-off's place depends on the cost function and is not computed.
- Group: 9 (b) (touches 4, point 7)
- Competes with, depends on: the record's section 5, row 2 (how much is prepared ahead); S8b-25; S8b-21
  (priority by counts of use).
- Opened: `mayer2015-arxiv` lines 155 to 205, 479 to 515, 606 to 717, 922 to 975.

### S8b-33. When the need changes: count, add a fixed step, discount, and grow less the more is already held
- From: A9-125 (IR-H, count and discount), A9-126 (IR-H, forgetting), A9-127 (IR-H, when memory pays), A9-128
  (IR-H, locality), A9-139 (IM11).
- In the field: (a model, fitted in one place to data) "each pathogen encounter leads to a fixed increment" of
  the matching cells; the counts start from pseudo-counts that stand for the inherited expectation
  (`mayer2019-pnas` lines 240 to 246) [opened]. **Law:** the growth on a hit is not a constant factor; it is
  (1 + kappa/coverage^(1+alpha))^(1/(1+alpha)) (equation 9, lines 319 to 327) [opened]: on a first meeting
  (1 + 1/theta)^(1/(1+alpha)), observed as 100 to 1,000 times, which implies a sparseness theta of 10^-6 to
  10^-4 and "from ... 0.1 to 1,000" targets present at a time (lines 329 to 334) [opened]; it fits booster data,
  "the larger boosting at small prevaccination titers and ... no increase for large titers, while the
  proportional model predicts constant boosting" (lines 346 to 348) [opened]. Growth by a constant factor (30
  times) "quickly leads to very suboptimal repertoire compositions" as the recurrent takes the store over, and
  "this suboptimality persists, even if ... some global regulation caps" it; "negative feedback ... is very
  important", while "the precise levels of updating do not need to be finely tuned" (lines 387 to 393) [opened].
  **Forgetting:** the discount time is tau_mem = tau_c |theta|/(|n| - 1), the environment's own time scale times
  the prior over what has been counted: "memory should be discounted more quickly when the immune system has
  gathered more information"; at a high rate of meetings tau_mem = tau_c |theta|/lambda (lines 294 to 309)
  [opened]; it "does not matter at young age" and "need not be finely tuned" (lines 393 to 395) [opened].
  **Locality:** changing only the types that match the met target above a threshold "provides protection that
  comes within 1% of the cost achievable by the best global update"; the best update depletes the near
  neighbours of a strengthened type, less so if the need is expected to be smooth (lines 407 to 424) [opened].
  **When it pays:** the environment "must be effectively sparse to be learnable"; "having encountered
  circulating pathogens only once on average can reduce the overall cost of infections by half" (lines 430 to
  435) [opened]. A first response peaks in 5 to 10 days, a second in 1 to 3 (A9-139, round 2) [account].
  Conditions: the environment does not react to the store; updates are instant.
- In the kit: what is remembered from job to job (the record's group 4, point 9). As a rule: a recurrence of a
  kind adds a fixed step to its entry and never multiplies it; the entry is discounted on a time set by how
  fast the code under it changes, and faster the more cases have been gathered; an update touches only entries
  that match the case above a threshold, and thins their near neighbours; a cap on the largest entry is not a
  substitute for the falling step.
- Law carried: fold change on a hit = (1 + kappa/c^(1+alpha))^(1/(1+alpha)), c what the entry already covers;
  discount time = (time over which the area's code changes) x prior/(count - 1).
- Condition carried: few kinds present at a time: not known; it is the share of a job's places and faults that
  are of a kind met before. An environment that does not react to the store: met (the code does not change to
  escape the kit).
- Size carried: for illustration [mine], alpha = 1 and a first hit worth 100 times: the second hit is worth
  1.41 times, the third 1.22. The field's gain from one meeting per kind present: half the cost.
- Group: 4 (point 9) (touches 9 (b))
- Competes with, depends on: S8b-36 (what a remembered entry does to a fresh one); S8b-24 (the standing entry as
  a rate); S8b-18 (how many lessons one read-out holds).
- Opened: `mayer2019-pnas` lines 236 to 246, 292 to 350, 366 to 437.

### S8b-34. Narrowing is decided by a scarce second signal from another part of the same item, inside a window of strength
- From: A9-111 (IR-C, the scarce confirming signal), A9-112 (IR-C, the window), A9-113 (IR-C, two stages),
  A9-134 (IM6), P33-6 (`mit-hst176-b_lymphocytes` lines 192 to 241, 433 to 474).
- In the field: a cell that has met its target expands only when a helper that recognises a different part of
  the same item confirms it (A9-111) [account]. The helpers "are limiting during the initial stages", and the
  winners were those with "affinities between 8- and 60-fold higher" than their neighbours; "single amino acid
  changes ... destroyed immunodominance" (`frank2002-book` lines 3099 to 3109) [opened]. With fewer helpers the
  broad early response still came and the switch to the narrow one did not: "competition for T cell help is the
  rate-limiting step in the transition from the broad ... to the narrow" (lines 3111 to 3116) [opened]. **The
  window:** "very strong epitope-paratope binding prevents stimulation; weakly binding B cells are
  outcompeted": the product already released against the strongly bound site "bound so efficiently ... that
  they outcompeted the matching" receptor and stopped its own line (lines 3069 to 3087) [opened]. What decides
  changes with the stage: strength at balance first, speed of capture later (rates 14 to 50 times higher,
  strength unchanged) (A9-113) [account]. **Two routes** (a lecture): for repetitive targets a quick route whose
  second signal is a general pattern detector, with cells "pre-activated" for it, giving an answer "of
  relatively low affinity" and no refinement; for the rest the slow route through the specific helper, the only
  one that opens the rounds of S8b-38, "within 1-3 weeks" (P33-6) [account].
- In the kit: the second look that decides which passing attempt is kept and worked further (the record's
  group 3, the scarce second judge). As a rule: the second look judges from another feature of the same change
  than the first check did; it is kept scarce, and its scarcity is the setting that turns a broad set of
  passable attempts into one refined one; a quick route with a general second signal serves places of a
  repetitive kind, with no rounds.
- Law carried: none in numbers beyond the record's (strongest selection when 0.5 to 1 % of judges can rescue a
  given attempt). Added: with too few judges the narrowing does not happen at all and the broad output is what
  remains; the measure that wins changes from "how well" to "how fast" between stages.
- Condition carried: a second feature of the same item that an independent look can judge: the problem's, per
  kind of place. The window's upper edge (an attempt whose own early output removes the evidence it is judged
  on) has no counterpart worked out here.
- Size carried: the field's 8 to 60 times between winner and neighbours; one changed position moves the win.
- Group: 3 (touches 4)
- Competes with, depends on: the record's section 5, row 1 (which passing attempt is kept); S8b-35; S8b-31.
- Opened: `frank2002-book` lines 3061 to 3118.

### S8b-35. Dominance: the one that starts first wins, and it starves the rest through the target they share
- From: A9-114 (IR-D, who starts first), A9-115 (IR-D, Nowak's law), A9-116 (IR-D, the share that dominates),
  A9-117 (IR-D, what cannot be said).
- In the field: "the dominant CTL clones began their numerical expansion earlier than subordinate clones. CTL
  clones double every six to eight hours; thus a one-day advance in clonal activation causes an 8- to 16-fold
  difference"; the winners "were not particularly frequent" beforehand and did not divide faster
  (`frank2002-book` lines 3303 to 3314) [opened]. The losers are not attacked: the fast response "suppressed the
  viral load quickly enough that the weaker-stimulated [cells] did not have time to develop"; "these kinetic
  processes lead to indirect competition", an order that "prior exposure only to B can reverse" (lines 3432 to
  3453) [opened]. **Law** (Nowak): each line grows with the amount of what it matches and dies at its own rate;
  the best-matched one brings the target down to the level at which it just holds itself, and "the most
  efficient predator reduces the prey down to a level where less efficient predators cannot survive" (lines
  3717 to 3743) [opened]. Only about 1 piece in 2,000 of a foreign protein raises a dominant response, "very
  rough" (A9-116); whether dominance comes from more cells or from an earlier start in general "the available
  data cannot distinguish" (A9-117) [account].
- In the kit: several attempts at one place against one check. As a rule the field describes what "the first to
  pass is kept" does: the check that selects is also the thing the winner removes (once it passes, no other
  attempt at that place gets a signal), so what is kept is set by who was ready first, and who is ready first is
  a matter of start time, not of worth.
- Law carried: lead = 2^(head start / doubling time) where attempts multiply; in the kit attempts do not
  multiply, and the lead is all or nothing: the first pass clears the target. The order can be reversed only by
  what was there before the race (a kept spare, a remembered answer).
- Condition carried: one shared target that a pass clears: met wherever a place has one check; not met where
  all attempts present at a deadline are compared (the record's section 5, row 1, the other side).
- Size carried: the field's 8 to 16 times for a day's lead. For the kit: none; the bias it names (toward the
  attempt that finishes first, which is the shorter one) is a thing to measure: faults found later for
  first-passing against later-passing attempts.
- Group: 4 (touches the record's section 5, row 1)
- Competes with, depends on: S8b-34 (a scarce judge among those present); the record's group 4, point 6 (losers
  kept as spares).
- Opened: `frank2002-book` lines 3300 to 3321, 3432 to 3453, 3717 to 3745.

### S8b-36. The order of meeting fixes the answer: a remembered entry holds back a fresh one
- From: A9-118 (IR-E, three patterns), A9-119 (IR-E, how memory holds back), A9-137 (IM9), A9-140 (IM12).
- In the field: three patterns (`frank2002-book` lines 3598 to 3659) [opened]. (a) A second, like variant calls
  up the answer to the first, "with relatively higher specificity for" the first. (b) A variant that "does not
  elicit a response" when met first is answered only through the memory of a like one met before: here memory
  is what makes an answer possible. (c) With two sites, one changed: "a strong response against a constant
  epitope represses the response against the changed epitope". **How:** "it is not known how memory B or T
  cells reduce stimulation of naive clones"; one candidate is indirect, "the rapid response from memory cells
  may keep parasite density below the threshold required to stimulate naive" cells; the other is direct
  repression (lines 3661 to 3670) [opened]. Prior exposure to the weaker site alone reverses the order of
  dominance (A9-137); a near-copy of a target can switch the answer to the original off (A9-119) [account].
  No text gives a size for the loss (A9-140).
- In the kit: a remembered answer (a lesson, a kept solution, an earlier job's edit) met by a case that is like
  the old one and not the same. As a rule, in the three patterns: the old answer is applied and fits the old
  case better than the new; a case too weak to draw fresh work is answered only because a like one is
  remembered; where a job has an unchanged part and a changed part, the remembered answer to the unchanged part
  satisfies the check far enough that the changed part draws no fresh attempt. The indirect candidate is
  S8b-35's law: the remembered answer clears the shared target first.
- Law carried: none in numbers. By the indirect candidate, the holding back is exactly as strong as the check
  is blind to what changed.
- Condition carried: a check that the remembered answer can clear without touching the changed part: met
  whenever the checks were written for the old case.
- Size carried: none in the field. The record holds one figure measured on sessions (overwriting rose from 15 %
  to 30 % of hand-offs when the other's edit history was given).
- Group: 4 (point 9)
- Competes with, depends on: S8b-33 (the falling step and the discount are the model's answer to the same
  trouble); S8b-23 (a frame speeds filing; here the frame misleads).
- Opened: `frank2002-book` lines 3581 to 3670.

### S8b-37. Tested when made: built blindly, checked first by a test that needs nothing from outside, edited before it is discarded
- From: A9-133 (IM5), A9-142 (IM14), P32-1 (`arxiv-1910.13357-antibody-repertoire-least-damage` lines 37 to 69),
  P33-1 (`mit-hst176-b_lymphocytes` lines 20 to 120, 397 to 406), P33-2 (lines 27 to 29, 96 to 100, 407 to 416),
  P33-3 (lines 122 to 165, 417 to 423), P33-4 (lines 125 to 161), P33-5 (lines 166 to 190, 424 to 432).
- In the field: entries are made by random joining, "over 10^8 different genes by reassortment of less than 200"
  segments, so the store matches what it must not as well as what it should: "a trade-off between having a
  large enough shape space ... and yet reducing self-reactivity" (P32-1). **Three tests in order.** First, a test
  of the entry against itself: a new cell goes on only if its own product can be assembled into a check
  receptor that exists "not to respond ... to external clues, but to monitor if the 'right' kind of
  rearrangement has taken place"; "approximately one-third" pass (P33-1); the same signal stops further
  building, so that a cell carries one receptor (P33-2). Second, against the forbidden set: a new cell strongly
  bound by the body's own is "given another chance": it makes a new join that "will delete out and replace the
  previously rearranged" one (P33-3); outright deletion exists, and "the weight of the more recent evidence
  favors" editing (P33-4). Third, a positive test on the way out, where the strength of the signal sets what
  kind of cell it becomes (P33-5). **Sizes:** of about 10^8 cells made a day "only about 10-15% actually make it
  to the periphery" (P33-5); for the other cell line about 80 % die unselected and 50 to 80 % of the rest are
  deleted, "fewer than 1 %" passing both tests (A9-133, round 2 and Frank) [all account]. What the store knows
  is in the tests, not in the maker; the maker's inherited bias is the prior (A9-142).
- In the kit: attempts and stored entries made cheaply and tested at once (the record's group 4). As a rule: the
  tests run in this order: is it well-formed by its own lights (it parses, it builds: nothing outside is
  needed); does it touch what must not be touched; is it of use; an attempt that fails the second gets one
  bounded edit that replaces the offending part and leaves nothing of the old part behind, before it is
  dropped; what passes the first test stops being rebuilt.
- Law carried: attempts made per attempt kept = 1/(product of the pass shares). The field's shares give 3 at the
  first test, 7 to 10 over all for one line, over 100 for the other.
- Condition carried: a self-test that needs no outside input: met for code (a parser, a compiler). A forbidden
  set a program can test: met as far as the base checks reach.
- Size carried: the field's one third, 10 to 15 % and under 1 %. In the kit the pass share per test is Q8 by
  kind of place, not measured.
- Group: 4 (touches 3)
- Competes with, depends on: the record's group 3, point 4 and section 5, row 4 (few tries then discard, against
  mending: the field mends once, at one test only); S8b-38.
- Opened: account only (P33 and P32 are partial readings; nothing beyond them was opened).

### S8b-38. Rewriting in rounds on copies: only the matching part is varied, the target is held, most are lost; and what it costs
- From: A9-135 (IM7), A9-136 (IM8), P33-7 (`mit-hst176-b_lymphocytes` lines 243 to 325, 448 to 453), P33-8 (lines
  329 to 346, 454 to 465), P33-9 (lines 348 to 361, 454 to 457), P33-10 (lines 363 to 375).
- In the field: cells that passed S8b-34 multiply in one zone while the part of their receptor that carries the
  match is varied; in another zone they meet the target held on a surface; "most ... will undergo apoptosis";
  "clones with the highest affinity for antigen are selected and expand" (P33-8). The variation is aimed: it
  "starts from the 5' end of the rearranged V gene" and falls on hotspots of the part being read out, and one of
  its two ways of resolving is "error prone", giving every possible change (P33-9, P33-8). The matched part can
  be kept while the form of the output is swapped, by a deletion that moves it beside another constant part,
  steered by local signals (P33-7). **Sizes:** about 1,500 cells at the start; rounds of 4 to 6 hours over 2 to
  3 weeks; about 90 % go round again; about 1,000 times in binding (A9-135, round 2); one case 30,000 times
  through nine changes; in another system strength at balance did not rise at all and the speed of capture rose
  14 to 50 times: "which quantity improves differs between systems" (A9-135). A mix of variants of the target
  selects for binding to the aggregate (A9-136). **The price:** "approximately 90% of all human lymphomas arise
  from activated B cells", most from cells that went through these rounds (P33-10) [all account].
- In the kit: rounds of near variants of the best attempts at a hard place (the record's group 4, point 5). As a
  rule: only the place's own text is varied and its border with the rest is held; the check is held and not
  used up; what improves over the rounds is whatever the held check measures, and nothing else; a solution once
  matched is put out again in another form by a program without being found again; the rounds are where damage
  outside the place comes from, so the base checks stand over them.
- Law carried: none new in numbers. Gain per round in the field [mine]: 1,000 times over some 84 to 126 rounds
  is about 1.06 to 1.09 a round: many small steps, nine tenths of the survivors going round again.
- Condition carried: a held target that the variants cannot use up or fit themselves to: the record's group 4,
  point 4. A border a program can hold: met where proposals are applied by a program in a copy.
- Size carried: the field's 90 % going round again (the record has 80 % from a model).
- Group: 4
- Competes with, depends on: the record's group 3, point 4 (few tries then discard: here the rounds are of
  fresh near variants on copies, not of tries on one attempt); S8b-37; S8b-39 (the price put into the law).
- Opened: account only.

### S8b-39. Least damage: one price that sets a fault left standing against harm to what was right
- From: P32-2 (`arxiv-1910.13357-antibody-repertoire-least-damage` lines 131 to 146, 176 to 202), P32-3 (lines 204
  to 239), P32-4 (lines 241 to 316, 564 to 607), P32-5 (lines 311 to 336), P32-7 (lines 394 to 466), P32-8 (lines
  467 to 514), P32-9 (lines 516 to 542), P32-11 (lines 1140 to 1351).
- In the field: (a model, in a draft; the old account's lost item on a price for harm to self, A9-144, is this
  text) each kind of entry is defined by what its release does, r_mu = -(d log A_T / d b_mu), the fall of the
  free target per unit released, and r^S_mu likewise for the body's own (P32-2). **Law:** the release that makes
  the total damage least, damage by the target being "the amount of free Ag times the time it spends" and
  damage to self the amount of self removed over time, with one price gamma between them (the action of P32-4),
  is Lambda_mu x (acceleration of release of kind mu) = A_T r_mu - gamma A_S r^S_mu (P32-5): each kind is pulled
  by the target still free times its strength on the target, and braked by gamma times the self still free
  times its strength on self. At balance A_T/(gamma A_S) = r^S_mu/r_mu for every kind at once. Kinds that bind
  only self "are not used" (P32-7). Where every kind binds target alpha times as well as self, the time
  constant of removal is tau = 1/sqrt(2 A0_S |r^S|^2 (beta - gamma)), beta the starting quotient of target to
  self; the half-life of the target is at least tau/alpha; and since |r^S|^2 is the variance plus the squared
  mean of the strengths, "removal is faster in a more diverse repertoire, and slower when the repertoire has
  higher self-reactivity" (P32-8). The two damages over time are bounded together: with alpha above 1, "a large
  decrease of free target ... and a small decrease in free self"; below 1, "the opposite" (P32-9). With many
  targets and many kinds of self each pair obeys one such equation (P32-11). **Limits:** "a finite amount of Ag,
  with a fixed repertoire"; no refinement of the entries; no measured value; the figures' values are chosen
  [all account; part of the supplement is overprinted and was not written by the reader].
- In the kit: the set of checks, looks and repairs applied to a job, each with a strength on real faults and a
  strength on good work (a pass refused, a right line changed, tokens spent on what was sound). As a rule: each
  is measured by its marginal effect in the mix it works in; each is applied in proportion to (faults still
  present x its catch strength) minus gamma x (good work at risk x its harm strength); one price gamma, stated
  before the job, sets the two against each other; a look that only harms is never applied; a mix of looks with
  varied strengths clears sooner than a uniform one of the same mean.
- Law carried: drive_mu = e r_mu - gamma (1 - e) r^S_mu, e the share of places still faulty: look mu is worth
  applying while e/(1 - e) > gamma r^S_mu/r_mu, so as faults fall the looks drop out in the order of their harm
  to catch quotient, highest first. A_T becomes the faults left, A_S the good work, r the catch share (1 - m of
  Q10), r^S the share of sound places the look refuses or spoils.
- Condition carried: both strengths measured per look: Q10 gives the first; the second (false refusals, harm
  done by a repair) is not among the record's quantities and is not measured. gamma: the owner's, not set. A
  well-mixed pool at balance: as in S8b-31.
- Size carried: for illustration [mine]: at gamma = 1, a look that refuses 5 % of sound places and catches 90 %
  of faulty ones is worth applying only while more than about 5.3 % of places are faulty; at the record's
  target of 5 faulty places in 10,000 (group 3, point 1) only looks with a harm to catch quotient under
  0.0005/gamma remain worth applying.
- Group: 3 (touches 5, point 6: what is given up in order; and 6: a target per job)
- Competes with, depends on: the record's group 3, point 2 (the count of looks, which has no term for harm) and
  section 5, row 10 (a look by a model as a gate); S8b-31.
- Opened: account only (a partial reading; nothing beyond it was opened).

---

## (a) Entries not carried

Sixty-six entries, in seven groups, each with its reason.

1. **Notes of what an old account did not read or did not have** (27 rows): A10-015 to A10-018; A10-038 to
   A10-046; A10-078 to A10-083; A10-099 to A10-102; A9-144 to A9-147. Reason: they are notes, not mechanisms. Of
   what they name as unread, this has since been read and is carried above from the new accounts: the five
   grid-cell texts, the methods and appendix of Wei 2015, the three hippocampus texts, the methods of
   Litwin-Kumar 2017, the preprint on diversity against self-reactivity (S8b-39), one of the seven immunology
   lectures. Still unread or not had by anyone: Rolls chapter 9, Kumaran 2016 box 10, the 2007 index paper;
   Stensola 2012, Mathis 2012; the rest of Rasch and Born 2013 and of the Sutton and Barto chapters; a course
   chapter on the fly circuit; the rest of Frank's book, the two immunodominance reviews, six of the seven
   lecture files, the supporting appendix of Mayer 2019, the scan of Perelson and Weisbuch.
2. **Round-2 mechanisms for which no text read in either round of accounts gives a law or a size** (6 rows):
   A10-014 (DG7, DG8, DG10 to DG14), A10-034 (G12), A10-065 (HC6), A10-075 (HC16), A9-138 (IM10: these texts hold
   "nothing on the chain"; a resetting chain is in the record's group 3 from the genetics accounts), A9-141
   (IM13). Reason: they stand only in the round-2 field files, which are not among this group's accounts; by the
   brief's rule 2 a mechanism without its law and size is listed, not carried.
3. **Methods of measuring in the field** (6 entries): A10-048 (HP-B), P29-13, P22-11, P22-19, P22-61, O6m-14.
   Reason: how a replay event is told from chance, how spike trains were re-analysed, how a network was
   simulated, how results were averaged; P22-61's results are in a figure the copy does not hold. One caution
   they carry is in list (b): every count of replay depends on the null it was tested against.
4. **Findings that are evidence for a mechanism carried above and set no quantity of the kit** (8 entries):
   A10-059 (HP-M), P29-14, P29-20, P29-21, P29-28, P29-29, P29-36, P29-42. Reason: recordings in people, imaging
   of which region is active when, lesion and inhibition studies with two undecided readings, ratings of
   confidence, markers of gene activity. They bear on whether S8b-20, S8b-23 and S8b-28 are true of brains.
5. **How the pattern forms in tissue, how it develops, and the rival models of its formation** (11 entries):
   P22-1, P22-17, P22-37, P22-38, P22-39, P22-41, P22-44, P22-59, P22-62, P22-63, P22-65. Reason: surround
   inhibition, tonic drive, interfering oscillators, a teacher network in development. The kit's stores are made
   by programs; nothing in it forms as a lattice forms. What these texts say of drift and of resetting is
   carried in S8b-4 and S8b-5.
6. **Descriptions without a law** (6 entries): P22-24, P22-26, P22-29, P22-35, P22-58, O6m-13. Reason: a shift
   of fields by sequence learning, channels of frequency, where the cells lie, gating by rhythms, a list of
   properties, the sizes of a wiring model of another brain region.
7. **No counterpart in the kit** (2 entries): A9-143 (IM15, the target changes to escape the store: the code and
   the request do not react to the kit; the model of S8b-33 assumes the same), P32-10 (two-armed antibodies and a
   removal step: extensions of the chemistry of the model that leave its law as S8b-31 and S8b-39 have it).

## (b) Plain facts and limits that are not mechanisms

| fact | value | place and how known |
|---|---|---|
| grid modules in one animal | four in most; "probably less than 10" | P22-33, P22-43 [account] |
| step between successive module scales | 1.42 (24 ratios, 16 rats, variance 0.17); 1.64 (6 ratios, 5 rats, variance 0.09) | O6g-9 [account] |
| cells in one grid network | 1,000 to 10,000, "plausible" | `sreenivasan-fiete-2011-SI` line 1017 [opened]; P22-15 |
| integration with no outside cue | about 10 to 100 m and 1 to 10 minutes | P22-12 [account] |
| time to loss of the state by noise | about 400 s at 10^4 neurons and CV 1; 85 s where turning is free | `burak-fiete-2009` lines 383 to 385 [opened]; P22-10 |
| a range of 100,000 | 17 bits whole; 18 bits as five residues of at most 4 bits | P22-50 [account] |
| the fly's circuit | about 50 channels, about 2,000 cells, 6 inputs a cell, 5 % active, 34 output cells | A10-089 [account] |
| the fly's novelty cell | reads about 350 cells, about 20 active per stimulus; recovery about an hour | A10-096 [account] |
| learning rate of the output connections | in no text read | A10-099 |
| rat-sized layers | 200,000 at 6.25 %; 850,000 at 0.39 %; 160,000 at 2.42 % | `oreilly-mcclelland-1994` lines 311 to 317 [opened] |
| strong connections onto one CA3 cell | 52 to 87; recurrent ones about 10,000 | same text, line 685 [opened]; A10-011 |
| a replay event | 100 to 300 ms; ripples 40 to 120 ms at 140 to 250 Hz | A10-047 [account] |
| speed-up of replay | 10 to 20 in slow-wave sleep; 6 to 7 in the prefrontal cortex; 7 to 10; about 20 | `rasch-born-2013` lines 590, 600 [opened]; P29-39; A10-047 |
| counting replay | every count depends on the shuffle it was tested against; one study kept events of 100 to 750 ms with five or more cells, above the 95th percentile of three shuffles | A10-048; P29-13 [account] |
| replay rates in one study | asleep 0.019 to 0.037 events a second; awake, at rest on the track, 0.09 to 0.13 | P29-2, P29-3, P29-6 [account] |
| a stable map of a new track | after about 15 minutes of running | P29-14 [account] |
| the mark's life | lost if no sleep follows within 24 hours | P29-1 [account] |
| need for the fast store, people | a few years for facts; decades of loss with wider damage | P29-27 [account] |
| building a frame, then using it | about 6 weeks; then 2 days | P29-33 [account] |
| the turn to habit | 100 against 500 rewarded presses | `sutton-barto-cmu/text-ch14.txt` lines 1450 to 1466 [opened] |
| contacts of one dopamine cell | about 500,000 | `sutton-barto-cmu/text-ch15.txt` line 414 [seen by search] |
| targets and cells | 5 x 10^9 presentable pieces; 10^8 T cells in a mouse; one receptor binds about 5 x 10^5 | `frank2002-book` lines 2159 to 2181 [opened] |
| doubling of a responding clone | every six to eight hours | `frank2002-book` line 3311 [opened] |
| first and second response | peaks at 5 to 10 days and at 1 to 3 | A9-139 [account] |
| receptor genes | over 10^8 from fewer than 200 segments | P32-1 [account] |
| new B cells | about 10^8 a day; 10 to 15 % reach the periphery; a third pass the first test; long-lived ones 6 to 8 weeks | P33-1, P33-5 [account] |
| the rounds of rewriting | start within 1 to 3 weeks; about 90 % of lymphomas come from cells that went through activation | P33-6, P33-10 [account] |
| life of immune memory | "years or decades", by turnover without the target | `mayer2019-pnas` lines 303 to 305 [opened] |

## (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

1. **Lines 942 to 947 and 55 to 56** (9 (e): for grid cells "the limit does not bind and nothing is carried"; the
   short version: "the grid code's error correction" does not need carrying). Sharpened, not contradicted: it
   holds for the capacity of keys a program makes (S8b-1, S8b-7). The same field holds four things outside that
   sentence: the law of a state kept up by increments, which binds for state a model made (S8b-4); the law of
   the tree of scales (S8b-8); the price of reading a code back (S8b-3); and what splits and what needs the
   whole (S8b-10).
2. **Lines 903 to 905** (9 (a): "For 10,000 symbols at a fan-out of 8: five levels, about 40 summaries").
   Sharpened: by the tree-of-scales law it is 35 at a fan-out of 8 and 25 at 3; the cost against the best is
   r/(e ln r); with a fixed cost per level the best fan-out is where r (ln r - 1) equals that cost (S8b-8).
3. **Lines 928 to 931** (9 (c): "a program's arithmetic is not scarce in the kit, and the texts show the dense
   form retrieves better. So the sparse form is not needed"). Sharpened: the text's sentence is that the lead
   "is per active cell, not per operation" [opened]; it counts where the kept units are what is paid for
   (S8b-11). Added: the bound on what any such tags can tell apart, which the record does not have (S8b-12).
4. **Lines 924 to 926** (the tags "keep distances in expectation (Lemma 1 ...)"). Sharpened: the lemma has a
   second term that vanishes only when every input has the same total, and the width has to be of the order of
   the inputs when they are sparse [opened] (S8b-11).
5. **Lines 1204 to 1207** (the dentate gyrus: a key a program makes distinct, and another path for a partial
   cue). Sharpened with laws and sizes: separation has degrees (S8b-13); the two paths and the fixed first stage
   (S8b-14); spread, not mean, decides a top-few choice (S8b-15); the switch at half the features shared
   (S8b-16); the capacity of recall by likeness (S8b-17). A program's exact key is the far end of the scale, at
   which a pair 99 % alike is not reused.
6. **Lines 949 to 956** (9 (f): "No selection rule in numbers is in the texts"). Sharpened: still no rule, but a
   measured predictor: the cumulative count of waking re-runs explains 0.554 of later replay (S8b-21). "Biased
   by newness, reward and expected use" is sharpened by the counter-cases [opened], by familiarity lowering
   replay, and by reward showing in people only after months (S8b-22). The arbitration between planner and
   habit is given in the text's words (S8b-27), and the surprise signal with its law (S8b-29).
7. **Lines 915 to 917 and 921** (9 (b): replay is a fixed amount moved by cues). Confirmed at the source
   [opened] and by a second text ("at the cost of the noncued content"); added: an item's turn falls with each
   pass, and everything not gone over is weakened (S8b-25).
8. **Lines 546 to 549 and 580 to 582** (group 4: the share as the frequency to the power 1/(1 + alpha); growth
   that falls with what is held). Confirmed at the source [opened]; sharpened by the formula of the growth on a
   hit, by "a cap does not cure it" in the text's words, by the law of the discount time, and by the local rule
   with its condition (S8b-32, S8b-33).
9. **Lines 550 to 551** (dominance: a day's lead is 8 to 16 times; the winner starves the rest). Confirmed
   [opened]; added: the winners were neither commoner beforehand nor faster, so the start time decides (S8b-35).
10. **Lines 452 to 454 and 425** (group 3: the scarce second judge; the immune field's IR-C as a member).
    Sharpened: with fewer helpers the narrow response does not form at all; the second signal comes from
    another part of the same item [opened] (S8b-34).
11. **Lines 466 to 470 and 497 to 498** (group 3, point 2: the count of looks; a look by a model as a layer).
    Not contradicted; two laws are added for other conditions: a saturating law for overlapping weak looks
    (S8b-31) and a law with a term for harm and one price (S8b-39), which the count of looks does not have.
12. **Lines 585 to 587** (group 4, point 9: the remembered answer holds back the fresh one). Sharpened: there
    are three patterns, in one of which the memory is what makes any answer possible; how memory holds back the
    fresh "is not known" [opened] (S8b-36).
13. **Line 1210** (the immune field's entries by group). The law of count (S8b-30) and the local rule (S8b-32)
    were pointers only and are carried now. The old account's lost item, a price for harm to self set against
    the price of a miss, is held by the new partial account (S8b-39).
14. **Line 1194** ("None was opened at its source beyond the four places named in group 9"). In this session the
    sources of all five old accounts were opened at the places the "Opened" lines name.

## (d) New places where two mechanisms compete

| # | the place | the mechanisms | what would settle it |
|---|---|---|---|
| 1 | how an item of a large store is addressed | a place-value tree (S8b-8: order visible, a wrong step high up is not corrected); independent parts of like size (S8b-1, S8b-10: correction, no order, a table as long as the range to read it back, S8b-3); a tag that keeps likeness (S8b-11) | what the reader needs (the exact item, the nearest item, or the item in spite of a wrong cue) and the measured share of wrong first steps on a way down |
| 2 | the fan-out of the tree of summaries | the code's own fan-outs; about three, with levels a program adds (S8b-8) | the fixed cost of a level (a request or none), and the share of ways down that open the wrong child at each fan-out |
| 3 | the key of a stored item | exact equality (the record's group 6, point 6); a separating key of a set degree (S8b-13); a threshold of likeness (S8b-16) | the share of a job's places that are near-equal and not equal, and wrong reuses against missed reuses at each setting |
| 4 | upkeep of the map and its summaries | update by increments (the record's 9 (a)); rebuild from the code at an interval the drift law gives (S8b-4) | the fault per increment of each updater, and what a rebuild costs (nothing in tokens for a program's state; its tokens again for a model's) |
| 5 | what is gone over in idle time | priority by counted use (S8b-21); a mark set by result or by word (S8b-22); shares by frequency of need (S8b-32); the surprise signal (S8b-29) | which of the four predicts that a later job uses the entry |
| 6 | how a remembered entry grows | a fixed step with a discount (S8b-33); a constant factor with a cap; separate exact entries that never merge | the share of kinds that recur, and the faults traced to an old entry applied to changed code |
| 7 | who acts for a kind of place | a planning request; a stored rule applied by a program (S8b-27) | both scored on the same cases per kind; the count of cases at which they cross |
| 8 | the law of several looks | independent chances to reject, m to the power n (the record's group 3); overlapping pulls on one pool, 1/(1 + B) (S8b-31) | the joint table of what the looks miss (Q9, Q10) |
| 9 | whether a look is applied | the count of looks the job's size asks for (the record's group 3); harm against catch at one price (S8b-39) | the share of sound places each look refuses or spoils, and the price |
| 10 | a failed attempt (adds to the record's section 5, row 4) | one bounded edit at one test, then drop (S8b-37); few tries, then discard; rounds of near variants on copies (S8b-38) | faults found later by the path the kept attempt took |
| 11 | which passing attempt is kept (adds to row 1) | the first to pass, which is the first to be ready (S8b-35); one chosen by a scarce second look at another feature (S8b-34) | as row 1 says, and whether first-passing attempts are the shorter ones |
| 12 | where a finding is written | at once into the standing store when it fits a frame (S8b-23); into the job's record until like cases have come (S8b-20) | a measure of fit and the share of wrong filings; how long the fast copy has to be kept (S8b-28) |

## (e) What would have to be measured, cheapest first

By a program over what exists, with no model request:
1. The fan-outs of the map's tree as it stands, level by level, and the summaries read on one way down, against
   r/(e ln r) (S8b-8).
2. The spreads of the exact-edge score and of the likeness score over real lists of candidates (S8b-15).
3. The number of independent features left after decorrelating the feature vectors of a repository's places
   (S8b-12; it bounds S8b-17 and S8b-18).
4. The share of a job's places that are near-equal (above 90 % and above 99 % alike) to a place already done,
   and not equal (S8b-13, S8b-16).
5. From existing transcripts: how often each record entry was read again during its job, and whether a later
   job used it (S8b-21).
6. From existing records: the share of a job's places and faults that are of a kind met in an earlier job
   (S8b-33: whether memory across jobs can pay at all).

By a program with planted changes, still no model request:
7. The fault per increment of each updater of the map and of its summaries: one planted change of each kind and
   size, and whether the state moves by exactly that change; which kinds are never registered (S8b-4).

With model requests on real places:
8. The share of wrong children opened on a way down, by level and by fan-out (S8b-8, S8b-9).
9. For a summary a model wrote: its faults after n updates by increment against a rebuild (S8b-4).
10. For each look and each repair: the share of sound places it refuses or spoils, beside what it catches (the
    record's Q10 with the other column added) (S8b-39).
11. The joint table of what several weak looks miss, to tell the saturating law from the power law (S8b-31).
12. Faults found later, and length, of first-passing against later-passing attempts at the same place (S8b-35).
13. Wrong reuses against missed reuses at each threshold of likeness (S8b-16).
14. The pass share at each of the three tests in their order (S8b-37).

Over many jobs:
15. For each kind of place: the confidence of a stored rule and of a planning request on the same cases, and
    the count at which they cross (S8b-27).
16. Whether a mark set after the event selects as well as one set at the time; in the field the effect shows
    after months and not at once (S8b-22).
