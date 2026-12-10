# Account P14: the Barnes-Hut tree code, Salmon 1991 thesis, part 1 of 2 (reader P14, Opus, 2026-12-10)

In the field's own terms only. Nothing carried over to any design. The existing account
(`research-tree/build/units/kit-redo/FIELD-TREE-barnes-hut.md`) names this text only as unread (BH-3); its BT-A
mentions "Salmon and Warren's rule" from the guide. Every entry below is therefore new; where an existing name fits
(BH1-BH7, BT-A to BT-G) it is given in brackets.

**Plain copy:** `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\barnes-hut\salmon1991-thesis\text.txt`
(11,082 lines; OCR of a scanned typescript). Many displayed equations did not survive the OCR: where a law is lost,
the entry says "equation number only in the plain copy" and gives what the prose states. Page numbers below are the
thesis's own page numbers as they appear in the plain copy.

| id | key | lines in the plain copy | lines read | entries written |
|---|---|---|---|---|
| X-121 | salmon1991-thesis (part 1 of 2) | 11,082 | 1-5541 (front matter, ch. 1-6, ch. 7 to the middle of 7.1.4) | 43 |

## P14-1. Particle-particle (PP) direct summation, and the short-range cutoff (X-121 salmon1991-thesis)
- What it is: every body interacts with every other body (Codes 1.1, 1.2); if the interaction is negligible beyond a
  distance r_cut, the loop is restricted to the bodies in a ball of that radius (Code 1.3). Simple, vectorises,
  parallelises "reasonably straightforward[ly]".
- Law: PairInteraction is called "N(N - 1) times"; half as many for a commutative interaction; with a cutoff
  "O(N N_neigh)" executions, N_neigh of O(1) for homogeneous systems; neighbours selectable in time O(N_neigh)
  (p. 3-4).
- Sizes: without a natural cutoff PP is "limited to situations in which N < few x 10^4" (p. 4).
- Conditions: the cutoff form helps only if N_neigh is small; "if N_neigh is very large, this may be little
  improvement over the O(N^2) behavior" (p. 4).
- Cannot do: scale to large N for long-range interactions.
- Depends on: none.
- Place: section 1.1.1, p. 2-4, lines 770-797.

## P14-2. Particle-mesh (PM): the field solved on an auxiliary mesh (X-121 salmon1991-thesis)
- What it is: densities are put on a mesh from the bodies' positions, Poisson's equation is solved, the gradient is
  differenced and interpolated back to the bodies.
- Law: O(N) for large N; multigrid solves converge "in time O(N_mesh), with a remarkably small constant" (p. 4-5).
  Equations 1.1, 1.2 are equation numbers only in the plain copy.
- Sizes: N and N_mesh "should be roughly comparable", otherwise "laboriously obtained information is thrown away"
  moving between representations (p. 5).
- Conditions: interactions between bodies closer than "a few mesh spacings" are "significantly reduced"; PM models
  only length scales larger than a few mesh spacings; for a highly inhomogeneous system spanning "a few orders of
  magnitude" the mesh "may become prohibitive" (p. 5).
- Cannot do: resolve short-range interactions.
- Depends on: none.
- Place: section 1.1.2, p. 4-5, lines 798-814.

## P14-3. PPPM: a short-range PP correction added to the mesh force (X-121 salmon1991-thesis)
- What it is: an analytic approximation to the PM error, of limited range, is computed by the cutoff PP loop and added
  to the PM force.
- Law: correction in time O(N N_neigh) (p. 5).
- Sizes: none stated.
- Conditions: with a large range of length scales one chooses "between a very large mesh, or a very large average
  value of N_neigh"; with N_mesh comparable to N, N_neigh may be a significant fraction of N, "leading to O(N^2)
  behavior, albeit with a much smaller constant"; the simplicity that eased vectorisation and parallelisation "is
  lost" (p. 5-6).
- Cannot do: handle highly inhomogeneous systems without one of the two costs.
- Depends on: P14-1, P14-2.
- Place: section 1.1.3, p. 5-6, lines 815-825.

## P14-4. Appel's clump hierarchy: node-node interaction in a binary tree (X-121 salmon1991-thesis)
- What it is: bodies are collected into "clumps" in a binary tree: first a k-d tree splitting at the median
  coordinate, the axis alternating by level; then a local "grab" refinement so that the nearest external clump to
  any clump is its parent. Accelerations are computed between nodes: each node stores velocity and acceleration
  relative to its parent, and its acceleration is "due solely to the influence of its sibling" (Code 1.4). Interact
  (Code 1.5) subdivides the larger of two clumps until the larger's diameter no longer exceeds delta times the
  separation, then uses a monopole.
