# Account P17: the Barnes-Hut tree code and its relatives (hierarchical force calculation)

Reader P17, step 2 of the kit's final-design round, 2026-12-10. In the field's own terms only; nothing carried over.
Existing account: `research-tree/build/units/kit-redo/FIELD-TREE-barnes-hut.md` (BT-A to BT-G; round-2 BH1-BH7). None
of the seven texts below was read for it (its section 3 lists them all as unread), so every entry here is new; where
an entry touches a mechanism the account already names, the entry says so in its title.

Plain copies: `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\barnes-hut\<key>\text.txt`.
Line numbers below are lines of that plain copy. Where the plain copy lost a symbol (Greek letters, square roots,
fraction bars), the quotation keeps the plain copy's characters and the lost symbol is named in square brackets as
"[lost: ...]", read from the surrounding words; nothing else is restored.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-113 | beatson-greengard-fmm-short-course | 2361 | 1-2361 | 22 (P17-1 to P17-22) |
| X-120 | makino-etal2006-blocktimesteps | 510 | 1-510 | 14 (P17-23 to P17-36) |
| X-122 | trenti-hut2008-nbody-review | 292 | 1-292 | 18 (P17-37 to P17-54) |
| X-118 | fmm-encyclopedia-2012 | 1483 | 1-1483 | 14 (P17-55 to P17-68) |
| X-123 | umd-astr415-class21-treecodes | 273 | 1-273 | 9 (P17-69 to P17-77) |
| X-114 | bindel-cs5220-f11-lec23 | 276 | 1-276 | 11 (P17-78 to P17-88) |
| X-115 | bindel-cs5220-s10-lec21 | 272 | 1-272 | 0: the same slides as X-114 apart from the lecture number, date and logistics slide; its places are mapped under X-114 |

Total: seven texts, 5467 lines, all read whole; 88 entries.


---

# X-113. Beatson and Greengard, "A short course on fast multipole methods" (beatson-greengard-fmm-short-course)

Lecture notes. Sections: 1 Introduction (kernels, degenerate kernels); 2 hierarchical and fast multipole methods in one
dimension; 3 the fast Gauss transform; 4 the FMM in two dimensions; 5 the FMM in three dimensions; 6 conclusions;
bibliography (lines 2290-2361, not entries). Formulas are garbled in the plain copy, as the row says.

## P17-1. Fast methods are approximate, analytic and robust; the FFT is exact, algebraic and brittle (X-113 beatson-greengard-fmm-short-course)
- What it is: direct summation of all pairwise interactions costs O(N^2); "fast summation methods" cut it. The FFT is
  "exact", "based on considerations of symmetry (algebra)" and "brittle", meaning "it requires a uniform spatial grid
  to be applicable". FMMs are "approximate, based on analytic considerations, and robust (insensitive to source
  distribution)"; "each one relies on a detailed analysis of the pairwise interaction, and each one permits rigorous a
  priori error bounds".
- Law: fast summation = cost "O(N^a) with 1 <= a < 2 [lost: alpha], O(N log N), O(N log^2 N), etc."; FFT "in about
  5N log N operations" (lines 144-150).
- Sizes: FFT about 5 N log N operations (line 150).
- Conditions: FFT needs a uniform grid (line 151). Some other N-body accelerators "are very broad in their
  applicability, while others, like FMMs, are intended for a specific kernel" (line 157).
- Cannot do: acoustic scattering (kernel e^{ikr}/r) is "beyond the scope of these lectures" (lines 83-90); other
  accelerators (Barnes and Hut among them) are not reviewed (lines 155-157).
- Depends on: P17-2, P17-3.
- Place: 1.1, lines 130-157.

## P17-2. A degenerate (finite-rank) kernel: compute moments once, evaluate a short series everywhere (X-113)
- What it is: if K(x,y) = sum_{k=1..p} phi_k(x) psi_k(y), first compute the moments A_k = sum_i w_i psi_k(y_i), then
  evaluate u(x) = sum_k A_k phi_k(x) at each point. u "must always be a linear combination" of p functions whatever
  the sources: "there is a tremendous amount of compression in the transformation" from the N-dimensional data to
  the p-dimensional function space.
- Law: (1.11), "K(x, y) = sum_{k=1}^{p} [lost: phi_k](x)[lost: psi_k](y)"; work "of the order O(N p)" (lines 160-180).
- Sizes: O(Np) (line 180).
- Conditions: "the N-body problems of mathematical physics are not of this type, [but] the degenerate case serves as a
  useful model" (line 180). Compression "is fundamental to the fast Gauss transform and to the FMM for the Laplace
  equation, although not to the FMM for the Helmholtz equation" (line 183).
- Cannot do: none stated beyond the above.
- Depends on: none.
- Place: 1.2, lines 159-183.

## P17-3. The four features of tree codes and FMMs; a stated accuracy is what admits approximation (X-113)
- What it is: "Most tree codes and fast multipole methods are based on a judicious combination of": a specified
  acceptable accuracy; "a hierarchical subdivision of space into panels, or clusters, of sources"; "a far field
  expansion of the 'kernel' ... in which the influence of source and evaluation points separates"; and (optional)
  "the conversion of far field expansions into local expansions". The first "is very simple but absolutely crucial.
  Once it is admitted that the result of a calculation is needed only to a certain accuracy, then approximations can be
  used"; the same holds for "other fast methods such as the multigrid method".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none (it names P17-4, P17-5, P17-9 as its parts).
- Place: 2, lines 184-191.

## P17-4. The far-field expansion separates source from target; "well separated" means one diameter away (X-113)
- What it is: the 1-D multiquadric phi(x-t) is expanded in a Laurent series valid for large |x|; each term is a
  coefficient that depends on the source alone times x^{-j}, which depends on the target alone, so the truncated
  expansions of all sources in a panel "may be summed. The form of the series stays the same"; more sources only
  change the coefficients. For a panel of radius h centred at t, the error bound holds "whenever |x - t| >= 3h";
  "the far field expansion ... converges at a conveniently fast rate whenever x is separated from the panel T by at
  least the diameter of T. Such points x will be said to be well separated from T." Far-field evaluation "will be much
  quicker than direct evaluation whenever the number of terms in the series is much smaller than the number of sources
  in the panel".
- Law: error bound (2.2), and for a panel (2.4)/(2.6): "|sT(x) - rT(x)| <= DT 4h (1/2.12...)^{p+1} 1/(1 - 1/2.12...)"
  (plain copy, garbled; lines 318-324, 360-366), with D_T = sum over the panel of |d_j|; geometry ratio "|x| /
  sqrt(h^2 + h^2) >= 3 [lost: /sqrt 2] = 2.12..." (line 314).
- Sizes: separation |x - t| >= 3h for a panel of radius h (line 368); convergence ratio 2.12... (line 314).
- Conditions: valid for |x| > sqrt(t^2 + c^2) (line 280); 0 < c <= h (line 203).
- Cannot do: none stated.
- Depends on: P17-2 (separation of variables as in a degenerate kernel).
- Place: 2.1, lines 200-371.

## P17-5. Use the largest well-separated panel: the hierarchical walk (X-113)
- What it is: points in [0,1] are cut into a binary tree of panels. At x, s(x) is the direct influence of the near
  neighbours of the childless panel holding x plus far-field series of panels far from x; "we always use the largest
  possible, that is the highest level, source panel for the far field series". Using two level-2 series instead of
  four level-3 series for [1/2,1] "halves the flop count for this part". A panel's series is allowed when the panel is
  well separated from the parent of the panel holding x. Each extra evaluation falls "from O(N) to O(log N), or even
  O(1)".
- Law: total error "bounded by [lost: epsilon] if the error in approximating phi(x - t) at every level is bounded by
  [lost: epsilon]/||d||_1" (line 579).
- Sizes: two level-2 series instead of four level-3 series, half the flops for that part (lines 484-488).
- Conditions: allowed only for panels well separated (P17-4) from the parent of the target's panel (lines 490-530).
- Cannot do: none stated.
- Depends on: P17-4.
- Place: 2.1, lines 372-579; Fig. 2 and 3.

## P17-6. The 1-D tree code: setup and evaluation, and its cost (X-113)
- What it is: Setup. Step 1, choose p from the accuracy; Step 2, levels m ~ log2 N, which "guarantees that each
  childless panel contains a number of sources which is bounded independently of N" if the data is about uniform;
  Step 3, work down from the root splitting panels and assigning sources ("one comparison for every source for each
  level"); Step 4, work up from level m to level 2 forming each panel's p + 2 coefficients. Evaluation, recursive form:
  "if (T is far away from x) ... return(rT(x)) else if (T is childless) ... return(sT(x)) else ... return(eval
  recur(T->child[0], x) + eval recur(T->child[1], x))". Non-recursive form: for k = 2..m add far series of panels well
  separated from x not inside a panel already used; at the bottom add direct sums of near neighbours. "No work is
  undertaken for near neighbours until the finest level"; "the largest possible source panels are always used ...
  thus the flop count is minimized". Locating a point's panel on a uniform split is one multiplication by 1/h, and
  walking up from level m, the panel at level k-1 is the parent of that at level k.
- Law: "Choose p >= |log_2.12([lost: epsilon]/||d||_1)|" (line 602); incremental cost of one more evaluation "O(mp)
  ~ O(|log([lost: epsilon]/||d||_1)| log N)" (line 664).
- Sizes: 0 < epsilon < 1/2 (line 585); at most 3 far-field expansions of p + 2 terms per level, levels 2 to m (line
  660); at most 3 bottom-level panels evaluated directly, each with O(1) sources (lines 661-662).
- Conditions: the bounded-sources-per-leaf guarantee holds "If the data is approximately uniformly distributed" (line
  608). Setup cost is ignored in the per-evaluation figure (line 660).
- Cannot do: none stated.
- Depends on: P17-4, P17-5.
- Place: 2.1, lines 580-665.

## P17-7. Adaptive splitting and shrunk panels (X-113)
- What it is: splitting uniformly to level m "irrespective of the distribution of sources" is "clearly inefficient";
  split a panel "only when it contains a certain minimum number of sources", and shrink children "to the minimum size
  necessary to contain all their sources", so the tree is finer where sources are dense and stops early where sparse.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P17-6.
- Place: 2.2, lines 666-670.

## P17-8. Convert far-field series into local polynomials per panel: one polynomial per evaluation (X-113)
- What it is: a far-field series is smooth away from its centre, so it can be approximated by a truncated Taylor series
  in any panel well separated from it; summing coefficients gives each panel one polynomial for all far sources.
  Evaluation is then one polynomial of order about p plus at most three near panels of O(1) sources. "There is a
  price to pay": converting Laurent to local expansions, summing coefficients, and shifting to each child's centre.
- Law: incremental cost falls "from O(|log([lost: epsilon]/||d||_1)| log N) flops to O(|log([lost: epsilon]/||d||_1)|)
  flops" (lines 682-683).
- Sizes: at most three near panels (line 681).
- Conditions: "even for relatively moderate values of N, the fast multipole scheme ... is quicker than the
  hierarchical scheme previously described" (lines 684-685).
- Cannot do: none stated.
- Depends on: P17-6.
- Place: 2.2, lines 671-685.

## P17-9. The fast Gauss transform: a nearly degenerate kernel, a uniform mesh, neighbours only (X-113)
- What it is: the heat kernel is expanded in Hermite functions about a box centre; the truncation error falls so fast
  that the kernel is "very nearly degenerate", and that expansion with its bound "is the only analytical tool needed".
  Steps: sort N sources into a mesh of squares of side sqrt(T) [lost: sqrt]; choose p from the error bound; per box
  form moments (each source contributes to exactly one expansion); per target, find its box and evaluate only the
  nearest (2n+1)^2 boxes' expansions, since the kernel "decays exponentially fast". Extremes: for T = 10^-10 each
  source's effect is negligible beyond about 10^-5, so the problem is "substantially one of sorting and finding near
  neighbours"; for T = 1 one box, one set of moments, one expansion per target. The method "performs worst when
  sources are uniformly distributed"; "the more clustering present in the source distribution, the better", which
  "is atypical of standard numerical methods".
