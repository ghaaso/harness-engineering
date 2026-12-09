# The dentate gyrus and CA3: account for the redo round (session f63f1085, 2026-12-07)

In the field's own terms only; nothing carried over to software. The base is the round-2 field file
`research-tree/build/units/context-tree-2/FIELD-DENTATE-CA3.md` (DG1-DG14). This account adds what three texts read
in this round hold and gives the sizes and conditions they report for the round-2 mechanisms (lost item DG-R).
Short names: **OM** = O'Reilly and McClelland 1994 (`tree/dentate-ca3/oreilly-mcclelland-1994`); **KH** = Krotov and
Hopfield 2016 (`tree/dentate-ca3/krotov-hopfield-2016`); **SH** = Scholarpedia "Hopfield network", section 8
(`tree/dentate-ca3/scholarpedia-hopfield`). Entries with places: `SOURCES-INDEX-TREE.md` part 2. Not read here: the
Rolls textbook chapter 9 (DG-1), Kumaran 2016 box 10 (DG-5); the 2007 index paper has no open copy (DG-3).

## 1. Mechanisms, with law, sizes, dependencies and limits

**DC-A. Separation by sparse competitive recoding (the first stage).** An output unit's hits are hypergeometric in
(active inputs k_i, fan-in F, inputs N_i); kWTA keeps the units in the upper tail; for an overlapping second pattern
the hit distribution shifts up in proportion to overlap and narrows, while the threshold sits in its concave tail,
so output overlap stays below input overlap (OM, Pattern separation; Figs. 4, 7). *Sizes:* sparser output separates
more (DG 0.39 % > CA3 2.42 % > EC 6.25 %; Fig. 8); fan-in matters little once large (4,000 and 20,000 alike; only small
F separates worse; Fig. 9). Rat-sized numbers: EC 200,000 at 6.25 %; DG 850,000 (about 1 x 10^6 granule cells) at
0.39 % with F = 4,006 (about 5,000 synapses each in the animal); CA3 160,000 at 2.42 % with F_EC = 4,003 (3,750-4,500)
and F_DG = 64 (52-87 mossy synapses) (OM, Table 1 and anatomy). *Depends on:* activity regulated by inhibition
(kWTA, or k-or-less with a floor) and diffuse random input wiring; ordered wiring with sigma .25 changes little.
*Cannot:* separate a noisy cue usefully for recall: a cue with 90 % signal and 10 % noise gives under 50 % overlap
with the original (OM, Pattern completion).

**DC-B. Separation compounds over stages; completion does not.** 90 % input overlap: 50 %, 8 %, 0.45 %, ... 0.2 %
over successive DG-like layers; two stages judged a fair cost (OM, Multiple stages). Completion under kWTA yields a
full-size pattern of which only part matches; the next stage separates that noise away (OM, Multiple stages of
separation and completion). Hence a direct path for completion alongside the two-stage path for separation.

**DC-C. The second-stage input wins by variance, not mean.** Of two summed hit distributions, the one with the larger
variance dominates the tail. Mean hits: EC about 244, DG about 0.23 (over 1,000x apart); SD at 0.25 overlap: DG 0.76,
EC 15; a mossy strength M near 20 equalises them. M = 10 already acts; M > about 15 makes CA3 more separated than
the DG; M = 50 equals mossy-only (OM, Figs. 10, 11). Few strong inputs give the variance with less mean drive (F = 64,
M = 10: sigma 7.6, mu 7.0; F = 4,000, M = 2: sigma 8.0, mu 32). A focused projection (each CA3 cell sampling about
2,000 DG units, about 0.2 %) behaves like a diffuse one once the pool exceeds about 1,000 (OM, Fig. 19).