- Law: "if( Diameter(Larger) > delta * Separation(A, B) )" recurse, else Monopole (Code 1.5). Appel claimed O(N log
  N); Esselink showed Monopole runs O(N) times. Salmon's argument: interacting clumps are about the same size;
  partners of a clump C lie between its size times delta^-1 and 2 delta^-1 (farther ones would have interacted with
  C's parent), so O(1) partners per clump; 2N - 1 clumps in a binary tree, hence O(N) (p. 10-11).
- Sizes: delta "may be freely varied between 0 and 1"; delta = 0 gives every pair (p. 10).
- Conditions: the effectiveness of "grab" "is difficult to analyze"; the imposed hierarchy may give "non-physical,
  hierarchical artifacts"; the tangled tree after "grab" makes accuracy "difficult to analyze precisely"; monopole-
  only needs a low delta and many Monopole calls (p. 11). Higher multipoles (Greengard's or Zhao's) can be adapted
  into the framework (p. 11).
- Cannot do: tides between two clumps without subdividing (see P14-7).
- Depends on: none.
- Place: section 1.2.1, p. 6-11, lines 830-890.

## P14-5. The Barnes-Hut octree method: body-cell interaction, tree rebuilt each step (X-121 salmon1991-thesis) [BH1-BH3]
- What it is: each internal cell is a cube with up to eight children of half its edge; the tree is "recomputed, ab
  initio for each iteration"; accelerations are computed "only for bodies": internal nodes "are merely data
  structures", so forces can be computed on test bodies not in the tree. Algorithm: (1) build the tree so each
  terminal node has zero or one body; (2) compute mass and centre of mass of each internal cell; (3) for each body,
  walk from the root with ComputeField (Code 1.6): a terminal cell is used directly; a cell is opened if it is too
  close by the angle test, else used as a monopole. The tree is "adaptive": deeper where density is high.
- Law: Code 1.6 (garbled in the plain copy) opens a cell when its distance and size fail the test with parameter
  theta; "when ComputeField is called for every body in the tree, Monopole is executed O(N log N) times" (p. 14,
  proved in chapter 4).
- Sizes: terminal cells have edge an integer power of 1/2 of the volume (p. 12-13).
- Conditions: generalisations listed (p. 14-16): a terminal-size parameter m (BH use m = 1); quadrupole and higher
  terms; other interactions than Newtonian gravity; other opening criteria; vector machines; parallel machines.
- Cannot do: none stated here.
- Depends on: none.
- Place: section 1.2.2, p. 11-16, lines 891-961.

## P14-6. Greengard's method (fast multipole): fixed-level grids, error set by the number of multipoles (X-121 salmon1991-thesis)
- What it is: as in Appel, interactions between internal nodes (O(N)); as in BH, cells are space-filling cubes; the
  hierarchy is a set of grids each twice as fine per direction as the one above; presented in static (non-adaptive)
  form, the finest level sampling the whole volume at one detail. No tunable opening parameter: each cell interacts
  with a fixed set of nearby same-level cells; error controlled by the number of multipole terms; the basic operation
  is translating an expansion from one centre to another.
- Law: fractional error bounded by eq. 1.3 and the required order by eq. 1.4 (equation numbers only in the plain
  copy). Each cell interacts with "875 = 10^3 - 5^3 nearby cells at the same level" (p. 18); translation needs "some
  p^4 floating point operations"; "some 875 p^4 N operations" to compute potentials for N bodies (p. 18).
- Sizes: 875 cells; p^4 operations per translation; up to "2^10-pole" terms in the example (p. 21).
- Conditions: "despite its extremely promising O(N) asymptotic behavior, the constant of proportionality ... is very
  large"; forces need extra work not discussed by Greengard (p. 18).
- Cannot do: adapt to non-uniform density in the form presented.
- Depends on: none.
- Place: section 1.2.3, p. 16-18, lines 962-986.

## P14-7. Where the three methods differ: the tides example (X-121 salmon1991-thesis)
- What it is: Earth and Sun as clouds of thousands of bodies. Appel: both clumps at their centres of mass; all Earth
  bodies get the same acceleration, "there would be no tides"; to get tides delta must fall so that the Earth is
  subdivided, which forces the Sun into many Earth-sized clumps, and the split need not be the "correct" one, so "the
  only safe procedure" is delta << Diameter(Earth)/Separation(Earth, Sun). BH: the Sun is a point mass, but each Earth
  body is evaluated separately, so tides are "obtained with relatively little effort". Greengard: the Sun's
  expansion is translated to the Earth's centre; tides come from the Sun's monopole feeding the quadrupole term about
  the Earth.
- Law: eqs. 1.5-1.9 (partly garbled); the condition "Diameter(Earth) > delta Separation(Earth, Sun)" (eq. 1.6) and
  "delta << Diameter(Earth)/Separation(Earth, Sun)" (eq. 1.7).
- Sizes: none beyond "several thousand bodies" per cloud.
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: P14-4, P14-5, P14-6.
- Place: section 1.2.4, p. 18-21, lines 987-1064.

## P14-8. Other hierarchical methods and what they leave out (X-121 salmon1991-thesis)
- What it is: Jernigan and Porter: binary tree as a dynamical object, sibling pairs in "regularized" form. Pepin et
  al.: binary tree with Greengard's 2-D expansions for vortex particles; parallelised "achieving good efficiency on
  up to 32 processors". Zhao: Greengard's structure with Taylor series in Cartesian coordinates; Zhao and Johnsson
  ran it on the Connection Machine. Katzenelson: one framework for Greengard and non-adaptive Barnes. Benz, Bowers,
  Cameron and Press: binary tree built from "mutual nearest neighbor" pairs, BH-like walk with quadrupoles.
- Law: Benz et al. need O(N log N) quadrupole interactions (p. 23).
- Sizes: Connection Machine: "65536 single-bit processors and 2048 floating point units" (p. 22); Benz et al.: force
  evaluation about as costly as BH at given accuracy, "but the construction of the tree takes roughly ten times as
  long" (Makino; p. 23).
- Conditions: Zhao and Johnsson's results are "only for uniform distributions" and "do not consider problems of load
  balancing or implementation of adaptive hierarchies"; Katzenelson "also does not consider the problem of load
  balance or the need for adaptive structures" (p. 22).
- Cannot do: as in Conditions.
- Depends on: P14-4, P14-6.
- Place: section 1.2.5, p. 21-23, lines 1065-1088.

## P14-9. The classification of tree methods: what interacts with what decides the scaling (X-121 salmon1991-thesis)
- What it is: six criteria (Table 1.1): tree type (binary or octree), multipole formalism, adjustable opening
  criterion, adaptive, scaling, interaction type. Octrees "are generally easier to construct, as they do not require
  searching for neighbors, computing medians"; binary trees "may introduce fewer artifacts"; "There is little evidence
  one way or the other". A non-adaptive method can be made adaptive by changing the data structure from "an '1-D array
  of 3-D arrays' to an octree".
- Law: "The methods which allow nodes to interact have a scaling behavior of O(N), while those which have only
  body-node interactions scale as O(N log N). Generally, node-node interactions are extremely complex." (p. 24).
- Sizes: Table 1.1 (partly garbled): BH oct-tree, quadrupole, adjustable, adaptive, N log N, B-N; Greengard oct,
  spherical, not adjustable, not adaptive, N, N-N; Zhao oct, Taylor, no, no, N, N-N; Pepin binary, spherical, yes,
  yes, N, N-N; Benz binary, quad, yes, yes, N log N, B-N; Jernigan-Porter binary, mono, yes, yes, N log N, B-N.
- Conditions: "For practical values of N, the 'constants' are at least as important as the functional form" (p. 24).
- Cannot do: none stated.
- Depends on: P14-4 to P14-8.
- Place: section 1.3, p. 23-24, lines 1089-1137.

## P14-10. Why BH: the crossover against the O(N) method, and the separation of tree building from force calculation (X-121 salmon1991-thesis)
- What it is: reasons for studying BH: most used in astrophysics; source available; "The firm distinction between
  the force calculation and the tree construction phase makes effective parallelization much easier"; Appel's and
  Greengard's methods "require considerably more bookkeeping because of the need to store and compute interactions for
  non-terminal objects", and "load balance will be considerably harder" for them; and the constants.
- Law: Greengard's estimate "1752 N pair interactions per time-step" against BH "with theta = 0.8 ...
  approximately 15-35 N log_2 N pair interactions per timestep" (p. 25).
- Sizes: crossover "near N ~ 10^15 - well beyond any planned simulations" (p. 25).
- Conditions: "the exact value of the crossover point depends exponentially on the precise constants"; it "can be
  changed by many orders of magnitude by relatively small adjustments in parameters or algorithms" (p. 25).
- Cannot do: none stated.
- Depends on: P14-5, P14-6.
- Place: section 1.4, p. 24-26, lines 1138-1172. The chapter outline (p. 25-26) also states that the parallel
  inefficiency "is not related to interprocessor communication. Most of the overhead is due to processor
  synchronization and redundant calculations" (lines 1165-1169); the abstract gives "speedups in excess of 380 on a
  512 processor system for simulations of galaxy mergers with 180000 bodies" (lines 80-81).

## P14-11. Building the generalised BH tree by insertion (X-121 salmon1991-thesis) [BH2]
- What it is: generalised BH tree: octree of cubical cells; no terminal node has more than m bodies; any node with m
  or fewer bodies is terminal. Built by inserting bodies one at a time into an empty tree (Code 2.1): descend to the
  most refined element containing the body; if terminal with fewer than m bodies insert directly; if it has exactly m,
  replace it with a new internal cell with eight empty children and re-insert the m old bodies and the new one.
  Internal cells hold multipoles and up to eight child pointers; terminal cells hold only the head of a linked list of
  bodies and the cell's size and place ("if m is chosen correctly, then terminal cells need not store a multipole
  expansion").
- Law: Code 2.1 (p. 28). "the sequence ... would be very different had we inserted bodies in a different order.
  Nevertheless, the tree that finally results from this procedure is unique." (p. 33).
- Sizes: m = 1 in BH; snapshots at 8, 16, 24, 32 bodies (Figs 2.1-2.4).
- Conditions: multipoles of internal nodes are then computed by the parallel axis theorem (chapter 4).
- Cannot do: none stated.
- Depends on: none.
- Place: section 2.1, p. 27-33, lines 1178-1285.

## P14-12. The expected size of the tree: internal and terminal cells (X-121 salmon1991-thesis) [BH2]
- What it is: N bodies are independent samples of a density p(x) in a cube V_0; a cell gamma at depth d has volume
  V_0 8^-d; a cell is internal exactly when it holds more than m bodies. The expected counts follow from the binomial
  distribution of the cell's probability p_gamma.
- Law: "Prob(gamma is internal) = D_N,m(p_gamma)" (eq. 2.9); C_avg = sum over cells of D_N,m(p_gamma) (eq. 2.10);
  lim_{p->0} D_N,m(p) = p^(m+1) C(N, m+1) (eq. 2.8); G_N,m(d) = O(8^-md) so the sum "converges very rapidly" (eq.
  2.13). Probability a cell is terminal = D_N,m(p_parent) - D_N,m(p_gamma) (eq. 2.19). T_avg = 7 C_avg: "the expected
  number of terminal cells is exactly seven times the expected number of internal cells" (eq. 2.20), matching the
  geometric sum N_term (1 + 1/8 + 1/64 + ...) (eq. 2.21).
- Sizes: factor 7.
- Conditions: p bounded (eq. 2.12); the sums include empty terminal cells, which "will not require storage space, so
  the results are not of great significance" (p. 38).
- Cannot do: give C_avg without an assumption on p (p. 44).
- Depends on: P14-11.
- Place: sections 2.2-2.5, p. 33-38, lines 1286-1483.

## P14-13. Terminal cells hold on average slightly fewer than m/2 bodies (X-121 salmon1991-thesis)
- What it is: the expected number of "terminal bodies" in a cell is small when the cell is likely internal (large
  p) and when it is likely empty (small p); in the Poisson limit it peaks near lambda = N p_gamma slightly below m.
- Law: <Pop(V_gamma)> = N p_gamma (D_N-1,m-1(p_parent) - D_N-1,m-1(p_gamma)) (eq. 2.26); Poisson limit
  <Pop(V_gamma)> = lambda_gamma sum_{i=0}^{m-1} (P_i(lambda_gamma) - P_i(8 lambda_gamma)) (eq. 2.29).
- Sizes: peak height and width "approximately proportional to m"; "we can expect, on average, slightly fewer than m/2
  bodies in the terminal nodes" (p. 40); a node with lambda about m holding m+1 bodies "will likely give rise to eight
  smaller terminal cells, with an average population of only (m+1)/8" (p. 40). Figures 2.5-2.6 for m = 1 to 5.
- Conditions: N large, p_gamma small, N p_gamma = lambda_gamma; p almost constant over the cell (eqs. 2.27-2.28).
- Cannot do: none stated.
- Depends on: P14-12.
- Place: section 2.6, p. 38-40, lines 1484-1549.

## P14-14. Average depth of a body, and the uniform-density bounds (X-121 salmon1991-thesis) [BH2]
- What it is: summing populations by depth gives the average depth of a body; for uniform p the sums are evaluated
  numerically and give tight bounds on cell count and depth.
- Law: D_avg = sum over cells of p_gamma D_N-1,m-1(p_gamma) (eq. 2.36); the check sum of populations is exactly N
  (eqs. 2.34-2.35). Uniform: C_avg = sum_d 8^d D_N,m(8^-d) (eq. 2.41), D_avg = sum_d D_N-1,m-1(8^-d) (eq. 2.42).
  Conjecture, proved in Appendix A: "C_avg < c_m N / m for all N" (eq. 2.43); eq. 2.44 (a bound on D_avg with
  constant d_m; equation number only in the plain copy; from p. 55 the depth is of the order log_8(d_m N/m)).
- Sizes: Table 2.1 (p. 46): m = 1: c_m 0.50, d_m 5.2; m = 2: 0.52, 4.1; m = 3: 0.55, 4.0; m = 4: 0.58, 4.1; m = 5:
  0.63, 4.2; m = 20: 0.78, 5.2. m C_avg/N "remarkably constant over a large range in N" (Fig. 2.8).
- Conditions: uniform density; extended to non-uniform in P14-15.
- Cannot do: "We cannot make further progress ... unless we make assumptions about p" (p. 44).
- Depends on: P14-12, P14-13.
- Place: sections 2.7-2.8, p. 40-50, lines 1551-1895.

## P14-15. Non-uniform densities: the bounds hold with an "entropy" correction (X-121 salmon1991-thesis) [BH2]
- What it is: partition V_0 into a set S of cells over each of which p is about constant; treat each as its own BH
  tree; add the cells that assemble them. Cell count stays linear; average depth gains a term H, an integral like the
  entropy of p, which is zero for constant p and positive otherwise.
- Law: condition "N_gamma^(1/2) >> 1" in every member of S (eq. 2.47): a distribution "measurable with N samples"
  (p. 52); "C_avg(N) < c_m N / m + |S|/7" (eq. 2.53); D_avg as a sum over S (eq. 2.54) with depth(gamma) =
  -log_8(V_gamma/V_0) (eq. 2.55); H >= 0, equality only when V_gamma/p_gamma = V_0 (eqs. 2.62-2.64). Jaffe model:
  H_Jaffe = ((4 + lambda)/lambda... ) log_8(1 + lambda) - log_8(3 e^2) (eq. 2.65, partly garbled); large lambda: H
  grows "only logarithmically"; small lambda: H -> about 0.43 (eqs. 2.66-2.67).
- Sizes: H_Jaffe(lambda = 10) about 2.43 (eq. 2.68); "For practical values of N, in the range 10^4 - 10^6, H is
  considerably smaller than log_8(d_m N/m), so the correction ... does not greatly affect the average depth" (p. 55).
- Conditions: p bounded with bounded derivatives; N large enough that N samples reconstruct p, "always satisfied by
  practical N-body simulations" (p. 51).
- Cannot do: "our conclusions cannot be as specific" as for uniform p (p. 51).
- Depends on: P14-14.
- Place: section 2.9, p. 51-55, lines 1898-2086.

## P14-16. The multipole expansion for an arbitrary Green's function (X-121 salmon1991-thesis) [BH1]
- What it is: the potential is linear in the density, so space can be cut into disjoint regions and each region's
  contribution expanded by a Taylor series of G about a point r_gamma (not necessarily inside the region); the
  region's mass is then represented by a countable set of moment tensors M_gamma(n), and evaluation needs only G and
  its derivatives at r - r_gamma.
- Law: phi(r) = sum_gamma phi_gamma(r) (eq. 3.4); phi_gamma(r) = M(0) G - M(1)^i d_i G + (1/2) M(2)^ij d_i d_j G -
  (1/6) M(3)^ijk d_i d_j d_k G + ... (eq. 3.7) and the gradient (eq. 3.8); phi_gamma = sum_n phi_gamma(n), a_gamma =
  sum_n a_gamma(n) (eqs. 3.12-3.13).
- Sizes: "In a large elliptical galaxy, there may be 10^11 stars" (p. 56).
- Conditions: "assuming that the Taylor series converges" (p. 58).
- Cannot do: none stated.
- Depends on: none.
- Place: sections 3.1-3.2, p. 56-58, lines 2089-2217.

## P14-17. Spherically symmetric and softened Green's functions: the expansion as traces and contractions (X-121 salmon1991-thesis)
- What it is: for G(r) = g(|r|) = f(r^2/2) the derivatives are written in inverse powers of d = |r - r_gamma| and the
  unit vector e; each term of the expansion becomes a sum over traces of the moment tensor contracted with powers of
  e. For the Plummer-softened potential (g = -1/R, R^2 = r^2 + epsilon^2) the same holds with a "softened unit-vector"
  h.
- Law: eqs. 3.14-3.26 (general), 3.27-3.37 (Plummer); g(n)(r) = (2n-1)!! (-1)^n (r/R)^2n (eq. 3.32, partly garbled);
  Plummer density rho = (3/4 pi) epsilon^2/(r^2 + epsilon^2)^(5/2) (eq. 3.29).
- Sizes: none stated.
- Conditions: the softened potential "behaves like Newtonian gravity for separations much greater than epsilon";
  it limits "the maximum potential energy, and hence orbital frequency, of a pair of bodies" (p. 62). Hernquist's
  formulas "apparently, failed to account for the terms involving the trace of the various multipoles", which "almost
  certainly explains his results which indicate a failure of the second order correction for separations approaching
  epsilon" (p. 64).
- Cannot do: none stated.
- Depends on: P14-16.
- Place: sections 3.3-3.4, p. 58-64, lines 2219-2506.

## P14-18. Pure Newtonian potential: the reduced (trace-free) multipole tensor (X-121 salmon1991-thesis)
- What it is: away from the origin the Newtonian Green's function satisfies Laplace's equation, so any multiple of
  the Kronecker delta can be added to a moment without changing phi(n) or a(n); choosing it to make the tensor
  trace-free on every pair of indices (the "reduced multipole tensor" Q(n)) kills all but the leading term of each
  order.
- Law: eqs. 3.38-3.51; C(3) through C(6) in terms of M (eq. 3.44); with Q: phi(n) and a(n) need only two inner
  products, (Q(n)|e(n)) and (Q(n)|e(n-1)) (eqs. 3.46-3.49).
- Sizes: none stated.
- Conditions: epsilon = 0 (pure Newtonian), away from the origin.
- Cannot do: none stated.
- Depends on: P14-16, P14-17.
- Place: section 3.5, p. 64-67, lines 2507-2707.

## P14-19. Storage of the multipoles (X-121 salmon1991-thesis) [BT-D]
- What it is: an order-n moment is a fully symmetric rank-n tensor; only the components with ordered indices are
  stored.
- Law: (n+2 choose 2) distinct components of M(n) (eq. 4.2); storage for all orders up to p is (p+3 choose 3) per
  cell; whole tree "C_avg (p+3 choose 3) = O(p^3)" (eq. 4.4), C_avg proportional to N.
- Sizes: as in the law.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P14-14.
- Place: section 4.1, p. 68-69, lines 2715-2739.

## P14-20. Computing the moments: direct summation, the parallel axis theorem, and a hybrid with a cutoff (X-121 salmon1991-thesis) [BH2]
- What it is: two ways to fill each cell's moments. Direct summation over the bodies in the cell costs in proportion
  to the bodies. The generalised parallel axis theorem translates a child's moments to the parent's centre and adds
  them, in time independent of the bodies. The hybrid (Codes 4.1-4.3) walks the tree bottom-up and for each child
  uses direct summation if the child holds fewer than N_cutoff bodies or is terminal, else the translation;
  ChooseRgamma for a cell is called after its children's moments are known.
- Law: direct summation "N_gamma (p+3 choose 3)" operations (eq. 4.8); translation independent of N_gamma (eq.
  4.14); the cutoff "N_cutoff (p+3 choose 3) ~ 2 (p+6 choose 6)" or "N_cutoff ~ (p+6)^3/10^3"-like (eqs. 4.15-4.16,
  partly garbled); for p = 2, "Eqn. 4.16 suggests N_cutoff ~ 3"; executions of ParAxis about c_Ncutoff N / N_cutoff
  (eq. 4.20); total time T_GenerateMultipoles ~ N T_BodyMulti (c_Ncutoff + log_8(2 N_cutoff / m)) (eq. 4.22):
  "linear in N", the constant scaling with p (eq. 4.23); parallel axis for p = 2 at the centre of mass: M'(2)^ij =
  M(2)^ij + y^i y^j M(0) (eq. 4.11).
- Sizes: in production p = 2 and N_cutoff = 1 was used, "almost certainly not optimal, but ... not so far from
  optimal as to contribute significantly to total running time" (p. 74); c_m "well below unity" for m < 20 (p. 75).
- Conditions: "In practice, N_cutoff should be determined empirically from timing data", eq. 4.16 if none (p. 74);
  optimal when N_cutoff = T_ParAxis/T_BodyMulti (p. 75).
- Cannot do: none stated.
- Depends on: P14-13, P14-14, P14-19.
- Place: section 4.2, p. 69-76, lines 2740-2916.

## P14-21. Where to centre a cell's expansion: centre of mass or geometric centre (X-121 salmon1991-thesis)
- What it is: the centre of mass makes the dipole vanish and minimises the quadrupole; the geometric centre minimises
  b = sup |x - r_gamma| over the cell, on a power of which the maximum error depends (chapter 5).
- Law: rule stated: "If the calculation will be limited to low orders, e.g., only terms up to quadrupole ... it is best
  to use the center of mass ... If the calculation will include high order multipoles then it is best to follow
  Greengard and use the geometric center" (p. 76-77); dipole vanishes at the centre of mass (eqs. 4.24-4.25).
- Sizes: none stated.
- Conditions: computing the centre of mass costs about as much as the dipole, so either way the work is already
  counted (p. 77).
- Cannot do: none stated.
- Depends on: P14-16; the error bounds of chapter 5 (P14-25 and following).
- Place: section 4.3, p. 76-77, lines 2918-2966.

## P14-22. The cost of one body-cell interaction by kind of Green's function (X-121 salmon1991-thesis)
- What it is: operation counts for evaluating phi(n) and a(n) up to order p.
- Law: arbitrary G: a sum of 3^n terms per order, each with an n-th derivative of G (eq. 4.27); spherically
  symmetric: phi(n) "requires time cubic in n" (eq. 4.31), a(n) about twice phi(n), all orders "time proportional
  to p^4" (eq. 4.32); softened Newtonian: same with h for e (eq. 4.34); pure Newtonian with reduced moments: two
  inner products per order, total "proportional to p^3" (eqs. 4.35-4.36), the precomputation of products of e
  then "not negligible, contributing approximately the same number of operations as the computation of the inner
  products".
- Sizes: as in the law.
- Conditions: products of e precomputed once and shared across orders (p. 79).
- Cannot do: "A detailed accounting ... is not particularly useful, as a practical implementation of any particular
  Green's function can certainly be optimized" (p. 78).
- Depends on: P14-17, P14-18.
- Place: section 4.4, p. 77-80, lines 2967-3044.

## P14-23. The terminal size m set from the cost ratio of a multipole to a pair interaction (X-121 salmon1991-thesis)
- What it is: a body-multipole interaction costs more than a body-body one; a multipole is worth computing and
  storing only for a group larger than the cost ratio q. Setting m to q means terminal cells never need moments and
  internal cells (more than m bodies) always have them; Code 4.1 never computes moments for terminal cells.
- Law: "q = T_b-m / T_b-b" (eq. 4.41); "it is never advantageous to use Eqn. 4.38 unless N_gamma > q" (eq. 4.42);
  "m = floor(q)" (eq. 4.43).
- Sizes: none stated (q is implementation-dependent).
- Conditions: "A smaller value of m would lead to the computation of useless multipole moments, while a larger value
  of m would lead us to use Eqn. 4.37 on occasions when Eqn. 4.38 would be preferable" (p. 82).
- Cannot do: none stated.
- Depends on: P14-20, P14-22.
- Place: section 4.5, p. 80-82, lines 3045-3103.

## P14-24. Running time of the walk: O(N log N) proved for samples of a density, with a counter-example (X-121 salmon1991-thesis) [BH3]
- What it is: Code 4.5: one walk per body; a terminal cell gives a body-body interaction (BB) per member; an internal
  cell that passes the opening criterion is opened; one that fails gives a body-cell interaction (BC). Counting is done
  per cell: around a cell gamma, V_near is where the criterion opens gamma, V_far is where the parent is not opened,
  V_mid between them is "the only region in which the multipole approximation for V_gamma will be used". BC with
  gamma = bodies in V_mid, when gamma holds more than m bodies; BB per terminal cell from the bodies in it, its
  siblings and the region near its parent.
- Law: <N_bc> = N sum_gamma p_mid D_N-1,m(p_gamma) (eq. 4.52); <N_bb> = N(N-1) sum_gamma p_gamma p_mid
  C_N-2,m-1(p_gamma) (eq. 4.59). Uniform density, with F_oc = V_mid / V_gamma a constant of the opening criterion
  (eq. 4.61): <N_bc> <= F_oc N D_avg(m+1) <= F_oc N log_8(d_m+1 N/(m+1)) (eq. 4.63); <N_bb> = F_oc N m O(1) (eq. 4.68),
  conjectured <N_bb> about b_m F_oc N m (eq. 4.69, equation number only; form from eq. 4.74). Non-uniform (measurable)
  density: <N_bb> about b_m F_oc sum N_gamma, "identical to Eqn. 4.69" (eq. 4.74); <N_bc> gains a term in H, which
  "does not depend on N, and so it does not influence the assymptotic 'order'" (eqs. 4.75-4.85). Only p_gamma and
  p_mid appear in the results (p. 92).
- Sizes: Table 4.1 (b_m from numerical evaluation over 8 <= N <= 2 x 10^6): m = 1: 0.52; 2: 0.55; 3: 0.59; 4: 0.62;
  5: 0.64; 20: 0.79 (p. 96). The counter-example gives N_bb >= N(N-1)/2 (eq. 4.45).
- Conditions: holds "for any collection of bodies drawn independently from an underlying distribution"; "not ...
  guaranteed to be true in all circumstances" (p. 83). Counter-example: N bodies on a line at positions clumping
  "exponentially closely near the origin" (eq. 4.44): body j lies inside j internal cells, so whatever the opening
  criterion at least j cells open and j-1 BB interactions run. It is "clearly contrived": "there is no underlying
  distribution function ... which could plausibly give rise to bodies distributed in this way for arbitrarily large N"
  (p. 84). Non-uniform result needs p about constant over V_mid, V_near and V_gamma for each member of S (eq. 4.70),
  stronger than eq. 2.45; for any continuous bounded p there is always such an N. For N in 10^4 - 10^6, H is
  "considerably smaller" than log_8(d_m+1 N/(m+1)), so non-uniformity has "only a small effect" (p. 101); "the
  performance of the BH algorithm should degrade somewhat as p departs from uniformity" (p. 101).
- Cannot do: the bound on <N_bb> is a conjecture; "A rigorous proof ... can almost certainly be constructed" (p. 96).
- Depends on: P14-12 to P14-15.
- Place: section 4.6, p. 82-101, lines 3105-3600.

## P14-25. Other numbers of dimensions (X-121 salmon1991-thesis)
- What it is: the counts of chapter 4 restated for d dimensions.
- Law: components of M(n): (n+d-1 choose d-1) (eq. 4.86); translating M(n): (n+2d-1 choose 2d-1) operations (eq.
  4.88); all orders through p: (p+2d choose 2d) (eq. 4.89); arbitrary G about d^(p+1)/(d-1) multiplications (eq.
  4.90); spherically symmetric (p+d+2 choose d+1) (eq. 4.91); "The total number of BBInteractions ... is still
  proportional to N m"; BC count bounded as in eq. 4.93 with other d_m (p. 103).
- Sizes: none beyond the law.
- Conditions: "The results of this chapter apply only to systems in three spatial dimensions" otherwise (p. 102).
- Cannot do: the constants for d not equal to 3 are not given.
- Depends on: P14-19, P14-20, P14-22, P14-24.
- Place: section 4.7, p. 102-103, lines 3604-3658.

## P14-26. Error bound of a truncated expansion: arbitrary and spherically symmetric Green's functions (X-121 salmon1991-thesis) [BH1, BH4]
- What it is: the infinite sums are replaced by finite sums with a remainder (Taylor with error term, Lagrange and
  Cauchy forms); the error after n terms is the mass integral weighted by a kernel K_n, bounded by its supremum over
  the cell.
- Law: |Phi_gamma(n)| bounded by K_n^sup times the mass when p >= 0 (eqs. 5.8-5.10). Arbitrary G: the error after n
  terms "is bounded by the leading term in the expansion times the n+1 power of the ratio of the radius of V_gamma to a
  length-scale, D_n+1" (eq. 5.18); sufficient for convergence "lim |D_n| > 3b" (eq. 5.19), b = sup |x - r_gamma| (eq.
  5.14). Spherically symmetric G: the error is "bounded by the n+1 power of the radius of V_gamma divided by the
  distance from r to the shadow of V_gamma" (eqs. 5.28-5.30), d_min being "a natural unit of length".