- Law: (3.3), truncation error <= "1/p! (1/8)^p" (garbled; lines 773-786); ignoring all but the nearest (2n + 1)^2
  boxes incurs an error "of the order e^{-n^2/4}" (line 815); moment work "proportional to N p^2" (line 813); per
  target "(2n + 1)^2 p^2", total "proportional to N + M" (lines 820-821).
- Sizes: p = 4 for four digits, p = 6 for eight digits, p = 10 for fourteen digits (lines 790-791); n = 6 gives about
  10^-4 (line 815); T = 10^-10, reach about 10^-5 (line 823); for 100,000 sources and targets the (more complex)
  Greengard-Strain version is "about three orders of magnitude faster than direct summation" (lines 827-834).
- Conditions: if T >= 1 the unit square needs no refinement (lines 793-794). The error bound is independent of the
  target's location (line 1066).
- Cannot do: the more efficient version is referred to the original paper, not given (line 827).
- Depends on: P17-2.
- Place: 3, lines 687-836.

## P17-10. The 2-D multipole expansion and its error bound; compression depends on precision and distance (X-113)
- What it is: tree codes rest "on the observation that at some distance from the sources, the gravitational field is
  smooth and should be representable in some compressed form". In complex form, m charges within radius r have, for
  |z| > r, phi(z) = Q log(z) + sum_k a_k / z^k with Q = sum q_i and a_k = sum -q_i z_i^k / k. "The amount of
  compression achieved depends both on the desired precision and the distance of the target from the sources", unlike
  the Gauss transform. Forming expansions and bounding them "is all that is required for an O(N log N) fast summation
  algorithm", combined with a recursive divide and conquer.
- Law: Lemma 4.2, (4.9): truncation error <= "A/(p+1) ... 1/(c-1) (1/c)^p" with c = |z/r|, A = sum |q_i|
  (garbled; lines 953-978); "if c >= 2, then [error] <= A (1/2)^p" (4.11; lines 1045-1064).
- Sizes: c >= 2 gives (1/2)^p (line 1045).
- Conditions: valid for |z| > r (line 926).
- Cannot do: none stated.
- Depends on: P17-4.
- Place: 4, Lemma 4.1-4.2, lines 838-1069.

## P17-11. The N log N scheme: near neighbours, well separated boxes, interaction lists (X-113)
- What it is: boxes are refined by quartering (level l+1 from l). Definitions: near neighbours are boxes at the same
  level that share a boundary point (a box is its own near neighbour); well separated boxes are at the same level and
  not near neighbours; a box's interaction list is "the children of the near neighbours of i's parent which are well
  separated from box i". At level 2 well-separated pairs first exist and interact by multipole expansions with
  rigorous bounds; at each finer level, boxes outside the parent's near neighbours are "already accounted for" and
  current near neighbours cannot be expanded, which leaves exactly the interaction list. Recursion halts after about
  log N levels; at the finest level near neighbours interact directly.
- Law: p = log_2(1/[lost: epsilon]) terms (lines 1091-1092); per level about N p to form expansions and 27 N p to
  evaluate (lines 1099-1101); total "approximately 28N p log N + 8N" (4.12; line 1125).
- Sizes: at levels 0 and 1 no well-separated pairs; level 2 has sixteen boxes (line 1090); at most 27 boxes in an
  interaction list (2-D) (line 1100); finest level about 4^{log_4 N} = N boxes (line 1115); near-neighbour step about
  8 N operations (line 1121).
- Conditions: "let us assume for the moment that the particles are fairly homogeneously distributed in a square"
  (line 1072); O(1) particles per box "By the assumption of homogeneity" (line 1119).
- Cannot do: all particles are "accessed" at every level, which is why it is N log N (line 1400).
- Depends on: P17-10.
- Place: 4.1, Definitions 4.3-4.5, lines 1071-1127; Fig. 5-8.

## P17-12. The adaptive algorithm: prune empty boxes (X-113)
- What it is: for nonuniform distributions each box is examined in refinement; if it holds particles it is split,
  otherwise "pruned from the tree structure and ignored at subsequent levels". Complexity "depends on the total number
  of refinement levels which is not determined a priori"; "For distributions of practical interest, this turns out to
  be proportional to log N".
- Law: "if the interparticle spacing collapses as N^{-p}, where p is independent of N, then p * log N levels are
  needed", so the adaptive algorithm is also "of the order N log N" (lines 1172-1174).
- Sizes: none stated.
- Conditions: as stated in the law.
- Cannot do: the complexity is "harder to state precisely" (line 1171).
- Depends on: P17-11.
- Place: 4.2, lines 1169-1181.

## P17-13. Shifting a multipole expansion (multipole to multipole): a parent from its children without the particles (X-113)
- What it is: Lemma 4.6 re-centres a multipole expansion of charges inside a circle of radius R at z0 to the origin,
  valid outside the circle of radius R + |z0|. Observation 1: a parent box's expansion is formed from its four
  children's "without re-examining each particle".
- Law: (4.15) coefficients b_l in binomials (garbled; lines 1210-1218); bound (4.16) "A/(1 - |(|z0| + R)/z|) |(|z0| +
  R)/z|^{p+1}" (garbled; lines 1224-1241); the error bound follows "from the uniqueness of the multipole expansion"
  (lines 1268-1274).
- Sizes: 4p^2 operations per parent, "since each shift requires p^2 work" (line 1394).
- Conditions: z outside the circle of radius R + |z0| (line 1201).
- Cannot do: none stated.
- Depends on: P17-10.
- Place: 4.3, Lemma 4.6 and Observation 1, lines 1183-1275, 1392-1394.

## P17-14. Converting a multipole expansion into a local expansion (multipole to local) (X-113)
- What it is: charges in a circle of radius R at z0 with |z0| > (c+1)R, c > 1, give an expansion that converges inside
  the circle of radius R at the origin, where the potential is a power series sum b_l z^l.
- Law: (4.18)-(4.19) coefficients (garbled; lines 1291-1313); error bound (4.20): "< A(4e(p + c)(c + 1) + c^2) /
  (c(c - 1)) (1/c)^{p+1}" (garbled; lines 1315-1322). Proof referred to Greengard and Rokhlin [29] or Greengard [23]
  ("We state the second result without complete proof", line 1186).
- Sizes: none stated beyond the bound.
- Conditions: |z0| > (c+1)R with c > 1 (line 1279).
- Cannot do: the proof of the bound is not given here (line 1360).
- Depends on: P17-10.
- Place: 4.3, Lemma 4.7, lines 1278-1360.

## P17-15. Shifting a local expansion (local to local) by a complete Horner scheme (X-113)
- What it is: a polynomial about z0 is re-centred about 0 by nested multiplication: "for j from 0 to p - 1 do for k
  from p - j - 1 to p - 1 do a_k := a_k - z0 a_{k+1}", overwriting the coefficients. Observation 2: a box's local
  expansion "which describes the field induced by all particles outside b's nearest neighbours" is passed to its
  children this way.
- Law: Lemma 4.8 (lines 1362-1381).
- Sizes: 4p^2 operations per box (four children, p^2 each) (line 1398).
- Conditions: within a region of analyticity (line 1185).
- Cannot do: none stated.
- Depends on: P17-14.
- Place: 4.3, Lemma 4.8 and Observation 2, lines 1362-1398.

## P17-16. The FMM in 2-D: upward pass, downward pass, O(N) (X-113)
- What it is: "the N log N scheme was of that complexity because all particles were 'accessed' at every level"; the
  shifts avoid that. Initialization: choose levels so that there are on average s particles per finest box (about N/s
  boxes). Upward pass: expansions at the finest level from the sources, then merged upward (P17-13). Downward pass:
  each box's multipole expansion is converted into a local expansion about the centre of every box in its interaction
  list (P17-14); from the coarsest level, local expansions are shifted to children and added (P17-15). At the finest
  level each box holds a local expansion of everything outside its near neighbours; "It is only this expansion which
  is evaluated"; near neighbours directly. The richer analytic structure "permits a large number of modifications and
  optimizations which are not available to other hierarchical schemes" (symmetry to reduce shifts; cheaper
  translation).
- Law: total "approximately N p + 29 (N/s) p^2 + N p + 9N s" (garbled as "N N p + 29 s p2 + N p + 9N s"; lines
  1420-1425): forming expansions, shifting, evaluating local expansions, near neighbours. "Choosing s = p, this yields
  40N p" (lines 1428-1430).
- Sizes: timings from Hrycak and Rokhlin, N = 400, 1600, 6400, 25600: T_HR 0.5, 2.3, 8.7, 34.7; T_CGR 1.4, 5.2, 25.8,
  110.6; T_dir 1.0, 17.1, 285.2, (4400); errors E_HR 3.5e-13, 1.1e-12, 4.9e-13, 2.5e-12; E_dir 3.0e-13, 1.1e-12,
  2.7e-12, --- (lines 1443-1465; units not stated; the parenthesised direct time reads as an estimate).
- Conditions: "compares favorably with the estimate (4.12) even for modest N" (line 1436). A rudimentary complexity
  analysis of the adaptive FMM is in Carrier et al., a fuller one in Nabors et al. (line 1440).
- Cannot do: adaptive FMM complexity is not given here (line 1440).
- Depends on: P17-11, P17-13, P17-14, P17-15.
- Place: 4.3, lines 1400-1465.

## P17-17. The 3-D multipole expansion in spherical harmonics, and why the Legendre form will not do (X-113)
- What it is: 1/r~ expands in Legendre polynomials P_n(u) with u = cos gamma, but "u depends on both the source and the
  target locations. We cannot use it to expand the field due to a large number of sources"; the addition theorem
  splits P_n(cos gamma) into a sum of products of spherical harmonics of source and of target, giving Theorem 5.2:
  for k charges with |rho_i| < a and r > a, Phi(P) = sum_n sum_m M_n^m / r^{n+1} Y_n^m(theta, phi), M_n^m = sum q_i
  rho_i^n Y_n^{-m}(alpha_i, beta_i).
- Law: (5.17) truncation error "<= A/(r - a) (a/r)^{p+1}", A = sum |q_i| (lines 1795-1822).
- Sizes: none stated beyond the bound.
- Conditions: r > a (line 1765).
- Cannot do: (5.10) "does not meet our needs" (line 1562).
- Depends on: P17-4.
- Place: 5, 5.1, Theorems 5.1-5.2, lines 1467-1822.

## P17-18. The 3-D N log N scheme: 8 children, 27 neighbours, 189 in the interaction list (X-113)
- What it is: as in 2-D, a cube recursively subdivided; "In the nonadaptive case, each box has eight children, 27
  nearest neighbours and an interaction list of dimension 189"; an expansion has p^2 terms rather than p; for a target
  in a well-separated cube the error decays like (sqrt3/3)^p.
- Law: cost "approximately 189N p^2 log_8 N + 27N", "where p = log_{sqrt3}(1/[lost: epsilon])" (5.19; lines 1833-1839;
  the square roots lost in the plain copy, read from "(3/3)p" and "log3").
- Sizes: 8, 27, 189 (lines 1828-1829); error decay (sqrt3/3)^p "rather than (1/2)^p or (sqrt2/3)^p" (line 1831).
- Conditions: nonadaptive case (line 1828).
- Cannot do: none stated.
- Depends on: P17-17, P17-11.
- Place: 5.2, lines 1824-1839.

## P17-19. The 3-D FMM: translations, operation count, and the M2L accuracy catch (X-113)
- What it is: Theorems 5.3 (multipole translation), 5.4 (multipole to local, |rho| > (c+1)a, c > 1) and 5.5 (local
  translation) give an upward pass (form at finest, merge by 5.3) and a downward pass (interactions by 5.4, passed down
  by 5.5). "There is a catch": for two unit cubes A (sources) and B (targets), the worst multipole error decays like
  (sqrt3/3)^p (sqrt3/2 the radius of the sphere enclosing A, 3/2 the shortest distance to B), but the conversion to a
  local expansion in B depends on the sphere enclosing B too and has worst error of order (3/4)^p, so the FMM needs
  more terms p than the N log N scheme for the same precision. The original FMM's remedy: count "second nearest
  neighbours" as near; "the latest generation" recovers N log N accuracy without it.
