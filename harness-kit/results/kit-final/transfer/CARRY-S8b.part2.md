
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