- Sizes: none stated.
- Conditions: V_gamma bounded; derivative of G bounded (eq. 5.16).
- Cannot do: for arbitrary G only "dimensional arguments"; specific claims need a specific g(r) (p. 109).
- Depends on: P14-16, P14-17.
- Place: sections 5.1-5.1.2, p. 104-109, lines 3661-3861.

## P14-27. Softened Newtonian potential: where the expansion converges (X-121 salmon1991-thesis)
- What it is: with the Plummer potential the kernel K_n is a Legendre polynomial integral in three parameters
  (alpha = c/d, mu, beta = epsilon/d); its gradient splits into parts parallel and perpendicular to e.
- Law: eqs. 5.31-5.44; convergence if (1-t) d alpha / R_t < 1 for 0 < t < 1 (eq. 5.45); "the multipole expansion of a
  softened Newtonian potential converges for all points, r, outside a ball of radius, (b^2 - epsilon^2)^(1/2),
  centered on the point, r_gamma" (eq. 5.48, p. 112).
- Sizes: none stated.
- Conditions: convergence is "of little practical use"; what matters is K_n at small fixed n (p. 112).
- Cannot do: the fixed-n analysis is deferred to the pure Newtonian case.
- Depends on: P14-17, P14-26.
- Place: section 5.1.3, p. 109-112, lines 3863-4008.