- Law: (5.24) bound "sum |q_i| / (r - (a + rho)) ((a + rho)/r)^{p+1}"; (5.27) bound "sum |q_i| / (ca - a) (1/c)^{p+1}"
  (garbled; lines 1928-1946, 1996-2020); total operation count "189 (N/s) p^4 + 2N p^2 + 27N s" (garbled "189 N p4 +
  2N p2 + 27N s. s"; line 2106); "Choosing s = 2p^2, the operation count becomes approximately 150N p^2" (line 2107).
- Sizes: M2L worst case (3/4)^p against (sqrt3/3)^p (lines 2112-2114); with second-nearest neighbours the error decays
  "approximately like (0.4)^p", near neighbours 125, interaction list 875 (lines 2115-2116); M2L cost "189p^4
  operations per box", "the major obstacle to achieving reasonable efficiency at high precision" (lines 2118-2119).
- Conditions: Theorem 5.4 needs rho > (c+1)a, c > 1 (line 1955).
- Cannot do: the fix in the latest FMMs is only "sketched" (line 2117).
- Depends on: P17-17, P17-18.
- Place: 5.3, Theorems 5.3-5.5, lines 1841-2117; Fig. 10.

## P17-20. Cheaper multipole-to-local translation by rotation; diagonal forms are unstable (X-113)
- What it is: translation along the z axis needs only p^3 operations; so rotate the frame so the line between source
  and target box lies on z (p^3), shift along z (p^3), rotate back (p^3). Diagonal translation schemes need O(p^2)
  work but "are all subject to certain numerical instabilities. They can be overcome, but at additional cost".
- Law: total "189 (N/s) 3p^3 + 2N p^2 + 27N s" (garbled; line 2126); "Choosing s = 3p^{3/2}, the operation count
  becomes approximately 270N p^{3/2} + 2N p^2" (5.32; line 2150; exponents as in the plain copy "3p3/2" and "p3/2").
- Sizes: p^3 per step, three steps (lines 2122-2123).
- Conditions: none stated.
- Cannot do: diagonal O(p^2) schemes unstable without extra cost (lines 2154-2155).
- Depends on: P17-19.
- Place: 5.3, lines 2118-2155; Fig. 11.

## P17-21. Exponential (plane-wave) expansions: translation becomes multiplication (X-113)
- What it is: from an integral representation of 1/r, discretised by the trapezoidal rule in the angle and Laguerre or
  generalised Gaussian quadrature in the other variable, the multipole expansion is converted into a sum of
  exponentials. These are "direction dependent": one for each of the six faces of the cube. Translation of an
  exponential expansion "corresponds to multiplication and requires only p^2 work"; conversion from multipole to the six
  outgoing exponentials "requires 3p^3 work".
- Law: replaces "189p^4 or 189p^3 operations per box with 3p^3 + 189p^2" (lines 2235-2236); total "189 (N/s) p^2 +
  2 N p^2 + 27N s + 3 (N/s) p^3" (garbled; lines 2240-2242); "Setting s = 2p, the total operation count is about 200 N
  p + 3.5N p^2" (lines 2246-2248).
- Sizes: three-digit accuracy, p = 8, Sun SPARCStation 2: N = 1000, 8000, 64000; levels 3, 4, 5; T_Rot 13, 160, 1700;
  T_Fourier 12, 140, 1400; T_Exp 8, 67, 610; T_dir 14, 900, (58000) (lines 2250-2263). Ten digits, p = 30: N = 5000,
  40000; levels 3, 4; T_Rot 1030, 12300; T_Exp 230, 1930; T_dir 350, (22,400) (lines 2271-2283). Time units not
  stated.
- Conditions: "The new FMM has only been tested on relatively uniform distributions using a nonadaptive
  implementation" (line 2250).
- Cannot do: the 3-D version is only sketched (line 2159); adaptive and non-uniform cases untested (line 2250).
- Depends on: P17-19.
- Place: 5.4, lines 2157-2284; Fig. 12.

## P17-22. Where FMMs have been applied (X-113)
- What it is: boundary value problems for the Laplace and biharmonic equations, the Poisson equation, molecular
  dynamics, with references only.
- Law: none stated. Sizes: none stated. Conditions: none stated. Cannot do: none stated. Depends on: P17-16.
- Place: 6, lines 2285-2288.

---

# X-120. Makino, Hut, Kaplan and Saygin 2006, "A Time-Symmetric Block Time-Step Algorithm for N-Body Simulations" (makino-etal2006-blocktimesteps)

Paper, arXiv astro-ph/0604371v2. Sections: 1 introduction; 2 block time steps (2.1-2.5); 3 tests for the 2-body
problem; 4 N-body implementation (4.1 eras, 4.2 era-based iteration, 4.3 results, 4.4 the algorithm); 5 discussion;
references (lines 503-508, not entries). The figures are images; only their captions are in the plain copy.

## P17-23. Block time steps: every step a power of two below the largest (X-120 makino-etal2006-blocktimesteps; touches BT-F)
- What it is: in an individual time-step scheme each particle has its own step; in block time steps "all time step
  sizes are smaller than a maximum time step size by an integer power of two". Many particles then "share the same step
  size, which implies that their orbit integration can be performed in parallel", and the positions of all particles
  need be predicted "only once per block time step, rather than separately for each particle that needs to be moved
  forward". "For the sake of efficiency, block time steps have been the most popular".
- Law: (7), "[lost: Delta]t_n = 2^{n-1} [lost: Delta]t_1 ... where [Delta]t_1 is the maximum time step length" (plain
  copy "tn = 2n-1 t1"; the minus sign of the exponent is lost; the abstract says steps are smaller than the maximum by a
  power of two) (lines 102-105).
- Sizes: none stated.
- Conditions: "the only allowed values for the time step length are powers of two (Aarseth, 2003)" (line 28).
- Cannot do: see P17-24.
- Depends on: none.
- Place: abstract and 1, lines 6-7, 28-31; 2.2, lines 102-105.

## P17-24. Adaptive steps destroy symplecticity and time symmetry (X-120)
- What it is: two ways to keep conserved quantities from drifting: symplectic schemes (the simulation follows "a
  slightly perturbed Hamiltonian system") and time-symmetric schemes (the same trajectory "when run backward or
  forward"). "In both cases ... the introduction of adaptive time steps tends to destroy the desired properties":
  symplectic schemes are perturbed to different Hamiltonians at different step lengths and "lose their global
  symplecticity"; time-symmetric schemes set the step at the beginning of a step, so "running a step backward gives a
  slightly different length for that step". The total energy is the usual indicator of drift.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: remedies are referred to Leimkuhler and Reich (2005) (line 27).
- Depends on: none.
- Place: 1, lines 14-27.

## P17-25. Implicit iterative time symmetrisation: the step is the mean of the criterion at both ends (X-120)
- What it is: for any adaptive self-starting scheme, let f(xi_i, Delta t_i) map the state at t_i to t_{i+1}; make the
  step depend on both ends. This is implicit and "can be solved most easily through iteration": zeroth guess with the
  step from the start state only, then each iteration recomputes the step with the last guess of the end state. It
  converges "as long as the time steps are small enough and the function [Delta]t_i does not fluctuate too rapidly".
  Shown with the self-starting time-symmetric leapfrog; "All our considerations carry over to higher-order schemes, as
  long as the base scheme can be made time-symmetric when iterated to convergence", e.g. the Hermite scheme.
- Law: (1), "xi_{i+1} = f(xi_i, Delta t_i), Delta t_i = (h(xi_i) + h(xi_{i+1}))/2, where h() can be any time step
  criterion" (Hut, Makino and McMillan 1995; lines 44-64, symbols lost); iteration (2)-(5): "xi_{i+1}^(k) = f(xi_i,
  Delta t_i(xi_i, xi_{i+1}^(k-1)))" (line 83); leapfrog (6): r_{i+1} = r_i + v_i Delta t + a_i (Delta t)^2/2, v_{i+1} =
  v_i + (a_i + a_{i+1}) Delta t/2 (lines 91-93).
- Sizes: "one or two iterations suffice to get excellent accuracy, but at the cost of doubling or tripling the number of
  force calculations" (lines 64-65).
- Conditions: small steps, slowly varying step function (line 80).
- Cannot do: does not converge once steps are forced into blocks (P17-26).
- Depends on: none.
- Place: 2.1, lines 37-98.

## P17-26. The flip-flop: quantising the symmetrised step to blocks stops the iteration converging (X-120)
- What it is: take the continuous symmetrised step Delta t_{c,i} = (h(xi_i) + h(xi_{i+1}))/2 and force it to the
  block value Delta t_n for the smallest n with Delta t_n <= Delta t_{c,i}. Then the iteration need not converge: with
  h = 0.502 and dh/dt = -0.01 the iterates alternate f(xi_i, 0.5), f(xi_i, 0.25), f(xi_i, 0.5), ... "for every odd
  value of k ... and for every even value of k: the process of iteration will never converge". "Under realistic
  conditions, for slowly varying h functions and small time steps, this flip-flop behavior will not occur often, but it
  will occur sometimes, for a non-negligible fraction of the time."
- Law: (8)-(9), the block step is the Delta t_n "for the unique n value for which n = min_k { 2^{-(k-1)} [Delta t_1]
  <= (h(xi_i) + h(xi_{i+1}))/2 }" (garbled; lines 105-116); worked iterations (10)-(12) (lines 118-161).
- Sizes: with dh/dt = -0.01, flip-flop for any "0.50125 < h(xi_i) < 0.5025"; iteration converges over the rest of
  "0.5 < h(xi_i) < 1", so "flip-flopping occurs about one quarter of one percent of the time, over this interval. This
  is far too frequent to be negligible" (lines 162-166).
- Conditions: as in the example (linear decrease of h).
- Cannot do: "a straightforward extension ... does not work for block time steps, because iteration does not converge"
  (line 167).
- Depends on: P17-23, P17-25.
- Place: 2.2, lines 100-168.

## P17-27. Resolving the flip-flop by taking the smaller step: dearer, and still not time-symmetric (X-120)
- What it is: in a flip-flop take the lower of the two values. "In general, it is only at the third iteration that it
  becomes obvious that a flip-flop is occurring" (h = 0.501 gives 0.5, 0.25, then 0.25 for all higher iterations). And
  "there is still no guarantee that taking the lowest value in a flip-flop situation leads to a time-symmetric recipe";
  even without a flip-flop the block-symmetrised scheme is not time-symmetric: with h(0.00) = 0.502, h(0.25) = 0.499,
  h(0.50) = 0.499, forward integration takes Delta t = 0.5 and the subsequent backward integration takes Delta t =
  0.25. The root cause: "the very first step in any of our algorithms proposed so far has not been time symmetric ...
  this trial integration is not exhaustive: it may already go too far, or not far enough, and thereby it may simply
  overlook a type of move that the same algorithm would make if we would start out in the time-reversed direction".
- Law: none beyond the counterexample (13)-(15).
- Sizes: one iteration already gives "good results", a penalty of "a factor two compared to non-timesymmetric explicit
  integration" in force calculations per step; flip-flop resolution forces at least two iterations, "raising the penalty
  to become at least a factor of three" (lines 179-181).
- Conditions: none stated.
- Cannot do: not time-symmetric (lines 224-225).
- Depends on: P17-26.
- Place: 2.3, lines 170-225; 2.4, lines 227-230.

## P17-28. First attempt: try the largest aligned step and halve until both directions accept it; fails by huge jumps (X-120)
- What it is: "At any point in time, let us first try to make the largest step that is allowed. If that step turns out
  to be too large ... we try a step that is half that size", until "a step size that agrees with our algorithm, when
  evaluated in both time directions". Only "a mathematical criterion" (alignment of block steps) sets the largest step;
  "the physical criteria" are applied "symmetrically in both directions". At t = 0.125 the largest allowed step is
  0.125, since a larger one "in the backward direction ... would jump over t = 0". Failure: a system crawling at Delta t
  = 1/1024 that reaches t = 1 is told to try Delta t = 1, "a 1024-fold increase"; "Whatever subtle physical effect it
  was that forced us to take such small time steps, is completely ignored". A double star needs steps "far shorter
  than the orbital period"; a trial step far larger "may or may not give spuriously safe-looking results". Similar to
  Quinn et al. (1997).
- Law: none stated.
- Sizes: largest step unity, tries 1, 0.5, 0.25, ... (line 236); the 1024-fold jump (line 247).
- Conditions: none stated.
- Cannot do: not implemented in the tests, "because it is guaranteed to lead to large errors in those cases where a new
  large time step is allowed again just before pericenter passage" (line 292).
- Depends on: P17-27.
- Place: 2.4, lines 226-250; 3, line 292.

## P17-29. The time-symmetric block scheme: change by a factor two at most, increase only at even times, test from larger to smaller (X-120)
- What it is: allow at most a doubling in either time direction; then a decrease can be at most a halving, because "a
  decrease of a factor four in one direction in time would automatically translate into an increase of a factor four in
  the other direction". A block step of size 1/2^k joins two times, one of the form Z/2^(k-1) (an "even time" for that
  step size) and one "odd". Algorithm: find the size of the last step and whether the current time is even or odd for
  it. At an odd time: try the same size; if it passes the symmetry test (Eq. 9) on iteration keep it, else halve. At an
  even time: try doubling, then the same, else halve ("no further testing is needed"). "The direction of consideration
  is always from larger to smaller, never from smaller to larger. This guarantees that we do not run into the flip-flop
  problem."
