# The fly's mushroom body: account for the redo round (session f63f1085, 2026-12-07)

In the field's own terms only. Nothing here is carried over to software; that is stage 2's work. The round-2 field
file `research-tree/build/units/context-tree-2/FIELD-MUSHROOM-BODY.md` (mechanisms M1-M9) stays the base; this
account adds what the two texts read in this round hold (the 2017 supplement with the proof; the 2026 connectome
test) and gives, for each round-2 mechanism, its sizes and the conditions they hold under, with places.

Short names: **DS** = Dasgupta, Stevens, Navlakha 2017, supplementary materials (`tree/mushroom-body/dasgupta-2017-supp-caltech`);
**CT** = Senge 2026, connectome test, preprint (`tree/mushroom-body/connectome-test-2610.09114`). Round-2 short
names (PML, LIN, LK, D17, D18, CFW, CMU-M, CMU-A, AI, SLD, SN) as in the round-2 file, section 1; their figures
below are as the round-2 file quotes them, at its places; this session did not reopen those texts.
Index entries for DS and CT: `SOURCES-INDEX-TREE.md` part 2.

## 1. The circuit, its law and its sizes

**MB-A. Expand at random, keep the strongest few (the tag).** Step by step (DS "Theoretical analysis"): d input
channels x; m wide-layer cells; y = Mx with M binary, each entry 1 with probability p; the feedback neuron leaves the
k largest y_i and zeroes the rest; the tag is the k survivors (their values, or in the binary form their indices).
*Law:* E|Y - Y'|^2 = m p[(1 - p)|x - x'|^2 + p(1.(x - x'))^2] (DS Lemma 1): squared distances are kept in
expectation once the second term vanishes, which needs every input to have the same total activity. How tight
around the expectation: m = O(d) always suffices and is necessary for sparse x; m = O(1) suffices for x close to
uniform; the governing ratio |x|_4^4/|x|^4 runs from 1/d (uniform) to 1 (one active channel) and is about 6/d for
inputs drawn from one exponential distribution (DS Lemmas 2, 3; the bound is Chebyshev, so it scales as 1/delta).
The top-k step has no proof in DS; it is called a simple way to keep "the largest and most discriminative
coefficients".
*Sizes as measured in the animal:* about 50 channels (glomeruli; 49 shared across four connectomes); about 2,000
wide-layer cells per side, 1,761 to 2,406 measured; 5.00 to 6.05 inputs per cell measured (the 2017 model: 6, from
p = 6/d) (CT Table V; DS). Inputs per cell in theory: best 4 to 8 for the fly's numbers at a fixed total of
connections; the gain in dimension stops growing at 10 to 50 times as many cells as inputs; the fly has about 40
times (LK, as the round-2 file quotes it, M2). Active share: 5 to 10 % reliably, up to 20 % unreliably (PML); the
models use 5 % (D17, D18; CT's primary k = 92 of 1,886 cells).
*Sizes as the hash performs:* sampling 10 % of inputs per cell gave the most consistent results; 1 % sufficed on
some data sets but is "likely more sensitive to noise"; 50 % added nothing (DS Fig. S1 text). Winner-take-all beats
choosing tag cells at random; random choice performs like the usual hash (DS Fig. S2; CT Results A). The gain is
largest at short tags: 3.1x the usual hash in AP@200 on MNIST at k = 4 (recall 1.7x; odours 1.7x), shrinking with k;
on odours and GloVe the usual hash overtakes from k about 8-16 (CT Results A, Fig. 2).
*Depends on:* (i) the normalising step (equal mean input; DS Lemma 1 and "fly" paragraph); (ii) inputs whose values
have a high-rate tail, exponential or Gaussian: the cells sampling the tail form the tag (DS Discussion); (iii) a
wide layer of order d or more cells.
*Cannot:* (i) **beat dense random projections at equal arithmetic**: per active cell the fly code leads from d = 32
on, but given the same number of operations real-valued Gaussian projections retrieve better at every input size and
on all four data sets tested (CT Results B, Fig. 3); its edge is per active unit. (ii) Give exact neighbours. (iii)
Learn: the 2017 scheme is data-independent; learning a hash online from experience is left open (DS Discussion).
(iv) Name a bucket: it makes the tag only; the binning that turns tags into a sub-linear lookup is outside the paper
(DS "Formal definition"), and the follow-up says the scheme is unusable without it (SN, round-2 M9: for a million
items about 860,000 distinct codes).

**MB-B. The wiring: random in its pairing, uneven in its fan-out.** In four complete connectomes the pairing of
channels to cells departs from random by co-occurrence in 6 of 7 hemispheres, but that pairing gives **no retrieval
advantage** over degree-preserving random wiring: median -1.6 % across 168 combinations, -0.7 % to -3.1 % on odours
(CT Results C, Table V). Fan-out is skewed (up to 473 cells for one channel against a mean near 195; profile spans
about 17x; coefficient of variation 0.47-0.57) and similar across animals (Spearman median 0.86). At equal total
connections, even fan-out raises retrieval in all 7 hemispheres (+3.9 % to +6.4 %); even inputs per cell lowers it
(-4.2 % to -1.1 %) (CT Results D, F). *Cannot be read as:* a biological cost; the skew may serve innate valence of
food odours or novelty detection, untested (CT Results D, Discussion). The round-2 file's "mostly random, food
channels meet on the same cells" (PML) is the same fact seen from the biology.

**MB-C. The brake that sets the share.** One neuron takes excitation from all wide-layer cells and inhibits them in
proportion; it silences "the slowest-firing" cells (DS Discussion); more robust than a per-cell threshold alone
(DS, citing LIN). In the mouse the same sparse tag needs at least five classes of inhibitory neuron, mechanism
unknown (DS). Sizes and conditions: the round-2 file M3 (the band between silence and indiscriminate firing;
"feedback is in all likelihood all-to-all"; local, not only global; partial weakening changes little). Not modelled
in the connectome test beyond winner-take-all (CT Limitations).

**MB-D. Why the code must be sparse for learning to be specific.** Learning changes only active synapses; the input
channels fire for most odours, so learning on them would change most other odours' weights; only tags that barely
overlap let one odour's synapses change alone (DS Discussion). Sizes of the store this allows (round-2 M6): one
output cell with 200,000 inputs learned 60 to 70 patterns at a 1 % false-alarm rate in a simulation; Marr's rule:
stored events x active share of input layer x active share of output layer < 1 (CMU-A; CMU-M).

**MB-E. The novelty read-out.** Graded surrogate: weight w_j = 1 - c_j/n after n stored items; novelty = mean w_j
over the k active cells; the binary filter saturates at these sizes (CT Results E). Sizes: MNIST, 4,000 stored,
k = 94 (5 %): AUC 0.741; odours, 3,000 stored, k = 92: AUC 0.560; one filter per class as a classifier: 0.700
ten-class accuracy. The real filter (D18, round-2 M7): one output cell reads 350 cells, a stimulus activates about
20; familiarity recovers in about an hour in the animal (CFW). *Cannot:* tell "similar and long ago" from
"dissimilar and recent" (D18).

## 2. Round-2 mechanisms with their sizes and conditions (MB-R)

| round-2 | sizes the field gives | conditions they hold under | place |
|---|---|---|---|
| M1 circuit | ~50 channels (49 shared); ~2,000 cells (1,761-2,406); 5.0-6.05 inputs per cell (model 6); 34 output cells | adult fly, four connectomes, every reconstructed connection counted | CT Table V; DS; PML |
| M2 widen | gain stops at 10-50x cells per input (fly ~40x); best 4-8 inputs per cell at fixed connections (7 observed) | independent, normalised inputs; input wiring not trained; supervised input plasticity reverses it | LK (round-2 M2) |
| M2, the hash side | 10 % sampling best; 1 % noise-sensitive; 50 % no gain; m = O(d) needed for sparse inputs | equal operation count; data sets d = 128-960, 10,000 items | DS S5, Lemma 2 |
| M3 brake | 5-10 % reliable, up to 20 % unreliable; model 5 % | the loop intact; graded, not a hard cap | PML; LIN; D17 |
| M4 not too sparse | below about a tenth active, trial-to-trial variation rises | odour responses in the animal | PML (round-2 M4) |
| M5 likeness kept | distances kept in expectation (Lemma 1); 3.1x AP@200 at k = 4 on MNIST, shrinking with k; trails dense projections at equal arithmetic | equal input totals; high-rate-tail inputs; short tags | DS; CT Results A, B |
| M6 read-out store | 60-70 patterns at 1 % false alarms for 200,000 inputs; Marr: events x a_in x a_out < 1 | simulation in the course lecture; most synapses still unmodified | CMU-A; CMU-M |
| M7 novelty | 350 inputs to the output cell, ~20 active per stimulus; recovery about an hour; surrogate AUC 0.741 (MNIST), 0.560 (odours) | D18 model; CT static surrogate, exploratory | D18; CFW; CT Table VI |
| M8 share kept | homeostasis after four days of forced inhibition; no compensation for total loss of inhibition | development and adult manipulations | PML (round-2 M8) |
| M9 three steps | banding worked case: ~1 in 3,000 of 80 %-alike pairs missed, ~1 in 20 of 30 %-alike pairs become candidates; ~860,000 distinct codes per million items | textbook's band and row numbers; SN's data sets | SLD; SN |

**Learning rates** (named in lost item MB-R): no text read in round 2 or here gives a numeric learning rate for the
output synapses; D18's depression and recovery are given as "sharp" and "slow" (round-2 M7). Not found.

## 3. What the texts do not hold

- No course or textbook chapter on the fly circuit itself (MB-2 open; Modi, Shuai, Turner 2020 needs a sign-in).
- DS proves the distance-keeping of the projection only; nothing on winner-take-all, on binning, or on learning.
- CT is one author's preprint, four animals; its algorithmic claims are within one binary, rate-free model.