## P14-28. Newtonian potential: firm error bounds for the potential and for the acceleration (X-121 salmon1991-thesis) [BH4]
- What it is: with beta = 0 the maximum of K_n is at mu = 1 (field point on the line through the expansion centre
  and the farthest mass point); the error after n terms is a constant times the first term, the constant a function
  of b/d. The acceleration's bound carries an extra factor and a factor about n.
- Law: |K_n| maximal at mu = 1 (eq. 5.54); eq. 5.57 (equation number only in the plain copy): "the error after n
  multipole terms is bounded by a constant times the magnitude of the first multipole term", the constant a function
  of b/d; acceleration: |A_gamma(n)| <= |a_gamma(0)| alpha^(n+1)/(1-alpha)^2 (n + 2 - alpha(n+1)) (eq. 5.60), and with
  alpha < b/d eq. 5.61, which has "an additional factor of (1 - b/d)^-1, and another factor approximately proportional
  to n" against eq. 5.57.
- Sizes: none stated.
- Conditions: the mu = 1 maximum of |grad K_n| is a conjecture "verified empirically for n < 4" (p. 113).
  "if a given number of multipole terms provides a desired level of accuracy in the computation of potentials, it will
  not necessarily provide the same level of accuracy in the computation of accelerations"; Greengard "computes only
  errors in the potential"; accelerations likely need "even more multipole terms" (p. 114).