- Law: the rules above; even time "t = Z/2^(k-1), with Z an integer" (lines 260-263).
- Sizes: for Delta t = 0.125, even times 0, 0.25, 0.5, 0.75, 1; odd times 0.125, 0.375, 0.625, 0.875 (line 264).
- Conditions: the step criterion must be strict: if steps are too large the criterion may ask to shrink by a factor of
  four, the algorithm can shrink by only two, "which may imply an unacceptably large step"; "if our time step criterion
  is sufficiently strict ... it will be able to resolve the gradients ... gracefully through halving and doubling"
  (lines 255-258).
- Cannot do: none stated here.
- Depends on: P17-23, P17-25.
- Place: 2.5, lines 251-275.

## P17-30. The two-body test of four schemes (X-120)
- What it is: a bound two-body orbit with eccentricity e = 0.99, period T = 2. Schemes: 0) the original continuous
  time-symmetric scheme, five iterations per step; 1) block steps with a fixed number of iterations, five; 2) block
  steps, variable iterations: if after five the fourth and fifth differ, take the smaller; 3) the scheme of P17-29.
  Errors from largest to smallest: 1, 2, 3, 0. Within an orbit errors are "far larger than the systematic error that is
  generated during a full orbit", so the error is also shown once per orbit at apocentre. Schemes 1 and 2 "both show a
  linear drift in energy. This is a clear sign of the fact that they violate time symmetry"; scheme 3 gives "a time
  dependency that looks like a random walk. This may well be the best that can be done with block time steps, when we
  require time symmetry."
- Law: none stated.
- Sizes: e = 0.99; T = 2; five iterations (lines 277-291); Fig. 3 covers ten times the duration of Fig. 2 (line 296).
- Conditions: N = 2, where block and individual steps are not really needed; used "to implement and test our basic
  ideas in the simplest case" (lines 311-313).
- Cannot do: figure values are not in the plain copy (images).
- Depends on: P17-29.
- Place: 3, lines 276-309; Fig. 1-3 captions.

## P17-31. Eras: cut the history at a maximum step so the circular dependence on the future is finite (X-120)
- What it is: to set particle i's step at t one needs every particle j at t; a j with a longer step must be interpolated
  "between ... times earlier and later than t", but j's future depends on i's orbit and so on i's step: "a circular
  dependence", and following it one "would have to know the complete future of a whole simulation". Remedy: impose a
  maximum step Delta t_max; from t0 all particles reach t1 = t0 + Delta t_max "by making one or more steps. At that
  time, all particles will be synchronized", so symmetry is worked within [t0, t1] "without the need for any
  information about any particle at any time t > t1". "We divide and conquer: we split the total history of our
  simulation into a number of smaller periods, which we call eras."
- Law: era length = Delta t_max "or ... an integer multiple of [Delta]t_max, whatever turns out to be the most
  convenient" (lines 330-331).
- Sizes: none stated.
- Conditions: t0 and t1 chosen as integer multiples of the era length (lines 407-408).
- Cannot do: none stated.
- Depends on: P17-23.
- Place: 4.1, lines 314-331.

## P17-32. Era-based iteration: a forward pass stores every state, later passes interpolate and symmetrise (X-120)
- What it is: zeroth iteration: "standard forward integration, with the usual kind of non-time-symmetric block step
  algorithm, for the complete duration of our era", storing positions and velocities (and higher derivatives if needed)
  for all steps of all particles. Each later iteration integrates the whole era again with two differences: the force
  from j on i uses j "interpolate[d] ... using stored positions and velocities of particle j at slightly earlier and
  later times, using a time symmetric interpolation scheme" instead of extrapolation; and i's step is symmetrised, with
  the step estimate at the start of the step "from the current iteration" and at the end "from the previous iteration".
  Step criterion and symmetrisation: the step sizes the criterion gives at both ends must not be smaller than the step
  used, i.e. the step is "the minimum of the two"; "We could have taken the average, but here we have used the minimum
  value, for simplicity."
- Law: (16), "Delta t_i = eta min_j |r_ij| / |v_ij|, where eta is a constant parameter" (lines 349-350).
- Sizes: none here (see P17-33).
- Conditions: leapfrog as base; "Generalizations to higher-order schemes are somewhat more complex, but follow the same
  basic logic" (lines 347-348).
- Cannot do: none stated.
- Depends on: P17-31, P17-29.
- Place: 4.2, lines 332-352.

## P17-33. N-body results: N = 100 and N = 512 (X-120)
- What it is: random Plummer models in standard N-body units; each run integrated without and with symmetrisation. "All
  runs without time symmetry show a systematic drift in energy, while no such systematic tendency is visible for time
  symmetrized runs. Among the twenty non-symmetrized runs, even the best result came out worse than the worst result
  among the symmetrized runs." The symmetrised bundle spreads "in square-root-of-time fashion like a random walk"; the
  non-symmetrised lines "show a systematic, near-linear decrease in energy". At N = 512 the second and third iterations
  "already show a dramatic improvement"; a different initial condition "changes the details but not the overall
  picture".
- Law: none stated.
- Sizes: G = 1, M = 1, E_tot = -1/4; 50 time units; maximum step 1/64; eta = 0.1; Plummer softening 0.01 (N = 100);
  forty integrations from twenty realisations; six iterations "to guarantee sufficient convergence"; "at least three
  iterations were necessary to achieve high accuracy" (lines 354-366); N = 512 softening 1/512, other parameters the
  same (lines 369-371).
- Conditions: small softening, so errors come from close encounters (line 375).
- Cannot do: figure values are not in the plain copy.
- Depends on: P17-32.
- Place: 4.3, lines 353-373; Fig. 4-6 captions, lines 359-361, 386-395.

## P17-34. Why the gain grows with N and with duration, and when it is not worth it (X-120)
- What it is: errors are "largely generated by close encounters ... dominated by weak encounters"; if symmetrisation
  replaces their systematic effect by a random one, linear drift becomes square-root drift. Whether to prefer it
  "depends on the number of particles and the duration of the integration": at N = 100 the error is about ten times
  smaller, "but the same effect could be achieved in a computationally cheaper way by reducing the step size by a factor
  of 10"; for large N and very long integrations symmetrisation is "clearly better" (error grows as sqrt t against t).
- Law: weak encounters within the inter-particle distance (of order N^{-1/3}) per time unit: "O(N^{4/3})"; symmetrised:
  "O(N^{2/3})"; "the relative reduction in the total energy error, due to time symmetrization, grows with N, as
  N^{2/3}" (lines 376-379; the exponent signs as read from the plain copy "N 1/3", "N 4/3", "N 2/3").
- Sizes: N = 100 error about a factor 10 smaller (line 380); a globular cluster of 10^6 stars needs at least 10^5
  half-mass crossing times; core crossing time at least 100 times shorter; core particles followed for as many as 10^7
  local crossing times; sqrt t against t gives "roughly 10^3.5" in energy error; with a second-order scheme "a factor
  of 100 difference in the necessary step size", fourth-order "a factor of ten"; "even applying five iterations will
  produce a gain of a factor two" against cutting the step tenfold (lines 389-401).
- Conditions: as above.
- Cannot do: "To prove that this will be the case for realistic applications clearly requires further detailed
  investigations, beyond the scope of the current paper" (lines 487-488).
- Depends on: P17-33.
- Place: 4.3, lines 374-401.

## P17-35. The algorithm in detail: prediction, the "occasional miss", rigidly shifted interpolation, trapezoidal correction (X-120)
- What it is: first pass, standard block steps with the predictor-corrector leapfrog (17); particles j with longer steps
  are predicted to i's time (position second-order, velocity first-order, since the velocity difference enters Eq. 16);
  every r_new, v_new is stored. Later iterations: let Delta t be the criterion's step at t and Delta t_p the block step
  not exceeding it; one needs the criterion at t + Delta t_p. If i ended a step at that time in the previous iteration,
  test the criterion there and halve Delta t_p if it is smaller; if not ("we are not in luck"), adopt the forward step
  and wait for a later iteration: "This occasional miss explains why the iteration procedure often requires several
  iterations before accurate time symmetry can be obtained." Positions of j: linear interpolation between stored
  previous-iteration points, the old segment "shift[ed] ... rigidly" by the difference between its start in the current
  and previous iteration; if the current start is unavailable the shift is zero, "postponing further accuracy
  improvement until the next iteration". Corrector: trapezoidal, velocity first, then position.
- Law: (17) r_new = r_old + v_old Delta t + a_old Delta t^2/2, v_new = v_old + (a_old + a_new) Delta t/2 (lines
  412-415); (18) r_p,j = r_j + v_j(t - t_j) + a_j(t - t_j)^2/2, v_p,j = v_j + a_j(t - t_j) (lines 425-429); (19)
  r_p = (1 - f) r_s + f r_e + [lost: Delta] r_s, f = (t - t_s)/(t_e - t_s) (lines 447-451); (20) [Delta] r_s = r_s,new
  - r_s (line 454); (21)-(22) v_c,new = v_old + Delta t (a_old + a_new)/2, r_c,new = r_old + Delta t (v_old +
  v_c,new)/2 (lines 466-469).
- Sizes: none stated.
- Conditions: code published (footnote 5, line 421).
- Cannot do: none stated.
- Depends on: P17-32.
- Place: 4.4, lines 403-473.

## P17-36. What the era store costs and buys: memory against CPU by the choice of era length (X-120)
- What it is: in an era "all positions and velocities of all particles are stored in memory", kept from one iteration to
  the next. This "prevents sudden surprises": a particle that suddenly gains speed and nears one with a long step, or a
  supernova that others "normally only notice when the[ir] current time step has finished"; after the first iteration
  all particles "have access to full knowledge about these unexpected events" and adapt during iteration. Memory: with
  a large era "memory use is increased significantly"; for CPU-limited work "this may not be much of a concern"; where
  memory matters, take an era "close to the harmonic mean of the time steps of all particles": half the cost of the
  non-symmetric scheme then lies with particles whose steps are shorter than the era, and particles with longer natural
  steps are shortened to the era, "the total increase in time steps [being] less than a factor two".
- Law: era about the harmonic mean of all particles' time steps (line 492).
- Sizes: memory "less than twice the memory requirement of non-symmetric schemes, at a CPU performance penalty of less
  than a factor two" (lines 490-491).
- Conditions: as stated.
- Cannot do: "The reason that our scheme is somewhat complicated is purely empirical: all else failed"; whether it is
  the simplest such scheme "is an open question ... we certainly have no mathematical proof" (lines 494-496);
  higher-order applications left to "a future paper" (line 479).
- Depends on: P17-31, P17-32.
- Place: 5, lines 475-496.

---

# X-122. Trenti and Hut 2008, "Gravitational N-body Simulations", Scholarpedia (trenti-hut2008-nbody-review)

Review article, arXiv 0806.3950. Sections: 1 introduction; 2 astrophysical domains and timescales; 3 Newtonian
gravity methods (3.1 direct to 3.8 celestial mechanics); 4 mean field methods; 5 hardware; 6 simulation environments;
7 suggested readings; 8 open source codes; references (lines 276-290; 7, 8 and references not entries).

