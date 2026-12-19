whole (reader 4); account `FIELD-TREE-database.md` |whole (reader 4); account `FIELD-TREE-database.md` |whole (reader 4); account `FIELD-TREE-database.md` |whole (reader 4); account `FIELD-TREE-database.md` |whole (reader 4); account `FIELD-TREE-database.md` |whole (reader 4); account `FIELD-TREE-database.md` |whole (reader 4); account `FIELD-TREE-database.md` |# Index of the session tree's sources (fetch round of 2026-12-07; started by session c44b17e7)

Two parts. **Part 1** lists every text on disk for these fields and how far it has been read; the session that
reads a text marks it here. **Part 2** holds one entry per text read, written by the reader as it reads.

## Form of an entry in part 2 (from the common brief, section 3)

`### <field> / <folder>`: what it is (title, authors, year, kind: course notes, textbook chapter, review, paper,
system document); its level; why its scope fits the field's task; bytes; where on disk; how much was read (whole,
or which sections, and why not the rest); then, mechanism by mechanism, in the field's own terms only: what it
does step by step and the law it follows; its sizes as the text gives them, with the conditions they hold under;
what it depends on; what it cannot do, with the case; the exact place (section, page, figure or table). Nothing
carried over to software.

## Part 1. Texts on disk

### 1a. Fetched in this round