- Cannot do: the acceleration bound rests on the conjecture.
- Depends on: P14-26, P14-27.
- Place: section 5.1.4 to 5.1.4.2, p. 112-114, lines 4009-4125.

## P14-29. The shape of the region where the error stays below a level: boxy, following the cell (X-121 salmon1991-thesis)
- What it is: K_n over its domain (contour plots in alpha and mu, Figs 5.1-5.6) and surfaces of constant K_n^sup
  around a cubical cell (Figs 5.8-5.10). The maximum over the cell is found on the cell's boundary, at the point of
  largest alpha for each mu (eqs. 5.62-5.65).
- Law: K_n is "a strictly increasing function of alpha", so the search is restricted to the boundary (p. 123).
- Sizes: cube of side b: contour K^sup = 0.01, "maximum radius = 4.33b" (Fig. 5.8); K^sup = 0.1, "maximum radius =
  2.20b" (Fig. 5.9); K^sup = 0.1, "maximum radius = 1.60b" (Fig. 5.10); the order n of each figure is garbled in the
  plain copy. Contours drawn every 0.05 (p. 115).
- Conditions: (1) averaged over mu at fixed alpha "the error vanishes" (shown in 5.2); (2) "the typical value of K_n(x)
  is much less than the maximum value, which occurs at mu = 1", so the worst-case bound "may be very pessimistic"; (3)
  the same holds "to a much lesser extent" for the gradient (p. 115). The surfaces "are not at all round. They follow,
  more-or-less, the shape of the cubical volume" (p. 125); they mark "the region of space that must be excluded if one
  wishes to guarantee a certain accuracy".