## P17-37. Fixed steps cannot hold accuracy, and a shared adaptive step freezes the system (X-122 trenti-hut2008-nbody-review; touches BT-F)
- What it is: the force has a singularity as two particles approach, "which can lead to arbitrarily large relative
  velocities"; the equations are non-linear, so the singularities "are movable, that is they depend on the specific
  choice of initial conditions" (in linear ODEs they do not). "Therefore constant timestep methods are unable to
  guarantee a given accuracy ... and lead to unphysical accelerations during close encounters, which in turn may
  create unbound stars. A shared adaptive timestep scheme can correctly follow a close encounter, but the price is paid
  in terms of efficiency as all the other particles of the system are evolved on the timescale of the encounter".
- Law: (1), F_i = -G sum_{j != i} m_i m_j (r_i - r_j)/|r_i - r_j|^3 - grad Phi_ext(r_i) (lines 15-19).
- Sizes: the encounter timescale "may be several orders of magnitude smaller than the global timescale, resulting
  essentially in a freezing of the system" (line 30); G = 6.67300 x 10^-11 m^3 kg^-1 s^-2 (line 19).
- Conditions: none stated.
- Cannot do: an analytical solution exists "only for up to two bodies" (line 21).
- Depends on: none.
- Place: 1, lines 14-30.

## P17-38. Softening: suppress the interaction below a length, at the price of the dynamics (X-122)
- What it is: modify gravity at small scales with a smoothing length epsilon, "a typical distance below which the
  gravitational interaction is suppressed". Finite-size kernels with continuous force derivatives limit the error and
  the effect beyond epsilon. "This strategy effectively suppresses binary formation and strong gravitational
  interactions, but at the price of altering the dynamics of the system." In collisionless runs softening is used
  "not only for computational convenience to limit the maximum relative velocity during close encounters but
  especially to prevent artificial formation of binaries", because a simulation particle stands for many real ones;
  "two body relaxation is driven by close as well as by distant encounters, so softening does not suppress it".
- Law: (2), F_i = -sum_{j != i} G m_i m_j (r_i - r_j) / (|r_i - r_j|^2 + epsilon^2)^{3/2} (lines 31-34).
- Sizes: galaxies hold 10^11 stars, simulations "typically use only N ~ [10^6 : 10^9]" (line 92).
- Conditions: "In principle any numerical method that has a small scale softening is appropriate for following
  collisionless dynamics" (lines 93-94).
- Cannot do: does not suppress two-body relaxation (line 93); alters the dynamics (line 36).
- Depends on: P17-37.
- Place: 1, lines 31-36; 2.2, lines 89-94.

## P17-39. The cost of direct summation (X-122)
- What it is: for a fixed number of steps the work "scales as N^2, as the evaluation of the force on each particle
  requires to take into account contributions from all other members".
- Law: O(N^2) per step (line 37).
- Sizes: one core at about 5 GFlops, 10 floating point operations per pair: one force evaluation about 1 second for
  N = 10^4, "more than a week for N = 10^7" (lines 38-39).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: 1, lines 37-39.

## P17-40. The method is chosen by timescale and collisionality (X-122)
- What it is: "the most appropriate technique to use depends on the specific context, and in particular on the
  timescale and collisionality of the problem". A system reaches dynamic (virial) equilibrium in a few crossing times;
  then it evolves by two-body relaxation toward equipartition. Galaxies and dark matter halos have relaxation times
  "much longer than the life of the Universe and are thus considered collisionless"; globular and open clusters are
  collisional ("the relaxation time is shorter than their age"); relaxation is suppressed when one body dominates the
  potential (solar system). Bound subsystems (binaries) form in close encounters of three or more and are "best
  followed through direct, unsoftened, N-body techniques". Four domains, "each requiring a different numerical
  technique to guarantee maximum performance and accuracy": celestial mechanics (very high accuracy against time
  discretisation and round-off); dense stellar systems (relaxation timescale, correct short-range interactions); the
  sphere of influence of a massive black hole ("a difficult hybrid", post-Newtonian terms near the hole); galaxy
  dynamics and cosmology (mean field, softening).
- Law: T_cr ~ 1/sqrt(GM/R^3) (line 50, root lost); virial equilibrium 2K/|W| = 1 (line 51); "T_rel ~ N/log(0.11N)
  T_cr" (line 54).
- Sizes: none beyond the laws.
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: none.
- Place: 2, 2.1, lines 43-64; 2.4, lines 122-138.

## P17-41. The mean-field reduction: from 6N+1 to 6+1 dimensions when relaxation is slow (X-122)
- What it is: the N-body solution is a trajectory in a 6N+1 dimensional phase space; "If the number of particles is
  large enough, that is if the two body relaxation time is long compared to the time-frame one is interested in, then a
  statistical description of the problem is possible", in terms of a single-particle distribution function f(x, v, t)
  that "uniquely defines all the properties of the system", governed by the collisionless Boltzmann equation with the
  Poisson equation. In practice it is "usually solved by sampling the initial distribution function and then by
  evolving the resulting N-body system" with small-scale softening.
- Law: (3), Df/Dt = df/dt + v . grad_x f - grad_x Phi_T . grad_v f = 0; (4), laplacian Phi = 4 pi G rho, rho = integral
  f d^3v (lines 76-89).
- Sizes: 6N+1 to 6+1 dimensions (lines 66-71).
- Conditions: relaxation time long against the time-frame (line 70).
- Cannot do: none stated.
- Depends on: P17-40.
- Place: 2.2, lines 65-94.

## P17-42. Encounters as a collision operator: Markov, local, weak; Monte Carlo and Fokker-Planck (X-122)
- What it is: for collisional systems the Boltzmann equation gets a collision operator C[f], "the probability for
  particles to enter/leave a phase space element as a result of gravitational encounters", built assuming encounters
  are "1. Markov processes, that is C depends only on the present state of the system; 2. local, that is only the
  velocity of the particles are changed and not their positions; 3. weak, that is the typical velocity change is much
  smaller than the velocity itself". Under these, Monte Carlo methods follow test particles whose velocities are
  perturbed at each step "by random fluctuations accordingly to the assumed form for the collision operator", which
  depends on computed cross sections for two, three and four body encounters.
- Law: (5), Df/Dt = C[f] (line 98).
- Sizes: Monte Carlo complexity "linear with the number of particles"; realistic N > 10^5 with a serial code (lines
  231-232).
- Conditions: the three assumptions (lines 105-112). "The method is ideal for exploring grids of initial conditions,
  after proper validation through comparison with direct integration" (line 232).
- Cannot do: none stated.
- Depends on: P17-41.
- Place: 2.2, lines 95-114; 4.2, lines 228-232.

## P17-43. The Jeans equations do not close (X-122)
- What it is: velocity moments of the Boltzmann equation give the Jeans equations; the first three are formally the
  Navier-Stokes equations for a self-gravitating gas (so N-body algorithms also serve fluid dynamics, e.g. SPH). But
  Navier-Stokes assume a highly collisional system and close with an equation of state; "The Jeans Equations are
  instead an infinite open set, where the n-th velocity moment depends on the n-th+1 moment."
- Law: as quoted (line 121).
- Sizes: none stated. Conditions: collisionless limit (line 119). Cannot do: no closure stated. Depends on: P17-41.
- Place: 2.3, lines 115-121.

## P17-44. Direct methods: exact force, individual steps, regularised encounters; limited by cost and load imbalance (X-122)
- What it is: direct methods "do not introduce approximations in the solution of the equations of motions and thus
  deliver the highest accuracy at the price of the longest computation time". Adaptive (individual) time steps,
  commonly a fourth-order Hermite integrator; close encounters and bound subsystems "treated exactly in terms of
  Kustaanheimo-Steifel transformations" (a perturbative approach over the analytic two-body solution); for several
  strongly interacting particles, chain regularisation recasts the problem "in terms of a series of separate
  Kustaanheimo-Steifel interactions". "The algorithm can be parallelized, but in practice load imbalances may saturate
  the gain in efficiency", so some of the heaviest runs use special-purpose hardware.
- Law: O(N^2) per step (line 153).
- Sizes: for globular clusters "about N = 20000 is the practical limit for a serial run, as such a run takes about 1000
  cpu hours"; 10^6 particles for a similar number of relaxation times "about 10^8 cpu hours" (lines 158-159); 2008
  direct codes reach N = 10^5 over a relaxation time (line 146).
- Conditions: none stated.
- Cannot do: Hubble-time runs of large N (lines 157-159).
- Depends on: P17-37.
- Place: 3, lines 139-149; 3.1, lines 152-161.

## P17-45. Tree codes: one opening angle, low average error, unbounded worst case, no momentum conservation (X-122; touches BH4, BT-E)
- What it is: "a fast, general integrator for collisionless systems, when close encounters are not important and where
  the force contributions from very distant particles does not need to be computed at very high accuracy". Small-scale
  interactions are typically softened; distant groups are replaced by multipole expansions about their centres of mass.
  The long-range error is "controlled by a single parameter (the so called opening angle) that determines how small and
  distant a group of particles must be to use the approximation. This strategy works well to keep the average force
  error low, but a worst case scenario analysis highlights that unbound errors can arise for rare, but astrophysically
  reasonable configurations, such as that of the classic 'exploding galaxy' (Salmon & Warren 1994). In addition, force
  errors from the tree code may lead to violation of momentum conservation." Typical codes expand to quadrupole order
  and build the hierarchy "using a recursive binary splitting algorithm". "The tree does not need to be recomputed from
  scratch at every timestep, saving significant cpu time."
- Law: computation time O(N log N) (line 165).
- Sizes: "Systems with several hundred thousands of collisionless particles can be easily simulated on a GFlops
  workstation for a Hubble time" (lines 170-173).
- Conditions: collisionless; close encounters unimportant (line 163); but see McMillan and Aarseth 1993 for unsoftened
  use (line 164).
- Cannot do: worst-case error unbounded; momentum not conserved (lines 167-169). How the tree is kept without
  recomputing is not described.
- Depends on: P17-38.
- Place: 3.2, lines 162-173.

## P17-46. The fast multipole method: nearby sinks share the far field; symmetric treatment conserves momentum (X-122)
- What it is: "A standard tree code implementation does not take advantage of the fact that nearby particles will be
  subject to a similar acceleration due to distant groups of particles"; the FMM "uses a multipole expansion to compute
  the force from a distant source cell within a sink cell". "One advantage ... is that the symmetry in the treatment of
  sink and source cells with respect to the multipole expansion can guarantee an exact conservation of the momentum."
  Implementations: Dehnen's Cartesian scheme (GyrfalcON), PKDGRAV.
- Law: "claimed to reduce the complexity from O(N log(N)) to O(N), but the exact scaling seems implementation dependent
  and has been debated in the literature" (lines 176-177).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: the O(N) claim is debated (line 177).
- Depends on: P17-45.
- Place: 3.3, lines 174-180.

## P17-47. Particle-mesh: a grid potential, a mass-assignment kernel used both ways, poor short range (X-122)
- What it is: the potential is built on a grid from the density by solving the Poisson equation; "Particles do not
  interact directly between each other but only through a mean field"; this "essentially softens the gravitational
  interactions at small scales, that is below the cell length". Mass is split to cells by a kernel: all to one cell
  "leads to significant force fluctuations", reduced by cloud-in-cell or triangular-shaped-cloud kernels. Poisson is
  solved by FFT (or e.g. successive over-relaxation). The grid force is assigned back "using the same kernel employed
  for the density field construction, in order to avoid spurious self forces".
- Law: "linear complexity in the number of particles and (O(N_g log(N_g)) in the number of grid cells" (line 188).
- Sizes: cloud in cell 8 points, triangular shaped cloud 27 points (lines 185-186).
- Conditions: none stated.
- Cannot do: "the force is a poor approximation of Newton's law up to several grid spacing of distance" (line 189).
- Depends on: none.
- Place: 3.4, lines 181-189.

## P17-48. Adaptive mesh refinement: refine where the estimated truncation error is largest (X-122)
- What it is: grid elements are concentrated where more resolution is needed; one way is "to first construct a
  low-resolution solution of the Poisson Equation and then to progressively refine regions where the local truncation
  error (estimated through the Richardson extrapolation) is highest". "A multigrid structure needs to take into account
  issues such as matching the solution at the grid interfaces." Suited to cosmology (ENZO).
