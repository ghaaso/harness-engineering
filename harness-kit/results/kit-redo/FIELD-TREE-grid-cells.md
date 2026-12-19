# Grid cells: account for the redo round (session 3c86c40b, redo-read-tree-2, 2026-12-08)

In the field's own terms only; nothing carried over to software. The base is the round-2 field file
`research-tree/build/units/context-tree-2/FIELD-GRID-CELLS.md` (G1-G15), whose body was read in full before this was
written. This account adds what one text read in this round holds and gives the sizes and conditions for the
round-2 mechanisms (lost item GC-5, and the grid part of the results owed). Short name: **SI** = the supporting
information of Sreenivasan and Fiete 2011 (`tree/grid-cells/sreenivasan-fiete-2011-SI`), sections 1-13, read whole;
the entry with places is in `SOURCES-INDEX-TREE.md` part 2 (SF1-SF14). Its terms: GPC, the grid population code (N
networks of M neurons, one phase each); CPC, the classical code (one network of N x M single-peaked neurons); R_l,
the range actually used; R, the range the phases could name.

**How each size below is known.** "SI" = read in the supplement in this round, at the section given. "round 2" = a
figure the round-2 file quotes from its own texts; not opened again here. Every SI figure is a model result
(analysis or simulation); the supplement holds no measurement on an animal.

## 1. Mechanisms, with law, sizes, dependencies and limits

**GC-A. Precision from periodicity: the code's information against a classical code.** At equal neuron number, equal
spiking statistics and equal range, the Fisher information ratio is (R_l / period)^2 (SI 4.3.1, eq. 17). Because the
phases could name a range R = about period x (1/Delta)^N (Delta the phase uncertainty of one network), R_l can be
chosen far above the period: with R_l = period x (1/Delta)^(kN) the ratio is (1/Delta)^(2kN), exponential in the
number of networks (eq. 18). The error reached is Delta^(kN) x sqrt(N / N_l) of the classical code's, N_l = about kN
(eq. 21): part of the local precision "is given away for global error-correction". *Sizes:* k about 1/2 in the main
paper's first figure; Delta scales as M^(-1/2D). *Depends on:* R_l far above the period (at R_l near the period the
code is a set of single-peaked curves with a classical code's information); several different periods, for
"identifiability" of which period one is in (SI 4.5); independent neurons, M large. *Cannot:* be matched by a
single-peaked code with several field widths, which stays in the classical class (SI 4.3.3); the gain is not from
tuning-curve shape (SI 2) and not from sparse or dense coding (SI 4.4).

**GC-B. The spacing of valid codes grows with the number of networks.** The used range traces Q = 2 R_l / (period x
sqrt(N)) parallel segments through the N-dimensional cube of phases; if they are well spaced, the smallest distance
between them scales as sqrt(N), and an error is correctable up to half that distance (SI 7; SI 11). *Depends on:*
periods of about equal size; the good spacing, which is assumed, not derived. *Cannot:* correct a total error past
d_min/2: after that the read-outs are "almost always wrong" (SI 11).

**GC-C. Repeated updating needs near-exact error removal.** In twenty rounds of noise followed by decoding, the
classical code's values degrade badly and the grid code's stay close to the original (SI 1: R_l = 256, N = 18
periods of 10 to 78 units, M = 50, phase-noise SD 0.1). The integrating stage itself must carry no location bias, so
any prior about where the animal is likely to be sits in a separate read-out stage (SI 9.2).

**GC-D. The read-out loop.** Read-out cells, wired by Hebbian pairing during visits, each sum the networks'
agreement with their stored phases; the most active cell is, up to the spacing of the cells, the maximum-likelihood
location; it then resets the networks' phases (SI 5, 6, 8). In the animal: entorhinal cortex integrates, CA3 gives
priors, CA1 competes and corrects (SI 8, a mapping proposed, not tested). *Depends on:* equal, narrow read-out
fields; phase noise independent per network. *Cannot:* resolve below half the read-out spacing (SI 6).

**GC-E. What the read-out costs, and when the advantage survives it.** With a unary read-out (one cell per h of
range, N_r = R_l / h) and all neurons counted for the classical code, the error ratio is about period x (N M + N_r)
/ (R_l x M); at a fixed information rate and many networks it tends to period / (M h): no longer exponential, and
below 1 only if M exceeds the period divided by h (SI 9.1, eqs. 46, 48). *Sizes:* R_l = 300 m, 12 networks of 30 to
74 cm, 3,000 read-out cells at 10 cm: 1/10 at M = 50, 1/40 to 1/50 at M = 1,000-10,000, 1/100 if the read-out is not
counted. The authors hold that the read-out is a common cost, since it also serves a classical code (error slope
11.67 without it, 4.17 with it, against 0.333 for the grid code with it; SI 9.2). *Cannot (stated):* the unary
read-out is "likely not the optimal decoder in terms of number of neurons"; whether a sparse combinatorial read-out
works "largely remains to be shown".