- Cannot do: none stated.
- Depends on: P14-28.
- Place: sections 5.1.4.3-5.1.4.4, p. 115-128, lines 4128-4354.

## P14-30. Statistical errors: the expected term equals the density's term, the fluctuation falls as 1/N_eff (X-121 salmon1991-thesis)
- What it is: for N mass points drawn independently from p inside a cell, each multipole term is averaged over
  configurations and over direction. The expected n-th term equals the n-th term of the underlying density; the mean
  square adds a "statistical" term proportional to N_eff^-1 times the monopole term.
- Law: "the expected magnitude of the nth multipole correction to a collection of N mass points is precisely equal to
  the magnitude of the nth multipole correction to the underlying probability distribution" (eq. 5.76, p. 131); same
  for the acceleration (eq. 5.78); mean square = (1 - 1/N_eff) times the squared density term + (1/N_eff) times the
  monopole squared times an order-unity integral (eqs. 5.80-5.81); N_eff "the effective number of particles in the
  sample" (eq. 5.82). Uniform sphere of radius b: mean terms vanish for n > 0 (eqs. 5.83-5.84); <<phi(n)^2>> =
  (1/N_eff) phi(0)^2 (b/d)^2n 3/((2n+1)(2n+3)) (eq. 5.85); <<|a(n)|^2>> = (1/N_eff) |a(0)|^2 (b/d)^2n 3(n+1)/(2n+3)
  (eq. 5.86).
- Sizes: as in the law.
- Conditions: positions independent and identically distributed; Newtonian G; "It has not proved possible to obtain
  useful results from a statistical treatment of the complete error term", so each term is treated separately; one
  "looks at the mean and variance of the first few terms which are not computed" (p. 129). For a uniform sphere "the
  multipole approximation may, in fact, be much better than the estimates of the worst-case situation" (p. 133).
- Cannot do: the complete error term statistically.
- Depends on: P14-18, P14-28.
- Place: section 5.2 to 5.2.1, p. 129-133, lines 4357-4527.

## P14-31. Uniform cube: the first non-vanishing mean term is order 4; the acceleration's is five times the potential's (X-121 salmon1991-thesis)
- What it is: for a cube of side l with uniform density, the expected moments vanish for odd n and the lowest order
  whose expectation does not vanish is n = 4; lower orders have only fluctuations, with a factor N_eff^-1.
- Law: |<<phi(4)>>|max = |phi(0)| (l/d)^4 7/480 (eq. 5.103); |<<a(4)>>|max = |a(0)| (l/d)^4 7/96 (eq. 5.104),
  maxima "when e points in one of the cartesian directions"; fluctuations for n = 1, 2, 3 with max and sphere-averaged
  constants (eqs. 5.109-5.111), e.g. <<phi(1)^2>> max, avg = (|phi(0)|^2/N_eff)(l/d)^2 (1/12, 1/12) and <<|a(1)|^2>>
  (|a(0)|^2/N_eff)(l/d)^2 (1/2, 1/2) (partly garbled).
- Sizes: 7/480 and 7/96.
- Conditions: "7/480 ... will be, on average, quite small"; "7/96 ... considerably larger, indicating that the
  fourth-order correction to the acceleration is not likely to be completely negligible, unless l/d is sufficiently
  small. This is further evidence that analysis of the potential only can be misleading" (p. 137). Fluctuations "are
  most significant when the number of bodies in the cell is small" (p. 137).
- Cannot do: none stated.
- Depends on: P14-30.
- Place: section 5.2.2, p. 134-145, lines 4531-4771.

## P14-32. The general form of the opening criterion: a size-over-distance test with a distance function and a metric (X-121 salmon1991-thesis) [BH3, BH4, BT-A]
- What it is: every error estimate grows with b/d; the criterion opens a cell when b/theta > D(cell, body). D may be
  the distance from the body to the expansion centre r_gamma or to the edge of the cell, in the Cartesian, Manhattan
  (L1) or L-infinity metric: six criteria. theta sets the accuracy: small theta, fewer multipole approximations.
- Law: "In general, the approximation is completely unreliable for b/d > 1, and the error goes to zero as (b/d)^(p+1)"
  (eq. 6.2); "return b/theta > D(cell, body)" (Code 6.2); theta_BH = theta for (r_gamma, Cart) (eq. 6.3). "The
  optimal form for D would have contours that follow the constant-error contours of Figures 5.8 through 5.10" but
  "there is little benefit in following" them precisely; D "should be as simple as possible" while roughly that shape
  (p. 147).
- Sizes: none beyond the law.
- Conditions: the criterion "must be sufficiently conservative that whenever the multipole approximation is used,
  sufficient accuracy results, but it must also allow enough multipole approximations to achieve acceptable
  performance" (p. 146).
- Cannot do: none stated.
- Depends on: P14-28, P14-29.
- Place: section 6.1, p. 146-148, lines 4774-4852.

## P14-33. Opening criteria in the literature: Makino's statistical rule and Barnes's group rule (X-121 salmon1991-thesis) [BT-B]
- What it is: Makino's criterion minimises an "error" assumed proportional to N^(1/2) from the N_eff^-1 factor of
  the statistical error. Barnes's vectorised criterion is applied to groups of bodies: all bodies of a group interact
  with a cell or not by one test, the distance taken from the group's boundary to the cell's r_gamma; groups are the
  terminal nodes of a BH tree with m = n_crit, n_crit "comparable to the vector length".