- Law: none stated. Sizes: none stated. Conditions: none stated. Cannot do: none stated.
- Depends on: P17-47.
- Place: 3.5, lines 190-197.

## P17-49. Self-consistent field: expand in a basis; accurate when the basis fits, so not general (X-122)
- What it is: density and potential expanded in orthogonal eigenfunctions. It "guarantees at fixed computational
  resources a higher accuracy than the tree code and the particle mesh algorithms, provided that the set of basis
  function is appropriately selected. This limits in practice a general application of the method"; it is competitive
  for stability studies of systems built from distribution-function models.
- Law: none stated. Sizes: none stated.
- Conditions: a suitable basis (line 201).
- Cannot do: general application (line 201).
- Depends on: none.
- Place: 3.6, lines 198-202.

## P17-50. P3M and PM-tree: mean field far, direct near; clustering pushes the near part to N^2 (X-122; touches BT-F's far/near split)
- What it is: couple "a mean field description on large scales with a direct, softened, treatment of the gravitational
  interactions on distances of the order of or below a few grid spacing" (P3M). "However in presence of strong
  clustering a large number of particles will interact directly between each other, slowing down significantly the
  computation to O(N^2)." Remedies: adaptive meshes refined at high density, or a tree code for the short range
  (PM-tree, e.g. Gadget2).
- Law: adaptive P3M cost "scales as O(N log(N)), like in a tree code" (lines 207-208).
- Sizes: none stated.
- Conditions: strong clustering (line 206).
- Cannot do: plain P3M under clustering (line 206).
- Depends on: P17-47, P17-45.
- Place: 3.7, lines 203-209.

## P17-51. Celestial mechanics: local coordinates against round-off, perturbation theory, symplectic integrators (X-122)
- What it is: small N (N <= 20); "extremely high precision given the chaotic nature of the N-body problem". Methods use
  "local system of coordinates, to fight round-off errors in systems with a wide dynamic range", variational
  equations and perturbation theory "to take advantage of the analytical, unperturbed motion", and symplectic
  integrators.
- Law: none stated.
- Sizes: N <= 20 ("N 20" in the plain copy, symbol lost); N = 3 the smallest non-trivial (line 211).
- Conditions: one body dominates (line 125).
- Cannot do: none stated.
- Depends on: none.
- Place: 3.8, lines 210-218.

## P17-52. Grid solvers of the Boltzmann equation: memory is the bottleneck unless symmetry cuts dimensions (X-122)
- What it is: solving the 6D+time equation on a grid uses standard PDE methods, but "the bottleneck is thus the very
  large amount of memory needed"; it "is competitive if the astrophysical problem of interest presents symmetries that
  reduce the number of dimensions", e.g. a 3-D model for globular clusters with spherical symmetry in position (1D) and
  radial anisotropy in velocity (2D).
- Law: none stated.
- Sizes: "Terabites just to have a moderate resolution grid with 100 elements in each dimension" (lines 224-225).
- Conditions: symmetry (lines 225-227).
- Cannot do: none stated.
- Depends on: P17-41.
- Place: 4.1, lines 222-227.

## P17-53. Post-Newtonian corrections and full relativity, by field strength (X-122)
- What it is: near a black hole's horizon Newtonian physics is not enough; "Post-Newtonian approximations are used when
  the gravitational field does not deviate too much from the Newtonian case" and "are typically good enough" for stars
  around a black hole; "A full general relativity framework is only required to study the merging and gravitational
  waves emission of two black-holes".
- Law: none stated. Sizes: none stated. Conditions: as quoted. Cannot do: none stated. Depends on: none.
- Place: 4.3, lines 235-239.

## P17-54. Special-purpose hardware: a pipeline for the one simple kernel, a host for everything else (X-122)
- What it is: for direct simulations "the bottle neck of computation is just the evaluation of the gravitational force,
  which has a very simple expression"; GRAPE optimises "a hardware pipeline to compute (r_i - r_j)/|r_i - r_j|^3",
  interfaced with a general-purpose computer "which takes care of all the other numerical operations". GPUs appear
  superior in Flops per dollar to GRAPE-6, but "currently operate in single precision".
- Law: none stated.
- Sizes: largest collisional-timescale simulation with GRAPE-6, N = 131028 (lines 244-245); history: Holmberg 1941, 37
  particles with lightbulbs and galvanometers; early sixties up to 100 particles; 2008 up to N = 10^5 direct over a
  relaxation time, N = 10^10 for cosmology (Millennium Run), N ~ 10^6 disk/ring particles over hundreds of dynamical
  times (lines 140-148).
- Conditions: direct simulations (line 241).
- Cannot do: GPUs single precision (line 247).
- Depends on: P17-44.
- Place: 3, lines 139-149; 5, lines 240-247.

---

# X-118. Martinsson, encyclopedia entry "Fast Multipole Methods", University of Colorado at Boulder, August 2012 (fmm-encyclopedia-2012)

Encyclopedia entry. Sections: short definition; 1 introduction; 2 notation; 3 the general idea; 4 multipole
expansions; 5 a single-level method; 6 a multi-level algorithm; 7 a tree of boxes; 8 the classical FMM; 9 error
analysis; 10 adaptive trees; 11 extensions; 12 practical notes; references and figure captions (lines 1198-1481,
interleaved; the figures' box numbers are in the plain copy as bare numbers).

## P17-55. What the FMM does and what its cost depends on (X-118 fmm-encyclopedia-2012)
- What it is: rapid evaluation of "all pairwise interactions in a system of N electrical charges"; "A parameter in the
  FMM is the prescribed accuracy [lost: epsilon] to within which the electrostatic potentials and forces are computed.
  The choice of [epsilon] affects the scaling constant implied by the O(N) notation." More generally "FMM" names a
  broad class of algorithms with linear or near-linear complexity for any pairwise kernel; an important use is the
  product x -> Ax with A a dense N x N matrix from a discretised integral operator. The tree structure "enables such
  schemes to adaptively refine non-uniform charge distributions, and are well-suited for multi-core and parallel
  computing platforms".
- Law: direct O(N^2); FMM O(N); "A more precise estimate of the time required (in d dimensions) is O(N log^(d-1)(1/
  [epsilon])) as [epsilon] -> 0" (line 5).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P17-56 to P17-62.
- Place: short definition, lines 1-10.

## P17-56. A smooth kernel between separated boxes has low rank: P(M + N) work instead of MN (X-118)
- What it is: "the kernel g(x, y) ... is smooth when x and y are not close". For sources in one box and targets in
  another, g is approximated by a short sum of tensor products of rank P (the "interaction rank"); then the sum is
  done in two steps: compress the sources into P numbers, expand them at the targets. "The power of this observation
  stems from the fact that high accuracy is achieved even for small P when the regions ... are moderately well
  separated." In matrix terms the M x N block "admits an approximate rank-P factorization A ~ B C", so Aq ~ B(Cq). When
  targets and sources coincide no one such relation holds for all pairs, so the domain is cut into pieces, distant
  pieces interact through such approximations and close points directly: "exploiting rank-deficiencies in off-diagonal
  blocks of A".
- Law: (5), "g(x, y) ~ sum_{p=0}^{P-1} B_p(x) C_p(y), when x in [target box], y in [source box]"; (6)-(7) the two
  steps; "evaluating (4) directly requires M N operations, evaluating (6) and (7) requires only P (M + N) operations"
  (lines 64-93).
- Sizes: none stated.
- Conditions: the boxes "moderately well separated" (line 94).
- Cannot do: no single relation for coinciding source and target sets (lines 98-99).
- Depends on: none.
- Place: 3, lines 52-103.

## P17-57. Outgoing and incoming expansions and the three translation operators (X-118)
- What it is: for a source box with centre c, the series for log(x - y) gives the outgoing expansion q^ (P numbers), "a
  compact representation of the sources ... It contains all information needed to evaluate the field ... when x is a
  point 'far away'". For the target box the field of those sources is harmonic, so it has a convergent local series
  about the target centre whose coefficients v^ (the incoming expansion) follow from q^. As matrices: T^ofs
  (outgoing-from-sources, P x N_source), T^ifo (incoming-from-outgoing, P x P), T^tfi (targets-from-incoming, entries
  (x_i - c)^(p-1)). These three are the factors of an approximate rank-P factorisation of the block. Remark 1: the
  original names are "multipole expansion" and "local expansion", and incoming-from-outgoing is "often called the
  'multipole-to-local' or 'M2L' operator"; the names are used "even in summation schemes where the expansions have
  nothing to do with multipoles". Fig. 2: the diagram "commutes to high precision".
- Law: (10), the series converges "whenever |y - c| < |x - c|"; "When the sum is truncated after P - 1 terms, the error
  incurred is roughly of size (|y - c|/|x - c|)^P" (lines 143-191); (11) outgoing coefficients; (13) incoming from
  outgoing; (14) "A(I_tau, I_sigma) ~ T^tfi T^ifo T^ofs", sizes "N_tau x N_sigma ~ N_tau x P, P x P, P x N_sigma"
  (lines 507-522).
- Sizes: as in (14).
- Conditions: convergence condition as quoted.
- Cannot do: none stated.
- Depends on: P17-56.
- Place: 4, lines 105-528; Fig. 2, lines 1217-1252.

## P17-58. A single-level method: one grid, neighbours direct, the rest by expansions; O(N^{4/3}) at best (X-118)
- What it is: cut the domain into m x m equal boxes. For each box, its neighbour list (boxes that touch it) and its
  far-field list (the rest). Three steps: (1) outgoing expansion of every box; (2) every box's incoming expansion as
  the sum of T^ifo applied to every far box's outgoing expansion; (3) at every box expand the incoming expansion at
  its targets and add the box's own and its neighbours' sources directly. The cost depends on m: "If the number m^2 of
  boxes is large, then Steps 1 and 3 are cheap, but Step 2 is expensive."
- Law: "The optimal choice is m^2 ~ N^{2/3}, and leads to overall complexity O(N^{4/3})" (lines 657-658).
- Sizes: neighbour list "between 3 and 8" boxes "depending on where [the box] is located in the grid" (line 576).
- Conditions: none stated.
- Cannot do: "does not achieve O(N) complexity" (line 531).
- Depends on: P17-57.
- Place: 5, lines 530-658; Fig. 3.