**GC-F. How the loop degrades.** (i) Read-out cells with several fields (4 cells per 10 cm bin from a pool of 3,000;
549 used): with 12 networks "significantly worse"; restored with 15 networks and wider-spaced periods (28 cm median
error after 900 cm) (SI 10). (ii) Sparse read-out cells with a firing threshold: fidelity falls as spacing grows
from 10 to 20 to 50 cm; at 50 cm the phases have drifted half a period before the first correction and the loop
never recovers; a continuity prior narrower than the spacing only repeats the last answer (SI 11). (iii) Imperfect
weights: 5 % deleted and 2 % jitter change nothing measurable (34 cm after 900 cm) (SI 12). (iv) Few networks: in
two dimensions with 5 networks the loop without a prior is worse than the classical code, with 9 it is exact for
36 s; a local prior restores 5 (SI 13).

## 2. Round-2 mechanisms with their sizes and conditions

| round-2 | sizes | conditions | place and how known |
|---|---|---|---|
| G1 triangular lattice, three parameters | none in the SI | | round-2 file |
| G2 modules in discrete steps | 4-5 found, about 10 estimated; mean step 1.40-1.43 (32 modules, 11 rats); 1.64 (six pairs), 1.42 (24 pairs); smallest about 30 cm. The SI's working values: 12 networks, periods 30 to 74 cm, "reasonable approximations ... in actual rats"; 1,000-10,000 cells per network "plausible" | the SI's periods rise by a fixed 4 cm, not by a ratio | round 2 (its G2); SI 9.1 |
| G3, G4, G5 one module rigid, tied to surroundings | none in the SI | | round-2 file |
| G6 updating by shifting the pattern; drift | integrates about ten minutes and a hundred metres before the pattern is lost; SI: phase-noise SD per 200 ms step 0.033 (one dimension), 0.039 per component in two (from a 32 x 32 Poisson network); uncorrected drift up to 131 cm in 36 s at rest | noise independent per network; the integrator free of location bias | round 2 (its G6); SI 11, 13, 9.2 |
| G7 the remainder reading; range | R = about period x (1/Delta)^N; Delta as M^(-1/2D); round 2: twelve lattices of 30-74 cm separate about 2,000 m at 6 cm | periods of like size, ratios not simple; phases read finely | SI 4.3.1; round 2 (its G7) |
| G8 no top register, no carry | none in the SI | | round-2 file |
| G9 what the arithmetic cannot do | none in the SI | | round-2 file |
| G10 fragile whole, self-correcting in part | information ratio (R_l/period)^2 = (1/Delta)^(2kN); error ratio Delta^(kN) sqrt(N/N_l); valid codes d_min apart, growing as sqrt(N); correctable up to d_min/2; twenty noisy rounds survive | R_l far above the period and far below R; well-spaced codes assumed; a decoder | SI 4, 7, 1 |
| G11 two read-outs; where the entries are | unary read-out N_r = R_l/h: 3,000 cells for 300 m at 10 cm; counted, the error ratio is 1/10 to 1/50 and tends to period/(M h); multi-field cells need 15 networks for 12; spacing 50 cm ends correction | read-out fields narrow and equal; h below the continuity radius | SI 9, 10, 11 |
| G12 not a map | none in the SI | | round-2 file |
| G13 the nested reading | not treated. The SI's result on single-peaked codes of several widths (classical class, 4.3.3) is about unimodal fields, not about nested periodic ones; its condition "strictly for R_l >> period" excludes the nested reading's regime (range about the largest period) from the exponential gain | | SI 4.3.1, 4.3.3; round 2 (its G13) |
| G14 the two readings | no new size | | round-2 file |
| G15 one code per setting | none in the SI | | round-2 file |

## 3. What the text does not hold, and what is unread

The supplement is analysis and simulation: no recording, no measured module count, no measured noise. Its sphere-
packing step is an assumption. It does not treat periods in a geometric ladder (the measured arrangement), only
periods of like size rising by a fixed amount. The cost of forming the read-out weights is not counted.

Unread on disk for this field (index part 1): `burak-fiete-2009` (the attractor model: where the noise and drift
figures come from), `moser-2015` and `moser-moser-2014-network-mechanisms-of-grid-cells` (the measurements of the
modules; remapping), `rns-rome-lecture6-2023`, `touretzky-cmu15883-hc-gridcells`; and in the round-2 set the methods
and appendix of Wei 2015 (the derivation of the nested reading's optimum). Not had: Stensola 2012 (the owner),
Mathis 2012 (not reached).