Under `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\<field>\<folder>\`. Link, licence
line, date and how each was got: that field's `MANIFEST.md`; every request made, including the failures: the
helpers' records `FETCH-TREE-H1.md` (neuroscience fields), `FETCH-TREE-H2.md` (chromatin, immune, vessels),
`FETCH-TREE-H3.md` (Barnes-Hut, database) in this folder. 89 folders, about 9.5 MB of text (166 MB with
originals). Known defects: `database/denning1980-working-sets-past-present` and `immune/perelson-weisbuch-sfi-wp`
are scans with no text layer (render the pages as pictures to read them); `vessels/murray1926-I` holds only the
1.8 KB challenge page that refused the download (not a text); formulas are garbled in the astrophysics papers, the
fast-multipole short course and the R-tree scan.

### barnes-hut

| folder | text files (characters) | original bytes | read so far |
|---|---|---|---|
| `barnes-treecode-guide` | text-treedefs.h.txt (3954), text-treegrav.c.txt (11470), text-treeguide.txt (45166), text-treeload.c.txt (14780) | 92068 | guide whole (reader 4); the .c and .h files not yet |
| `barnes2026-treecode2` | text.txt (107527) | 2214506 | not yet |
| `beatson-greengard-fmm-short-course` | text.txt (67763) | 267022 | not yet |
| `bindel-cs5220-f11-lec23` | text.txt (9256) | 234699 | not yet |
| `bindel-cs5220-s10-lec21` | text.txt (9157) | 284885 | not yet |
| `dehnen2002` | text.txt (40064) | 266791 | not yet |
| `dehnen2014` | text.txt (94699) | 3529310 | not yet |
| `fmm-encyclopedia-2012` | text.txt (32002) | 535206 | not yet |
| `gadget2-springel2005` | text.txt (158941) | 2468371 | 3, 3.1-3.1.3, 4.2 (reader 4) |
| `makino-etal2006-blocktimesteps` | text.txt (45545) | 2280136 | not yet |
| `salmon1991-thesis` | text.txt (483248) | 10018418 | not yet |
| `trenti-hut2008-nbody-review` | text.txt (34562) | 151961 | not yet |
| `umd-astr415-class21-treecodes` | text.txt (10895) | 105270 | not yet |

### chromatin

| folder | text files (characters) | original bytes | read so far |
|---|---|---|---|
| `dekker-mirny-2024` | text.txt (175865) | 547048 | not yet |
| `libretexts-bergtrom-8.04-genes-chromatin` | text.txt (17333) | 138669 | not yet |
| `libretexts-jakubowski-23.03-chromosome-packaging` | text.txt (63061) | 218590 | not yet |
| `mirny-dekker-2021` | text.txt (95336) | 337661 | not yet |
| `mirny-imakaev-abdennur-2019` | text.txt (63475) | 235023 | not yet |
| `mit-6047-compiled` | text-ch22-chromatin-interactions.txt (28409) | 43478050 | not yet |
| `saarland-hic-v7` | text.txt (25165) | 4465624 | not yet |

### database

| folder | text files (characters) | original bytes | read so far |
|---|---|---|---|
| `arge-buffer-tree-au-slides` | text.txt (11099) | 152127 | not yet |
| `arge-buffer-tree-dartmouth-handout` | text.txt (8766) | 93598 | not yet |
| `arge1996-buffer-tree-brics-rs-96-28` | text.txt (80602) | 619310 | not yet |
| `bender2015-b-epsilon-trees-login` | text.txt (35531) | 639503 | not yet |
| `cmu15445-f26-notes-15-optimization1` | text.txt (13485) | 1217594 | not yet |
| `cmu15445-f26-notes-16-optimization2` | text.txt (16890) | 1346141 | not yet |
| `cmu15445-f26-notes-21-multiversioning` | text.txt (15958) | 276656 | not yet |
| `comer1979-ubiquitous-btree` | text.txt (59028) | 1371674 | not yet |
| `cornell-cs432-2006-spatialdb` | text.txt (10186) | 137835 | not yet |
| `denning1968-working-set` | text.txt (54911) | 1446246 | not yet |
| `denning1980-working-sets-past-present` | text.txt (21) | 2401869 | not yet |
| `duke-cps216-index-notes-part2` | text.txt (5987) | 125728 | not yet |
| `freiburg-infosys-multidim-indexing` | text.txt (20632) | 499596 | not yet |
| `guttman1984-rtrees` | text.txt (30508) | 1098858 | not yet |
| `itu-blg341-lecture14-spatial` | text.txt (15731) | 110522 | not yet |
| `megiddo-modha2003-arc` | text.txt (76106) | 374697 | not yet |
| `oneil1993-lruk` | text.txt (55145) | 1229298 | not yet |
| `oneil1996-lsm-tree` | text.txt (117150) | 122526 | not yet |

### dentate-ca3

| folder | text files (characters) | original bytes | read so far |
|---|---|---|---|
| `krotov-hopfield-2016` | text.txt (61074) | 957157 | whole but references (f63f1085) |
| `oreilly-mcclelland-1994` | text.txt (167438) | 2593129 | whole (f63f1085) |
| `scholarpedia-hopfield` | text.txt (40720) | 79248 | section 8 (f63f1085); 1-7 in round 2 |

### grid-cells

| folder | text files (characters) | original bytes | read so far |
|---|---|---|---|
| `burak-fiete-2009` | text.txt (119985) | 1472245 | not yet |
| `moser-2015` | text.txt (68187) | 268808 | not yet |
| `moser-moser-2014-network-mechanisms-of-grid-cells` | text.txt (41402) | 181647 | not yet |
| `rns-rome-lecture6-2023` | text.txt (21578) | 1180267 | not yet |
| `sreenivasan-fiete-2011-SI` | text.txt (91186) | 931406 | whole (redo-read-tree-2) |
| `touretzky-cmu15883-hc-gridcells` | text.txt (14084) | 2816298 | not yet |

### hippocampus-cortex

| folder | text files (characters) | original bytes | read so far |
|---|---|---|---|
| `olafsdottir-2018` | text.txt (89880) | 240059 | main text whole (redo-read-tree-2; the end of the Conclusions by reader 4); account `FIELD-TREE-hippocampus-cortex.md` |
| `pmc10710481` | text.txt (85109) | 165606 | not yet |
| `pmc4721959` | text.txt (86782) | 247433 | not yet |
| `rasch-born-2013` | text.txt (584822) | 1872962 | II.F.2-3, III.A.1-5, IV.D-E only (redo-read-tree-2) |
| `squire-2015-memory-consolidation` | text.txt (97913) | 317184 | not yet |
| `sutton-barto-cmu` | text-ch08.txt (114896), text-ch14.txt (120415), text-ch15.txt (147686), text-full.txt (1742584) | 43634706 | 14.5, 14.6, 15.2-15.6, 15.11 only (redo-read-tree-2) |

### immune

| folder | text files (characters) | original bytes | read so far |
|---|---|---|---|
| `arxiv-1910.13357-antibody-repertoire-least-damage` | text.txt (138026) | 2036078 | not yet |
| `frank2002-book` | text.txt (862745) | 2305735 | not yet |
| `immunodominance-cd4-2015` | text.txt (41494) | 188665 | not yet |
| `immunodominance-cd8-2021` | text.txt (55481) | 221327 | not yet |
| `mayer2015-arxiv` | text.txt (94686) | 2426398 | not yet |
| `mayer2019-pnas` | text.txt (63664) | 261811 | not yet |
| `mit-hst176-apoptosis` | text.txt (13658) | 216283 | not yet |
| `mit-hst176-b_lymphocytes` | text.txt (23255) | 60488 | not yet |
| `mit-hst176-hdt_b_lympho` | text.txt (16705) | 335310 | not yet |
| `mit-hst176-hdt_lymph_act` | text.txt (21529) | 175549 | not yet |
| `mit-hst176-mem_death_immun` | text.txt (23468) | 44899 | not yet |
| `mit-hst176-memorydeath` | text.txt (52927) | 119567 | not yet |
| `mit-hst176-t_lymphocytes` | text.txt (17386) | 52216 | not yet |
| `perelson-weisbuch-sfi-wp` | text.txt (1241) | 4507311 | not yet |

### mushroom-body

| folder | text files (characters) | original bytes | read so far |
|---|---|---|---|
| `connectome-test-2610.09114` | text.txt (56397) | 470671 | whole (f63f1085) |
| `dasgupta-2017-supp-caltech` | text.txt (32991) | 733570 | whole (f63f1085) |
| `parnas-2024-learn-mem` | text.txt (98699) | 1748906 | not yet |

### vessels

| folder | text files (characters) | original bytes | read so far |
|---|---|---|---|
| `capillary-pruning-2020` | text.txt (140573) | 465650 | not yet |
| `duke-cv-notes` | text.txt (18645) | 82633 | not yet |
| `huo-kassab-2011` | text.txt (46053) | 215782 | not yet |
| `keelan-hague-2020` | text.txt (47361) | 725697 | not yet |
| `murray1926-I` | none | 1817 | not yet |
| `pries-secomb-physiology` | text.txt (57597) | 223615 | not yet |
| `pries-secomb-shear-adaptation` | text.txt (46140) | 199608 | not yet |
| `savage-deeds-fontana-2008` | text.txt (118628) | 301876 | not yet |
| `secomb-hemodynamics-2016` | text.txt (160137) | 412315 | not yet |
| `umd-fisher-lecture6` | text.txt (93433) | 3516440 | not yet |
| `vessel-pruning-remodeling-2023` | text.txt (78164) | 280096 | not yet |

### 1b. Already on disk from round 2 (not downloaded again)

Under `research-tree/build/teaching/context-tree/`: the database set (`cmu15445-*`, `ostep-*`, `deepdive-*`,
`tinykv-*`) and the field texts (`gridcells-*`, `hippocampus-*`, `dgca3-*`, `mushroombody-*`, `chromatin-*`,
`immune-*`, `vessels-*`, `barneshut-*`). What round 2 read of each is in the source table at the head of each
`units/context-tree-2/FIELD-*.md`. Read at passages only or not at all, and so owed here: the whole database set
for the designer's side (DB-1); the Rolls textbook's chapter 9 in `dgca3-rolls-textbook-2023/src.pdf` (HC-8, DG-1);
Wei 2015 methods (GC-5); Litwin-Kumar 2017 methods (MB-6); Altan-Bonnet sections II.A-C, IV, V, VII.A, B, D (IM-4);
Kumaran 2016 box 10 and glossary (DG-5).

## Part 2. Entries

Entries by session f63f1085 (reading successor, group 1: keys and lookup), 2026-12-07, in reading order.

### mushroom-body / dasgupta-2017-supp-caltech

**What it is.** Supplementary materials of Dasgupta, Stevens, Navlakha 2017, "A neural algorithm for a fundamental
computing problem" (Science 358, 793): materials and methods, supplementary text with three lemmas and their proofs,
three figures (captions only in the text). Paper supplement, graduate research level. **Scope:** it is the proof
behind the claim that the fly circuit is a similarity-keeping hash (round 2 had the main text only; lost item
MB-1); the field's task here is that circuit as a hash, so the supplement covers it fully. 733,570 bytes (PDF),
32,991 characters of text; `research-runs/kit-redo-2026-12-07/tree/mushroom-body/dasgupta-2017-supp-caltech/`.
**Read:** whole, every line. Formulas are partly garbled by extraction (Lemma 2's bound, Lemma 3(b)); where a figure
below rests on a garbled line it says so. Figures S1-S3 not seen (captions only).

**S1. The equal-cost rule for comparing with the usual hash** (Materials and Methods, "Fixing the computational
complexity"). Usual locality-sensitive hashing (LSH) computes m = k dense Gaussian projections, each 2d operations.
A fly projection sums about 10 % of the inputs (6 of 50), so 0.1d operations; at equal cost the fly computes m = 20k
projections and then keeps k by winner-take-all. The only extra cost is the sparsifying step. *Sizes:* data sets
SIFT d = 128, GLOVE d = 300, MNIST d = 784, GIST d = 960; 10,000 inputs each, all-against-all for the true
neighbours; every input normalised to the same mean. *Condition:* the comparison is at equal operation count, not
equal memory.

**S2. The definition used** (Supplementary Text, "Formal definition"). h: R^d -> R^m is locality-sensitive if
Pr[h(p) = h(q)] = sim(p, q) in [0, 1]. A second, ordinary hash then puts each m-dimensional tag into a discrete bin
so that a query finds its bin and returns the most similar items in it, in sub-linear time. **The paper studies only
the first function (the tag), not the binning**: "How the tag is subsequently used is the next natural question";
in the animal the tag is used for learning (which cells answer, and changing their synapses onto approach and
avoidance), and "How learning occurs algorithmically using this tag remains an open problem."

**S3. The model of the circuit** (Supplementary Text, "Theoretical analysis"). d = 50 input neurons, m = 2000
Kenyon cells; y = Mx with M an m x d binary matrix, each entry 1 independently with probability p; p = 6/d gives
about 6 inputs per cell, "which matches experimental findings". After the feedback inhibition (APL) only the k
largest y_i keep their values, the rest are zeroed: the tag z. Footnote: in practice a quantising step y = floor(Mx/w).
**Law (Lemma 1):** E Y_j = p(1.x); E Y_j^2 = p(1-p)|x|^2 + p^2(1.x)^2; E|Y - Y'|^2 = m p[(1-p)|x - x'|^2 + p(1.(x - x'))^2].
The second (bias) term vanishes when two inputs have the same total activity, which holds in the fly because every
odour is an exponential distribution of firing rates with the same mean at every concentration; then the projection
keeps squared Euclidean distances **in expectation**. *Depends on:* equal total input across odours (the normalising
step); without it the bias term adds the difference of totals to every distance.

**S4. How many cells are needed for the distance to hold, not only on average** (Lemma 2, Lemma 3, and the two
extreme cases). The spread of |Y|^2 depends on how sparse the input is. If x has one non-zero entry, each Y_j is x_1
with probability p and 0 otherwise; if x is uniform, Y_j/x_o is roughly Poisson. **m = O(d) always suffices and is
also necessary for sparse x; for x close to uniform m = O(1) suffices.** Lemma 2 (bound garbled in the extraction):
by Chebyshev, with probability at least 1 - delta, (1 - eps)E|Y|^2 <= |Y|^2 <= (1 + eps)E|Y|^2 once m exceeds a
constant times (1/(eps^2 delta)) times a term in c = pd and in d|x|_4^4/|x|^4 (the proof gives
var(Y_1^2) <= 5cp|x|_4^4 + 9cp^2|x|^4). The ratio |x|_4^4/|x|^4 lies in [1/d, 1]: 1 for a very sparse x, 1/d for a
uniform one; **for inputs drawn independently from one exponential distribution it is about 6/d** (Lemma 3(a):
E|X|_4^4/(E|X|_2^2)^2 = 6/d). *Condition:* a Chebyshev bound, so the delta dependence is 1/delta, not log(1/delta).
*Cannot:* the guarantee is on the norm of one vector and the distance of one pair; it says nothing about the top-k
step, which the text calls "a simple method for sparsifying ... while preserving the largest and most discriminative
coefficients" with a citation, not a proof.

**S5. How many inputs each cell samples** (Supplementary Text, "Varying the density", Fig. S1). Sampling 1 %, 10 %
and 50 % of the inputs per cell: 1 % sufficed for some data sets "though this is likely more sensitive to noise";
10 % gave the most consistent performance across all data sets; 50 % gave no improvement. **10 % (6 of 50) is
called the best trade between cost and performance.**

**S6. Scaling and the binary form** (Fig. S2, S3 captions and text). On GIST (d = 960) the same trend holds: sparse
binary projections perform like dense Gaussian ones; winner-take-all beats choosing the tag cells at random; a 10d
expansion gives a further gain over the 20k expansion. Binary form: the tag is the set of indices of the top k cells
(1) and 0 elsewhere; against binary LSH (y = sgn(Mx), dense Gaussian M) the fly scheme performed better on all four
data sets.

**S7. Why the sparse wide code and not the inputs themselves** (Discussion). Biologically: learning changes only
active synapses; most input neurons fire for most odours, so learning on the inputs would change the weights of
most other odours and no odour could be told apart. "The only solution is to have non-overlapping KC tags so that
just the synapses associated with one odor can be modified". Algorithmically: random projections give better
guarantees, and in LSH "it is often necessary to build multiple hash tables to boost recall", which needs
randomness to make several independent hash functions.

**S8. When the scheme works best** (Discussion). When each input's feature values have a high-rate tail (Gaussian,
exponential): cells that sample the tail are the least likely to fire at the same rate for another input, and they
form the tag after winner-take-all; the input neurons of the fly produce exactly such an exponential distribution.
*Cannot (implied):* inputs without such a tail are not covered by this statement.

**S9. Winner-take-all with one neuron** (Discussion). One neuron (APL) takes feed-forward excitation from the cells
and gives proportional feedback inhibition "to silence the slowest-firing neurons"; this is said to be more robust
than a threshold that each cell applies (citing Lin and others 2014). In the mouse the analogous sparse tag uses at
least five classes of inhibitory neurons, and how is unclear.

**S10. What the paper leaves open** (Discussion, "Learning and data-dependent hashing"). The scheme is
data-independent: the hash does not learn from data. Learning hashes online from experience, "as opposed to using a
fixed offline database", "remains an important question". Related work: sparse sign-mixed matrices (Kane, Nelson)
give unbiased estimators, unlike this one; Shi and others bound dot products with additive error; "LSH families
themselves have not been based on sparse binary projections" before.

### mushroom-body / connectome-test-2610.09114

**What it is.** Senge 2026, "A Connectome Test of the Fly Hashing Algorithm", arXiv 2610.09114v1 (cs.NE), preprint
by one independent researcher, not peer reviewed (lost item MB-4). Research level. **Scope:** it re-runs the 2017
fly-hash protocol and replaces the random projection with the measured wiring of four complete fly connectomes; the
field's task here is the circuit as a hash and how much of it rests on random wiring, so it fits that part exactly.
470,671 bytes (PDF), 56,397 characters; `.../tree/mushroom-body/connectome-test-2610.09114/`. **Read:** whole,
every line; the text is two-column layout extraction, tables and figure values partly interleaved, figures not seen.
Its pre-registration and supplement are in a code repository it names; not fetched.

**C1. The connectomes as measured** (Background; Methods A; Table V; Fig. 1b, c). About 50 olfactory glomeruli, so an
odour is first a vector of about 50 activities; about 2,000 Kenyon cells per hemisphere, each taking input from a
handful of glomeruli; one inhibitory neuron (APL) feeds back onto all of them "so that only the most strongly driven
few percent fire". In the four connectomes (MaleCNS v1.0, hemibrain v1.2, FlyWire v783, BANC v888; four animals,
seven hemispheres, one male): 49 shared glomeruli; **1,761 to 2,406 Kenyon cells; 5.00 to 6.05 inputs per cell**
(Table V by hemisphere: MaleCNS R 1,886 cells, 5.28; MaleCNS L 1,865, 5.30; hemibrain R 1,761, 6.05; FlyWire R
2,406, 5.00; FlyWire L 2,378, 5.12; BANC R 2,046, 5.03; BANC L 2,089, 5.18). The 2017 model used six uniform inputs
per cell. **Fan-out (how many cells one glomerulus reaches) is strongly skewed**: up to 473 cells for one glomerulus
(DC1, MaleCNS R) against a mean near 195; coefficient of variation 0.47 to 0.57; the profile spans a factor of about
17 and is similar between animals (Spearman 0.73 to 0.95, median 0.86) and between the two sides of one animal
(0.80 to 0.94) (Results F). The rule for building M: every reconstructed connection counts, no synapse threshold.

**C2. The 2017 result holds when re-run** (Results A; Fig. 2; Table I). With random matrices: choosing the tag cells
at random performs like LSH; winner-take-all at m = 20k beats both; m = 10d does better still. **The advantage is
largest at short hash lengths: 3.1x in AP@200 on MNIST at k = 4 (recall 1.7x; 1.7x on odours) and shrinks as k
grows; on odours and GloVe LSH overtakes the fly hash from k about 8-16.** GloVe is near chance at small k for every
method. *Conditions:* 10,000 vectors, 1,000 queries, the true neighbours are the top 2 % by Euclidean distance on
raw features; each vector centred by its own mean; each cell samples 10 % of inputs; 50 trials, matrices and
queries redrawn. The 2017 paper's "mean average precision" has no formula; the convention that reproduces its LSH
baseline (0.159 against 0.160) does not reproduce its fly score (0.365 against 0.448) and ignores misses, so this
paper scores AP@200 (misses count) and recall@200.

**C3. The advantage is per active cell, not per operation** (Results B; Fig. 3; Table II). The 2017 comparison sets
k active cells against k projections; that equates arithmetic only at m = 20k. At m = 10d with about d/10 inputs per
cell the fly costs about d^2 additions against 2kd for LSH, a factor near d/2k (98x on MNIST at k = 4). Over input
dimension (MNIST reduced by PCA): **per active cell the fly hash trails LSH at d = 8, ties at 16 and leads from 32
on (not monotonically); given equal arithmetic, real-valued LSH leads at every d** and on all four data sets, for
random matrices (LSH 0.31-0.81 AP) and for the connectome (its additions buy 98 Gaussian projections on image and
word input, 102 on odours; these beat it on 4 of 4 data sets). The fly/LSH ratio at d = 8 depends on how ties among
cells are broken (random priority 0.07, index order 0.31). Against one-bit sign codes the contest is closer (Table
II, odours, MaleCNS, AP@10): at the primary size k = 92 the fly hash 0.406, sign codes of k bits 0.296 (fly 1.37x),
storage-matched 0.454 (fly 0.90x), operation-matched 0.305 at 102 bits (fly 1.33x); at k = 8: 0.197, 0.019, 0.264,
0.305. So at matched operations the fly trails for small k and leads from k = 32.

**C4. The measured pairing of glomeruli to cells buys nothing for retrieval** (Results C; Table III; Fig. 4; Table V).
Null: binary matrices with the same row and column sums (degree-preserving), sampled by curveball trades (30 per
cell). **Across 168 hemisphere x data set x size combinations the connectome's AP is a median 1.6 % below its null
(interquartile -3.2 % to -0.3 %), negative in 134, below every null draw in 59, above every draw in 2.** Odours,
MaleCNS R, primary k = 92 (5 % of cells): 0.4063 against 0.4148 +- 0.0035, -2.06 % (p = 0.020; 0.100 counting all
five sizes as one family); bootstrap 90 % interval -3.1 % to -0.8 %. All seven hemispheres negative on odours
(-3.1 % to -0.7 %). Over 26 one-factor variations (Table IV) the deficit runs -3.9 % to +0.8 % and depends on how
unmeasured odour responses are treated (imputed: -0.7 % to +0.6 %; all 46 glomeruli with data: 0.0 %). The pairing
is not random by its co-occurrence statistic Q in 6 of 7 hemispheres (z 0.0 to 17.8); the hemibrain's exception
disappears once single-synapse connections are dropped (z = +2.9). Yet "seven hemispheres do not allow a general
statement about structure and retrieval".

**C5. Even fan-out retrieves better; even inputs per cell does not** (Results D; Fig. 5). At the same total number of
connections, making every glomerulus reach the same number of cells raises AP **in all 7 hemispheres, +3.9 % to
+6.4 % averaged over data sets and sizes** (MaleCNS R: +3 % to +17 % on image and word input, interval above zero in
17 of 18; +1 % to +3 % on odours). Making inputs per cell even **lowers** it in all 7 (-4.2 % to -1.1 %), its gains
confined to some small hash sizes. The 2017 six-input construction behaves like the even-fan-out control; the
authors attribute its better retrieval mainly to its even fan-out. Removing the per-vector centring changes the
connectome's AP by -7 % to -5 % at the smallest hash size and at most 2 % at the largest. *Cannot:* "This shows that
more even fan-out would retrieve better at equal cost in this model, not that the skew is a biological cost: it may
serve other ends" (innate valence of food odours, novelty detection, not tested). Structural synapse counts do not
offset the skew: synapses per connection correlate positively with fan-out in 6 of 7 hemispheres (rho -0.13 to
+0.66); fan-out relates only weakly to odour tuning (rho +0.13 to +0.30 with breadth of response).

**C6. Novelty and classification with the same tag** (Results E; Table VI; exploratory). A graded surrogate of the
novelty filter: after storing n items, cell j's output weight w_j = 1 - c_j/n (c_j = stored items that activated
it); novelty of a query = mean w_j over its k active cells ("the binary filter saturates at these sizes"). One
filter per class gives a nearest-neighbour classifier (the class whose filter finds the query least novel). Sizes:
MNIST 6,000 images per trial, 4,000 stored, 2,000 queries, k = 94 (5 % of cells): null novelty AUC 0.741,
ten-class accuracy 0.700; odours 3,000 stored mixtures, 500 familiar and 500 novel queries, k = 92: novelty AUC
0.560. The connectome differs from its null by -0.006, -0.009, -0.003; even fan-out +0.003, +0.010, -0.007; even
inputs -0.015, -0.009, -0.001.

**C7. Limits it states** (Limitations). Four animals, one male; differences mix biology and reconstruction; absolute
values of 2017 not recovered; image and word input compressed to one PCA component per glomerulus and assigned
arbitrarily; the odour deficit depends on unmeasured entries set to zero; **the model is binary and rate-free and
ignores inhibition beyond winner-take-all**. Three pre-registered algorithmic and theory experiments outside this
comparison did not meet their criteria (reported in its repository, not read here).

### dentate-ca3 / oreilly-mcclelland-1994

**What it is.** O'Reilly and McClelland 1994, "Hippocampal conjunctive encoding, storage, and recall: avoiding a
trade-off", Hippocampus 4(6): 661-682; journal paper with analytical (hypergeometric) models; author's copy.
Graduate research level, and the paper the field's course text cites for the trade-off (lost item DG-2). **Scope:**
the field's task is the first stage that keeps keys apart and the second that completes from a part; this paper
computes both, and the price of each against the other, for the feed-forward path from the entorhinal cortex (EC)
through the dentate gyrus (DG) to CA3: it covers that task fully; it does not treat the recurrent completion in CA3
(it cites Treves and Rolls for that). 2,593,129 bytes (PDF), 167,438 characters; `.../tree/dentate-ca3/oreilly-mcclelland-1994/`.
**Read:** whole, every line, from a copy with spacing squeezed; two-column text interleaved; figure axes not
readable, so curve values below come from the text only. Equation bodies (1-3, 6-8, appendix B) are lost in
extraction; their logic is given in the text and is stated here from it.

**O1. The trade-off itself** (Introduction; Abstract). Separation at storage makes similar inputs give distinct
stored patterns; completion at recall needs an overlapping input to bring back the old pattern, not make a new one.
"To the extent that the system takes similar input patterns and separates them, it will form distinct new
memories. However, this will work against the completion process". Recurrent completion in CA3 depends on how close
the probe is to the stored pattern, so the feed-forward path should do as much completion as it can; and maximal
separation is needed "to avoid spurious blending of attractors" in the recurrent path. So the feed-forward path
should do as much of both as possible.

**O2. The model and the sizes it uses** (Hippocampal anatomy; Assumptions; Table 1). Two layers: N_i input units,
k_i of them active; each output unit has F random incoming synapses; output activity a_o set by k-winners-take-all
(kWTA): roughly a constant number k of the units with the most input become active; inhibition acts as a floating
threshold; "k-or-less" if the threshold has a fixed lower bound. Rat figures (text): each DG granule cell receives
about 5,000 synapses; each CA3 cell 3,750-4,500 from the EC (about 2 % of the roughly 200,000 layer II EC
neurons); DG has 4-6 times as many excitatory neurons as other regions (about 1 x 10^6 granule cells) against
about 160,000 pyramidal cells in CA3 and 250,000 in CA1; mossy fibres: each CA3 cell receives only about 52-87 of
them, each much stronger than a perforant-path synapse (exact strength unknown), sparse, focused, topographic; EC
to DG and CA3 strictly feed-forward. **Table 1 ("rat-sized"):** EC a = 6.25 %, N = 200,000; DG a = 0.39 %,
N = 850,000, F_EC = 4,006; CA3 a = 2.42 %, N = 160,000, F_EC = 4,003, F_DG = 64. The DG activity is an estimate
(personal communication). Fan-ins are tuned to hit the activity level despite integer thresholds. Fig. 2: DG far
sparser than all other regions; CA3 and CA1 less active than EC and subiculum. Ordered (Gaussian, sigma .25 of a
half-width) rather than random connectivity "does not affect our results significantly" (footnote).

**O3. Separation, the law** (Pattern separation; Hypergeometric model; Figs. 4, 5, 7). The probability that an
output unit gets H_a hits (active inputs among its F) is hypergeometric in (k_i, F, N_i). The kWTA threshold H_a*
is found by summing the upper tail from the largest possible number of hits until the sum reaches a_o. Output
overlap for pattern B overlapping A by Omega_i is the conditional probability that a unit active for A is active
for B (four regions of the input space, appendix A). Why it separates: the units active for both come from the tail
of A's hit distribution; as overlap grows, the distribution of B's hits shifts its mean roughly in proportion and
narrows; the threshold sits in its concave tail, so the area above threshold grows less than the mean: **output
overlap falls below input overlap ("sublinear")**. *Sizes:* the critical parameters are the output activity (how far
into the tail the threshold sits) and the shape of the hit distribution; **sparser output separates more** (Fig. 8:
DG > CA3 > EC). *Fan-in hardly matters*: small F separates worse, 4,000 and 20,000 differ little; "once the
'sample' is sufficiently large, increasing it more yields decreasing returns" (Fig. 9; F = 57 chosen to land at
2.4 %). *Condition:* the absolute amounts are not the point, because input overlap in the rat's EC is unknown; the
comparisons between parameter settings are.

**O4. Separation compounds over stages; completion does not** (Multiple stages; Abstract). Each DG-like stage
separates; **90 % input overlap would become 50 %, 8 %, 0.45 %, ... 0.2 % over succeeding DG-like layers** (text,
figures as extracted). Two stages (EC to DG to CA3) are argued to be "a reasonable cost/performance tradeoff".
Completion does **not** compound: under kWTA a partially completed first layer yields a *full-size* pattern of which
only part matches; the rest are units not in the original, i.e. noise; the second layer then separates that noisy
pattern, so its overlap falls ("the negative impact of multiple stages of processing on pattern completion may be
the key to understanding why the hippocampus has direct inputs from the EC").

**O5. Variance, not strength, carries the separation of the second stage** (The strength of DG inputs; Many and weak
vs. few and strong; Figs. 10, 11). The mean hits from the EC (6.25 % on 4,006 weights: about 244) exceed those from
the DG (0.4 % on 64 weights: about 0.23) by over 1,000 times; mossy fibres are probably tens of times stronger, not
thousands. Yet **when two hit distributions are summed, the one with the larger variance dominates the upper tail,
whatever its mean**. At 0.25 input overlap the SD of DG hits is 0.76, of EC hits 15; a mossy strength M of about 20
equalises the variances. **M = 10 already affects separation; M above about 15 compounds separation (CA3 more
separated than DG); M = 50 equals the mossy-only system.** Mean hits about F a_I; sigma proportional to M sqrt(F a_I
(1 - a_I)) (eq. 4, garbled); mean mu = M F a_I (eq. 5). For a fixed sigma, small F and big M give less mean input:
at 0.25 overlap F = 64, M = 10: sigma 7.6, mu 7.0; F = 4,000, M = 2: sigma 8.0, mu 32. The skew of a small-N hit
distribution raises its variance with overlap (0.48 at baseline; 0.76 and 0.81 at overlaps .25 and .5; down to .53
at .9), so the mossy path's relative weight nearly doubles up to overlap .5. *Why not simply make CA3 as sparse as
DG:* with about 10,000 recurrent synapses per CA3 cell, 0.4 % activity gives only about 40 active recurrent inputs
against about 250 from the EC; at 2.5 % the recurrents deliver about 250, level with the feed-forward input.

**O6. Completion and the effect of learning** (Pattern completion; Completion and the effects of learning; Figs.
12-14). A noisy cue is the separation case: **a noisy cue with 90 % signal and 10 % noise gives less than 50 % output
overlap with the original.** A partial cue (a subset, with a k-or-less input layer) can instead engage completion.
Without learning, completion looks like separation plus a constant offset. Weight-increase-only learning (WI, like
associative LTP: an active output unit raises its weights from the inputs active with it; hits from the overlapping
region multiplied by 1 + L_rate): completion rises with the learning rate and is substantial at small rates, **but
separation erodes as the rate rises**; on the trade-off plot gains in completion are "completely offset by losses
in pattern separation" (rates 0 and .1 on the plot; .2, .3, .4, .8 off its scale). The DG's lower activity
separates better but **completes worse, and its overall trade-off is worse than CA3's: "lower activity levels impair
completion more than they enhance separation"**; a higher rate needed for the DG causes more interference with
stored patterns. Reference points of the plot: 0.5625 overlap for separation, 0.25 partial cue for completion
(chosen to differentiate, not for realism).

**O7. Increase-and-decrease learning sets a threshold between separating and completing** (Increase and decrease
learning; Fig. 15). WID: also multiply the hits from inputs *inactive* in A by 1 - L_rate (heterosynaptic LTD).
Below about 50 % input overlap (most hits from the unique region) a unit active for A becomes less likely for B
(separation); above it, more likely (completion). **With equal rates for increase and decrease the switch sits near
50 % input overlap; unequal rates move it up or down.** WID keeps the DG's separation advantage at low rates with
comparable completion. *Depends on:* heterosynaptic LTD, "still the subject of some debate". *Cannot (as is):*
repeated many times with sparse activity, all weights would go to zero because decreases far outnumber increases;
the remedies named (exponentially shrinking steps near the bounds, a lower bound above zero) "remain to be
thoroughly explored" (Discussion).

**O8. Direct versus two-stage input, and the learning rate it costs** (Fig. 16). Mossy strengths 0, 15, 25, 50 and
mossy-only, under WID: the mossy-only (purely two-stage) system gives the best trade-off, because once overlap
exceeds 50 % after the DG the second stage completes. **But it needs a far larger learning rate: on the chosen
trade-off line, from about .1 for M = 0 to about 2.6 for mossy-only.** Larger rates change more weights and cause
more interference with stored memories, so an intermediate M (for example 15) may be the better trade once
interference is counted.

**O9. Hybrids: let the DG work at storage and not at recall** (Hybrid systems; Figs. 17, 18; Implications of MSEPO).
MSEPO ("mossy for separation only"): with strong inhibition and spiking thresholds, a partial EC cue may fail to
drive DG cells, so recall runs on the direct path alone and storage on both. FM ("fixed mossy"): mossy weights not
learned. **FMSEPO gives the best trade-off; MSEPO reaches maximal separation and completion at learning rate .2
against .3 for mossy-only.** Fig. 18: for a 25 % cue a threshold above the kWTA level gives a clearer but weaker
signal (the proportion of signal keeps rising); for a 90 % cue the proportion of signal is near maximal at the kWTA
threshold. MSEPO requires the mossy input to be only a modest part of the active CA3 cells' input, so that learning
on the direct path can make up for its absence at recall: the mossy path "selecting a random sample from the
population of CA3 neurons that is strongly excited by the perforant path input".

**O10. A focused mossy projection does no harm** (The consequences of a focused mossy fiber pathway; Fig. 19). Each
CA3 cell seeing 64 inputs from a sub-space of about 2,000 DG units (about 0.2 % of the DG) gives nearly the same
distributions as sampling the whole DG: as long as the sub-space is large (above about 1,000), the proportion of
active units, not the size of the pool, sets the probabilities. With 2,000 DG units only about eight are active, so
the SD of the overlap seen rises from .00742 (whole DG, 3,400 active) to .153; convolved through the separation
curve, the expected-value computation underestimates CA3 overlap "only by a small amount".

**O11. What the paper says it cannot claim** (Discussion). No comparison with recordings: the needed simultaneous
EC, DG and CA3 pattern data did not exist; the model rests on two assumptions only (activity regulation by
inhibition; diffuse random connectivity). Parameters found *not* to matter: fan-in size and the focus of the mossy
path. LTD is judged "very important", the other two hybrids plausible but less critical. The DG probably is not
totally silent at recall (perforant-path LTP to the DG is easily induced, which would be puzzling if the DG only
separated); a relatively fixed DG threshold would let the cells active at recall be very likely ones from storage.
"if it is doing what we think it is, then it is well designed to do so."

### dentate-ca3 / scholarpedia-hopfield (section 8 only)

**What it is.** Scholarpedia article "Hopfield network", section 8 "Dense Associative Memory or Modern Hopfield
Network" (8.1-8.5), the part the round-2 helper cut (lost item DG-4); reviewed encyclopedia, graduate level, CC
BY-NC-SA 3.0. **Scope:** the capacity law of completion memories, which the field's second stage needs. 79,248
bytes (HTML), 40,720 characters; `.../tree/dentate-ca3/scholarpedia-hopfield/`. **Read:** section 8 whole (text
lines 239-417); sections 1-7 were read in round 2.

**H1. Capacity of the classical and the dense memory** (8, 8.1). Classical networks (quadratic energy) "suffer from
a small memory storage capacity, which scales linearly with the number of input features". Dense memories use
E = -sum_mu F(sum_i xi_mu,i V_i) with F growing fast; update: each neuron takes the state of lower energy given the
rest; F(x) = x^2 gives back the classical network. **Error-free capacity for random binary patterns: for F = x^n,
N_mem max about N_f^(n-1) / (2(2n-3)!! ln N_f); for F = e^x, about 2^(N_f/2)** (exponential). "The network still
requires a sufficient number of hidden neurons." Key idea: an energy "more sharply peaked around the stored
memories".
**H2. Two-layer form and convergence** (8.2-8.4). Feature neurons and memory (hidden) neurons with symmetric weights
xi, no connections within a layer; activations defined as derivatives of Lagrangians; the energy (a Legendre
transform plus the coupling term) never increases if the Lagrangians' Hessians are positive semi-definite, and
with a lower bound the dynamics reach a fixed point. With hidden neurons much faster than feature neurons the
theory reduces to feature neurons only; with a log-sum-exp Lagrangian one update step "is the attention mechanism".
The classical continuous network is the limit with a quadratic hidden Lagrangian (T_ij = sum_mu xi_mu,i xi_mu,j).
**H3. Layered form** (8.5). Layers with feed-forward weights equal to feedback weights, no lateral or skip
connections; a global energy exists under the same conditions, so the layered network is an attractor network;
top-down signals help lower layers decide.

### dentate-ca3 / krotov-hopfield-2016

**What it is.** Krotov and Hopfield 2016, "Dense associative memory for pattern recognition", NIPS 2016, arXiv
1606.01164v2; research paper with two appendices. Graduate research level. **Scope:** the capacity of completion
from a partial cue as a function of the sharpness of the energy, and the feature/prototype regimes; the field's
second stage needs exactly this. 957,157 bytes (PDF), 61,074 characters; `.../tree/dentate-ca3/krotov-hopfield-2016/`.
**Read:** whole except the reference list; formulas partly garbled, restated below from the text and the Scholarpedia
section.

**K1. Why the classical memory fails, and the cure** (section 2). Classical: E = -1/2 sum sigma_i T_ij sigma_j,
T_ij = sum_mu xi_i^mu xi_j^mu; **capacity for random memories about 0.14N; storing more makes neighbouring
memories merge into a ground state "which has nothing to do with any of the stored memories"**; removing second-
order correlations between memories raises it to N. Cause: several memories contribute energy of the same order;
"the energy decreases too slowly as the pattern approaches a memory". Cure: E = -sum_mu F(xi^mu . sigma), F = x^n or
the rectified x^n.
**K2. The capacity law** (section 2, eqs. 5, 6). Energy gap of a flipped bit: mean about 2nN^(n-1); noise variance
alpha_n (K - 1) N^(n-1), alpha_n = 4n^2 (2n-3)!!. Requiring the single-bit error below a small value (0.5 %) gives
K_max = alpha_n N^(n-1) (n = 2 gives 0.14N); **for perfect recovery (error < 1/N): K_max about N^(n-1) /
(2(2n-3)!! ln N)**. *Conditions:* random patterns, large N and K, Gaussian noise; correlated patterns may differ
"however it still rapidly increases with increase of n" (section 6). *Checked by simulation* (Appendix B): N = 100,
K = 2,000: error-free capacity by eq. 6 is 11 (n = 2), 360 (n = 3), 7,240 (n = 4); n = 2 and 3 fail to recover,
n = 4 peaks sharply at perfect recovery, n >= 5 all 10,000 starts converge to a memory; for n = 3 the measured K_1/2
over 50 <= N <= 200 follows eq. 6 (rectified slightly above).
**K3. Sharpness sets features against prototypes** (section 4, Fig. 2). Small n: many memories contribute about
equally; each memory is a feature used by several classes (most vote for 3-5 classes). Large n: one memory dominates
(n = 30: over 40 % of memories vote for one class; in more than 8,000 of 10,000 test images no other memory comes
within 0.9 of the largest contribution). "Optimal computation occurs in the intermediate range." Sizes (MNIST, 784
visible and 10 class neurons, K = 2,000 memories, one update of the class neurons): test error n = 2 about 1.6 %,
n = 3 below 1.6 % in all samples; the 2 % threshold first reached at 179-312 epochs (n = 2) and 158-262 (n = 3);
figure samples 1.51 %, 1.44 %, 1.61 %, 1.80 % for n = 2, 3, 20, 30 (as extracted). XOR (section 3): three units, four
memories (K > N) solved for odd n >= 3 (rectified: n >= 2), impossible for n = 1, 2.
**K4. One update of the dense memory is a one-hidden-layer network** (section 5). With the class neurons started at
-epsilon and epsilon small, c = g(beta sum_mu xi^mu_alpha f(xi^mu . v)) with f = F': energy power n corresponds to an
activation of power n - 1 (ReLU is n = 2; tanh and logistic n = 1). Valid when labels hold far less information
than the data. *Cannot:* the one-step form equals full recall only if each stored pattern has a basin of at least
one flipped neuron, i.e. within eq. 6's capacity (section 6).

Entries by the second reading successor (session name redo-read-tree-2, Fable, high), 2026-12-08, in reading order:
the rest of group 1 (grid cells), then group 2 (hippocampus and cortex, the immune repertoire, chromatin).

### grid-cells / sreenivasan-fiete-2011-SI

**What it is.** Supporting information of Sreenivasan and Fiete 2011, "Grid cells generate an analog error-correcting
code for singularly precise neural computation" (Nature Neuroscience, doi 10.1038/nn.2901): thirteen sections, nine
figures, 25 pages. Paper supplement, graduate research level. **Scope:** the derivations behind the round-2 file's
G10 and G11 (how much finer the code is than a classical one, how far apart valid codes lie, the read-out loop and
what it costs); round 2 had the main text only (lost item GC-5). 931,406 bytes (PDF), 91,186 characters;
`research-runs/kit-redo-2026-12-07/tree/grid-cells/sreenivasan-fiete-2011-SI/`. **Read:** whole, every line, the
reference list included. The Greek symbols are lost in the text layer (period, phase, widths, rate); the formulas
below are restated from the prose and from what remains of each line, and a formula that could not be restored with
confidence is marked "as extracted". Figures not seen: captions and axis labels only.

Its terms: **GPC** = the grid population code: N networks, M neurons each, each network holding one phase (the
location modulo that network's period); **CPC** = the classical population code: one network of N x M neurons with
single-peaked tuning curves over the whole range; **R_l** = the "legitimate" range, the part of the range actually
used; **R** = the full range over which the phases name a location uniquely.

**SF1. Why near-exact error removal matters when an estimate is updated step by step** (section 1, Fig. S1). Twenty
rounds of: add noise, decode, add noise to the decoded value. After 20 rounds the CPC images "are badly degraded",
the GPC image is "close to the original". *Sizes:* each pixel a variable with legitimate range 0-255 (R_l = 256);
GPC N = 18 periods (10, 14, ..., 78 units), M = 50 neurons each, phase-noise SD 0.1 of a period; CPC with N x M
neurons, the same R_l, phase-noise SD 0.1/N. *Law stated:* "the importance of near-exact error removal for
iterative or recursive noisy computation".

**SF2. The gain does not come from the shape of the tuning curve** (section 2, Fig. S2). A Gaussian curve on the
wrapped phase and a circular normal curve are identical as the width goes to 0 and "already nearly
indistinguishable" at width 0.1 of a period; numerical results show "no qualitative difference". "the exponentially
strong error correction of the grid code comes not from the tuning curve shape around the preferred firing
locations, but from the fact that the preferred locations are periodic."

**SF3. One network's phase and its firing-rate vector are equivalent** (section 3, Fig. S3). The distance between two
rate vectors of one network is a monotonic function of the distance between their phases over [0, 0.5] (a ratio of
Bessel functions, eq. 4; plotted for width 0.1): one-to-one and onto, so an analysis on phases and one on rates
give "similar results". This is the sense in which the noisy phase is a sufficient statistic.

**SF4. Fisher information of the grid code against the classical code** (section 4, eqs. 12-29). *Assumptions:* each
neuron's response independent given the location (Poisson); M large; one time step of integration; tuning separable
over D dimensions; all periods of similar size. *Law:* J_GPC is proportional to N M / (width^2 x period^2);
J_CPC to N M / (width^2 x R_l^2) (eqs. 13, 16). (a) Equal tuning widths: **J_GPC / J_CPC = (R_l / period)^2** (eq.
17). The grid code's full range is R = about period x (1/Delta)^N, Delta the phase uncertainty of one network, which
"scales as M^(-1/2D)"; so R_l can be set far above the period and far below R at the same neuron number. With
R_l = period x (1/Delta)^(kN), 1/N < k < 1: **J ratio = (1/Delta)^(2kN)** (eq. 18): exponential in the number of
networks. (b) The error actually reached is worse than that bound: "Some of the potential for local coding
precision is given away for global error-correction"; only N_l = about kN of the N periods cut the local variance,
so the root-mean-squared error ratio is Delta^(kN) x sqrt(N / N_l) (eq. 21); independent of D at equal widths. In the
main paper's Fig. 1, k is about 1/2. (c) CPC curves narrowed in step with its N-fold larger network: the ratio keeps
its exponential term and gains only an algebraic factor in N and D (eqs. 24, 25; as extracted). (d) A single-peaked
code with several field widths (N networks whose widths span about a decade, as place fields do along the long axis
of the hippocampus) has the 1/R_l^2 dependence of the CPC; for D = 2 its ratio to the GPC equals eq. 17 "regardless
of the field widths": **"multi-scale unimodal representations are not in the same performance class as the GPC"**
(4.3.3). *Depends on:* R_l far above the period: if R_l is about the period or less, the GPC "turns into sets of
unimodal tuning curves with slightly different scales" with about the CPC's information; "the exponential advantage
of the GPC holds strictly for R_l >> period". *Why it works* (4.5): each network packs exponentially many peaks into
R_l where the CPC has one peak that grows exponentially wide; but many peaks alone do not suffice, "because of a
lack of identifiability: it is not possible to discriminate between different periods of the periodic response"; a
monotonic curve added for identity has "very low resolution over the large range"; several different periods give
identity and resolution together. The gains "are not due to sparse or dense coding considerations" (4.4).

**SF5. The best read-out without prior knowledge** (section 5). Maximum likelihood over the locations of R_l (eq.
30); used for the main paper's Figs. 1 and 3.

**SF6. The network read-out approximates maximum likelihood** (section 6, eqs. 31-37). A read-out cell with preferred
location x_i sums its grid-cell inputs through weights formed by Hebbian pairing during visits; its drive reduces
to the sum over networks of cos 2 pi (stored phase at x_i minus current phase); the most active cell is the
location maximising the log of the likelihood. *Assumes:* equal area under every read-out field; narrow read-out
fields; Gaussian phase noise, independent per network, small variance. *Cannot:* resolve below "half the spacing
between the discrete place cell centers".

**SF7. How far apart the valid codes lie, against the number of networks** (section 7, eqs. 38-41). The coding space
is the N-dimensional unit cube of phases with wrap-around; the locations of [0, R_l) trace parallel line segments
along the cube's diagonal (periods about equal). Mean segment length sqrt(N)/2, so the number of segments is
Q = 2 R_l / (period x sqrt(N)) (eq. 38). The segments pierce the hyperplane through the cube's centre perpendicular
to the diagonal, whose volume tends to sqrt(6/pi), "independent of N" (eq. 41, by Eulerian numbers and again by the
central limit theorem). **If** the piercing points are "well-spaced" (the centres of a good sphere packing, balls
filling about 0.8 of that volume, eq. 39), the ball radius follows from the volume of an (N-1)-ball and **d_min = 2
R_ball scales as sqrt(N)**. *Condition:* the good spacing is an assumption ("We will assume"), not derived. The
correctable error is half of it: a total error amplitude past d_min/2 gives a wrong read-out (section 11).

**SF8. Where the loop sits in the animal** (section 8, Fig. S4). The entorhinal cortex integrates movement in the
code, with noise; CA3 "contributes contextual priors"; CA1 "performs inference on both its inputs through
competitive dynamics, then corrects" the entorhinal phases.

**SF9. The read-out counted as a cost** (section 9.1, eqs. 42-48). Give the classical code every neuron: N M + N_r,
N_r the read-out cells. With its tuning optimally narrowed, **error_GPC / error_CPC = about period x (N M + N_r) /
(R_l x M)** (eq. 46, restated; it reproduces the text's three figures). The read-out is unary, N_r = R_l / h (h the
spacing of read-out centres), so at a fixed information rate (R_l growing as e^(rate x N)) and N large the ratio
tends to **period / (M h)** (eq. 48): "the GPC does not now display an exponential advantage"; it stays better "If
the number of neurons in each GPC network exceeds the inverse spacing of readout cell centers (in units of the
typical grid period)". *Sizes:* R_l = 300 m, periods 30 to 74 cm, N = 12 ("reasonable approximations ... in actual
rats"), 3,000 read-out cells at 10 cm; with M = 50 (used only because weight matrices past 3,000 x 3,000 would not
fit the computers) the ratio is about 1/10; with M = 1,000-10,000 ("plausible estimates") about 1/40 to 1/50; not
counting the read-out (main paper eq. 7) about 1/100.

**SF10. The read-out does more than decode, for either code** (section 9.2, Fig. S5). Priors cannot sit in the
integrating stage: "Path integrators must be free of location biases", their dynamics "translationally invariant to
location"; so "any location-biasing priors must be implemented in a separate stage". A read-out of N_r cells that
applies a direction-and-continuity prior (favouring cells within 10 cm ahead of the last winner; 10 cm = 50 cm/s x
0.2 s) helps the classical code more than adding N_r cells to it. *Sizes:* slope of squared error against distance
travelled 11.67 for the enlarged CPC without prior (2,000 neurons), 4.17 for the CPC with prior, 0.333 for the GPC
with prior ("more than a 10-fold advantage"); 300 cm trajectories, 100 trials, R_l = 1,000 cm, periods 10 cm rising
by 4 cm, N = 10, N_r = 1,000, phase-noise SD 0.165 per network per 200 ms step, mean speed 25 cm/s (the caption
gives M = 1,000 and also "N M = 1000": inconsistent as printed). From this the text argues the read-out is "a common
cost to both" and the advantage "remains exponential". *Cannot (stated):* the unary read-out "is not guaranteed to be
a unique or optimal decoder ... it is likely not the optimal decoder in terms of number of neurons used"; a sparse
combinatorial read-out "if it exists, would require far fewer neurons"; "It largely remains to be shown whether and
how such a readout would work".

**SF11. Read-out cells with several fields** (section 10, Fig. S6). Each 10 cm bin of R_l = 1,500 cm gets K = 4
read-out cells drawn with replacement from 3,000; in one sample 549 cells had at least one field, at most 3 (inset
counts 497, 47, 4 as extracted). The top K cells win. With the same 12 networks the loop was "significantly worse",
"attributable to the decline in the uniqueness of the ensemble code". Restored by **N = 15 instead of 12**, periods
8 cm apart from 30 cm, and correction every 500 ms instead of 200 ms: median error 28 cm after 900 cm (1,000
trajectories), "comparable" to dedicated cells; the classical code's curve ends near 2,500 cm (figure label).
"error-correction is nevertheless possible ... albeit at the cost of requiring more grid cell networks".

**SF12. Sparse read-out cells give partial correction and then none** (section 11, Fig. S7). A read-out cell fires
only above a threshold (95 % of its peak drive); with no cell above it "there is no readout, and the grid cell
activity is allowed to evolve without feedback correction". *Sizes:* R_l = 3,000 cm, phase-noise SD 0.033 per 200 ms
step, top speed 50 cm/s, 100 trajectories, read-out centres every 10, 20 or 50 cm. "the fidelity of integration
decreases as readout cell density decreases"; at 50 cm the phases "have completely decohered" (off by about half a
period) before the first read-out field is met, and "Subsequent readouts are almost always wrong because the total
error amplitude has exceeded d_min/2". A continuity prior of radius 10 cm does not help at 20 or 50 cm: the ball is
smaller than the spacing, so it forces the same cell again, "causing a rounding error". A prior that spreads and
fades: at starting amplitudes 0.07-0.7 the drive falls below threshold "within a few time steps"; above 0.7 it forces
the next cell in the direction of travel and rounding errors accumulate. Not done: using the winner's graded rate to
place the animal inside its field.

**SF13. The loop tolerates imperfect weights** (section 12, Fig. S8). 5 % of the forward and 5 % of the return
weights deleted, every other weight perturbed by Gaussian noise of SD 2 % of its value: median error 34 cm after
900 cm (100 trajectories, phase-noise SD 0.165 per step), "virtually identical" to the unperturbed loop; the
classical code's curve ends near 7,800 cm (figure label). *Reasons given:* many grid cells converge on each read-out
cell (averaging); a reset grid network "takes on an attractor state closest to the reset".

**SF14. Two dimensions** (section 13, Fig. S9). Analytically the advantage "does not depend on dimension" (SF4).
Numerically only a 300 x 300 cm arena could be run ("explosion in the size of the neural and weight vectors"), and
"Because the range R_l is substantially reduced, the relative advantage ... is smaller". *Sizes:* 32 x 32 neurons
per network; N = 9 or 5; periods from 30 cm in 4 cm steps; phase-noise SD 0.039 per component per 200 ms step (the
drift of a continuous attractor model of 32 x 32 Poisson neurons, their reference 15); 900 read-out cells; animal
stationary for 36 s; 100 trials. N = 9: every read-out correct for the whole 36 s; without correction the drift
reaches 131 cm; the single-population code about 31 cm. **N = 5: the loop without a prior is worse than the
classical code**; with a local continuity prior "essentially perfect".

### hippocampus-cortex / olafsdottir-2018

**What it is.** Olafsdottir, Bush, Barry 2018, "The Role of Hippocampal Replay in Memory and Planning", Current
Biology 28, R37-R50; review, CC BY; research-review level (lost item HC-7). **Scope:** his note's "replays some of
those traces ... and drops the rest ... what was surprising or rewarded": the review covers what replay is, how it
is detected, what biases its content and its two proposed uses, so it covers the selection question as far as the
field has it; it does not treat what becomes of traces that are not replayed. 240,059 bytes, 89,880 characters;
`.../tree/hippocampus-cortex/olafsdottir-2018/`. **Read:** the main text from the summary to the first two
sentences of the Conclusions, Box 1 and the five figure captions included (3c86c40b); the rest of the Conclusions
read by reader 4 (2026-12-08), so the main text is whole (OB11). The reference list (about 160 items) not read.
Figures not seen.

**OB1. Replay, and its sizes** (Reactivation of Past Place Cell Sequences). During sleep and quiet wakefulness the
CA1 field potential shows sharp wave ripples: "short bouts (40-120 ms) of high frequency (140-250 Hz) oscillations";
CA1 cell activity rises sharply in them. Cells active in recent exploration "are most likely to be reactivated"
in the sleep that follows; cell pairs correlated during exploration are correlated in sleep after it and not in
sleep before it (50-100 place cells recorded per session). The order of firing is kept: "replay". *Sizes:* an event
lasts 100-300 ms, "a ~20 times increase in speed over the actual experience"; in REM sleep replay runs "at a more
natural speed". Not found in recordings made before the animal met the environment.

**OB2. How an event is counted as replay** (Box 1, Fig. 2). Three steps: candidate events (the 140-250 Hz ripple
band, or multi-unit firing more than three standard deviations above the mean for 40-500 ms); decoding (about 10 ms
windows, Bayes' formula with a uniform prior, Poisson firing, rate maps from running: a matrix of probability of
position against time); a constant-speed line fitted to that matrix, its goodness of fit ranked against more than
100 shuffles. *Limits stated:* different shuffles "make different assumptions about what constitutes a valid null
hypothesis"; shuffling spikes between cells "is likely to result in an overly liberal criterion"; one remedy is to
accept only events that pass several shuffles. Nearly all studies use tracks, which reduce experience "to a limited
number of place cell sequences".

**OB3. The forms** (Fig. 3). Offline (sleep, rest) and online (pauses while eating, grooming, at decision points);
both occur while the animal is still and theta is absent. Forward or reverse (the reverse sequences "are never
observed during normal exploration", because place cells on a track are directional). Local or remote: replay can
show paths far from the animal, or "enclosures entirely separate from the current one", met earlier that session or
on earlier days. In larger environments the replayed paths are longer.

**OB4. What is replayed more: the evidence on selection** (Replay as Systems Consolidation; Future Directions). "it
might be expected that novel, recent, and salient experiences are preferentially reactivated: this appears to be
the case." Novel environments more than familiar ones, reverse replay especially; "most pronounced on the first day
of exposure ... and diminished on subsequent days". Ripples and their activity "occurred more commonly after rats
made a correct turn and were rewarded, as opposed to after unrewarded incorrect turns". The number of goal-location
reactivations predicted later performance ("a causal relationship was not established"); interrupting ripples
slowed learning. Sounds played in sleep bias replay towards the places where they were heard. Dopamine: releasing
it during a novel environment gives "stronger CA1 reactivations of that environment during rest" and better
retention; reward-area neurons fire more during ripples in a task "but not during sleep"; "it is not known whether
dopamine directly modulates the occurrence of replay". **Against a simple rule:** replay also favoured "portions of
the maze that were not currently in use and which had not been recently visited", and paths the animal was trained
to avoid, replayed before it turned away. *Cannot (stated):* "the mechanism controlling which precise sequence of
place cells is replayed is also unknown." No count of traces replayed against traces not replayed is given, and
nothing on what becomes of the latter.

**OB5. Consolidation as the field now states it** (Replay as Systems Consolidation). One-shot learning leaves the
hippocampal store "prone to catastrophic interference"; hence consolidation. The standard model is complicated by:
changes inside the hippocampus itself; doubt "whether memory traces ever become fully independent of the
hippocampus"; a time scale "of decades in humans"; a rate that "has been shown to depend on the amount of related
prior knowledge"; and compression "by extracting the principal statistical features from multiple unique
experiences". So: "an active process by which new memory traces are selected and incorporated into the existing
corpus of knowledge at variable rates and with differential success according to their content".

**OB6. The cortex takes part, not always second** (same section; Fig. 4). Visual cortex replays the same paths at
the same time, sometimes "with no hippocampal contribution"; deep layers of the medial entorhinal cortex lag CA1
"by around 10 ms"; its superficial layers replay "without coordinated activity in the hippocampus". Ripples couple
to cortical delta waves (0.1-4 Hz) and spindles (10-20 Hz); stronger coupling went with recall; when encoding was
cut short, stimulating the cortex at each ripple "rescued" the memory. Reward delivered in sleep whenever one place
cell fired made the animal spend more time in that cell's field afterwards.

**OB7. Four caveats on the consolidation reading** (same section). Most findings on novelty, recency and salience
were made in awake animals; disrupting ripples may disrupt the state, not replay; replay may only stabilise traces
inside the hippocampus; and "preplay" (sequences before any experience) is reported and disputed, "a weaker
phenomenon than replay".

**OB8. Replay in planning** (Replay as Planning; Fig. 5). Forward replay before movement, reverse at reward (no
longer "clear cut"); in open-field search for a hidden goal replay ran in the direction about to be taken, not
shown to be the exact path; replay can join parts met separately and show a part "seen but not experienced".
Interrupting ripples at decision points impaired choices; at other points it did not.

**OB9. The switch the authors propose** (Replay as Planning, last paragraphs). The use of replay follows
engagement: on arriving at or leaving a decision point it is forward, local, task-focused, and precedes correct
choices; when the animal lingers it becomes forward and reverse, "distributed across the apparatus": "suggestive of
consolidation". "'Offline replay' ... is likely to consist almost entirely of consolidative replay. 'Online
replay' ... will be mixed". A hypothesis; "specific mechanisms are still lacking" (Future Directions).

**OB10. Outside rodents** (Replay in Human and Non-human Primates). Ripples near 100 Hz, about 50 ms, locked to slow
waves; reactivation in reverse order during a 30-second planning period (MEG); reactivation frequency at rest
correlates with later memory. "none of these studies provide direct evidence for hippocampal replay."

**OB11. The open questions the review ends on** (Conclusions, last lines; read by reader 4). "Current evidence
suggests that replay is used to selectively strengthen newly acquired memories for retention and guide adaptive
decisions during active behaviour." Open: whether replay mediates "the maturation of cortical memories, stabilise[s]
newly formed hippocampal cell assemblies, or instigate[s] changes in both regions"; and "Is the content of replay
prescribed or can it adapt to changing demands, dictated by current tasks and behavioural state?" The paragraph
before (Future Directions, its end) names the tools expected to settle them: two-photon imaging of hundreds of cells
across days, optical detection of replayed sequences, and optogenetic perturbation or generation of chosen sequences,
which "would likely require a control system triggered by the rapid decoding of replay trajectories". No sizes.

### hippocampus-cortex / sutton-barto-cmu (chapters 14 and 15, by sections)

**What it is.** Sutton and Barto, "Reinforcement Learning: An Introduction", second edition (2018), the final
edition from a university course copy: chapter 14 "Psychology", sections 14.5 and 14.6; chapter 15 "Neuroscience",
sections 15.2 to 15.6 and 15.11. Textbook, upper course level (lost item HC-6). **Scope:** wider than "replay by
utility": the textbook's account of what signals surprise about reward and of how a stored model of the world is
used; it has no section on how sleep replay selects (15.11 mentions the hippocampus's forward sweeps only).
`.../tree/hippocampus-cortex/sutton-barto-cmu/` (`text-ch14.txt` 120,415 characters, `text-ch15.txt` 147,686).
**Read:** the eight sections named, every line. Not read: 14.1-14.4, 14.7, 15.1, 15.7-15.10, 15.12, 15.13, the
remarks at the chapter ends; chapter 8 beyond what round 2 read (8.5-8.13 still unread). Formula symbols partly
lost.

**SB1. A cognitive map is a learned model with two parts** (14.5). A state-transition part and a reward part;
planning is "any process that computes a policy from such a model". It is learned without reward (latent learning:
rats left unrewarded in a maze "rapidly caught up" once food appeared), from examples state-next state,
state-action-next state, state-reward: "forms of supervised learning".

**SB2. Habit against goal-directed control, and the shift between them** (14.6). A model-free learner changes what it
does in a state only by going there and acting, "possibly many times". For a model-based one "A change in its
model automatically (through planning) changes its policy". *Sizes:* after food was made aversive away from the
lever, rats pressed less "right from the start" of testing (1981); with 100 rewarded presses of training the
devaluation "strongly decreased" pressing, with 500 it "had little effect" (1982). *Arbitration (Daw, Niv, Dayan
2005):* each process proposes an action; the one "judged to be the more trustworthy" by confidence measures acts.
Early the planner is the more trustworthy "because it chains together short-term predictions which can become
accurate with less experience"; later the model-free process, "because planning is prone to making mistakes due to
model inaccuracies and short-cuts ... such as various forms of 'tree-pruning'".

**SB3. The signals, kept apart** (15.2). Reward signal; reinforcement signal ("to direct the changes a learning
algorithm makes"); value; prediction error. The TD error: reward plus the (discounted) value of the new state minus
the value of the old. "it is unlikely that a unitary master reward signal ... exists in an animal's brain".

**SB4. The reward prediction error hypothesis** (15.3). The phasic activity of dopamine neurons delivers "an error
between an old and a new estimate of expected future reward". Four parallels with the TD error: a response only to
an unpredicted reward; cues come to give the response as they gain predictive value; the response moves to the
earliest reliable cue and leaves later ones; firing drops below baseline when a predicted reward is omitted.
*Depends on:* a baseline rate (errors can be negative, rates cannot) and a representation with a distinct internal
signal for each time step after a cue.

**SB5. Dopamine as a broadcast** (15.4). Each axon releases at "100 to 1,000 times more synaptic sites" than a
typical neuron's, "roughly 500,000 synaptic contacts". The signal is "not reward itself": it can be silent when a
reward "is fully predicted". Artificial bursts at the time of an omitted reward kept responding going and let
learning proceed where it "would ordinarily be blocked" (2013). Not one scalar after all: "different
subpopulations ... respond to input differently"; vector-valued errors address "How do you distribute credit ...
among the many component structures".

**SB6. The recordings** (15.5; Figs. 15.2, 15.3). Responses moved from the juice to the trigger cue, then to an
instruction cue 1 second earlier; fewer neurons responded once the task was well learned; on error trials firing
fell below baseline at the usual time of reward with no outside cue (23 to 44 neurons averaged).

**SB7. The worked example and where it fails** (15.6; Fig. 15.4). Early in learning the error equals the reward at
the time of reward; when learning is complete it is positive at the earliest predicting state and zero at the
reward; if the reward is omitted it is minus the reward. The earliest predictor is "an unpredicted predictor of
reward"; with overtraining even it loses the response, and a new task brings errors back. *Cannot:* when the reward
comes early, dopamine neurons respond to it but do not dip at the expected time as the model predicts (1998);
representations and traces mend some mismatches, "more mismatches are likely to be discovered".

**SB8. Where the model sits in the brain** (15.11). Dorsolateral striatum for habit, dorsomedial for goal-directed
control; orbitofrontal cortex for "the reward part of an animal's environment model"; the hippocampus for the
state-transition part: at a choice point its activity "sweeps forward (and not backwards) along the possible
paths", matching the path then taken. *Open (stated):* is all planning done at decision time, "Or are models
sometimes engaged in the background to refine or recompute value information"? "model-based influences appear
ubiquitous", dopamine signals included.

### hippocampus-cortex / rasch-born-2013 (the sections on selection and reactivation)

**What it is.** Rasch and Born 2013, "About sleep's role in memory", Physiological Reviews 93, 681-766; a review of
book length (lost item HC-2). Research-review level. **Scope:** the fullest single account of sleep and memory, so
wider than the question; read here only where it bears on which memories sleep keeps and how reactivation runs.
1,872,962 bytes, 584,822 characters; `.../tree/hippocampus-cortex/rasch-born-2013/`. **Read:** II.F.2, II.F.3, the
opening of III, III.A.1 to III.A.5, IV.D, IV.E (about 40 K of the 585 K characters), every line of those. Not read:
I, II.A-E, II.F.1, III.B, III.C, IV.A-C, IV.F, V to IX, references. Which two sections round 2 had was not checked.

**RB1. Sleep consolidation is selective, and by what** (II.F.2). "global and unselective strengthening would
inevitably produce a system overflow". Factors: explicit learning (robust); initial strength (data "not
consistent": an inverted-U proposal, weak items favoured in some studies, strong in others); emotion (some studies
yes, others "failed to reveal such effects"); **relevance for future plans ("consistently found")**: a reward
promised after learning for one of two equally trained sequences gave that one the larger gain overnight; subjects
told after learning that a test would follow kept more, and only in them did recall follow slow-wave activity; "in
all of these experiments, the expectancy ... was induced after the encoding phase". *Tag proposed:* cell assemblies
that fired while theta coherence between prefrontal cortex and hippocampus was high "showed a distinctly increased
probability to be reactivated" in slow-wave sleep. *Cannot (stated):* "the mechanisms underlying this selection
process are unclear"; whether a tag set after encoding works the same way "remains to be investigated". Sleep
favours what depended on the hippocampus at learning (context and place, not the item itself).

**RB2. The model** (II.F.3; III opening). An episode is written into cortical networks, its parts "bound together"
by the hippocampus; reactivation in sleep strengthens cortex-to-cortex links; reactivations in slow-wave sleep
"might only tag the involved cortical synapses for later strengthening during subsequent REM sleep". General
features emerge "simply because commonalities between acquired memories overall are more frequently reactivated".
Reactivation is repeated "to enable the gradual integration of the gist ... without overwriting these older
memories".

**RB3. Reactivation, with sizes** (III.A.1-3). Waking activity explains 10-30 % of the variance of the same cells'
spiking in the sleep that follows; replay runs 10-20 times faster in slow-wave sleep; it is "most prominent within
the first 20-40 min of sleep or rest after learning and decays later" (rarely seen past 24 h); it comes mostly with
sharp wave-ripples; fields "longer or more frequently explored" reactivate more strongly. Medial prefrontal
reactivation is compressed 6-7 times and follows hippocampal ripples by about 40 ms; in the ventral striatum the
firing tied to reward re-emerges just after hippocampal replay and "did not decay during the 40 min recording".
In REM sleep the evidence "remains ambiguous"; one reading is that REM "may help erasing episodic memory
information once it becomes familiar". *Caveat:* early studies used overtrained animals.

**RB4. Does it matter for memory** (III.A.4). Blocking CA3 output cut ripples, reactivation and later recall;
suppressing ripples by stimulation (84 % of pulses in slow-wave sleep) impaired spatial memory. "direct disruption
of memory reactivations and its impairing consequences for memory has not yet been demonstrated."

**RB5. A fixed amount of replay** (III.A.5). Sounds tied to the left or right of a track, replayed in sleep, biased
which place cells reactivated, more strongly early in non-REM sleep; "cueing did not increase the overall number of
reactivations, suggesting a capacity-limiting mechanism for replay activity during sleep".

**RB6. The timing frame** (IV.D, IV.E). A ripple (100-300 Hz) involves "only small subpopulations" of cells, varying
from ripple to ripple. Learning raises ripple size and number for "up to 2 h". The cortical slow oscillation
suppresses spindles and ripples in its down-phase and releases them in its up-state (the hippocampus follows by
about 50 ms); ripples nest in the troughs of fast spindles ("spindle-ripple events"), proposed as the transfer
step; during slow frontal spindles 200-500 ms later the cortex "might be 'functionally deafferented'". After
learning the spindle rise around a ripple lasts up to 2 s.

Entries by reader 4 (Opus, high; 2026-12-08), groups 3 and following, in reading order.

### database / cmu15445-f26-notes-15-optimization1

**What it is.** Carnegie Mellon 15-445/645 Database Systems, fall 2026, lecture notes 15, "Query Planning &
Optimization I" (J. Patel); course notes, upper undergraduate (lost item DB-7). **Scope:** a course's whole lecture
on how an engine chooses how to compute a declared request: wider than any one point of the field file. 1,217,594
bytes (PDF), 13,485 characters; `.../tree/database/cmu15445-f26-notes-15-optimization1/`. **Read:** whole, 7 pages.
Figures not seen (captions read).

**Q15-1. Logical against physical plan** (sections 1, "Logical vs. Physical Plans"). The request says what to
compute, not how; the optimizer maps a logical algebra expression to "the optimal equivalent physical" one; the
physical plan depends on the data's physical format (sort order, compression); the mapping is not one to one. The
first optimizer (System R, 1970s) was built when "people did not believe that a DBMS could ever construct a query
plan better than a human". "Query optimization is the most difficult part of building a DBMS"; no major engine
deploys a wholly learned optimizer.
**Q15-2. Granularity** (section 1). One request at a time: smaller search, no reuse of results across requests,
contention from other requests may need costing. Many at once: sharing of access and intermediate results, a much
larger search.
**Q15-3. Rewriting by equivalence** (sections 2, 3, 13). Two expressions are equivalent if they give the same set
of tuples; rules transform a plan without changing its result: apply filters as early as possible (predicate
pushdown), most selective predicate first, split conjunctions, turn Cartesian products into joins, drop unneeded
attributes early (projection pushdown; its gain "depends on number of columns"); de-correlate or flatten nested
subqueries, or compute them once into a temporary table; expression rewriting runs pattern rules until none
matches (impossible predicates evaluated at planning time; overlapping ranges merged).
**Q15-4. Heuristics against cost** (section 4). Static rules match patterns and "never need to examine the data
itself"; easy, good for simple requests, "nearly impossible to produce good plans for complex queries with
inter-dependent operators". Cost-based search estimates the cost of equivalent plans from the data. The search may
lack information (unknown parameter values, missing statistics).
**Q15-5. When the search stops** (section 6). Wall-clock time; a plan under a cost threshold; exhaustion; a fixed
number of rule applications.
**Q15-6. Access paths** (sections 7, 8). Cost factors: predicate selectivity, structure (B+ tree or hash), sort
order, extra data (included columns, zone maps), compression. For one relation the choice of access method is the
main obstacle; "Most new database systems just use heuristics"; short transactional requests are "sargable", having
one best index.
**Q15-7. Many relations: the search space and its two directions** (sections 9-11). The number of plans grows
rapidly with the number of joins, so the space must be restricted. Bottom-up (System R and most open engines):
static rules, then dynamic programming over join orders, building a left-deep tree of least estimated work.
Top-down (Volcano and its successors): rules from the goal downward, memoised sub-plans, the global best kept,
physical properties of data treated "as first-class entities". *Sizes:* none in this lecture.

### database / cmu15445-f26-notes-16-optimization2

**What it is.** Same course, lecture notes 16, "Query Planning & Optimization II"; course notes (lost item DB-7).
**Scope:** the search algorithms and the cost model of the course's optimizer lectures; together with notes 15, the
whole of the course's planning material. 1,346,141 bytes, 16,890 characters; `.../database/cmu15445-f26-notes-16-
optimization2/`. **Read:** whole, 6 pages. Figures not seen (captions read).

**Q16-1. Plan quality rests on three things** (section 1): the transformations, the search, the cost model.
**Q16-2. Bottom-up search, step by step** (section 2, Figure 1a). Best access path per table; enumerate every join
order, Cartesian ones included; from the base tables, for each pair try every physical join, keep only the cheapest
per intermediate result, repeat level by level. A property not in the logical plan (sorted output) is handled by
keeping the best plan with and without it and checking whether a final sort is cheaper.
**Q16-3. Top-down search** (section 2, Figure 1b). Branch and bound from the goal; logical-logical and
logical-physical rules; "enforcer" rules add an operator (a sort) where a required property is missing; any branch
whose cost already exceeds the best complete plan is pruned; the best plan per sub-expression is memoised.
**Q16-4. The cost model** (section 3). An operator's cost depends on its input size, which is another operator's
estimated output, so output sizes must be estimated. The cost only needs to rank plans; running them all is too
dear. Physical costs (CPU, I/O, cache misses, memory, messages) depend on the hardware; logical costs (output size)
do not. *Sizes:* Postgres's default weights assume a disk-resident database: a tuple processed in memory 400 times
faster than read from disk; sequential I/O 4 times faster than random; its documentation says "there is no
well-defined method for determining ideal values" of these constants.
**Q16-5. Statistics, and their trade-off** (section 4). Summaries built by scanning, kept in the catalog, refreshed
by background tasks, schedules, modification thresholds or by hand; per column, and for groups of columns (built
automatically by some engines for columns indexed together, otherwise named by a person). The choice trades
"accuracy, efficiency, memory consumption, coverage, and creation and maintenance costs". Four kinds: histograms
(most common), sketches (increasing), sampling (rare), learned models (experimental, very rare).
**Q16-6. Histograms** (section 4, Figure 2). Exact counts need space per distinct value. Equi-width buckets;
equi-depth (equal counts, "better worst-case and average error"); end-biased (exact counts for the N-1 most frequent
values, one average for the rest; example: 17/10 = 1.7). *Example sizes:* 45 tuples, 15 distinct values.
**Q16-7. Sketches** (section 4, Figure 3). Count-Min: d hash rows by w columns, increment one counter per row,
answer the minimum; collisions only add, so it can over-estimate, never under-estimate; more rows and columns,
more accuracy, more space. HyperLogLog: m = 2^b counters; the last b bits pick a counter, which keeps the maximum
position of the leftmost 1-bit in the rest; the estimate is a harmonic mean with a constant correction.
**Q16-8. Sampling** (section 4). Run the predicate on a random sample; the sample size depends on the table's size;
a read-only copy refreshed periodically, or the live table (which may show several versions of one tuple); renewed
when changes pass a threshold.
**Q16-9. Cardinality estimation and its three assumptions** (section 5). SC(A,R) = N_R / V(A,R). Equality:
count / |R|; with an equi-depth histogram the bucket's count is spread evenly over its values (assumption 1, uniform
data): exact 4/45 = 0.088 against estimated 1.8/45 = 0.04. Range: whole buckets plus a uniform share of the split
bucket (29/45 = 0.644). Negation: 1 - sel. Conjunction is the product (assumption 2, independence); "some systems
diminish the weight of each additional predicate to reduce underestimation". Disjunction: sum minus product.
Joins: estSize = N_R x N_S / max(V(A,S), V(A,R)) (assumption 3, containment: every key of the inner relation exists
in the outer). *Counterexample to independence:* 10 makes, 100 models: estimated 1/1000, real 1/100, ten times
higher; multi-column statistics answer it.
**Q16-10. Errors compound** (section 5, Figure 6). Each operator's estimate is built on its inputs' estimates; a
filter off by 10 times passes that error to every join above it. Measured on a real dataset (Leis et al., five
engines): every engine's estimates worsen as joins increase, are "usually underestimates", and can be "off by
several orders of magnitude". *Cannot:* the course gives no remedy beyond multi-column statistics and damping.

### database / cmu15445-f26-notes-21-multiversioning

**What it is.** Same course, lecture notes 21, "Multi-Version Concurrency Control"; course notes (lost item DB-10).
**Scope:** the course's whole lecture on keeping several versions of one object. 276,656 bytes, 15,958 characters;
`.../database/cmu15445-f26-notes-21-multiversioning/`. **Read:** whole, 6 pages.

**MV1. Versions instead of waiting** (section 1). Each write makes a new physical version; a read sees "the newest
version that existed when the transaction started". "writers do not block readers and readers do not block
writers"; writers of the same object still block each other. Read-only transactions read a consistent snapshot
with no locks. Without garbage collection, queries "as it was 3 hours ago" are possible. Steps: versioned storage;
a snapshot taken at start by copying the transaction status table; visibility decided from it. "now used in almost
every new DBMS implemented in last 10 years".
**MV2. Snapshot isolation and where it fails** (section 1). Only committed values in the snapshot; writes private
until commit; same-object conflicts: last writer wins. *Cannot:* write skew: two transactions writing different
objects (all white marbles to black; all black to white) give a result no serial order gives. *Serializable
snapshot isolation:* runtime checks on anti-dependencies (T1 read a version older than one T2 wrote); a cycle of two
anti-dependencies means at least one aborts and retries.
**MV3. Version storage** (section 2). A version chain per logical tuple, ordered by timestamp; indexes point to its
head. Append-only (all versions in the table; oldest-to-newest needs traversal, newest-to-oldest needs an index
update per version, "typically the better approach because most txns only care about the newest version");
time-travel (old versions copied to a separate table, main table overwritten); delta (only the changes kept: faster
writes, slower reads of old versions).
**MV4. Shared large values** (section 3). Unchanged overflow data is shared by pointer between versions; reclaiming
it needs reference counts or a walk of the chains (the more common).
**MV5. Garbage collection** (section 4). A version is reclaimable when no active transaction can see it or its
writer aborted. Tuple level: background vacuuming (periodic scans; a bitmap of pages changed since the last scan
lets unchanged pages be skipped) or cooperative cleaning by workers as they walk chains (oldest-to-newest only;
"The data will never be cleaned if it is not accessed"). Transaction level: each transaction keeps its own read and
write sets, used on completion. A fixed 32-bit transaction id wraps; Postgres's vacuum marks old rows "frozen" so
the past is not read as future.
**MV6. Deletes and holes; block compaction** (sections 5, 6, 8). Reuse slots (easy with append-only; with delta
storage it mixes versions and loses temporal locality) or leave them empty (new versions close together, holes
reclaimed by a separate compaction). Compaction coalesces less-than-full blocks; it should group tuples "likely to
be accessed together within a time window", by time since last update (begin timestamp), time since last access
("Expensive to maintain unless tuple has READ-TS") or application semantics. A tuple is physically deleted only
when no version is visible; a deleted flag or a tombstone version marks a logical delete; "first-writer wins" for
deletes.
**MV7. Indexes under versions** (section 7). Primary indexes point to the chain head; a key update is a delete plus
an insert. Secondary indexes: logical pointers (a fixed id and an indirection layer; updates touch only the
mapping) or physical pointers (every index updated when the head moves, "very expensive"). One key can name
different logical tuples in different snapshots, so indexes must hold duplicate keys until the old one is invisible;
unique indexes use an atomic check-then-insert. Index entries are removed only when no active transaction sees
them. *Sizes:* none beyond the 32-bit id.

### database / bender2015-b-epsilon-trees-login

**What it is.** Bender, Farach-Colton, Jannen, Johnson, Kuszmaul, Porter, Yuan, Zhan 2015, "An Introduction to
B-epsilon-trees and Write-Optimization", ;login: 40(5), 22-28; a tutorial article by the structure's builders
(lost item DB-5, and DB-9 in part: buffers kept in inner nodes). **Scope:** written to teach how the structure
works, its costs in the I/O model against the B-tree and the LSM tree, and how to build on it; it covers the
whole of DB-5's question for one family (not the buffer tree, which has its own texts on disk). 639,503 bytes,
35,531 characters; `.../database/bender2015-b-epsilon-trees-login/`. **Read:** whole, author notes to the end of
the references. *Defect:* the formulas of Table 1 and of several inline expressions were lost in extraction; the
costs below are those the prose states.

**BE1. The structure** (pp. 22-23, Figure 1). A search tree like a B-tree, node size a multiple of the device block
("a few hundred kilobytes to a few megabytes"); inner nodes hold pivots and child pointers and also a buffer of
messages (updates addressed to keys below that node), written to disk with the node. A tuning constant epsilon
between 0 and 1 splits a node of size B into B^epsilon of pivots (the fan-out) and B - B^epsilon of buffer.
**BE2. Writes as messages, moved in batches** (p. 23). An insert or delete is a message put in the root's buffer;
when a buffer fills, a batch is flushed to one child, "Generally, the child with the most pending messages"; at a
leaf the change is applied; leaves and inner nodes split as in a B-tree, the buffer divided between the halves.
Deletes are tombstone messages: the deleted item, "or even entire leaf node", stays until the tombstone arrives. A
run of messages all bound for one leaf should go straight to it (the implementations carry heuristics for this).
*Law:* a subtree is written to only "when enough messages have accumulated for that subtree to amortize the I/O
cost"; at least (B - B^epsilon)/B^epsilon, about B^(1-epsilon), messages move per flush, so "any node ... is only
rewritten if a sufficiently large portion of the node will change" (p. 24).
**BE3. Reads stay on one path** (pp. 23-24). Every message for key k lies in k's leaf or in a buffer on the root-
to-leaf path, so a point query visits one path and applies the messages it finds (a tombstone above a live leaf
entry returns "NOT FOUND"; the leaf is not updated by the query). Buffers are kept as balanced search trees sorted
by key then timestamp, so messages apply in order.
**BE4. Costs in the I/O model** (pp. 24-25; Table 1 garbled). Model: unit-size items, B per node, N in all, one I/O
per node. Point query: logarithmic, O(log_B N), times a constant 1/epsilon because the fan-out falls from B to
B^epsilon (epsilon = 1/2: at most twice the I/Os; 1/4: four times). Range query: O(k/B + log_B N) for k items.
Insert: the B-tree's cost divided by the batch size B^(1-epsilon); with B = 1024 and epsilon = 1/2, 16 times faster
(the prose's example). A random insert into a B-tree costs at least one I/O; in a write-optimised structure the
cost per insert is "much smaller than one I/O". epsilon = 1 is a B-tree; epsilon = 0 a binary tree with a large
buffer at each node (the buffered repository tree); in between, the same asymptotic query cost and asymptotically
better inserts. *Caching:* with an LRU cache the top of the tree hits; if only leaves miss, point queries and
updates cost one I/O and range queries one per leaf read.
**BE5. Node size: the B-tree's trade-off and how batching removes it** (p. 25). A B-tree's larger nodes help range
queries (seeks amortised) and hurt updates (whole nodes rewritten), so B-trees use tens to hundreds of KB; aging
scatters leaves. *Sizes:* 4 KB nodes on a disk with 5 ms seeks and 100 MB/s give range queries 800 KB/s, "less than
1% of the disk's potential bandwidth"; 4 MB nodes give one seek per 4 MB, over 88 MB/s. Batching lets the
B-epsilon tree use large nodes, so at equal node size it is deeper, but in practice it keeps "close to the same
fanout and height". In TokuDB and BetrFS: nodes about 4 MB, fan-out 4 to 16, flushes of at least 256 KB.
*Cannot:* real keys vary in size, so B and epsilon "are not fixed or known a priori"; the batching insight "still
applies".
**BE6. The search-insert asymmetry and the rules it gives** (pp. 25-27). Updates are "orders of magnitude faster
than point queries", so a read-modify-write runs at the speed of the read. Upserts: a message carrying a function
f and data, applied to the old value when it reaches the leaf, or by a query on the way; several pending upserts
for one key are collected on the path and applied in order; they do not slow searches ("one to two orders of
magnitude" faster updates). Rules: avoid query-before-update; keep whatever indexes the queries need, because
inserts are cheap and point queries are not; make indexes covering; shape them so that queries become range
queries.
**BE7. Against the LSM tree** (p. 27). An LSM tree is about log_B N B-trees of exponentially growing size, a full
level merged into the next; its growth factor plays the part of the fan-out. It can match the insert cost; a naive
point query is repeated in each level (the log squared); Bloom filters bring point queries back to one level, but
not range queries (every level searched), and not with upserts (a pending message for a key may sit in every
level). The authors' summary: the B-epsilon tree is asymptotically at least as good, faster for short range
queries and for point queries under many upserts.
**BE8. Measured, one prototype file system** (pp. 27-28, Figure 2, Table 2). One machine (four cores, 4 GB, a 7200
rpm disk), cold cache, 95 % intervals. Creating 3 million 200-byte files: steady rate an order of magnitude above
the B-tree and other file systems; 4-10 times fewer bytes written and an order of magnitude fewer write requests.
Directory scans of a source tree (data and metadata sorted by full path in large nodes; a second, metadata-only
index): find 0.36 s against 2.47-19.07 s; grep 3.95 s against 14.91-66.20 s. *Cannot (stated):* large renames,
large deletes and large sequential writes are "considerably worse", the last because every datum is written to a
log first and so "at least twice". One prototype, one machine.

### database / megiddo-modha2003-arc

**What it is.** Megiddo and Modha 2003, "ARC: A Self-Tuning, Low Overhead Replacement Cache", FAST '03, pp.
115-130; conference paper (lost item DB-4). Research level, not teaching material; on disk because the course
names ARC without its algorithm. **Scope:** the paper states the algorithm whole and reviews LRU-2, 2Q, LIRS, FBR,
LRFU and MQ with their tunables, so it covers DB-4's question (how a cache splits room between pages seen once and
pages seen again) as far as one paper can. 374,697 bytes, 76,106 characters; `.../database/megiddo-modha2003-arc/`.
**Read:** whole to the references. *Defect:* the PDF's symbol font was lost in extraction: list names, the
parameter's name, most inline numbers and the abstract's hit ratios are blank; Figure 4 (the algorithm) is partly
legible; table columns can be assigned only where the rows are regular. The PDF could not be rendered here (no page
renderer installed; nothing was installed). The algorithm below is from the legible prose of IV.B-IV.E and
Figure 4; the list names (T1, T2, B1, B2) and the target (p) are this entry's labels.

**ARC1. The problem as posed** (I.A). Two levels, uniform pages, demand paging (no prefetch): the replacement
policy is "the only algorithm of interest"; measures: hit rate over a long trace, and per-request overhead in time
and space. Real workloads "do not admit a one-size-fits-all characterization": long sequential reads, moving hot
spots, locality whose scale changes, phases of stable and of transient clustered references (I.B).
**ARC2. The two models of reference and their optimal policies** (II.A-C). Belady's MIN (evict the page with the
greatest forward distance) is optimal offline and bounds any online policy. If references follow an LRU stack
depth distribution, LRU is optimal; it captures recency, not frequency. Under the independent reference model,
LFU is optimal; it costs log time, ignores recent history and "accumulates stale pages with high frequency counts".
LRU-2 evicts the page whose second-to-last reference is oldest; under the independent model it has the largest
expected hit ratio of any online policy that knows at most the two last references; it needs a priority queue
(log time) and a "Correlated Information Period" (how long a page seen once is kept). 2Q has constant time and two
tunables. LIRS: one tunable (a set fraction of the cache; the figure is lost in extraction), a stack-pruning step that can touch very many pages
(constant time only in expectation), a stack that must be bounded a priori. FBR: counts per page, sections of an
LRU list; counts are not incremented for hits in the "new" section ("factoring out locality"); counts must be
rescaled periodically. LRFU: one value per page decayed exponentially (exponential smoothing), spanning LFU to LRU
by one parameter, plus a parameter for correlated references; up to log time and costly arithmetic. MQ: several
LRU queues by frequency, a history buffer and a lifetime parameter set to the peak of a "hill-shaped" distribution
of temporal distances (designed for second-level caches behind upstream caches).
**ARC3. The tunables do not carry across cache sizes or workloads** (II.C, Table II). LRU-2 on one workstation
trace (P12), hit ratio in % by its period parameter and by cache size (512-byte pages): at 1,024 pages, 0.87 with
the parameter at 0.01 and 4.07 at 0.99; at 32,768 pages, 15.95 at 0.01 and 9.03 at 0.99. The best setting reverses
with cache size. A small value suits stable independent-reference workloads, a large one stack-depth workloads;
2Q's authors found its parameter formula needs "an a priori estimate of the miss rate" and so is "of little use".
**ARC4. The class of policies and the doubled directory** (III). A directory of 2c pages (c the cache size) in two
LRU lists: L1, pages requested exactly once since last leaving the directory; L2, requested more than once. DBL(2c)
replaces L1's LRU page if L1 holds exactly c pages, else L2's, keeping |L1| <= c and |L1| + |L2| <= 2c. A policy in
the class keeps in the cache only a top (most recent) part of each list, T1 and T2, with the rest (B1, B2) held as
history only ("ghost" entries, II.G); keeping a page means keeping every more recent page of its list. LRU(c) is in
the class. Cost: about twice LRU's directory.
**ARC5. The adaptive rule** (IV.A-B, Figure 4). A fixed policy FRC(p) aims to keep p pages from T1 and c - p from
T2. ARC is FRC with p moved by a learning rule: a request found in B1 (a recently evicted once-seen page) raises p,
by 1 if |B1| >= |B2|, else by |B2|/|B1|, capped at c; one found in B2 lowers p, by 1 if |B2| >= |B1|, else by
|B1|/|B2|, floored at 0; "the smaller the size of [the ghost list hit], the larger the" step. A hit in T1 or T2
moves the page to T2's most recent end. On a miss, REPLACE evicts T1's LRU page into B1 if T1 is non-empty and
exceeds p (or equals p when the request was found in B2), else T2's LRU page into B2. "The idea is to 'invest' in
the list that is performing the best"; the rule induces "a 'random walk'" on p; ARC "never stops adapting". If the
adaptation is removed it is FRC(p). Constant time per request; two lists; no frequency counts, hence no rescaling.
**ARC6. Scan resistance** (IV.D). A new page enters T1 and reaches T2 only if requested again before it leaves T1,
so one-time sequential reads flush only T1; during a scan fewer hits fall in B1, so p falls and T2 is protected
further. *Extra history* (IV.E): a further list of pages dropped from B1 can be kept, but trimming it may touch
arbitrarily many pages (constant time in expectation only); the experiments use the plain form.
**ARC7. Sizes, as conditions of the mechanism** (V; Tables I, III, VI-VIII; Figure 7). Traces: 23, filtered by
upstream caches, from 0.9 million to 490 million requests, footprints from 187 thousand to 47 million pages;
cold start; read requests only. Bookkeeping time per request (Table I, miss cost set to zero): ARC and 2Q about
LRU's; LRU-2 about double; LRFU up to many times more (exact factors lost in extraction). On the SPC1-like trace
(long sequential scans mixed with random reads, 4 KB pages, 4 GB cache) LRU's hit ratio is 9.19 % and ARC's 20.00 %.
On a trace that swings between recency and frequency (P4), p "fluctuates over its entire range", touching both
ends, and the adaptive policy exceeds the best fixed FRC(p); on a stable frequency-heavy trace (P8) p stays small
and the adaptive policy is slightly below the best fixed one, because it "keeps fluctuating around the optimal
choice". *Depends on:* page identity recurring within about 2c distinct requests (the ghost lists' reach); uniform
page size; demand paging. *Cannot (stated):* for stable workloads "we expect ARC to be slightly worse than offline
optimal" FRC; "empirically universal" is an empirical claim on these traces, not a bound. No analysis of
convergence or of the step sizes is given.

### database / oneil1993-lruk

**What it is.** O'Neil, O'Neil, Weikum 1993, "The LRU-K Page Replacement Algorithm For Database Disk Buffering",
SIGMOD '93, pp. 297-306; conference paper (lost item DB-4). Research level; on disk because the course names LRU-K
without its algorithm. **Scope:** the algorithm, its statistical basis and its two time constants, with
simulations: the whole of DB-4's question for this policy. 1,229,298 bytes, 55,145 characters (a scan with an OCR
layer; many characters misread, and the first rows of Table 4.1 and all of Table 4.3's numbers are missing);
`.../database/oneil1993-lruk/`. **Read:** whole to the references.

**LK1. The fault in LRU** (1.1, Examples 1.1, 1.2). LRU decides "based on too little information", only the time
of last reference, so it cannot tell frequent pages from rare ones "until the system has wasted a lot of resources".
*Example 1.1 sizes:* 20,000 customer records of 2,000 bytes on 10,000 pages, a B-tree with 100 leaf pages;
references alternate leaf, record; with 101 buffer pages the right content is all leaves (each referenced with
probability 0.005, a record page with 0.00005), but LRU holds about 50 of each. *Example 1.2:* 5,000 of a million
pages take 95 % of references; a batch sequential scan replaces them ("cache swamping"). The earlier remedies need
an outside agent: pools tuned by a person (much human effort, no answer to moving hot spots), or hints from the
query plan (no help when plans of many users overlap, or when each page is referenced once per plan).
**LK2. The rule** (2, Definitions 2.1, 2.2). The backward K-distance b_t(p,K) is the number of references back to
the K-th most recent reference to p (infinite if fewer than K). Evict the buffered page whose b_t(p,K) is largest;
ties at infinity by a subsidiary rule (for example LRU). LRU is LRU-1. With K = 2 the interarrival time is measured
from an actual pair of references "rather than estimating simply by a lower bound". *Model:* each page has a
probability beta_p of being the next reference, stable over long periods; I_p = 1/beta_p.
**LK3. Correlated references and the time-out** (2.1.1). Reference pairs within one transaction, on a retry, or by
the next transaction of the same process are correlated and say nothing about long-term popularity; pairs from
independent processes are what counts. Remedy: a page is not dropped during a "Correlated Reference Period" after a
reference (canonical value about 5 seconds), and references inside it are collapsed to one point, the interarrival
time measured from the end of one such period to the start of the next. Alternatives: end the period on system
events (commit of the next transaction, abandonment of a retry), or per table by the administrator.
**LK4. History kept for pages not in the buffer** (2.1.2). Without it a page referenced regularly at intervals just
above its residence time is never seen twice. The "Retained Information Period": by the Five Minute Rule a 4 KB
page earns its place if re-referenced within about 100 seconds; for LRU-2 the period should be about twice that,
about 200 seconds; for larger-than-economic buffers, the upper bound is the largest backward K-distance of any page
one wants resident. The history is kept in memory, not in the page header, or every dropped page would need a
write. An asynchronous process purges history blocks past the period. *Open (stated, 5):* how much space to give
history blocks of non-resident pages; "turn buffer frames into history control blocks dynamically" is suggested.
**LK5. The algorithm** (2.1.3, Figure 2.1). HIST(p, 1..K) holds the times of the K last uncorrelated references;
LAST(p) the last reference of any kind. On a hit: if outside the correlated period, close it, shift the HIST entries
forward by its length and down one slot, set HIST(p,1); else only LAST. On a miss: among pages outside their
correlated period, evict the one with the smallest HIST(q,K) (largest backward K-distance), writing it back if
dirty; initialise or shift the new page's HIST. A search tree is needed in practice to find the maximum.
**LK6. Why it is near optimal** (3, Theorems 3.2, 3.3). Under the independent reference model, the policy A0 that
evicts the page with the smallest beta_p is optimal. From the last K references only the order of the beta_p can be
estimated, and a smaller backward K-distance means a higher estimate. The full paper's theorem: with m buffers
LRU-K's expected cost is below that of any other algorithm (knowing the last K references) with m - 1 buffers, so
it is optimal in all but at most one slot; the same holds for LRU-1 given its knowledge. *Depends on:* independent
references with stable probabilities, correlated references factored out.
**LK7. Sizes from simulation** (4, Tables 4.1-4.3). Two pools (100 and 10,000 pages, references alternating;
hit ratio measured over 30 x N1 references after 10 x N1 dropped): at a buffer of 60 pages LRU-2's hit ratio is
0.291 and LRU-1 needs about 140 pages for the same (ratio 2.3); the ratio of equal-effect buffer sizes falls from
about 3.2 to 1.8 as the buffer grows from 140 to 450 pages; LRU-3 is closer still to A0, which LRU-K approaches as
K grows under stable patterns. The same holds with all sizes times 1,000. Zipf 80-20 over 1,000 pages: the ratio is
about 2.0-2.2 at small buffers and falls to about 1.0-1.1 at 500 pages. Bank OLTP trace (one hour, about 470,000
references, 20 GB database): below 600 pages LRU-2's hit ratio is more than twice LRU-1's; above 3,000 the three
policies (LRU, LRU-2, LFU) differ insignificantly; 40 % of references fall on 3 % of the pages, 90 % on 65 %; about
1,400 pages pass the Five Minute Rule, and LRU-2 holds them with two thirds of LRU's memory (ratio 1.5 at 1,400).
LFU did "surprisingly good" on this stable trace but "never forgets", so cannot follow moving hot spots.
**LK8. What it cannot do** (2, 4.1, 5). K above 2 is "less responsive to changes in access patterns" (needs more
references to adapt); the authors advocate K = 2. The two periods are set by rules of thumb (5 s; 200 s by the Five
Minute Rule), not derived per workload. The optimality argument assumes independent references and an exponential
interarrival distribution (full paper).

### database / denning1968-working-set

**What it is.** Denning 1968, "The Working Set Model for Program Behavior", Communications of the ACM 11(5),
323-333; the paper that defines the model (lost item DB-3). Research level, and the source the operating-systems
chapters cite in one sentence. **Scope:** the model, its four properties, its use for memory management, scheduling
and admission by "balance": the whole of DB-3's question except page-fault-frequency control, which this paper does
not treat. 1,446,246 bytes, 54,911 characters (scan with OCR; formulas partly garbled, read from their prose);
`.../database/denning1968-working-set/`. **Read:** whole, appendix included, to the references.

**WS1. Why the system must observe, not be told** (1). Advice from users fails (shared procedures of unknown
needs; unclear what advice to ask or how to use it at low cost; each user would optimise for himself at the
community's cost); advice from compilers fails (modules unknown at compile time, data dependence, slower
compilers). Hence "mechanisms that monitor the behavior of a computation, basing allocation decisions on currently
observed characteristics".
**WS2. The measure of a paging policy is page traffic** (2). Two levels; the traverse time T (fault to page ready)
is long against a memory cycle. Traffic should be minimised: overhead of deciding, congestion on the channel, cycles
stolen from the processor. Paging in is on demand: look-ahead is not used because a process may block after using
only part of its set (and, with interactive modular programs, the set "is likely to change radically" at each
block, Figure 6). "The chief problem ... is not to decide which pages to load, but which pages to remove."
**WS3. The older policies and how each fails** (2). Random: removes useful pages, high traffic. FIFO: assumes
sequential execution, which modular programs with many inter-module calls do not show; under heavy load one cycle
of the list completes fast and removes pages still needed, "a self-intensifying crisis" of faults. LRU: reasonable
for one process, "also susceptible to overloading when many processes compete". ATLAS loop detection: good only for
loops, costly. Measured programs scatter references over many pages; the remedy is "enough core memory to contain
a program's working set. Paging is no substitute for real core." Belady: the ideal policy needs "some, though not
much" history; too much history can hurt.
**WS4. The definition** (3). W(t, tau): the pages referenced in the process-time interval (t - tau, t); tau the
working set parameter; omega(t, tau) its size. Process time excludes suspensions.
**WS5. Four properties** (3), for typical programs, assuming the set stays in memory and no sharing. P1 size:
omega(t, 0) = 0, increasing and concave in tau; on average omega(t, 2 tau) <= 2 omega(t, tau). P2 prediction: for
small separations alpha, W(t, tau) predicts W(t + alpha, tau) well, because references to a page cluster in time;
for alpha much greater than tau it does not. P3 reentry rate: if interreference intervals x are independent with
distribution F_x and mean x-bar, a reference is a reentry when x > tau; the mean process time between reentries is
x-bar / (1 - F_x(tau)), so the reentry rate is lambda(tau) = (1 - F_x(tau)) / x-bar; in real time, with a wait T
per reentry, phi(tau) = lambda / (1 + lambda T); with working sets filling a fraction beta of M pages, the return
traffic is Phi(tau) = beta M lambda / (1 + lambda T), and the channel must carry 2 Phi (pages in and out). P4
tau-sensitivity: sigma(tau) = -d lambda/d tau = f_x(tau) / x-bar >= 0: shrinking tau never lowers reentries.
**WS6. Choosing tau** (3, Figure 4). Too small: useful pages leave, high return traffic; too large: pages stay long
after use, wasted memory; a compromise. Residency of a page by its interreference interval x: 100 % if x <= tau;
tau / (tau + 2T) if tau < x <= tau + T (it is sent out and recalled in transit: two traverses); tau / (x + T) beyond.
To limit the drop at x = tau to 50 %, tau >= 2T. Recommendation: tau "comparable to the memory traverse time T".
**WS7. Detecting the set** (3, Figure 5, Appendix). In hardware: a timer per page frame, set to tau at each
reference, an alarm bit when it runs out; such pages are only eligible for removal (a page can leave and re-enter a
set without leaving memory); memory "manages itself". In software: sample use bits every sigma = tau/K of process
time, shift a K-bit history per page; the page is in W(t, K sigma) if any bit is set; if none and it is in memory,
it may be removed. The timer must be set in multiples of the queue cycle (n sigma / N for n processes on N
processors) and never below a multiple of T, "for otherwise when a process interrupts for a page fault its working
set may disappear".
**WS8. Admission by working-set size** (3, 4, Figure 7). "a program will not be run unless there is space in
memory for its working set": omega alone suffices, with pages loaded on demand into reserved free slots, so no
process displaces another's set. Scheduling and memory management are one activity: a ready list, a running list
with quantum q_i and bursts sigma (also the sampling interval), a blocked list, and a "checker" process in the
running list that samples page tables of processes served since its last run, removes pages, keeps a count w_i per
process, and admits from the ready list. Sampling occurs about every l sigma / N seconds.
**WS9. Sharing** (5). Overlapping sets: a shared page stays while it is in any set; processes sharing information
should run together; how to charge for shared memory is "an open question".
**WS10. Demand and balance** (6). Memory demand m_i = min(w_i / M, 1). Processor demand from the processor time q
used between interactions, whose density is hyper-exponential (most mass at small q, a long tail); the expected
remaining time Q(gamma) given gamma used since the last interaction rises from Q(0) to 1/a; p_i = Q(t_i) / (N A),
A a standard horizon (the tolerable response time). Balance: the running list's summed demand S equals (alpha,
beta), chosen fractions; S is updated on each admission and exit. Policy: admit the job whose demand comes closest
to restoring balance, memory first, processor second, because "system performance is particularly sensitive to
overcommitment of memory": too many sets in memory displace each other ("thrashing"), with many programs stalled in
page wait and congestion on the channel. A suggested quantum q_i = k Q(t_i), k >= 1. *Cannot (stated):* balance is
a utilisation criterion and favours small jobs over large; the interactions "are not yet fully understood".
**WS11. Conclusion's ordering** (7). Random gives the highest traffic, working set the lowest; its added cost "is
more than offset by its accuracy". No measured sizes in this paper beyond a cited simulation's "markedly".

### barnes-hut / barnes-treecode-guide (the guide; the source files not read)

**What it is.** Barnes, "Treecode Guide", for treecode version 1.4 (2001), the author's own guide to his public
tree code, with its C sources (`text-treeguide.txt`; `treedefs.h`, `treegrav.c`, `treeload.c` beside it); system
documentation by the method's author (lost item BH-1, the guide half). **Scope:** how the author builds the tree,
sets each cell's opening radius and walks the tree; it covers the field file's questions on the tree and the walk,
not the error analysis. 92,068 bytes; guide 45,166 characters. `.../tree/barnes-hut/barnes-treecode-guide/`.
**Read:** the guide whole. The three source files (30 K characters) not read; the default opening rule's formula is
in `treeload.c` (setrcrit) and was not opened.

**TG1. Where the method sits** (0). Hierarchical methods fill the gap between direct summation (accurate, general,
O(N^2)) and field methods (limited generality and accuracy, O(N)); each tree node gives "a concise description of
the matter within some spatial volume"; O(N) or O(N log N) per force calculation depending on the representation.
**TG2. Shared interaction lists** (1). Neighbouring bodies have similar interaction lists; one recursive scan of the
whole tree keeps an interaction list and, at each level, uses the fact that body b lies somewhere in cell c "to
winnow the set of possible interactions", so the winnowing cost is spread over all bodies in c. *Sizes:* typical
tree codes spend about half their time searching the tree; the shared lists are longer than tailor-made ones for
the same accuracy, so the gain needs faster summation; about a factor of two faster than the 1986 code at fixed
accuracy; 90-95 % of time then goes to summing lists ("upwards of 90%" in the two summation routines, 3.2); "more
robust when presented with 'perverse' mass distributions" (Salmon and Warren 1994).
**TG3. Parallel use** (1). Simplest: each processor holds the whole tree and bodies; better: order bodies as a tree
walk meets them, estimate each body's work, give each processor a contiguous block.
**TG4. The tree** (2.1, 3.1). An eight-way tree of cells (inner) and bodies (leaves); each node holds mass and
position (a cell's total mass and centre of mass), an update flag (which bodies need new forces; which cells to
search) and a "next" link; cells hold child pointers, a quadrupole matrix (sharing memory with the child pointers
after threading) and Rcrit2, the squared critical radius "beyond which the cell c can safely appear in interaction
lists". Build: a cube around the bodies, its size doubled until it fits (powers of two keep corners exact); bodies
inserted one at a time, a new cell made when two fall in one octant; then mass and centre of mass passed from leaves
to root, each centre checked to lie inside its cell ("failure indicates a bug"); the critical radius set per cell;
the tree "threaded" (next and more links) so a walk is a loop; quadrupole moments passed upward optionally.
**TG5. The opening rule per cell** (3.1 setrcrit; 3.2 accept). Each cell gets a critical radius when it is
summarised; three rules offered: the default, "extra careful with cells having relatively off-center mass
distributions" (Barnes 1995); Salmon and Warren's bmax rule; the 1986 rule. The test (accept) is made between a
cell and the whole volume of the node being walked: the squared distance from the cell to the nearest point of
that volume must exceed Rcrit2. A quick variant accepts any cell not touching the volume, "even at a single
corner". theta "governs the accuracy"; below 1, more accurate, dearer; quadrupole corrections "significantly
improve the accuracy ... at a fairly modest computational cost".
**TG6. The walk** (3.2). One recursive scan; at node p the cells above it already accepted stay on lists shared by
every body in p; active nodes around p are tested: accepted cells to the cell list, bodies to the body list,
rejected cells' children to the next active list; when p is a body, sum the lists. If p is a body but active nodes
remain undecided, the tree is extended "virtually" one more level.
**TG7. Time stepping** (3.3, 4.3). One global step, "synchronized leap-frog": v(n+1/2) = v(n) + (h/2) a(n); r(n+1) =
r(n) + h v(n+1/2); v(n+1) = v(n+1/2) + (h/2) a(n+1). The tree is rebuilt for every force calculation. *Test sizes:*
4,096 bodies, step 1/32, smoothing 0.025, theta 1.0, no quadrupoles: about 1.2 minutes on a 500 MHz processor.
*Cannot (stated):* "there are probably bugs or limitations not identified in these tests". No error figures in the
guide.

### barnes-hut / gadget2-springel2005 (sections 3, 3.1-3.1.3 and 4.2 only)

**What it is.** Springel 2005, "The cosmological simulation code GADGET-2", MNRAS 364, 1105; the code paper by its
author (lost items BH-4, BH-5, BH-R in part). Research level; the code is widely used in the field. **Scope:** the
sections read state, for one production tree code, the tree's layout and memory, the multipole order chosen and
why, the opening rule with its guard, and individual time steps: the field file's gaps on updating and time steps.
2,468,371 bytes, 158,941 characters; `.../tree/barnes-hut/gadget2-springel2005/`. **Read:** 3 (opening), 3.1,
3.1.1, 3.1.2, 3.1.3, 4.2 (to the sentence on work-load balancing; its last line or two not printed). Not read:
1, 2, 3.2 (TreePM), 4.1, 4.3, 5-8, references. Formulas partly garbled; (18) and (19) read from their prose.

**G2-1. Grouping, multipole order, opening rule: the three choices** (3.1, 3.1.1). Force per particle with O(log N)
interactions instead of N - 1; the error is controlled by the opening rule, and "the tree force can then be made
arbitrarily close" to the exact force given enough work. *Grouping:* the geometric oct-tree, shallower than a
binary kD-tree: about 0.3 N internal nodes for a nearly uniform distribution, about 0.65 N when heavily clustered;
no nodes of large aspect ratio (keeps higher moments small); doubles as a range-search tree; matches a space-filling
curve used to divide work. *Order:* higher order allows larger opening angles (fewer interactions) but costs more
per interaction and in building and storing the tree, so performance against order "forms a broad maximum" whose
place "may depend sensitively on fine details" of the implementation. GADGET-2 went back to monopoles (mass and
centre of mass).
**G2-2. Memory of the tree** (3.1.1). Build: insert particles one by one, each internal node holding 8 child
indices; then one full walk computes the moments; the 8 indices are not needed for the walk, which needs only "the
next one to look at in case the node needs to be opened" or the next in line if accepted. So the same memory holds
two links, mass, centre (3), side length (7 variables, one spare): at most 0.65 x 8 x 4 = about 21 bytes per
particle at 4 bytes per variable, less than the particles' own phase-space data. Compact nodes use the processor's
caches better; nodes are ordered in memory along the space-filling curve.
**G2-3. Updating the tree instead of rebuilding** (3.1.1). Monopoles "allow simple dynamical tree updates that are
consistent with the time integration"; the earlier code updated dynamically but neglected the time change of its
quadrupole moments, which "introduced a time asymmetry" with "the potential to introduce secular integration errors".
*Condition stated:* with radiative cooling the range of time steps can grow so large "that the tree construction
overhead would become dominant unless such dynamic tree update methods can be used". (How the update is done is not
in the sections read.)
**G2-4. The relative opening rule** (3.1.1, eq. 18, Figure 1). A node of mass M, size l, at distance r is used if
G M / r^2 x (l / r)^2 <= alpha |a|, |a| the particle's total acceleration at the last step, alpha a tolerance: the
estimated truncation error of the interaction is compared with the size of the total force, so "the typical
relative force error is kept roughly constant". Effects: where accelerations nearly cancel (early, near-uniform
times) opening angles become very small; once matter clusters they grow; the angle varies with distance. At the
first step there is no |a|: the geometric rule gives estimates, then the forces are recomputed. *Sizes (Figure 1, a
galaxy-collision model):* tolerances alpha from 0.0005 to 0.02 against angles 0.3 to 0.8; 200-4,000 interactions per
particle; "At the same computational cost, the relative criterion always delivers somewhat more accurate forces"
at the 99.9th and 50th percentiles of force error.
**G2-5. The guard against unbounded error** (3.1.1, eq. 19). Following Salmon and Warren 1994: standard rules give
"rather large worst-case force errors" where the nearest particle in a node is very close, unbounded within the
node; the relative rule could accept a node containing the particle. Added rule: the node is opened unless, on every
axis, |r_k - c_k| > 0.6 l (c the node's geometric centre): the particle must lie outside a box about 20 % larger than
the node. "Tests have shown that this robustly protects ... while incurring an acceptably small increase" of cost.
**G2-6. The same tree for neighbour search** (3.1.2). Walk with a rule "is there any overlap between node and search
sphere"; for pairs closer than max(h_i, h_j) each node also stores the largest smoothing length below it, refreshed
when smoothing lengths are recomputed. "insensitive in performance to particle clustering".
**G2-7. Periodic images: a correction with a different law gets its own walk** (3.1.3). The nearest image of each
node is used, plus an Ewald correction from a lookup table; applying the correction in the main walk roughly
doubled the cost. The correction is negligible near the particle and large near half the box, so it is computed in
a separate walk, opened finely only where it matters: "a significant reduction of the overhead".
**G2-8. Individual time steps** (4.2, Figures 5, 6). Dense regions need steps orders of magnitude shorter; one step
for all wastes work. A symplectic scheme with individual steps is "not possible" because the pair potential does
not separate; splitting the force into long-range (large step, all particles) and short-range (subcycled on a
power-of-2 hierarchy) parts gives a symplectic scheme. Tree forces for a fraction of particles cost "strictly
proportional to the number of particles considered", while the grid force is "all" or "nothing". Individual steps
are justified in the collisionless limit (each particle in a collective potential). Changing a step from step to
step loses long-term stability: on an eccentric orbit with step proportional to 1/sqrt|a|, energy error grows four
times faster in drift-kick-drift than in kick-drift-kick, because the time asymmetry is twice as large. Steps are
powers of 2 of a global step; a particle may move to a smaller step at any time, to a larger only when synchronised;
this minimises drifts and tree builds. *Cannot:* time-reversible step rules exist but are "computationally
impractical for large collisionless systems"; the danger is smaller because particles make few orbits.


## Part 3. Texts on disk not yet read: what each is and what it was fetched for (completed 2026-12-08 by the index check)

Part 1 above gives folder, size and "not yet" only. These rows add the kind of text (title, authors, year from the
field's `MANIFEST.md`) and the gap it was fetched for. The ids (DB-, BH-, GC-, HC-, DG-, MB-, CH-, IM-, VB-) are rows of
`LOST-INVENTORY-TREE.md` (its table gives the item in full); the "fetched for" cells follow the helpers' records
`FETCH-TREE-H1.md` (neuroscience), `FETCH-TREE-H2.md` (chromatin, immune, vessels) and `FETCH-TREE-H3.md` (Barnes-Hut,
database). Where a record names a text only as an extra or as a group, the cell says so; "item not recorded" means the
record names the group of texts but not which lost item each serves. The state is as of 8 December 2026, 22:40; texts
read by the readers of `SOURCES-INDEX-TREE-B.md` (immune and chromatin) are in that file and are not listed here. Path
for every row: `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\<field>\<folder>\`.

### barnes-hut (11 unread)

| folder | what it is | fetched for | read |
|---|---|---|---|
| `barnes2026-treecode2` | Barnes 2026, "Treecode2: The Power of Pluralism. I. Static Tests", arXiv 2602.06295, paper | an extra beside BH-4 and BH-5, taken for opening criteria (H3) | not yet |
| `beatson-greengard-fmm-short-course` | Beatson and Greengard, "A short course on fast multipole methods", course notes from the author's page (formulas garbled in the text) | the group "FMM / error control course notes" (H3); item not recorded (nearest: BH-6, the error bound, and BH-R, error against cost) | not yet |
| `bindel-cs5220-f11-lec23` | Bindel, Cornell CS 5220 fall 2011, lecture 23 slides (hierarchical N-body) | same group | not yet |
| `bindel-cs5220-s10-lec21` | Bindel, Cornell CS 5220 spring 2010, lecture 21 slides | same group | not yet |
| `dehnen2002` | Dehnen 2002, "A hierarchical O(N) force calculation algorithm", arXiv astro-ph/0202512, paper | BH-4 (updating a tree as bodies move) and BH-5 (individual time steps), per H3 "BH-4/5" | not yet |
| `dehnen2014` | Dehnen 2014, "A fast multipole method for stellar dynamics", arXiv 1405.2255, paper | BH-4 and BH-5 (H3) | not yet |
| `fmm-encyclopedia-2012` | Fast multipole method encyclopedia entry, 2012, University of Colorado Boulder page | the group "FMM / error control course notes" (H3); item not recorded | not yet |
| `makino-etal2006-blocktimesteps` | Makino, Hut, Kaplan, Saygin 2006, block time steps (time-symmetric block scheme), arXiv astro-ph/0604371, paper | an extra for BH-5 (individual and block time steps), per H3 | not yet |
| `salmon1991-thesis` | Salmon 1991, "Parallel hierarchical N-body methods", Caltech PhD thesis | BH-3 (Salmon's 1991 thesis; the earlier fetch failed twice) | not yet |
| `trenti-hut2008-nbody-review` | Trenti and Hut 2008, "N-body simulations (gravitational)", Scholarpedia, arXiv 0806.3950, review | an extra listed with BH-4 and BH-5 (H3); item not recorded | not yet |
| `umd-astr415-class21-treecodes` | Ricotti, UMD ASTR 415 class 21 notes on tree codes, course notes | the group "FMM / error control course notes" (H3); item not recorded | not yet |

### chromatin (5 unread)

| folder | what it is | fetched for | read |
|---|---|---|---|
| `libretexts-bergtrom-8.04-genes-chromatin` | Bergtrom, Basic Cell and Molecular Biology, 8.4 "Genes and Chromatin in Eukaryotes" (LibreTexts, CC BY), one page | CH-1, the open route in place of the Alberts chapter (a cell-biology textbook chapter on chromatin) | not yet |
| `libretexts-jakubowski-23.03-chromosome-packaging` | Jakubowski and Flatt, Fundamentals of Biochemistry, 23.3 "Chromosome Packaging" (LibreTexts, CC BY-SA), one page | CH-1, as above | not yet |
| `mirny-imakaev-abdennur-2019` | Mirny, Imakaev, Abdennur 2019, "Two major mechanisms of chromosome organization", Curr Opin Cell Biol 58:142, review | CH-3 (work on loop formation and the two organisers' competition); taken as an extra, dated 2019 and not after (H2) | not yet |
| `mit-6047-compiled` | Kellis and students, MIT 6.047/6.878 "Computational Biology: Genomes, Networks, Evolution" compiled notes, Fall 2015; the folder holds chapter 22 "Chromatin Interactions" only (bench-method sections cut out) | CH-2 (open courseware on chromatin and the contact map) | not yet |
| `saarland-hic-v7` | Saarland University, lecture 7 "Hi-C data analysis" (Problem-oriented bioinformatics WS 2021/22), slides with notes | CH-2, as above | not yet |

### grid-cells (5 unread)

| folder | what it is | fetched for | read |
|---|---|---|---|
| `burak-fiete-2009` | Burak and Fiete 2009, "Accurate path integration in continuous attractor network models of grid cells", PLoS Comput Biol, paper (CC BY) | GC-3, the half that could be got (Mathis and others 2012 was not reachable) | not yet |
| `moser-2015` | Moser, Rowland, Moser 2015, "Place cells, grid cells, and memory", Cold Spring Harb Perspect Biol (PMC4315928), review | GC-4 (dropped for size in round 2; remapping) | not yet |
| `moser-moser-2014-network-mechanisms-of-grid-cells` | Moser and Moser 2014, "Network mechanisms of grid cells", Phil Trans R Soc B (PMC3866436), review | an extra beside GC-4 (H1) | not yet |
| `rns-rome-lecture6-2023` | Univ. of Rome La Sapienza, "Residue Number System", lecture 6 of Intensive Computation, 2022-23, slides | GC-6 (a prose chapter on residue number systems); a weak match, slides only (H1) | not yet |
| `touretzky-cmu15883-hc-gridcells` | Touretzky, "Grid cells and path integration", CMU 15-883, fall 2023, slides | GC-1 (a course text that teaches the code and its read-out); slides only, thin (H1) | not yet |

### hippocampus-cortex (3 unread)

| folder | what it is | fetched for | read |
|---|---|---|---|
| `pmc10710481` | Huelin Gorriz, Takigawa, Bendor 2023, "The role of experience in prioritizing hippocampal replay", Nat Commun, paper | HC-7 (reviews and papers on replay in memory and planning) | not yet |
| `pmc4721959` | Igloi and others 2015, "A nap to recap or how reward regulates hippocampal-prefrontal memory networks during daytime sleep in humans", eLife, paper | HC-7 | not yet |
| `squire-2015-memory-consolidation` | Squire, Genzel, Wixted, Morris 2015, "Memory consolidation", Cold Spring Harb Perspect Biol (PMC4526749), review | HC-1 (a course or textbook text on how sleep replay selects), only partly met: no course text was found, this review stands in (H1) | not yet (round 2 read its own copy) |

### mushroom-body (1 unread)

| folder | what it is | fetched for | read |
|---|---|---|---|
| `parnas-2024-learn-mem` | Parnas, Manoim, Lin 2024, "Sensory encoding and memory in the mushroom body: signals, noise, and variability", Learn Mem, review (CC BY) | MB-2 (a course or textbook text on the fly circuit itself; the primer is not open), as a substitute (H1) | not yet |

### database (11 unread)

| folder | what it is | fetched for | read |
|---|---|---|---|
| `arge-buffer-tree-au-slides` | Buffer trees slides, Aarhus external memory course, 2003 | DB-5 (write-optimised trees: buffer trees) | not yet |
| `arge-buffer-tree-dartmouth-handout` | "Buffer trees", Dartmouth CS105 handout, 2005 | DB-5 | not yet |
| `arge1996-buffer-tree-brics-rs-96-28` | Arge 1996, "The buffer tree: a new technique for optimal I/O algorithms", BRICS RS-96-28 (earlier version of the Algorithmica 2003 paper) | DB-5 | not yet |
| `comer1979-ubiquitous-btree` | Comer 1979, "The ubiquitous B-tree", ACM Computing Surveys, survey | DB-9 (node summaries, prefix and suffix truncation), taken as an extra because it covers prefix B-trees (H3) | not yet |
| `cornell-cs432-2006-spatialdb` | Cornell CS 432, spatial data management slides, 2006 | DB-8 (multi-dimensional and spatial indexes) | not yet |
| `denning1980-working-sets-past-present` | Denning 1980, "Working sets past and present", IEEE Trans Software Eng; a scan with no text layer (`text.txt` is empty) | DB-3 (the working-set model and page-fault-frequency control); the pages need rendering as pictures | not yet; no text on disk |
| `duke-cps216-index-notes-part2` | Duke CPS 216 indexing notes part II (R-trees, GiST), 2003; little text layer | DB-8 | not yet |
| `freiburg-infosys-multidim-indexing` | Freiburg, Systems Infrastructure for Data Science, lecture 3 "Multidimensional indexing", 2012 | DB-8 | not yet |
| `guttman1984-rtrees` | Guttman 1984, "R-trees: a dynamic index structure for spatial searching", SIGMOD; a scan with an OCR layer, may be garbled | DB-8 | not yet |
| `itu-blg341-lecture14-spatial` | ITU BLG 341, lecture 14 "Indexing spatial data" (kd-trees, K-D-B, hB) | DB-8 | not yet |
| `oneil1996-lsm-tree` | O'Neil, Cheng, Gawlick, O'Neil 1996, "The log-structured merge-tree (LSM-tree)", paper | DB-5 | not yet |

### immune (11 unread)

| folder | what it is | fetched for | read |
|---|---|---|---|
| `arxiv-1910.13357-antibody-repertoire-least-damage` | Mozeika, Fraternali, Dunn-Walters, Coolen 2019, "Roles of repertoire diversity in robustness of humoral immune response", arXiv 1910.13357, paper | IM-6 (a price for autoimmunity set against the price of a miss in one cost function): diversity against self-reactivity | not yet |
| `immunodominance-cd4-2015` | Kim and Sadegh-Nasseri 2015, "Determinants of Immunodominance for CD4 T cells", Curr Opin Immunol 34:9, review | the immunodominance review sought beside IM-1 (the helper's note: narrow, helper cells only; the Yewdell 2006 review was not found open) | not yet |
| `immunodominance-cd8-2021` | Wellington and others 2021, "Immunodominance complexity: lessons from dominant T cell responses to SARS-CoV-2", Curr Opin Virol 50:183, review | same | not yet |
| `mit-hst176-apoptosis` | MIT OCW HST.176 Cellular and Molecular Immunology, Fall 2005: apoptosis lecture notes | IM-2, the open route in place of Janeway (memory, B-cell activation, self-tolerance) | not yet |
| `mit-hst176-b_lymphocytes` | same course: B lymphocytes lecture notes | IM-2 | not yet |
| `mit-hst176-hdt_b_lympho` | same course: B-lymphocyte development and tolerance slides | IM-2 | not yet |
| `mit-hst176-hdt_lymph_act` | same course: lymphocyte activation slides | IM-2 | not yet |
| `mit-hst176-mem_death_immun` | same course: Pillai, "Memory and death in the immune system" notes | IM-2 | not yet |
| `mit-hst176-memorydeath` | same course: memory and death lecture notes (second file) | IM-2 | not yet |
| `mit-hst176-t_lymphocytes` | same course: T lymphocytes lecture notes | IM-2 | not yet |
| `perelson-weisbuch-sfi-wp` | Perelson and Weisbuch, "Immunology for Physicists", Santa Fe Institute working paper 95-06-056 (an earlier form of Rev Mod Phys 69:1219, 1997); a scan, `text.txt` holds only the title page | IM-5 (the physicists' review; the 1997 version is paywalled); the pages need rendering as pictures | not yet; no text on disk |

### vessels (11 unread)

| folder | what it is | fetched for | read |
|---|---|---|---|
| `capillary-pruning-2020` | Santamaria and others 2020, "Remodeling of the Microvasculature: May the Blood Flow Be With You", Front Physiol 11:586852, review | VB-5 (veins; the cost of building or rebuilding a vessel); the cost as such was not found separately | not yet |
| `duke-cv-notes` | Jakoi, Introductory Human Physiology, "CV: pressure, volume, flow", Duke notes | VB-1 (a table of the tiers); partial: it holds no tier table, only prose and a pressure list (H2) | not yet |
| `huo-kassab-2011` | Huo and Kassab 2011 (J R Soc Interface 9:190, 2012), "Intraspecific scaling laws of vascular trees", paper | VB-3 (measurements at real junctions; junction exponents) | not yet |
| `keelan-hague-2020` | Keelan and Hague 2020, junction exponents of vascular trees, arXiv 2007.07039, paper | VB-3 | not yet |
| `murray1926-I` | Murray 1926, part I (PNAS 12:207); the folder holds only a 1.8 KB proof-of-work challenge page, not the paper | VB-2 (the original papers on minimum work); not got, needs the owner | not a text |
| `pries-secomb-physiology` | Pries and Secomb 2014, "Making Microvascular Networks Work: Angiogenesis, Remodeling, and Pruning", Physiology 29:446, review | VB-4 (the local rule, remodelling by flow, in equations) | not yet |
| `pries-secomb-shear-adaptation` | Pries and Secomb 2008, "Modeling structural adaptation of microcirculation", Microcirculation 15:753, paper (the model) | VB-4 | not yet |
| `savage-deeds-fontana-2008` | Savage, Deeds, Fontana 2008, "Sizing up allometric scaling theory", PLoS Comput Biol 4:e1000171, paper | VB-3 | not yet |
| `secomb-hemodynamics-2016` | Secomb 2016, "Hemodynamics", Comprehensive Physiology 6:975, review | VB-1; partial: vessel counts and geometry by class are in its Figure 8, which is not in the text (H2) | not yet |
| `umd-fisher-lecture6` | Fisher (Univ. of Maryland), "Circulation: Blood vessels, flow and regulation", lecture 6, adapted from Guyton and Hall 11th ed. (2012), slides | VB-1; partial: the tier table is scrambled and has area and velocity only (H2) | not yet |
| `vessel-pruning-remodeling-2023` | Wen and others 2023, "The role of blood flow in vessel remodeling and its regulatory mechanism during developmental angiogenesis", Cell Mol Life Sci 80:162, review | VB-5 | not yet |