## P17-59. The multi-level idea: build outgoing upward from children, convert each at its own length scale downward (X-118)
- What it is: the domain is split into a tree of boxes and the sum is done in two passes. Upward: outgoing expansions
  for all boxes; a leaf's from its sources, a parent's "not directly from the sources located in the box, but from the
  outgoing expansions of its children, which are already available". Downward: incoming expansions for all boxes, by
  converting outgoing ones; "The trick is to organize the computation so that each conversion happens at its
  appropriate length-scale". The leaf's incoming expansion comes from "the outgoing expansions of a set of O(log N)
  boxes that are sufficiently well-separated from the target that the expansions are all accurate". Two more operators:
  T^ofo (outgoing-from-outgoing, re-centre a child's outgoing expansion at its parent) and T^ifi
  (incoming-from-incoming, re-centre a parent's incoming expansion at its child), both P x P.
- Law: (15) and (16), the re-centring series (lines 677-730).
- Sizes: O(log N) boxes per leaf (line 669); T^ofo and T^ifi P x P (line 796).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P17-57.
- Place: 6, lines 661-796; Fig. 6.

## P17-60. The tree of boxes and its lists: parent, children, neighbours, interaction list (X-118; touches P17-11)
- What it is: split the root square into 4^L equal leaves, L chosen "large enough that each box holds only a small
  number of points"; merge by fours to the root. Level 0 is the root, L the leaves. Lists for a box tau: parent; children
  L^child; neighbours L^nei, "boxes on the same level that directly touch"; interaction list L^int, all boxes sigma
  such that "(1) [they] are on the same level, (2) [they] do not touch, and (3) the parents of [them] do touch".
- Law: the three conditions of the interaction list (lines 890-927).
- Sizes: "The optimal number of points to keep in a box depends on many factors, but having about 100 points per box is
  often reasonable" (line 799); Fig. 5: the neighbour list of box 35 is {28, 29, 34, 36, 37, 40, 46, 48} (line 1476),
  its interaction list 27 boxes in the figure (lines 1422-1442; counted from the figure's numbers in the plain copy,
  not stated in the text).
- Conditions: a fully populated tree, for "relatively uniform particle distributions" (lines 1157-1158).
- Cannot do: none stated.
- Depends on: P17-59.
- Place: 7, lines 798-927; Fig. 4-5, lines 1354-1476.

## P17-61. The classical FMM in five steps; operators precomputed because the tree gives few distinct offsets (X-118)
- What it is: find a minimal square holding all points; build the tree; fix P ("a larger P gives higher accuracy, but
  also higher cost"). (1) outgoing expansions on the leaves from sources; (2) outgoing expansions on all parents, "from
  finer to coarser levels so that when a box is processed, the outgoing expansions for its children are already
  available"; (3) each box's incoming expansion from the boxes of its interaction list; (4) "from coarser to finer
  levels", add the parent's incoming expansion re-centred to the child; (5) at each leaf, expand the incoming
  expansion at the targets and add the near field directly. "The translation operators ... can all be pre-computed
  since they depend only on P and on the vectors c_sigma - c_tau. The tree structure of the boxes ensures that only a
  small number of values of c_sigma - c_tau are encountered." Remark: for a leaf, the near field is itself plus its
  neighbours (direct); the far field is the union of the interaction lists of the box and of all its ancestors, each
  handled by those boxes' outgoing expansions.
- Law: the five formulas (lines 933-998); far field = union over the box and its "list of ancestors" L^anc of their
  interaction lists (lines 1117-1147).
- Sizes: none stated.
- Conditions: order constraints as quoted (steps 2 and 4).
- Cannot do: none stated.
- Depends on: P17-57, P17-59, P17-60.
- Place: 8, lines 929-1147; Fig. 6, lines 1478-1479.

## P17-62. Error: the global error is about the local truncation error; P from the tolerance (X-118)
- What it is: all expansions are truncated to P terms. "An analysis of how such errors could propagate through the
  transformations across all levels is technically complicated, and should seek to estimate both the worst case error,
  and the statistically expected error. As it happens, the global error is in most cases similar to the (worst case)
  local truncation error".
- Law: error "scales roughly as alpha^P, where alpha = sqrt2/(4 - sqrt2) = 0.5469..." (line 1151, roots lost in the
  plain copy, read from the value); "P ~ log(epsilon)/log(alpha)" (line 1153); "the asymptotic complexity of the 2D FMM
  is O(P N) (if one enforces that each leaf node holds O(P) sources)", so the overall complexity scales "as log(1/
  epsilon) N as epsilon -> 0 and N -> infinity" (lines 1154-1155).
- Sizes: alpha = 0.5469 (line 1151).
- Conditions: "in most cases" (line 1150); O(P) sources per leaf (line 1154).
- Cannot do: the propagation analysis is not given (reference [5], Darve) (line 1150).
- Depends on: P17-61.
- Place: 9, lines 1149-1155.

## P17-63. Adaptive trees, and where the FMM has competitors (X-118; touches P17-12)
- What it is: for non-uniform distributions "locally adaptive trees perform much better"; "The only modification
  required ... is that some outgoing expansions need to be broadcast directly to target points, and some incoming
  expansions must receive direct contributions from source points in certain boxes". When sources are uniform in a box,
  P3M competes: "somewhat easier to implement, and can be very fast since they leverage the remarkable speed of
  FFT-accelerated Poisson solvers. However, the FMM has few competitors for non-uniform point distributions", e.g.
  discretised boundary integral equations.
- Law: none stated. Sizes: none stated.
- Conditions: uniform against non-uniform distributions (lines 1157-1163).
- Cannot do: the adaptive version is described only by its modification (reference [2]).
- Depends on: P17-61.
- Place: 10, lines 1157-1163.

## P17-64. Three dimensions: the direct extension performs poorly (X-118; touches P17-18, P17-19)
- What it is: in R^3 replace log|x - y| by 1/|x - y|, the series by spherical harmonics, the quad-tree by an oct-tree;
  "the resulting algorithm performs quite poorly (especially at high accuracies) for two reasons": the interaction list
  grows and the number of expansion terms grows. Accelerated outgoing-to-incoming conversions exist [11].
- Law: terms for accuracy epsilon grow "from O(log(1/epsilon)) in 2D to O(log(1/epsilon)^2) in 3D" (lines 1170-1171).
- Sizes: interaction list "grows from 27 in 2D to 189 in 3D" (line 1170).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P17-61.
- Place: 11.1, lines 1165-1172.

## P17-65. Oscillatory kernels: ranks grow with box size, so the basic scheme breaks for large domains (X-118)
- What it is: for the Helmholtz (and time-harmonic Maxwell) kernels, when the domain is "at most a few dozen
  wave-lengths" simple modifications suffice; "when the domain becomes large compared to the scattering wave-length the
  paradigm outlined here breaks down. The problem is that the interaction ranks in this case depend on the size of the
  boxes involved and get prohibitively large at the higher levels of the tree." The high-frequency FMM keeps similar
  data structures but "the interaction mechanisms between boxes are quite different"; "close to linear complexity can
  be attained while relying on rank-deficiencies alone, provided that different tessellations of the domain are
  implemented".
- Law: none stated.
- Sizes: "at most a few dozen wave-lengths" (line 1176).
- Conditions: as quoted.
- Cannot do: the basic scheme for large domains (lines 1176-1180).
- Depends on: P17-56.
- Place: 11.2, lines 1174-1183.

## P17-66. Kernel-free FMMs: one framework instead of re-deriving operators per kernel (X-118)
- What it is: FMM variants exist for elasticity, Stokes, unsteady Stokes, modified Helmholtz (Yukawa) and more; "it is
  quite labor intense to re-derive and re-implement the various translation operators required for each special case.
  The so called kernel free FMMs overcome this difficulty by setting up a common framework that works for a broad range
  of kernels."
- Law: none stated. Sizes: none stated. Conditions: none stated. Cannot do: none stated. Depends on: P17-57.
- Place: 11.3-11.4, lines 1184-1187.

## P17-67. Rank deficiency beyond the product: H-matrices (X-118)
- What it is: the FMM does x -> Ax in O(N) "by exploiting rank-deficiencies in the off-diagonal blocks"; the same
  deficiencies allow "matrix inversions, construction of Schur complements, LU factorizations, etc, in close to linear
  time"; H-matrix methods "provide a general framework"; direct solvers designed for specific boundary integral
  equations reach higher efficiency.
- Law: none stated. Sizes: none stated. Conditions: none stated. Cannot do: none stated. Depends on: P17-56.
- Place: 11.5, lines 1188-1191.

## P17-68. Asymptotic scaling is easy, practical performance is not (X-118)
- What it is: "While it is not that daunting of an endeavor to implement an FMM with linear or close to linear
  asymptotic scaling, it is another matter entirely to write a code that actually achieves high practical performance
  -- especially in a scattering environment. This would be an argument against using FMMs were it not for the fact that
  the algorithms are very well suited for black box implementation." "Before developing a new code from scratch, it is
  usually worth-while to first look to see if a high-quality code may already be available."
- Law: none stated. Sizes: none stated. Conditions: none stated. Cannot do: none stated. Depends on: none.
- Place: 12, lines 1192-1197.

---

# X-123. Ricotti, University of Maryland ASTR 415, class 21, "N-body Techniques, Part 4: Tree Codes" (umd-astr415-class21-treecodes)

Course notes, six pages. Sections: tree codes; Barnes and Hut overview, details, accuracy, pseudocode; other types of
trees; fast multipole method; summary. The drawings of the 2-D subdivision (lines 28-61) survive only as scattered
numbers.

## P17-69. Near particles directly, far particles as one: build the tree by inserting particles one at a time (X-123 umd-astr415-class21-treecodes; touches BH2)
- What it is: "Nearest particles exert greatest forces -> direct summation. Distant particles exert smallest forces ->
  treat in groups", a distant group as "one large particle of equivalent mass". Barnes and Hut: place particles on the
  mesh one at a time; "Divide mesh into equal volume subdomains at each placement so that each particle occupies a
  single subdomain"; organise particles by the nesting of subdomains (root, nodes, branches, leaves, levels).
  Pseudocode put_in_tree(particle, node): find the subcell; if empty, make the particle a leaf there; if a leaf, make
  the cell a node and re-insert the old leaf into it; if a node, recurse.
- Law: none stated.
- Sizes: the 2-D drawing goes from 1 to 8 particles (lines 28-46).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: pages 1-2, lines 3-61; pseudocode, lines 170-191.

## P17-70. The opening test theta = l/d < theta_crit, and the walk that prunes (X-123; touches BH3)
- What it is: for the force on a particle, "If any subdomain subtends an angle theta = l/d < theta_crit as seen from
  particle 1 (l is size of subdomain, d is distance from particle 1), then treat all particles in that subdomain as
  one". Walk from the root: theta = size/distance; if below theta_crit apply the multipole expansion ("prune"); else
  for each non-empty subcell, a leaf gives a direct force, a node is walked recursively.
- Law: theta = l/d < theta_crit (line 65).
- Sizes: in the worked example "just 3 summations, instead of 7" (line 71).
- Conditions: none stated.
- Cannot do: see P17-73.
- Depends on: P17-69, P17-72.
- Place: page 2, lines 63-71; pseudocode, lines 206-218.

## P17-71. What the tree costs: depth, build, moments, force (X-123)
- What it is: the build's cost "depends on required depth (number of levels)"; the centre-of-mass pass is "one more
  O(N log N) pass through tree"; force evaluation ("pruning") is about 2^k - 1 sums per particle per level.
- Law: "For homogeneous particle distribution (i.e., no cells empty), tree depth ~ 1 + log_{2^k} N. For k = 3, depth ~
  1 + log N -> time required to construct tree ~ O(N log N)" (lines 75-77, the base read from "log2k N" in the plain
  copy); force "~ 2^k - 1 sums per particle at each level = O(log N) sums per particle (depends on theta_crit) =
  O(N log N) scaling << N^2 for N >> 1" (lines 82-84; relational signs lost and read from the sense).
- Sizes: k = 3 (line 76).
- Conditions: homogeneous distribution, no empty cells (line 76).
- Cannot do: none stated.
- Depends on: P17-69.
- Place: page 2, lines 73-84.

## P17-72. The multipole expansion about the centre of mass: the dipole vanishes; moments built bottom-up (X-123; touches BT-D)
- What it is: the cell's potential is a Taylor series: monopole -GM/r, dipole, quadrupole, ..., 2^l-pole. "If we choose
  expansion center to be center of mass of group, then sum m r' = 0 ... so dipole vanishes -> error term dominated by
  quadrupole." With the traceless quadrupole tensor and the parallel axis theorem, "the quadrupole of a parent cell can
  be constructed via the quadrupoles of its daughter cells". Pseudocode calc_moments(node): over non-empty subcells,
  a leaf adds its mass and mass-weighted position, a node is computed recursively and then added; finally divide the
  position by the mass.
- Law: Phi = Phi^(1) + Phi^(2) + Phi^(4) + ... + Phi^(2^l) (line 108); "Phi = -GM/r - G/(2r^5) (r . Q . r)" (lines
  130-134, garbled); "Q_ij = sum_k m_k (3 x_k,i x_k,j - r_k^2 delta_ij)" (line 139); "Q = sum_i Q_i + sum_i m_i (3 r_i
  r_i - r_i^2 1), where i is over the daughter cells and r_i is relative to the parent center of mass" (line 149).
- Sizes: none stated.
- Conditions: expansion centre at the centre of mass (line 126).
- Cannot do: none stated.
- Depends on: P17-69.
- Place: pages 2-3, lines 86-150; pseudocode, lines 193-203.

## P17-73. How good the approximation is: the critical angle, the order, and what trees break (X-123; touches BH4, BH5)
- What it is: "Often, quadrupole not needed (monopole is 'good enough')". With quadrupoles at theta_crit = 1 forces are
  typically accurate to about 1 %; "This is average error; certain pathological configurations can give much larger
  errors. Also, trees in general break F_ij = -F_ji". For high precision the octopole "does not help convergence
  much--need to go to next higher order, the hexadecapole!", which means "many more computations to compute force
  (still scales as O(N log N)), but can use larger theta_crit". "On balance, probably never need better than
  hexadecapole."
- Law: "keep theta_crit < 1/sqrt2 = 0.7 for 2-D tree, < 1/sqrt3 = 0.6 for 3-D tree" (line 155; roots lost, read from
  the values).
- Sizes: about 1 % at theta_crit = 1 with quadrupole (line 154); 0.7 (2-D) and 0.6 (3-D) (line 155).
- Conditions: the 1 % is an average (line 155).
- Cannot do: pathological configurations; momentum (F_ij = -F_ji) not kept (lines 155-157).
- Depends on: P17-70, P17-72.
- Place: page 3, lines 152-168.

## P17-74. Mutually-nearest-neighbour trees: join the two nearest until one cluster remains (X-123)
- What it is: given N particles, the two nearest are joined into a node (total mass, centre of mass), leaving N - 1
  entities; repeat until one cluster remains. "Advantage: Preserves physical proximity of particles (binaries). Can also
  let particles 'drift' a while before update." "Disadvantage: Arbitrary node shapes, hard to estimate error when
  expanding potentials."
- Law: "O(log2 N) levels (binary tree), O(N log N) update time" (line 230).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: error estimation for arbitrary shapes (lines 235-236).
- Depends on: P17-72.
- Place: page 5, lines 220-236.

## P17-75. k-D trees: bisect the longest dimension into equal counts; used to balance processors (X-123; touches BH6)
- What it is: find the dimension spanning the largest range; sort on it and "divide into halves containing equal numbers
  of particles"; repeat until each list holds one particle. "Often used for 'domain decomposition' to balance work
  between multiple processors." "Advantage: No empty cells, more efficient shape." "Disadvantage: Extreme oblong shapes
  -> larger error."
- Law: none stated. Sizes: none stated. Conditions: none stated.
- Cannot do: oblong cells give larger error (line 251).
- Depends on: none.
- Place: pages 5-6, lines 238-251.

## P17-76. The FMM in one line: local information passed up and swapped with distant nodes (X-123)
- What it is: "Improved tree walking/pruning"; "Idea is that local information is passed up the tree so it can be
  swapped with distant nodes: mutual multipole expansion (postal service analogy)".
- Law: "In principle can achieve O(N) scaling, and momentum conservation (!), but complex implementation" (lines
  254-256).
- Sizes: none stated. Conditions: "in principle" (line 254).
- Cannot do: simple implementation (line 256).
- Depends on: P17-72.
- Place: page 6, lines 252-262.

## P17-77. The four methods by cost and limit (X-123)
- What it is: PP (direct) "most accurate, but O(N^2)"; PM "O(N_g log N_g), but resolution limited"; tree codes "O(N log
  N), but sometimes difficult to implement"; P3M "direct summation over nearby particles, use grid for distant
  interactions".