- Law: none beyond the description.
- Sizes: none stated.
- Conditions: Makino's rule fails for large cells: with non-uniform matter "we no longer have the benefit of the extra
  factor of N^-1"; assuming exact uniformity "leads to an overly optimistic error estimate"; Makino: "convergence of
  the multipole expansion is not guaranteed for large cells" (p. 148-149). Barnes found "from a strictly numerical point
  of view there is little evidence to recommend one over the other", but the group criterion "remains susceptible to
  the systematic source of error" of 6.3 (p. 149).
- Cannot do: as in Conditions.
- Depends on: P14-30, P14-32.
- Place: section 6.2, p. 148-149, lines 4854-4879.

## P14-34. The detonating galaxy pathology and its cause (X-121 salmon1991-thesis) [BH4]
- What it is: with the original criterion (distance to the centre of mass), a cell whose centre of mass sits near one
  corner is not opened by a body just outside the opposite side; bodies that have moved into the cell (a small
  galaxy crossing a cell boundary) are represented by an expansion about that far corner, so a body just outside
  loses most of their attraction and the small galaxy "appears to detonate as it crosses the cell boundary". Distinct
  from the "self-interaction" problem (body inside the cell), which Hernquist and Barnes solved by always opening a
  cell containing the body.
- Law: the error bounds rewritten with a factor (d - b)^-1 for the potential and (d - b)^-2 for the acceleration
  (eqs. 6.5-6.6): "As the test point X approaches the boundary of V_gamma, the maximum possible error increases as an
  inverse power of the distance from the point to the boundary". Worst case: the distance from the test point to the
  cell's corner "is only b/theta - sqrt(3) b" (Fig. 6.3); "for any value of theta > 1/sqrt(3) ~ 0.58, there may be no
  distance at all between a test point and the boundary of a multipole approximated cell" (p. 154).
- Sizes: theta_BH about 0.58 found "quite by accident" to give errors that "can completely destroy a simulation"
  (p. 149); in the example the distance to the centre of mass is "about sqrt(2)" so for theta_BH > 1/sqrt(2) the cell
  is not opened (p. 151); the real case: two galaxies on a head-on orbit "inclined at 45 degrees to the Cartesian
  axes" (p. 151).
- Conditions: Barnes's tests used equal-mass galaxies colliding "parallel to one of the Cartesian axes" and Makino's
  a single Plummer sphere: "the pathology does not arise" in either, so both "verified" accuracy on cases that could
  not show it (p. 152-153). It "actually arose in a 'real' simulation before we were aware of its existence, so it may
  not be 'solved' by asserting that it will not occur in practice" (p. 151).
- Cannot do: none stated.
- Depends on: P14-28, P14-32.
- Place: sections 6.3-6.4, p. 149-154, lines 4880-4941.

## P14-35. Comparing opening criteria at equal work: the interaction volume F_oc (X-121 salmon1991-thesis)
- What it is: the total number of interactions is proportional to V_mid; F_oc = V_mid/V_gamma "is the only
  characteristic of the OpeningCriterion which influences the total number of interactions computed". Lacking a
  measure of accuracy, the criteria are assumed "equally good", and each is set to the theta that gives the same
  F_oc as a given theta_BH; the BH criterion is used as the benchmark "with 'known' numerical properties" despite the
  pathology.
- Law: F_oc(BH) = (4 pi/3)(2/theta_BH)^3 - (4 pi/3)(1/theta_BH)^3 (eq. 6.7); (edge, Cart): 7 + 6/theta + 3 pi/theta^2
  + 4 pi/(3 theta^3) (eq. 6.8); (r_gamma, Man): 28/(3 theta^3) (eq. 6.9); (r_gamma, L-inf): 56/theta^3 (eq. 6.10);
  (edge, Man) and (edge, L-inf) in eqs. 6.11-6.12 (garbled; (edge, L-inf) about 7(1 + 2/theta)^3). Equivalent thetas
  (eqs. 6.13-6.15, partly garbled): theta_(r,Man) about (pi)^(-1/3)... theta_BH, theta_(r,L-inf) = (6/pi)^(1/3)
  theta_BH; the other two read from Fig. 6.7.
- Sizes: as in the law; Fig. 6.6 plots V_mid against theta for all six.
- Conditions: the hypothesis that equal F_oc means at least equal accuracy is assumed, not measured: "we lack a
  quantitative measure of this phenomenon" (p. 154).
- Cannot do: rank criteria by accuracy.
- Depends on: P14-24, P14-32.
- Place: section 6.5, p. 154-161, lines 4942-5082.

## P14-36. Avoiding the pathology: edge distance, or a bound on theta; the safe operating speed (X-121 salmon1991-thesis)
- What it is: the pathology is removed by any finite separation between a body and an unopened cell. With the edge
  distance the separation is "by construction, always greater than zero", so edge criteria are not susceptible. With
  distance to r_gamma only some theta are safe; at that bound F_oc gives "an indication of the 'maximum safe operating
  speed'".
- Law: safe theta (eqs. 6.16-6.18, partly garbled): (r_gamma, Cart) theta < 1/sqrt(3) (from 6.4); (r_gamma, Man)
  theta < 1/3 (p. 165); (r_gamma, L-inf) theta < 1. F_oc at the bound: (r_gamma, Cart) > 28 pi sqrt(3); (r_gamma, Man)
  > 252; (r_gamma, L-inf) > 56 (eqs. 6.19-6.21).
- Sizes: "it is almost certainly a bad idea to use a (r_gamma, Man) OpeningCriterion with F_oc < 252", higher than the
  BH value, so "there is little to recommend the Manhattan metric"; with theta_(r,L-inf) = 1, F_oc "is only 56", about
  the speed of theta_BH about 0.8, which shows the pathology, "so the (r_gamma, L-inf) metric is preferred" (p. 162).
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: P14-34, P14-35.
- Place: section 6.6, p. 162, lines 5085-5129.

## P14-37. Making the opening test cheap: squared distance, early exit, and boxy metrics (X-121 salmon1991-thesis)
- What it is: the criterion "is evaluated approximately as many times as the pair-wise force computation", so its
  speed matters. Compare squared distance with (b/theta)^2 (no square root, Code 6.3); start from a cutoff b/theta and
  subtract each axis's contribution, returning as soon as it falls below zero (Codes 6.4-6.6 in C, written as
  comparisons with zero to map onto conditional-branch instructions).
- Law: Code 6.3 "return (b/theta)^2 > Dsquared(cell, body)"; Codes 6.4 (Cartesian to r_gamma), 6.5 (Manhattan to
  edge), 6.6 (L-inf to edge).