**DC-D. Learning buys completion and costs separation; an LTD term sets the switch point.** Increase-only learning
raises completion and erodes separation one for one on the trade-off plot. Increase-and-decrease learning separates
below and completes above about 50 % input overlap at equal rates; unequal rates move the switch (OM, Figs. 13-15).
Sparser layers complete worse more than they separate better (DG's trade-off below CA3's). The purely two-stage
system trades best but needs a learning rate of about 2.6 against about .1 with the direct path alone, and more
weight change means more interference with stored items (OM, Fig. 16). *Cannot (as stated):* repeated increase-and-
decrease with sparse activity drives all weights to zero; remedies untested (OM, Discussion).

**DC-E. Use the first stage at storage, not at recall.** If partial cues fail to drive the DG (strong inhibition,
spiking thresholds), recall runs on the direct path and storage on both (MSEPO); fixing the mossy weights (FM) adds
separation at no cost to completion; FMSEPO trades best; MSEPO peaks at learning rate .2 against .3 for mossy-only
(OM, Figs. 17, 18). For a 25 % cue a higher-than-kWTA threshold sends a cleaner, weaker signal; for a 90 % cue the
kWTA threshold is already near the cleanest. Agrees with Treves and Rolls 1992 that the DG matters more at storage.

**DC-F. Completion capacity grows with the sharpness of the energy.** Classical (quadratic) memory: about 0.14N
random patterns, beyond which memories merge into spurious states; decorrelated: N (KH section 2). Sharper energy
F = x^n: error-free capacity about N^(n-1)/(2(2n-3)!! ln N); exponential F: about 2^(N/2) (KH eq. 6; SH 8.1).
Simulated at N = 100, K = 2,000: fails at n = 2, 3 (capacity 11, 360), succeeds at n = 4 (7,240) and above (KH
Appendix B). *Depends on:* random patterns, a sufficient number of hidden (memory) neurons (SH), basins of at least one
flipped neuron for one-step recall (KH section 6). *Cannot:* the count for correlated patterns is not given ("might be
different", KH section 6). Sharp energies turn memories into whole-item prototypes; soft ones into shared features;
intermediate is best on the task tested (KH section 4).

## 2. Round-2 mechanisms with their sizes and conditions (DG-R)

| round-2 | sizes the texts read here give | conditions | place |
|---|---|---|---|
| DG1 sparse codes collide rarely | DG 0.39 %, CA3 2.42 %, EC 6.25 % activity; 90 % overlap -> 50 %, 8 %, 0.45 % over stages | random diffuse wiring; kWTA | OM Table 1; Multiple stages |
| DG2 few strong random connections | 52-87 mossy synapses per CA3 cell (model 64); strength M >= 10 acts, > 15 compounds, 50 = mossy-only | variance dominance; direct EC input present | OM Figs. 10, 11 |
| DG3 two paths, store and recall | mossy-only best trade at rate ~2.6 vs ~0.1 direct; MSEPO best at rate .2 | interference grows with learning rate | OM Figs. 16, 17 |
| DG4 completion from a part | noisy cue 90/10 -> < 50 % overlap; WI learning makes completion substantial at small rates | partial (subset) cue, k-or-less input | OM Figs. 12-13 |
| DG5 capacity, collapse past it | 0.14N classical; N^(n-1)/(2(2n-3)!! ln N) dense; 2^(N/2) exponential; 10,000 recurrent synapses per CA3 cell: 40 active at 0.4 %, 250 at 2.5 % | random patterns, large N | KH eqs. 5-6; SH 8.1; OM (CA3 recurrents) |
| DG6 separation against completion | equal-rate WID switch at ~50 % overlap; DG trade-off below CA3's | WID needs heterosynaptic LTD | OM Figs. 14-15 |
| DG9 competitive first stage | fan-in irrelevant above ~4,000; focused pool fine above ~1,000 units | hypergeometric model | OM Figs. 9, 19 |
| DG7, DG8, DG10-DG14 | no sizes in the texts read here | | round-2 file |

## 3. What the texts do not hold

OM treats only the feed-forward path; recurrent completion in CA3 and CA1's translation back to the EC are cited,
not computed; no comparison with recordings (the data did not exist). KH and SH give capacity for random binary
patterns; neither gives it for correlated items, which DG-R asked for.