- Law: as quoted. Sizes: none stated. Conditions: none stated. Cannot do: as quoted. Depends on: none.
- Place: summary, lines 264-271.

---

# X-114. Bindel, Cornell CS 5220, fall 2011, lecture 23, "Tree codes" (bindel-cs5220-f11-lec23)

Lecture slides, 17 November 2011. Slide titles from "Logistics" (lines 7-14, class dates only) to "Hierarchical
matrices and FMM". The formulas are garbled in the plain copy.

## P17-78. Coarse problem for long range, fine problem for local effects (X-114 bindel-cs5220-f11-lec23)
- What it is: "Lots of problems can be partitioned as: A 'coarse' problem that captures long-range effects; A 'fine'
  problem that handles local effects. So far: multigrid, multilevel graph partitioning. Today: tree codes."
- Law: none stated. Sizes: none stated. Conditions: none stated. Cannot do: none stated. Depends on: none.
- Place: slide "Recurring theme", lines 15-21.

## P17-79. A smooth kernel lets a far cluster stand as its total mass at its centroid (X-114; touches BH1)
- What it is: many problems reduce to phi(x) = integral K(x, y) w(y) dy or sum_i K(x, y_i) w_i "where the kernel K(x, y)
  is 'nice'" (N-body forces, integral equations, Stokes flow, electrostatic capacitance, Coulomb terms in DFT codes).
  For gravity, "If x - y_i and x - y_j are 'close', then ||x - y_i||^-1 ~ ||x - y_j||^-1". So split the sum: points in
  clusters j = 1..K are replaced by M_j / ||x - y-bar_j|| (M_j total mass, y-bar_j centroid); cluster 0 is summed
  directly. "How to build good clusters?"
- Law: phi(x) = -sum_{j=0}^{N} sum_{i=1}^{N_j} m_j,i / ||x - y_j,i|| ~ -sum_{i=1}^{N_0} m_0,i / ||x - y_i|| - sum_{j=1}^{K}
  M_j / ||x - y-bar_j|| (lines 63-71, garbled).
- Sizes: none stated.
- Conditions: the points' distances to x "close" to one another (line 57).
- Cannot do: none stated.
- Depends on: none.
- Place: slides "General algebraic picture" and "Example: Gravitational interaction", lines 22-71.

## P17-80. Adaptive quadtree or octree: insert particles one at a time; cost by coordinate bits (X-114; touches BH2)
- What it is: "Recursively cut boxes in four (2D) or eight"; subdivisions are children; "Can be adaptive (subdivide some
  children, not others)"; each box gets a total mass and centroid; "Interact x with small boxes nearby, large boxes far
  off". quadtree_insert(j, n): if n has children, recurse into the child holding j; else if n holds a particle p, add
  four children, move p into its child, recurse with j; else store j at n.
- Law: "Cost = O(Nb), b is number of bits in particle coordinates. Uniform case: O(N log N)" (lines 100-101).
- Sizes: none stated.
- Conditions: uniform case for N log N (line 101).
- Cannot do: none stated.
- Depends on: P17-79.
- Place: slides "Quadtrees and octree" and "Adaptive quadtree construction", lines 72-101.

## P17-81. Decorate every node with mass and centre of mass, bottom-up (X-114; touches BH2)
- What it is: quadtree_mass(n): for a node with children, recurse into each child and accumulate mass and mass-weighted
  centre, then divide by the mass; a leaf takes its particle's mass and position.
- Law: "Cost is number of nodes in quadtree (O(N) in uniform case)" (line 120).
- Sizes: none stated. Conditions: uniform case (line 120). Cannot do: none stated. Depends on: P17-80.
- Place: slide "Center of mass", lines 102-120.

## P17-82. The Barnes-Hut force: accept a node when D < theta |x - y|; expensive at high accuracy (X-114; touches BH3)
- What it is: force(n, x): y = centre of mass of n, D = size of n; "if D < theta*|x-y| compute force using centroid
  approximation", else sum force(c, x) over children. Summary: build an adaptive quad/octree, compute centre of mass
  and total mass per node, "Use center-of-mass approximation when accurate enough". "This gets expensive at high
  accuracy requirements..." "Barnes-Hut uses a simple center-of-mass approximation. What if we use more about the
  particle distribution?"
- Law: acceptance "D < theta*|x-y|" (line 129); "Cost is O(N log N), potentially large constant" (line 139).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: high accuracy cheaply (line 149).
- Depends on: P17-81.
- Place: slides "Force computation (Barnes-Hut)", "Barnes-Hut summary", "Beyond Barnes-Hut", lines 121-153.

## P17-83. The FMM: outer expansions up, inner expansions down, translations as matrix-vector products, O(N) (X-114)
- What it is: "Upward pass: compute outer expansions for far field. Downward pass: compute inner expansions of far
  field. Use multipole for outer expansion, Taylor for inner. Use translation operators to re-center expansions."
  Translation operators "Can implement as simple matvec on expansion coefficients"; used "to combine several multipole
  expansions"; built on the quadtree "as with center-of-mass". For each node the local potential is: "1. Contributions
  from nearest neighbor boxes at same level 2. Contributions from nearest neighbors at parent level 3. Contributions
  from things further away"; the last two "can be computed via outer-to-inner conversion and translation of inner
  expansions. And recurse! ... using direct evaluation at bottom level."
- Law: 2-D complex expansion phi(z) = sum_k m_k log(z - z_k) = M log(z) + sum_{j=1}^{r} a_j z^-j + O((max_k |z_k| /
  |z|)^{r+1}) (lines 177-189, garbled); "If points lie in a D-by-D box at origin, than for any point outside a
  3D-by-3D box, error is less than 2^{-r+1}" (lines 191-192; the exponent read from "2-r+1"); "Total cost: O(N)" (line
  215).
- Sizes: D-by-D box, 3D-by-3D exclusion (line 191).
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: P17-80.
- Place: slides "Fast Multipole Method" to "Conversion", lines 154-215.

## P17-84. Kernel-independent FMM: an equivalent point distribution on a bounding circle (X-114; touches P17-66)
- What it is: "Takes some coding work to build the expansions, translations! But kernel-dependent head-scratching goes
  into: Computation of the expansions; Translating expansions". Instead: "Approximate outside potential by point
  distribution on bounding circle. Distribution becomes expansion. Build automatic ways to compute, translate
  distribution for smooth enough kernels." (KiFMM3D.)
- Law: none stated. Sizes: none stated.
- Conditions: "smooth enough kernels" (line 227).
- Cannot do: none stated.
- Depends on: P17-83.
- Place: slide "Kernel-independent FMM", lines 216-228.

## P17-85. Parallel FMM on heterogeneous machines: message passing at the top, accelerators at the bottom (X-114; touches BH6)
- What it is: Lashuk et al., SC 09: "Uses kernel-independent FMM for basic algorithm; Massive MPI code at the top
  level; GPU accelerators at the bottom level".
- Law: none stated. Sizes: none stated. Conditions: none stated. Cannot do: none stated. Depends on: P17-84.
- Place: slide "Parallel implementation", lines 229-236.

## P17-86. Work partitioning: leaves in space-filling-curve order, splits chosen by sampled work (X-114; touches BH6)
- What it is: "Partition space using the octtree: Enumerate leaves in space-filling curve order; Use sampling to
  estimate work for different splits".
- Law: none stated. Sizes: none stated. Conditions: none stated. Cannot do: none stated. Depends on: P17-80.
- Place: slide "Work partitioning", lines 237-241.

## P17-87. The locally essential tree: each processor gets the part of the tree its octants need; the sender decides (X-114; touches BH6)
- What it is: Warren and Salmon, SC 93: "Partition work across leaf octants. Take one processors's leaf octants. LET ==
  part of quadtree needed to evaluate those octants. Sender decides what other processors need its parts, then sends
  these subsets (via position in quadtree). Will set up 'ghost' octants to receive neighbor data".
- Law: none stated. Sizes: none stated. Conditions: none stated. Cannot do: none stated. Depends on: P17-86.
- Place: slide "Locally Essential Tree", lines 242-252.

## P17-88. Far-range interactions summarised by a few intermediate variables: low-rank matrix structure (X-114; touches P17-67)
- What it is: "FMM says far-range interactions can be summarized via a few intermediate variables. Algebraically, this
  yields matrices with interesting low-rank structure": H-matrices, semi-separable matrices, skeletonisation. Reading:
  the Greengard-Rokhlin paper, the Beatson-Greengard short course; software KiFMM3D, PetFMM.
- Law: none stated. Sizes: none stated. Conditions: none stated.
- Cannot do: "Freely available parallel solver software?" left as a question (line 276).
- Depends on: P17-83.
- Place: slides "Parallel software + reading material" and "Hierarchical matrices and FMM", lines 253-276.

---

# X-115. Bindel, Cornell CS 5220, spring 2010, lecture 21, "Tree codes" (bindel-cs5220-s10-lec21)

Lecture slides, 12 April 2010; read whole (lines 1-272). Compared line by line with X-114 (`diff` of the two plain
copies): the only differences are the lecture number, the date and the "Logistics" slide (X-115 lines 7-10, seminar
and guest-lecture dates). From line 11 on, X-115 is word for word X-114 from line 15 on, so every X-115 line L equals
X-114 line L + 4. It holds no mechanism beyond P17-78 to P17-88; no new entries. Its places for them: P17-78 lines
11-17; P17-79 lines 18-67; P17-80 lines 68-97; P17-81 lines 98-116; P17-82 lines 117-149; P17-83 lines 150-211;
P17-84 lines 212-224; P17-85 lines 225-232; P17-86 lines 233-237; P17-87 lines 238-248; P17-88 lines 249-272.