- Sizes: none stated.
- Conditions: L-inf and Manhattan "contain fewer multiplications, but more conditional branches"; "approximately the
  same number of additions"; "likely ... somewhat faster, so they are recommended" (p. 164-165); (r_gamma, Man)
  rejected (reliable only for theta < 1/3, F_oc above BH's). The constant-error contours are "boxy"; the metrics'
  isosurfaces are octahedra (Manhattan), spheres (Cartesian), cubes (L-inf); "the most promising choice ... uses the
  L-inf norm and either the edge or r_gamma distance function" (p. 165-166). "the edge distance is advantageous for
  parallelization because the result of the OpeningCriterion is determined purely by the geometry of the cell, and is
  independent of its contents, which influence r_gamma" (p. 166).
- Cannot do: no timing figures given here.
- Depends on: P14-29, P14-32, P14-36.
- Place: section 6.7, p. 163-166, lines 5132-5218.

## P14-38. The target machine and the three steps of the parallel algorithm (X-121 salmon1991-thesis) [BH6]
- What it is: the class of machine: multiple instruction and data streams, message passing, tightly coupled,
  asynchronous (processors "synchronize only during transmission of messages"), distributed memory, large grain
  (each processor about a scientific workstation), highly parallel ("up to a few thousand"), homogeneous. The
  parallel algorithm: (1) divide the bodies among processors; (2) build a representation of the BH tree in each
  processor; (3) the bodies in each processor walk that processor's tree "exactly as in the sequential algorithm".
- Law: none stated.
- Sizes: "up to a few thousand" processors.
- Conditions: "if the algorithm performs well on a distributed memory machine, then it will perform at least as well
  on a shared memory machine. One can always elect not to share the memory"; it would also run on few processors
  (p. 168).
- Cannot do: none stated.
- Depends on: none.
- Place: chapter 7 opening, p. 167-169, lines 5221-5245.

## P14-39. Domain decomposition by orthogonal recursive bisection (ORB), and its hypercube pattern (X-121 salmon1991-thesis) [BH6]
- What it is: domain decomposition: each processor manages the bodies of a contiguous region of space. ORB
  repeatedly halves the set of processors and, at each halving, cuts the current region by a plane perpendicular to a
  chosen axis so that each half carries equal work; bodies on the other side are buffered and exchanged with a
  processor across the split (Code 7.1). If at each split every processor talks to a unique partner in the other
  subset, the communication is that of a hypercube: the loop over splits is a loop over channel numbers (bits of the
  processor number).
- Law: Code 7.1; hypercube of log2(N_proc) dimensions, each processor connected to the log2(N_proc) processors whose
  numbers differ in one bit (p. 172).
- Sizes: none stated.
- Conditions: domain decompositions are "susceptible to 'load imbalance'", the whole computation running "at the
  speed of the most heavily burdened processor" (p. 169). Cuts along arbitrary planes would give convex polyhedral
  domains, which "would present difficulties for the DomainOpeningCriterion" but are "in principle, possible"
  (p. 170). A hypercube in hardware is not needed: the paths may be routed "through some other network" (p. 172).
  Processor domains need not match cells of the BH tree (p. 179-180).
- Cannot do: none stated.
- Depends on: P14-38.
- Place: sections 7.1-7.1.1, p. 169-172, lines 5246-5288.

## P14-40. Estimating each body's work from the last step, and finding the split (X-121 salmon1991-thesis) [BH6]
- What it is: the work of each body in a step is recorded (by the clock or by counting interactions) and used as its
  work in the next step; a region's work is the sum over its bodies. The split coordinate is the root of the work
  fraction W(x) = 1/2, found with a general root-finder; W(x) is computed by each processor summing its own bodies'
  work above and below x and a global Combine (a commutative, associative reduction over the processor subset, with an
  identical result in every member; Code 7.2).
- Law: "W(x) = Work(sub-domain below x) / Work(whole domain)" (eq. 7.1); "W(x_split) = 0.5" (eq. 7.2). "The work
  associated with a body is roughly proportional to the logarithm of the local density of bodies in its neighborhood"
  (p. 172).
- Sizes: "locating the root with accuracy greater than a few percent is a waste of time, as the predictive power of the
  last timestep's estimates is only accurate to a few percent anyway" (p. 174).
- Conditions: holds because the time integrator needs the system's gross features not to change much between steps;
  "if any body's local particle density fluctuates rapidly then the time-step is much too large" (p. 172-173). First
  step: work unknown, all bodies assumed equal, so equal numbers of bodies per processor (p. 174). WeightFrac "is not
  strictly optimal" (could partly sort bodies to shrink later loops) but this was not implemented because its time
  "is not significant compared to other phases" (p. 173).
- Cannot do: predict work when the distribution changes abruptly.
- Depends on: P14-39.
- Place: section 7.1.2 (first part), p. 172-174, lines 5289-5355.

## P14-41. Balancing the work the bodies do not carry: a percentile split corrected by last step's imbalance (X-121 salmon1991-thesis) [BH6]
- What it is: in parallel "a significant fraction" of the computation is tree building and multipoles, whose cost
  depends on bodies outside a processor's domain and is not balanced by balancing force work. The split therefore
  seeks a percentile p of the force work, adjusted each step from the measured time imbalance of the last step.
- Law: "W(x_split) = p" (eq. 7.3); "l_old = (Total time in ProcessorSubset assigned below x_split)/(Total time in both
  ProcessorSubsets) - 0.5" (eq. 7.4); "p_new = p_old - l_old w, 0 <= w <= 1" (eq. 7.5); limit "0.25 < p_new < 0.75"
  (eq. 7.6).
- Sizes: w = 0.75 used, "chosen to prevent the percentile from oscillating because of overcorrections" (p. 175);
  range 0.25-0.75.
- Conditions: when the decomposition changes grossly (splitting directions change; the second step, when work data
  first exists) "the assumptions underlying Eqn. 7.5 are invalid, and it is best to revert to a simple median, i.e.,
  p_new = 0.5" (p. 176). "such large fluctuations have not been observed", the range limit is "prudent" (p. 175).
- Cannot do: predict tree-build work "a priori" (p. 175).
- Depends on: P14-40.
- Place: section 7.1.2 (second part), p. 174-176, lines 5357-5402.

## P14-42. Which processors go above the split: the Gray code assignment (X-121 salmon1991-thesis)
- What it is: assigning processors with a 1 in the channel's bit to the upper side gives a linear ("counting")
  order in which physical neighbours are not hypercube neighbours (data from 011 to 100 passes through 111 and 101).
  Flipping the side by the bit makes the assignment a Gray code.
- Law: "Above = Above Xor Bit" (eq. 7.7); "always gives rise to a Gray code, as long as the number of processors is an
  integral power of two" (p. 178).
- Sizes: eight-processor examples (Figs 7.2-7.3).
- Conditions: number of processors a power of two.
- Cannot do: none stated.
- Depends on: P14-39.
- Place: section 7.1.3, p. 176-178, lines 5404-5496.

## P14-43. Which axis to split, and why long thin domains cost memory (X-121 salmon1991-thesis; read to line 5541 only)
- What it is: choosing the axis without reference to the current domain, "Direction = channel mod 3" (eq. 7.8), gives
  domains equivalent to a rectangular grid with well-defined rows and columns; with a separate Gray code per axis,
  adjacent processors in a row or column are hypercube neighbours. But logical rows and columns need not be physical
  neighbours: with two well-separated galaxies a large border (0110-1010) is not a hypercube connection, though "most
  of the domain borders still correspond to hypercube channels" (p. 178). With a median or percentile split, an
  inhomogeneous density gives regions "of widely disparate sizes", the smaller "much longer than it is wide"; a
  processor must hold its bodies and every cell and body used for their forces, taken as all within L_int of the
  domain's boundary.
- Law: eq. 7.8; memory "approximately proportional to" eq. 7.9 (the equation itself lies past line 5541, in part 2).
- Sizes: none in part 1.
- Conditions: the argument continues in part 2 (cubical domains minimise memory at fixed volume; the split of a
  two-processor subset, eq. 7.10).
- Cannot do: in part 1, the memory law is not reached.
- Depends on: P14-39, P14-41.
- Place: section 7.1.4 (first part), p. 178-180, lines 5497-5541.

## Count

43 entries (P14-1 to P14-43) from one text. Last line read: line 5541, "Cartesian dimension. Then the total memory is
approximately proportional to" (section 7.1.4, before eq. 7.9). Not written as mechanisms: dedication, names and
acknowledgements (lines 1-61), the contents and list of figures (lines 83-746), figure bodies (OCR residue).
