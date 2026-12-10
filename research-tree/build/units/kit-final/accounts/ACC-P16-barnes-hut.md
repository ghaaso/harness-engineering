# Account P16: the Barnes-Hut tree code and its relatives (step 2, kit-final round; reader P16, Opus, 2026-12-10)

In the field's own terms only. No judgment, no design, nothing carried over. Places for X-112 are line ranges of the plain copy
`text.txt` beside each original under `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\barnes-hut\<key>\`.
Both that copy and a UTF-8 copy made for this reading (`accounts/plain/<key>.utf8.txt`, pdftotext -enc UTF-8) lose the
italic letters of the formulas (N, theta, d, l, delta and the like); where a letter is lost and the sentence around it
names it, it is written here in square brackets, e.g. `[theta]`. Signs such as "propto", "<=", "~" were taken from the
UTF-8 copy. Existing account: `research-tree/build/units/kit-redo/FIELD-TREE-barnes-hut.md` (BT-A to BT-G; BH1-BH7);
where an entry here meets one there, it carries the same name. Places for X-117 and X-116 are line ranges of their UTF-8 copies in `accounts/plain/` (said again at each text): their `text.txt` lose the Greek letters as well, the UTF-8 copies keep them. In the Dehnen texts the italic Latin letters survive; only "<~" and ">~" are lost.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-112 | barnes2026-treecode2 | 2649 | 1-2649 (whole, with the supplemental figures) | 19 (P16-1 to P16-19) |
| X-117 | dehnen2014 | 3373 (text.txt); 3166 (UTF-8 copy) | text.txt 1-500, then UTF-8 copy 1-3166 (whole) | 17 (P16-20 to P16-36) |
| X-116 | dehnen2002 | 1080 (text.txt); 982 (UTF-8 copy) | UTF-8 copy 1-982 (whole) | 12 (P16-37 to P16-48); fetched for BH-4/BH-5, holds neither |

---

# X-112 barnes2026-treecode2: Barnes 2026, "Treecode2: The Power of Pluralism. I. Static Tests" (B26)

## P16-1. Random root cell per step: tree averaging of the coordinate system (X-112 barnes2026-treecode2)
- What it is: an Eulerian oct-tree fixes a root cell with a position and orientation, so "treecode force calculation
  does not commute with translation or rotation operators" (44-46). The code instead chooses orientation, scale and
  centre of the root cell at random at each time step; each tree is a different representation of the mass
  distribution; "Individual force calculations still violate invariance, but over time, translational and rotational
  invariance are statistically recovered" and force errors "largely decorrelate from one timestep to the next" (119-123).
- Law: tree coordinate "r' = R S (r - T)" (eq. 2, 156); R a random rotation; S with log S uniform, "|log S| <= log
  Smax"; T uniform within a maximum radius [rho_max] (151-152). Root cell centred on the tree origin, size "the smallest
  power of 2 sufficient to enclose all particles" (160). Tree-averaged values "Phi = (1/Navg) sum Phi~_k, a = (1/Navg)
  sum a~_k" over Navg random coordinate systems (eq. 16, 1434-1452).
- Sizes: "setting [rho_max] = 2 covers all functionally different possibilities" (161); in the tests [rho_max] = 4
  length units (the distance between adjacent sweet spots), "virtually identical results ... with [rho_max] = 1" (1466-1467).
- Conditions: "depends critically on randomizing R, S, and T, with no correlation between timesteps. Holding these
  quantities fixed provides no benefit; it simply replaces one preferred CS with another" (165-166). Eq. 2 preserves
  angles, "ensuring that cubes are cubes. Non-cubical cells tend to have large high-order moments, which may require
  octapole or higher corrections" (174). Cell masses, centres and quadrupoles can be computed in simulation coordinates
  (163-164). Power-of-two root lets cell centres and boundaries be represented exactly in binary floating point (160-161).
- Cannot do: "This offers no advantages for a single force calculation; rather, the advantages accrue over multiple
  force calculations" (2053-2057). Static tests use a single CS (r' = r) for the baseline (294-295).
- Depends on: P16-3 (opening rule computed in simulation coordinates for the modified code), P16-13.
- Place: abstract 11-14; section 1 end 119-131; section 2.1, 148-167; footnotes 173-174; eq. 16, 1432-1454.

## P16-2. Quadrupole moments with a softening-corrected expansion (X-112 barnes2026-treecode2)
- What it is: each cell's mass, centre of mass and traceless quadrupole moment are computed during construction
  (137-138); the cell's potential is expanded to quadrupole order (169-200). Hernquist's softening (replace the distance
  by (r^2+eps^2)^1/2 in both denominators) is "somewhat less accurate in situations where large amounts of mass are
  concentrated on scales of order [eps]"; Nitadori's form "substantially improves the accuracy of softened body-cell
  interactions, while imposing only a modest computational cost" (202-231).
- Law: "Q = sum m (3 s s - s^2 I)" (eq. 3, 178-186, letters partly lost); expansion eq. 4 (188-198); single softened
  particle "Phi(s) = - M (s^2 + eps^2)^-1/2" (eq. 5, 205); corrected softened quadrupole eq. 6-7 (209-227; not
  recoverable in full from either plain copy). Acceleration "a = - dPhi / dr" (232).
- Sizes: Jaffe model, eps = 0.01: corrected potential and acceleration "~ 3 times more accurate" at [theta] = 1 and "a
  factor of ~ 10 better" at [theta] = 0.4; untreated tails come from particles within r^ ~ 10 [eps] of the centre
  (839-866). Other models improve "some by only a few per cent"; "essentially no benefit for Hernquist and disc models"
  (867-868). Without quadrupoles: "the saving in computing time is relatively modest, while the additional errors
  incurred are quite large" (650-651).
- Conditions: "softening corrections are likely to be important if a few per cent of the total mass lies within a
  sphere of radius [eps]" (1001-1002); the Jaffe model has ~1 per cent within r = [eps] (840). Implemented as a
  compile-time option (231).
- Cannot do: residual averaged-force features near log10 r^ ~ -1.7 in the Jaffe model, at most ~0.08 per cent, on the
  scale of eps, are linked to "residual errors in the softened quadrapole term" (1463-1473).
- Depends on: none in the text.
- Place: section 2.2, 169-232; section 3.4.1, 838-868, 1001-1002.

## P16-3. Opening rule with the centre-of-mass offset (BT-A) (X-112 barnes2026-treecode2)
- What it is: BH86's geometric test opens a cell when it is too near; it "can fail if the centre-of-mass (CM) of a cell
  is far from its geometric centre"; with a compact bound system in the cell, interactions inside it are not evaluated
  ("detonating satellite", Salmon & Warren 1994) (236-250). The offset between geometric centre and CM is added to the
  test; it gives "'extra attention' to cells which have large offsets relative to their sizes", which are "likely to
  have significant high-order moments" (255-263).
- Law: BH86: open if "d < l_c / [theta]" (eq. 8, 236-241), "(l/theta)^2 is stored in each cell during tree
  construction, and can be quickly compared to d^2" (244-245). New: open if "d < l_c / [theta] + [delta]" (eq. 9,
  255-259), [delta] the offset between geometric centre and CM.
- Sizes: eq. 8 with CM in one corner and the particle at the opposite one fails "unless the parameter < 1/sqrt3 ~
  0.577" (246-247); Hernquist's experiments found the containment test unnecessary for [theta] <~ 1.2 (247-248);
  Salmon & Warren's failure at [theta] ~ 1 (249). Eq. 9 "positively guarantees that any cell which contains [p] will
  be opened provided that [theta] < 2/sqrt3 ~ 1.16, which is larger than the values typically employed" (261).
- Conditions: [theta] "of order unity"; "In principle, this geometrical criterion insures that the maximum relative
  error from any individual cell is bounded" (243). The original criterion remains a run-time option (262-263).
- Cannot do: the rule bounds relative error per cell, not absolute error (413; P16-7). Discussion: the rule
  "minimize[s] a priori assumptions, basically aiming to constrain the relative error of each cell"; GADGET instead
  "prioritizes the accuracy of the cells which exert the largest forces", which "builds in some assumptions about
  simulation objectives"; an alternative "may be useful": reduce [theta] for cells with large octapole-plus moments,
  found by calculation or heuristics such as "standard deviation of mass in descendent nodes" (2045-2048).
- Depends on: P16-4 (the check that the rule did its work).
- Place: section 2.3, 234-263; discussion 2045-2048.

## P16-4. Self-visit check of every scan (X-112 barnes2026-treecode2)
- What it is: "Any tree scan which correctly opens every cell containing particle [p] will necessarily visit [p]
  itself. This provides a simple check which is easily implemented in the force-calculation tree scan. By default, a
  tree scan which fails this test triggers a fatal error" (264-265).
- Law: Algorithm 1: a flag set FALSE at ROOT; set TRUE when the scan meets p; at the end "if [flag] != TRUE then
  error: scan did not visit [p]" (288-292).
- Sizes: none stated.
- Conditions: holds for any scan using an opening test that opens all cells containing p (264).
- Cannot do: none stated.
- Depends on: P16-3, P16-5.
- Place: section 2.3 end, 264-265; Algorithm 1, 288-292.

## P16-5. Threading the tree: Next and More pointers (BT-D) (X-112 barnes2026-treecode2)
- What it is: a tree stored as ordered child arrays can only be walked recursively or with an explicit stack, "a
  significant overhead on each tree scan"; Makino's (1990a) transformation lets it be scanned "with a simple iterative
  algorithm" (267-271). Each cell keeps Next (node visited if not opened) and More (first descendant); each particle
  keeps Next; NULL ends the tree (274-276). Likened to a document whose page links "to a page which discusses the next
  topic" and optionally to "the present topic in more detail" (272-273).
- Law: Algorithm 1: "while [q] != NULL: if IsCell(q) then if MustOpen(p,q) then q <- More(q) else process interaction;
  q <- Next(q) ... else ... q <- Next(q)" (288-290).
- Sizes: none stated.
- Conditions: threading is done "following the initial phase of tree construction"; the eight descendant pointers are
  then "no longer needed, and the memory they occupy can be reused, in particular, for quadrapole moments" (277-278).
  Two particles at the same position (to 32-bit precision) are linked by Next at insertion, and the link survives
  threading (279-281); this "typically arises when a system with a high central density ... is displaced a few scale
  lengths from the origin" (285).
- Cannot do: "Even with threading, scanning the tree is expensive. Algorithm 1 visits only O(log N) nodes ... but these
  nodes are scattered in memory and are accessed in random order ... thwarting many of the optimizations attempted by
  modern compilers" (2241-2242).
- Depends on: none.
- Place: section 2.4, 267-285; Algorithm 1, 288-292; appendix A, 2241-2242.

## P16-6. Costs of building and walking (BH2, BH3) (X-112 barnes2026-treecode2)
- What it is: a typical tree has O(log N) levels, so construction costs O(N log N); each level contributes "a bounded
  number of cells and particles" to the field at a point, so a field evaluation is O(log N) and all forces O(N log N);
  "Force calculation is significantly more expensive than tree construction, but both obey the same scaling" (137-146).
- Law: tcpu propto [theta]^-2.5 for all five models (1306-1308); combined with error propto [theta]^3.5: "error propto
  tcpu^-1.4" (1322-1331), "a near-universal relationship between computing time and accuracy" (1335-1339). In the
  limit [theta] -> 0 the code behaves like direct sum, slope 2 in N (1429).
- Sizes: Fig. 13 slopes -2.58, -2.54, -2.47, -2.40, -2.45 (1214); the disc takes "roughly a third of the time" of
  Hernquist and Jaffe, which need a large root cell "subdivided quite deeply" for a few bodies at very large radii
  (1308-1320). Time vs N over log2 N = 14..22: slope 1.13 +- 0.02 at [theta] = 1.0, 1.25 +- 0.03 at [theta] = 0.4; an
  N log N curve has mean slope 1.08 (1428-1430); Fig. 14 slopes 1.20 1.19 1.18 1.17 1.19 at [theta] = 0.8 (1297-1300).
  Intel i7 at 3.40 GHz (1343).
- Conditions: "Pathological particle distributions can generate much deeper trees, but in practice these do not arise
  as Monte-Carlo representations of smooth distribution functions" (141).
- Cannot do: "for the values of [theta] tested here, the computing time grows slightly faster than log(N)" (1430).
- Depends on: P16-3, P16-5.
- Place: section 2 intro 132-146; section 3.7, 1304-1343, 1428-1430.

## P16-7. A particle's error is a correlated walk dominated by a few cells (X-112 barnes2026-treecode2)
- What it is: the error on a particle is the sum of the errors of the cells it uses (eq. 11), a "quasi-random walk"
  (334-348). "All of these random walks are dominated by their largest steps"; "the vast majority of cells each particle
  interacts with generate numerically small errors, while a tiny minority yield large errors" (410-413). "Although the
  cell-opening criterion limits the relative errors of cells ..., there is no corresponding bound on the absolute
  error"; the force at a point is often dominated by a few cells, whose relative errors are typical but absolute errors
  large (413-415). Errors of different cells are correlated (416-417); in a thin disc all paths are biased:
  "Tree-codes systematically underestimate the vertical acceleration fields of thin discs", because stratified
  distributions give cells "significant octapole and higher ('octapole-plus') moments", excluded at quadrupole order
  (418-442). Theme: "tree-code force errors are not statistically independent" (296-297).
- Law: "Phi~_p = sum_{c in C_p} dPhi~_{p,c}, a~_p = sum_{c in C_p} da~_{p,c}" (eq. 11, 337-346).
- Sizes: Fig. 2: five particles at radius ~1 in a Hernquist model, N = 2^18 = 262144, [theta] = 1.0 (406-410). Fig. 3:
  disc, five particles from R^2 < 0.2 and |z| ~ 0.15 (418-439).
- Conditions: conclusion: errors are "correlated at several levels": across the cells acting on one particle, and
  across adjacent particles that "interact with similar sets of cells" (2061-2071).
- Cannot do: "the very uneven distribution of step lengths makes it difficult to be certain" of correlation in the
  spherical case (417).
- Depends on: P16-3.
- Place: section 3 intro 293-297; section 3.2, 332-442; conclusions 2059-2071.

## P16-8. Error depends on where the system sits in the tree: sweet spots and orientations (X-112 barnes2026-treecode2)
- What it is: error patterns reflect the oct-tree ("barbs" spaced by factors of 2 in radius, "sawtooth" acceleration
  errors) (488-497). Offsets that put the bulk of the mass "more or less evenly divided between eight cells (which need
  not all be siblings)" give atypically accurate forces, "sweet spots" (525-530); discs aligned with the tree's planes
  are more accurate, "sweet orientations" (531-535). Most variation among realizations comes from the "macroscopic"
  offsets and rotations, not the "microscopic" Monte-Carlo sampling (315-317, 524, 532).
- Law: none stated.
- Sizes: one spot always at zero offset; a green realization at r_off = (-0.155, -0.207, -3.935) near a sweet spot at
  (0, 0, 4) (527-529); a disc tilted ~5.3 degrees to the x-y plane was markedly more accurate (533). Disc and group
  errors "significantly larger than those typical of spherical models", with "chaotic patterns" (508-520).
- Conditions: Fig. 4-5 at [theta] = 0.8, eps = 0.01, N = 2^18, quadrupoles with the softening correction (478-486).
- Cannot do: none stated.
- Depends on: P16-1 (which removes this dependence over many steps).
- Place: section 3.3, 444-538.

## P16-9. Error scaling with the opening angle and with N (X-112 barnes2026-treecode2)
- What it is: overall error of a force calculation summarised by mean and RMS relative errors of potential and
  acceleration (eq. 13, 542-550); "biases decrease as [theta] -> 0, but the manner of convergence depends on the mass
  model" (634-639).
- Law: RMS potential error "propto [theta]^(3.3+-0.3)" for all five models (643-644); RMS acceleration error "propto
  [theta]^(3.4+-0.2)" for the three spherical models, discs "propto [theta]^4.0" (648-649); without quadrupoles
  "propto [theta]^(2.4+-0.3)" for Hernquist and Einasto, Jaffe slower (650-653). Makino (1990b), large N: "propto
  [theta]^(7/2)" with quadrupoles, "[theta]^(5/2)" without, assuming homogeneous Poissonian cells and independent
  cells (654-655, 831-833). Error vs N: "propto N^[gamma]", indices "~ -0.07 to -0.15" for [theta] in [0.4, 0.8]
  (834-835).
- Sizes: Fig. 6 slopes potential RMS 3.07 2.98 3.26 3.54 3.39; acceleration mean 3.32 3.08 3.44 3.96 3.49;
  acceleration RMS 3.49 3.20 3.55 3.98 3.54 (711, 790, 805; Hernquist, Jaffe, Einasto, disc, group). Seven [theta]
  values from 0.4 to 1.0 (323). Supplemental Fig. 1 (no quadrupoles) slopes 2.45 1.97 2.65 2.02 2.68; 2.51 2.03 2.60
  2.36 2.69; 2.55 1.87 2.55 2.38 2.65 (2535-2571); supplemental Fig. 2 N-slopes -0.13 -0.04 -0.12 -0.12 -0.08 (2590).
- Conditions: agreement with Makino "may be partly fortuitous": inhomogeneous models have cells sampling gradients,
  whose "octapole-plus moments ... are not necessarily dominated by Poissonian noise" (831-833). Spherical models
  slightly biased to negative mean potential error for [theta] >~ 0.7; groups biased positive and converge more slowly;
  discs vary widely (635-639). Mean and RMS acceleration plots similar, so "the error distributions are not dominated
  by outliers" (646). Error with N: "If this explanation is correct, force errors should level off in the N -> infinity
  limit" (835-837).
- Cannot do: same realizations used for every [theta]: "a realization which happens to be an outlier for one [theta]
  value is often an outlier for other values as well" (323-325).
- Depends on: P16-2, P16-3.
- Place: section 3.4, 540-655, 831-837; Fig. 6 caption 816-820; supplemental figures 2525-2646.

## P16-10. Bulk force: correlated errors break Newton's third law (X-112 barnes2026-treecode2)
- What it is: the net force on an isolated system should vanish; a tree code's bulk force is the sum of per-particle
  errors (eq. 14). It arises because "the force a single particle exerts on a distant cell is not exactly equal and
  opposite to the force the cell exerts on the particle" (102-103); for an Eulerian code it "depends on the position of
  the system within the root cell" (104-105). Because errors are correlated, bulk forces are "generally much larger
  than a random-walk model would predict" (1026-1028). A disc centred on the tree cancels errors above and below the
  midplane; shifted, the cancellation is "spoiled" (1029-1055).
- Law: "F~bulk = sum m a~ = sum m da~" (eq. 1, 96-100; eq. 14, 1018-1024); if errors were independent "F~bulk ~
  sqrt(N) m da~rms" (1026, letters partly lost). Bulk force propto [theta]^(3.4+-0.2) for the four symmetric models,
  groups [theta]^4.3 against ~3.5 for their RMS error (1069, 1110-1112).
- Sizes: Fig. 1: N = 2^18, [theta] = 1, root cell -8 to +8; disc flattening 0.1; maximum disc force "~ 50 times larger
  than in the spherical case" (106-110; caption gives a plotted range 60 times greater, 91-92); spherical range
  +-1.0 x 10^-5 (91). Disc offset 5/64 gives a large bulk force (1030). Actual bulk forces "roughly an order of
  magnitude greater than their uncorrelated counterparts" in every model (1059-1060). Half the bulk force is reached at
  radii "up to two orders of magnitude smaller than their respective half-mass radii" (1097-1099). Jaffe ~30 times
  Hernquist at similar relative errors (1099-1100). A disc aligned with the x-y plane gave better accelerations but a
  bulk force "nearly an order of magnitude larger" (1103-1104). Group median potential ~ -1.63 (1109). Fig. 10 slopes
  3.64 3.43 3.08 3.62 4.26 (1079).
- Conditions: "Bulk forces per se are not a result of violating translational invariance" (104). Pure discs simulated
  with a tree code "sometimes 'lift off'" unless tuned for accuracy (109-110). Groups are not symmetric, so
  self-cancelling error patterns "almost never occur" (1107-1108).
- Cannot do: none stated.
- Depends on: P16-7.
- Place: section 1, 47-112; section 3.5, 1004-1112.

## P16-11. Bulk torque (X-112 barnes2026-treecode2)
- What it is: zero net torque needs the third law and also that forces "point in the right directions"; codes that
  enforce the third law "can still violate angular momentum conservation" (1117-1139). Torque is measured in the
  centre-of-mass frame (1141-1161). A slightly tilted disc "feels a torque which acts to increase its initial tilt"
  (1163-1166).
- Law: "T~bulk = sum m (r - r_cm) x da~ = sum m r' x da~" (eq. 15, 1155-1161). Spherical torques expected "propto
  N^-1/2" if from Monte-Carlo sampling (1171-1172); vs [theta]: spheres "propto [theta]^(2.0+-0.1)", groups
  "[theta]^4.0" (1285, 1302).
- Sizes: Jaffe median torques ~5 times the other spherical models (1169); spherical actual torques "only a few times
  larger" than uncorrelated (1170-1171); fitted N-indices -0.56, -0.68, -0.46 (Hernquist, Jaffe, Einasto) (1172-1173);
  disc torques an order of magnitude above uncorrelated, mostly at log10 R^ > -1, about the scale height (1174-1176,
  1282); Fig. 12 slopes 2.21 2.93 2.09 2.34 3.89 (1254). Group: half the torque on particles deep in the potential
  wells (1283-1284).
- Conditions: torques arise at larger radii than bulk forces, "presumably because larger radii provide longer lever
  arms" (1170). Disc and group torques show no systematic dependence on N (1282, 1284).
- Cannot do: none stated.
- Depends on: P16-10.
- Place: section 3.6, 1115-1302.

## P16-12. Checking against a direct-sum reference over an ensemble (X-112 barnes2026-treecode2)
- What it is: forces are tested on static configurations in a 5 x 5 x 5 array (mass model x N x random seed); the five
  realizations of each model and N are "statistically equivalent", so comparing them gives "some idea of statistical
  uncertainties" (298-303). Reference forces come from direct sum (318-321).
- Law: errors "dPhi~_p = Phi~_p - Phi_p, da~_p = a~_p - a_p" (eq. 10, 328); relative errors eq. 12 (446-452).
- Sizes: N from 2^14 = 16384 to 2^22 = 4194304 in factors of 4 (299-300); offsets |r_off| <= 4 (305-306); taper at
  radius 100 (305-308); Einasto index 3.5 (309); disc scaled by 0.1 (310-311); group of 4 Einasto models in a sphere
  of radius 4 (311). Direct sum with G = 1, eps = 0.01, in double precision; for N = 2^22 forces on a subset of 2^18
  (318-321). Tree code in single precision, adequate because "each sum contains only O(log N) terms" (325-326).
- Conditions: "Direct-sum forces take an excessively long time to evaluate for N > 2^20" (318-319). Particles at a
  model's centre "may yield alarmingly large values" of relative acceleration error because |a| is small (460-462).
- Cannot do: dynamical accuracy is "problematic, since we lack reference solutions for N > 2 particles" (2135);
  dynamical tests deferred to Paper II (128, 283-284).
- Depends on: none.
- Place: section 3.1, 298-330; section 3.3, 444-462.

## P16-13. What averaging removes and what it cannot: random against systematic error (X-112 barnes2026-treecode2)
- What it is: errors "peculiar to the specific tree CS" partly cancel when trees are averaged (1434-1435). "As a
  conceptual model, the error for a given particle may be split into two parts: a random part which depends on the
  tree CS, and a systematic part which is independent of the tree CS. Averaging suppresses the random part by a factor
  of Navg^-1/2, but has no effect on the systematic part" (1493-1497). Averaging erases the oct-tree signatures (barbs,
  sawtooth) (1460-1462) and reveals "a substratum of more fundamental errors" (2050-2051): cells with large
  octapole-plus moments, generic to the scheme (1483-1485).
- Law: "propto Navg^-1/2", the central-limit expectation "in the absence of systematic errors" (1491-1492).
- Sizes: Navg = 256: acceleration errors "about an order of magnitude smaller" (1458-1460). Disc and group potential
  median errors fall only by ~2 and ~2.5 as Navg grows, against order-of-magnitude falls for spheres (1498-1499).
  Jaffe residual: inward acceleration overestimated by at most ~0.08 per cent at [theta] = 0.8 for log10 r^ >~ -1.7,
  underestimated by a comparable amount inside (1472). Disc: sign change near the half-mass radius (log10 R^half ~
  0.07); acceleration errors suppressed by roughly an order of magnitude inside log10 R^ ~ 0, near the unaveraged
  errors outside (1474-1476). Combined with [theta] at Navg = 256: Hernquist and Einasto ~10 times more accurate,
  others >~ 6 (1740-1741); Fig. 18 slopes 3.15 3.05 3.58 3.05 4.37 and 3.76 3.49 3.85 3.97 4.14 (1710-1724). Navg axis
  2 to 1024 (Fig. 17).
- Conditions: by transformation (Fig. 17): for spheres "rotation (green) is by far the most effective", translation
  and scaling smaller and comparable (1502-1504); an Einasto realization with offset ~1.23 (mean 3.18 for the rest)
  gained less from rotation: "rotation alone will confer little benefit for spherical models situated near the origin"
  (1504-1506). Discs: rotation and translation equally effective, each nearly as good as all three; scaling helps
  more than for spheres (1507-1508). Groups: rotation gives the largest gain, varying by realization (1509-1510).
  "If systematic errors are comparable to random ones then tree averaging will provide limited benefits" (1498).
  Averaged disc residuals: pattern independent of [theta] in shape, invariant to rotation about the z-axis and
  reflection, "The octapole component dominates" (1477-1478); irregularities are dominated by N = 2^18 sampling rather
  than Navg = 256 (1478-1480).
- Cannot do: averaged residual field "is not the gradient of any function", "not a perfectly conservative force field"
  (1481-1482). Averaging "does not address" octapole-plus moments of flattened distributions, nor "the asymmetry between
  a cell acting on a particle and a particle acting on the cell" (2020-2023). It "exposes an eightfold pattern of
  errors ... likely intrinsic to any tree code using quadrapole but not octapole moments" (2083-2091).
- Depends on: P16-1, P16-7.
- Place: section 4, 1432-1510, 1738-1741; Fig. 15-18 captions; conclusions 2073-2091.

## P16-14. Bulk forces and torques under averaging (X-112 barnes2026-treecode2)
- What it is: averaging restores invariance, yet groups keep bulk forces: the particle-cell asymmetry holds
  "regardless of the tree CS, so averaging doesn't mitigate it"; symmetric distributions cancel their averaged errors,
  asymmetric groups let residuals "add coherently" (1748-1754). A sphere plus a thin disc 2 units apart "reliably
  generates a strong bulk force toward the sphere; after averaging, this force is independent of the system's position
  or orientation" (2026-2028).
- Law: spherical and disc bulk forces and torques "track ... propto Navg^-1/2 remarkably well" (1755).
- Sizes: groups: "For Navg >~ 128, the force on each of the five group realizations converges toward a nonzero value"
  (1748-1749); Jaffe bulk forces level off for Navg >~ 512 (1933). Navg = 256: spherical and disc bulk forces and torques
  "reduced by an order of magnitude" (1941-2013); Fig. 21 slopes 4.66 2.71 3.42 3.77 3.31 and 2.87 3.05 3.27 4.83 4.72
  (1949-1969, order as printed). By transformation: rotation and translation about equally effective on bulk forces;
  rotation usually superior on torques, Jaffe equal (1937-1940).
- Conditions: finite-N irregularities will make symmetric models "peel away from the Navg^-1/2 scaling law" too
  (1930-1934). Bulk forces and torques follow Navg^-1/2 "well beyond the point where the acceleration errors ... are
  clearly leveling off", so they "encode information above and beyond RMS acceleration errors" (1935-1936). Noether:
  conservation follows from invariance only if forces are conservative; averaged forces are not, so "a tree-code may
  approach invariance but not conserve momentum" (2025-2026). Symmetrizing the interactions (Dehnen 2000 and others) is
  named as what removes them (2023-2024).
- Cannot do: "Realizations with more particles should track Navg^-1/2 scaling even better ...; unfortunately, testing
  this is expensive!" (1934).
- Depends on: P16-10, P16-11, P16-13.
- Place: section 4, 1742-1755, 1930-1942, 2011-2013; section 5, 2020-2028.

## P16-15. Averaging's cost for one static field, against changing the opening angle (X-112 barnes2026-treecode2)
- What it is: "averaging over multiple tree CSs is an inefficient way to improve force calculations for static
  systems"; the intended use is "a different tree CS for each time-step" (2093-2124).
- Law: "CPU time is proportional to the number of averages, so errors scale like tcpu^-1/2 at best. In contrast,
  changing [theta] yields errors which scale roughly as tcpu^-1.4" (2095-2102).
- Sizes: as in the law.
- Conditions: "it's not a given that randomizing tree CSs while particles move will work as well as it does for static
  configurations" (2124-2128).
- Cannot do: see conditions.
- Depends on: P16-6, P16-13.
- Place: section 6, 2093-2132.

## P16-16. One random tree per time step in a running simulation: preliminary results (X-112 barnes2026-treecode2)
- What it is: with a new tree CS each step, the per-step errors are as large, but "in the averaged runs, these errors
  have less effect because they are decorrelated ... from one time-step to the next" (2142-2188). Force errors act like
  "an external 'heat source' driving the net binding energy upward toward zero" (2141-2142).
- Law: energy error "dE = (E(t) - E(0)) / |E(0)|" (2137-2138).
- Sizes: isolated models: eight Hernquist models, N = 2^18, ~15 half-mass orbital periods, step 1/256, [theta] = 1,
  eps = 0.01; averaging improves energy conservation "by an order of magnitude" (2137-2139); the floor from step size
  and 32-bit precision is "at least an factor of ten below the best outcomes" (2140-2141); energy recomputed every 8
  time units with [theta] = 0.5 (2145). Unaveraged runs level off near dE ~ 0.0004, unexplained (2189). Mergers: eight
  pairs (four of each kind in the figure text), parabolic, pericentre 2 units at t ~ 200, modified code, N = 2^18, step
  1/256, [theta] = 0.8, eps = 0.01 (2191-2193); averaged runs "track each other very closely"; fixed-tree runs vary from
  run to run (2198-2200). Independent-realization energy variation N^-1/2 ~ 0.002, 5 to 10 times the energy errors seen
  (2205-2206). Orbital angular momentum: fixed tree violates it "at the 0.1 per cent level"; averaged runs conserve it
  "to one part in 10^4 or better" (2208-2210); a 1 per cent change in orbital angular momentum changes the time between
  pericentres comparably (2207-2208).
- Conditions: fixed-tree run-to-run differences show dE "is sensitive to the precise trajectories of the models with
  respect to the fixed tree structure. Averaging, by restoring translational invariance, mitigates such effects"
  (2200-2204). Net accelerations of two close models appear "slightly but systematically underestimated" in both kinds
  of run (2194-2197).
- Cannot do: "Further examination of these points is beyond this paper's scope" (2190); the full dynamical tests are
  Paper II (2128-2132).
- Depends on: P16-1, P16-18 (mergers use the modified code).
- Place: section 6.1, 2134-2210.

## P16-17. Where else averaging applies, and choosing the sequence (X-112 barnes2026-treecode2)
- What it is: "a general strategy in numerical calculation: don't reuse a single approximation if alternatives exist"
  (2016-2018). Any tree, adaptive-refinement or mesh code with vacuum boundaries "could use rotation and translation
  with little difficulty; scaling is problematic for codes with mesh-based resolution" (2035-2037). Ewald periodic
  codes cannot rotate or scale, only translate (2038-2040), as Springel et al. (2021) do, with Dehnen (2000) as an
  option; Wang et al. (2020) translated the configuration in a periodic volume each step "in addition to Dehnen's
  algorithm" (124-127). PM-plus-tree codes solve a vacuum problem with the tree and "may be able to deploy all three"
  (2040-2041). Lagrangian nearest-neighbour trees are already invariant but each configuration "generates a unique
  tree" (2029-2034).
- Law: none stated.
- Sizes: none stated.
- Conditions: random choice "spans the entire space of possibilities, but not efficiently"; a well-chosen sequence
  "might be better, much as panel integration is typically more accurate than Monte-Carlo integration", but choosing it
  "seems non-trivial; it may depend on both the system to be simulated and the specific objectives"; randomness "is easy
  to implement and minimizes a priori assumptions" (2042-2044).
- Cannot do: the nearest-neighbour invariance "still permits violations of Newton's third law" (2032).
- Depends on: P16-1.
- Place: section 1, 124-127; section 5, 2015-2044.

## P16-18. The modified tree code: one interaction list shared by a small cell (BT-B) (X-112 barnes2026-treecode2)
- What it is: "Physically adjacent particles typically interact with very similar sets of nodes" (2243). The
  modified algorithm finds cells with no more than Nshare particles, evaluates their mutual interactions, then "performs
  a single tree scan to find nodes outside [c'] with which all the particles in [c'] can interact", storing particles
  and cells in two arrays summed for each particle; "everything is in a linear format", compatible with multi-threading,
  GPU or special hardware (2243-2248). The new opening test bounds the group by a sphere about the midpoint of its
  extreme coordinates (2251, 2327-2328).
- Law: open cell c if "d < l / [theta] + [delta] + r_max" (eq. A1, 2329-2333), d = |r_mid - r_c|, r_max the largest
  distance of a group particle from r_mid; this "guarantees that every particle in [c'] can interact with [c] without
  falling afoul of eq. (9)" (2335).
- Sizes: Nshare ~ 10^2 (2245); A1 raises particle-cell interactions by ~20 per cent and particle-particle by "a factor
  of a few", "somewhat" improving accuracy (2335-2336). Abort when more than a fixed number of external particles and
  cells is found, default space 20000, then process c's immediate descendants (2338-2343). Particles sharing a list
  average ~0.28 Nshare, insensitive to model, N >= 2^18 and Nshare in [16, 256] (2346-2347). Total cost "has a broad
  minimum for intermediate values of Nshare"; Nshare ~ 64 on one CPU (2348-2378); Fig. A1 used Nshare = 64 (2325). For
  any [theta] "the modified code is about twice as accurate as the standard one", from better short-range treatment
  (2382-2385). At equal accuracy it is faster, "never much more than a factor of two", near unity for discs at large N
  and [theta] = 1 (2515-2517). Disc break-even [theta]_be ~ 0.7, shifting to 0.8 (0.4) for N = 2^22 (2^14) (2380-2381).
  Fig. A1 slopes -2.58 -2.40 -2.01 -1.59 and 3.49 3.98 3.28 4.04 (2276, 2290).
- Conditions: the old version needed the minimum distance between volumes, "easily evaluated in the tree's CS, but
  harder to compute in simulation coordinates" (2249-2251). A1's side effect: every cell within r_max of r_mid is
  opened; inside a steep large-scale gradient this "can extend beyond [c'] and enclose an absurdly large number of
  particles" (2338-2340); aborts are likelier at small [theta] (~0.4) (2342-2343). The optimum Nshare "depends on
  hardware and implementation details"; with accelerated summation the minimum is at larger Nshare (2376-2377).
  Accuracy gain falls as [theta] grows (2384-2385).
- Cannot do: "Larger gains can be expected if force summations are parallelized or non-CPU hardware can be used" (not
  measured, 2517).
- Depends on: P16-3, P16-5.
- Place: appendix A, 2240-2520.

## P16-19. Shared lists combined with averaging (X-112 barnes2026-treecode2)
- What it is: the modified code was run with tree averaging; "For any given number of averages Navg, the
  modified-code yields consistently better results than those produced by the standard code", and its averaged
  spherical accelerations "track the Navg^-1/2 trend better" (2518-2520).
- Law: none beyond Navg^-1/2.
- Sizes: Fig. A3, Navg 2 to 1024, five models (2512-2513).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P16-13, P16-18.
- Place: appendix A end, 2512-2520.

---

# X-117 dehnen2014: Dehnen 2014, "A fast multipole method for stellar dynamics" (D14)

Read: `text.txt` lines 1-500 (3373 lines; the formula letters there are lost), then the whole UTF-8 copy
`accounts/plain/dehnen2014.utf8.txt` (3166 lines, the same text with Greek letters kept), lines 1-3166. **Places for
this text are line ranges of the UTF-8 copy.** Inequality signs "<~" and ">~" are lost in both copies; where the
sentence needs one it is written `[>~]` or `[<~]`.

## P16-20. FMM: expand at the sink as well as at the source (X-117 dehnen2014)
- What it is: the tree code Taylor-expands the Green's function about the centre of each source cell; FMM expands it
  "not only at the source positions xa, but also at the sink positions xb", approximating the field within each sink
  cell by its local Taylor expansion about a centre s; "Obviously, this approach is beneficial only if the forces for a
  large fraction of the sinks within a cell are to be computed simultaneously" (84-85). The tree code replaces direct
  summation (P2P) with P2M-M2M-M2P; FMM uses P2M-M2M-M2L-L2L-L2P (Table 1, 406-414). "a single M2L kernel replaces
  many M2P kernels of the tree code, because it accounts for all sink positions within the sink cell" (Fig. 2, 643).
- Law: eq. 3a-3g (189-398): potential in sink cell B from source cell A as a sum over n <= p of solid harmonics times
  field tensors F_n^m(s_B); "This expansion converges with increasing p if max_{a in A}{|xb - xa - r|} < |r| with r =
  sB - zA" (263-267). P2L: "Fnm(sB) = ma Theta_n^m(sB - xa)" (408).
- Sizes: none here (see P16-22).
- Conditions: collisionless N-body force "is only ever an estimate", which "motivates the use of approximate methods
  ... as long as the approximation errors are small compared to the estimation errors"; collisional simulations carry
  no estimation error, have no softening, and need approximation errors "much smaller than what is common in
  collisionless" ones (12-69). Direct summation N ~ 10^6-7 is "very challenging" (36-37).
- Cannot do: an earlier port of FMM to astrophysics (Capuzzo-Dolcetta & Miocchi 1998) "failed to obtain better practical
  efficiency than the tree code"; adapted with "a hierarchical tree data structure and a flexible opening angle", it is
  "substantially faster than the tree code" (80).
- Depends on: P16-21.
- Place: sections 1-2, 12-85; Table 1 and Fig. 2, 404-414, 643.

## P16-21. The dual tree walk (X-117 dehnen2014)
- What it is: multipoles are computed bottom-up for every cell (P2M for final cells, M2M upward) (596-600, 631). Then
  "a single dual tree walk" considers cell -> cell interactions from root -> root: "If the interacting cells are well
  separated, the interaction is approximated using the M2L kernel ... Otherwise, the interaction is split, typically into
  those between the daughters of the larger of the two interacting cells with the smaller" (633). Field tensors are
  then passed down with L2L and evaluated with L2P (635). "direct summation (P2P kernel) is used whenever
  computationally preferable, i.e. for interactions involving only a few sources and sinks" (637). A mutual version does
  A -> B and B -> A together (633); the implementation is one-sided, treating them independently (1051). The tree code,
  by contrast, does "a separate tree walk starting with the root cell" for each sink position (602).
- Law: none beyond eq. 3.
- Sizes: interactions are left to direct summation when "Cell -> cell interactions with NA NB < p^3, cell -> particle
  interactions with NC < 4p^2, and particle -> cell interactions with NC < p^2" (704).
- Conditions: the implementation chooses direct summation "based on a threshold for the number of particle-particle
  interactions 'caught' in a given cell-cell interaction" (1044).
- Cannot do: none stated.
- Depends on: P16-26 (acceptance criterion).
- Place: section 2.2, 559-637; 704; 1044; 1051.

## P16-22. Cost of the kernels by expansion order (X-117 dehnen2014)
- What it is: harmonic Green's function lets the expansion use spherical harmonics with (p+1)^2 coefficients instead
  of Cartesian tensors; rotating the interaction onto the z-axis lowers the M2L cost (91-97, 416-476, 2620-2628).
- Law: (p+1)^2 independent real numbers; computation via 3b, 3d, 3e "requires O(p^4) operations", "reduced to O(p^3)
  by rotating r into the z direction" (422-470). Cartesian: total coefficients "(p+3 choose 3)", about "(p+6 choose 6)
  multiplications", "O(p^6)"; FFT form "O(p^3 ln p)" (1736-1758). Rotation about z costs O(p^2) (2665-2693); swap
  matrices have "~ 4 times fewer non-zero entries" than Wigner matrices and are constants (2957). Fast M2L eq. 66
  (3001-3007).
- Sizes: "an effective p^2.3 scaling of the computational costs at p <= 10, shallower than the O(p^3) asymptote" (474-476);
  the rotation-accelerated M2L is faster than the direct form "for p >= 5" (404, 3106). Translation perpendicular to z
  "twice as fast" as general in the limit p -> infinity (2623).
- Conditions: footnote 2: asymptotic counts are "not necessarily very relevant, since in the range up to p ~ 10, as
  required in practice, the actual costs usually grow more slowly ... and because the numerical implementation may be
  data-dominated rather than computation dominated" (543-555). The M2L "occurs many more times in the FMM algorithm than
  the M2M and L2L kernels" (2624-2626).
- Cannot do: the Cartesian reduction to O(p^3) "could well" be possible but "I am not aware of a systematic
  demonstration" (1918-1920). Softened (non-harmonic) Green's functions cannot use harmonic FMM (1232; P16-33).
- Depends on: P16-20.
- Place: section 2.1, 86-476; footnote 2, 543-555; appendix A, 1587-3106.

## P16-23. Measuring accuracy: scaled error, the whole distribution, not energy (X-117 dehnen2014)
- What it is: dividing the absolute error by a mean field fails in the outskirts; the relative error fails in the
  centre where forces cancel; the error is normalised instead by the sum of absolute pair accelerations f, "in analogy
  to the error estimate of numerical quadrature in case of an integrand oscillating around zero" (650-656). Energy
  conservation is a poor check: for direct summation "the relative energy error is much smaller than the typical
  relative force error, simply because it is an average over many force errors", and computing the total energy
  "typically incurs a larger error" (647). For tree code and FMM measured energy non-conservation reflects error
  amplitude "in an average sense", but "a single large force error has hardly any effect on the energy conservation but
  may seriously affect the validity of the simulation"; "it is certainly better to consider the whole distribution of
  acceleration errors and pay particular attention to large-error outliers, than merely monitor an average" (648).
- Law: "fb = sum_{a != b} G mu_a / |xa - xb|^2" (eq. 4, 654-655); "fb >= ab"; in the outskirts f -> a ~ GM/r^2; in the
  centre f >> a; Plummer "f -> 2GM/rs^2 as r -> 0" (656). Error "da = |a_fmm - a_true|" (eq. 9, 712). Appendix B: one
  step "dE_tot = tau sum_b mu_b xdot_b . da_b" (eq. 67); "|dE_tot|/|E_tot| ~ eta eps / sqrt(N)" (eq. 68); after a
  dynamical time printed "~ eps eta/N" (eq. 69; a root sign may be lost in the copy); measurement error
  "~ 2 eps / sqrt(N)" (eq. 70) (3113-3161).
- Sizes: as in the law.
- Conditions: tree code and FMM potentials are only piecewise continuous; a particle crossing a boundary "suffers a
  jump in the (approximated) potential, and hence energy, while the corresponding kick in velocity ... is ignored", so
  "energy is not conserved (even for accurate time integration)" (3164-3165). Mesh and other solvers using exact
  derivatives of an approximated potential should conserve the approximated energy (3164).
- Cannot do: "While this latter goal is difficult to quantify" (validity of the simulation) (648).
- Depends on: none.
- Place: section 3 and 3.1, 645-656; appendix B, 3108-3165.

## P16-24. The tolerated error level, read from direct summation on GPUs (X-117 dehnen2014)
- What it is: the error tolerated in collisional practice is set by measuring the state-of-the-art GPU direct-summation
  library (sapporo 1.6) against double-precision direct sums (657-667).
- Law: none stated.
- Sizes: Plummer spheres of N = 10^5 and 10^6; "typical relative (or scaled) error is ~ 10^-7, comparable to the
  relative round-off error of single-precision"; a tail from small-radius particles; errors for N = 10^6 "on average ~
  sqrt(10) larger than for N = 10^5", so use with N [>~] 10^7 "is not advisable" (658-659). Conclusion: "relative (or
  scaled) acceleration errors with an rms value of a few 10^-7 and maximum ~ 10 times larger are accepted" (660-667).
  Bins 0.1 dex (666).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P16-23.
- Place: section 3.2, 657-667.

## P16-25. Error bounds and estimates for one interaction (X-117 dehnen2014)
- What it is: experiments on a Plummer sphere of N = 10^6 in an oct-tree compare, for every well-separated interaction,
  FMM against direct sums in 64-bit (675-716). Errors fall with smaller theta and larger p, "though there is substantial
  scatter"; "At theta ~ 1, the expansion order has little effect on the errors, implying that theta << 1 is required for
  small errors" (719). The strict bound is far too loose; a simple power law is closer but not strict; an improved
  estimate uses the source cell's multipole power and the sink cell's radius (721-917).
- Law: acceptance "theta < theta_crit" with "theta = (rho_z,A + rho_s,B)/r, r = |sB - zA|" (eq. 5-6, 678-686), rho the
  radii of the smallest spheres about z and s holding the sources and sinks (eq. 7-8, 688-703). Strict bound "da <=
  (MA/r^2) (p+1) theta^p / (1 - theta)^2" (eq. 10, 723-733). Simple estimates "da ~ theta^p MA/r^2 and da/a ~ theta^p"
  (eq. 11, 751-755). Multipole power "Pn^2 = sum_m (n-m)!/(n+m)! |Mn^m(z)|^2" (eq. 12, 797-836) with "Pn,A <= MA
  rho^n_z,A", rotation invariance, "|Mn^m(z)| <= Pn/n!" (838-867); "E_A->B = (1/MA) sum_{k=0}^p (p choose k) P_k,A
  rho_s,B^(p-k) / r^p" (eq. 13, 869-879), O(p) operations, "E <= theta^p with equality only for Pn,A = MA rho^n_A"
  (887); new estimates "da ~ E~ MA/r^2 and da/a ~ E~" with "E~ = 8 max{rho_z,A, rho_s,B} / (rho_z,A + rho_s,B) E"
  (eq. 14-15, 889-915).
- Sizes: bound eq. 10 "typically ... 10-100 times larger than the actual largest error" (735); dividing eq. 11 by
  sqrt(NA) reduces scatter but leaves a trend with p (760-764). With eq. 14 "hardly any interactions for which the force
  error is overestimated by more than a factor ten", "no systematic drift with expansion order" (917). Particle -> cell:
  underestimation "for a few percent of interactions and by less than a factor two" (936).
- Conditions: eq. 10 "predicts diverging errors for theta -> 1, while the actual errors behave much nicer", since
  diverging errors need "rare sink positions combined with extreme source distributions (such as all particles
  concentrated near one point at the edge of the source sphere)" (736-750). Absolute errors are underestimated in a
  tail because the largest error sits on the side of the sink facing the source, acceleration about MA/(r - rho_s,B)^2;
  replacing r by r - rho_s,B shrinks that tail but widens the distribution and creates a tail of overestimates (918-920).
  Cell -> particle errors are "streaky" (multi-modal) because "in an oct-tree cell size is quantised"; eq. 14 accounts
  for it (931-932). Particle -> cell errors "are larger than for any other type of interactions and are in fact
  approaching the theoretical limit"; "not much can be done about this in terms of error estimates" (933-934). With the
  simple criterion the expansion "is guaranteed to converge and have bounded errors"; footnote 3: the original
  Barnes-Hut definition "did not ensure bounded errors, causing the infamous 'exploding galaxies' bug" (704, 738).
- Cannot do: see conditions (particle -> cell).
- Depends on: P16-20.
- Place: section 4, 669-936.

## P16-26. The simple geometric acceptance rule: optimum angle and where its error goes (X-117 dehnen2014)
- What it is: traditional choices: tree codes fix p, centre on the centre of mass, accept by theta < theta_crit;
  traditional FMM takes geometric centres and accepts once the expansion converges (theta_crit = 1), controlling
  accuracy by p alone; "these issue[s] ... has not been much investigated" (947-948). With the simple rule the final
  error is "not the sum of the relative errors of individual FMM interactions, which are controlled by the simple
  multipole-acceptance criterion, but of their absolute errors", so interactions with cells of large surface density
  dominate the error budget (971-973).
- Law: cost "roughly scale as p^alpha / theta_crit^3 with alpha ~ 2.3" since interactions grow as theta_crit^-3 for
  large N (962, 978); aiming each interaction at da/a < eps, minimum cost at "theta_crit = e^(-alpha/3) ~ 0.46", "the
  optimal opening angle is independent of p"; costs rise "like |ln eps|^alpha" (978-980). "da ~ theta^p MA/r^2 ~
  theta^(p+2) MA / 4 rho^2_z,A" (973).
- Sizes: p [>~] 16 for eps < 10^-8 (980). Test: z = s_es, p = 8, theta_crit = 0.4, N = 10^7 Plummer: distributions
  "monomodal, but very wide"; tails "containing only 1% of the particles but reaching up to 1000 times the median error",
  from particles at large radii and (relative errors) small radii (977, 981). Errors of one interaction vary by "1-2
  dex"; maximal errors only near edges and corners of the sink cell; errors from opposing directions partly cancel; a
  single cell -> cell interaction's maximum relative error is ~10^-4 (Fig. 4) (982, 968-970); particles at very large
  radii have da/a ~ 10^-4, "exactly as expected from a few FMM interactions with near maximal errors" (973). Bins 0.01
  dex (977).
- Conditions: theta_crit = 1 "appears ill-suited for high accuracy" (950).
- Cannot do: see what it is.
- Depends on: P16-25.
- Place: sections 5 intro and 5.2, 937-983.

## P16-27. Choice of expansion centres (X-117 dehnen2014)
- What it is: all existing FMM codes known to the author set z = s per cell; for traditional FMM these are geometric
  centres, giving a finite set of interaction directions whose coefficients "could be pre-computed", though "computation
  ... on the fly is often faster than a table look-up" (950). "the restriction z = s reduces the freedom and hence the
  potential for optimising the method" (951). z = s = centre of mass: dipoles vanish, low-order multipoles near-minimal,
  and the mutual algorithm is cheaper and obeys Newton's third law exactly (951). The potential centre s is put at the
  centre of the smallest enclosing sphere, which minimises the sink radius and hence the estimated error (956).
- Law: "Fab + Fba = 0" for the mutual algorithm with z = s = z_com (951).
- Sizes: exact smallest enclosing sphere is O(n) per cell, O(N ln N) total, "prohibitively expensive"; approximated by
  "the smallest sphere enclosing the spheres of its grand-daughter cells", O(N) total, via CGAL (Matousek, Sharir, Welzl
  1996) (956-957). z = z_com against z = z_ses: errors "very similar with an rms deviation of ~ 0.15 dex", very small
  mean deviation; at p [<~] 8 z_com is more accurate, at p [>~] 8 z_ses (960).
- Conditions: "in practice there is no benefit from such an exact obedience of Newton's law, as the total momentum is
  not exactly conserved, because of integration errors arising from the fact that the particles have individual time
  steps"; exact momentum conservation then "does not reflect the true accumulated force errors", while in a general
  method momentum non-conservation "is somewhat indicative of the accumulated effect of the force errors" (952-954).
  z_com tends to be better if rho_z,A < rho_s,B, z_ses if rho_z,A > rho_s,B, because Pk is smaller for z_com at low k
  and larger at high k (960).
- Cannot do: none stated.
- Depends on: P16-25.
- Place: section 5.1, 949-960.

## P16-28. Acceptance by each interaction's own estimated error, balanced to the sink's scale (X-117 dehnen2014)
- What it is: criteria "which balance the absolute force errors of individual FMM interactions are preferable"; with
  the simple estimate or the bound this gives opening angles depending on the cells' mass or surface density (Dehnen
  2002), here replaced by the improved estimate (984-985). Each cell -> cell interaction is "considered on the merit of
  the error it likely incurs" (1506).
- Law: "theta < 1 AND E~_A->B MA/r^2 < eps min_{b in B}{ab}" (16a) and "theta < 1 AND E~_A->B MA/r^2 < eps
  min_{b in B}{fb}" (16b), aiming at da/a [<~] eps and da/f [<~] eps (987-1011).
- Sizes: with ab, fb from the direct-sum run: distributions "remarkably narrow with a median error ~ eps as targeted, a
  steep truncation towards large errors, and a maximum error ~ 10 eps" (1012); against the simple rule, median errors
  comparable, "maximum errors are more than 2 orders of magnitude smaller", tails to small errors "somewhat reduced,
  indicating that the improved criterion avoids overly accurate individual FMM interactions" (1013). Fig. 9: eps = 2 x
  10^-7 for (16a), 10^-7 for (16b), effort similar to the Fig. 8 run (1019). "This improvement has been achieved without
  increasing the overall computational effort" (1021).
- Conditions: with (16b) particles at small radii, where a << f, can have large da/a (1012). Since a <= f, (16a) is the
  tighter constraint and needs a larger eps for the same effort (1019).
- Cannot do: needs ab or fb before the forces are known (1023; P16-29).
- Depends on: P16-25, P16-29.
- Place: sections 5.3, 984-1021.

## P16-29. Where the per-particle scale comes from: last step, or a cheap first pass (X-117 dehnen2014)
- What it is: in a real run ab and fb are unknown a priori (1023). Options: a known mass profile, "ab ~ G M(rb) rb^-2"
  (1023); the previous step's accelerations, which cost nothing but make the solver "not self-contained" and need a
  starter (1025); or run FMM twice, "once with a simple multipole-acceptance criterion to obtain rough estimates for ab
  or fb, and then again using the sophisticated criteria (16) employing the results of the first run" (1030). f is like
  the potential with Green's function |r|^-2, so it too can be estimated by FMM, "albeit not using an explicitly
  harmonic formulation" (1031).
- Law: previous-step use: "da_new < eps a_old implies da_new/a_new < eps a_old/a_new" (1026).
- Sizes: low-order pass: p = 0 for f, p = 1 for gravity, theta < 1, s = z = z_com, mutual dual walk; estimates of f or
  |a| have "rms relative errors of ~ 15%"; extra effort "still much smaller than that of the high-accuracy approximation",
  f being faster (scalar, no square root) (1032-1036). Resulting errors "only very slightly worse" than with exact values
  (1037).
- Conditions: "using highly accurate values for ab or fb ... is unnecessary. Instead, rough estimates should suffice",
  because the estimate E~ "still has significant uncertainty" (1030). Using the last step "subtly introduces an
  artificial arrow of time": a particle moving toward increasing acceleration has smaller da/a on average; in collisional
  work integrators are irreversible already, so this "may not be a serious problem in practice" (1026-1028); footnote 4:
  different for collisionless runs with reversible integrators and larger errors (1033).
- Cannot do: see conditions.
- Depends on: P16-28.
- Place: section 5.4, 1022-1037.

## P16-30. Wall-clock time against accuracy, and the optimal order (X-117 dehnen2014)
- What it is: with criteria (16a, 16b), low-order estimates and N = 10^7 Plummer, p and eps were varied; "At any given
  error, there is an optimal expansion order p in the sense of providing the fastest approximation" (1055-1057). The
  method then has "only two free parameters: the expansion order p and a parameter eps"; "for any given eps there is an
  optimum p at which the computational cost are minimal" (1508-1516).
- Law: for fixed p, time vs error "a constant plus a power law that becomes flatter for larger p"; at optimal p the
  fastest time for a given error "scales very nearly like a power law with exponent ~ -0.18" (1057); Fig. 10 guide lines
  -0.16 and -0.2 (1065).
- Sizes: "when reducing the error by a factor ten, the computational costs rise only by a factor ~ 1.5" (1057). RMS
  "always ten times smaller than the 99.99 percentile", "implying the absence of extended large-error tails"; footnote 5:
  ratio ~ 20 at small errors, possibly from direct-sum inaccuracy (1057-1059). RMS error "typically slightly less than
  eps for the optimal expansion order"; at eps ~ 10^-8 about a factor 2 smaller; 99.99 percentile "typically a factor ten
  larger" (1105). Eps = 10^-6.25 gives optimal p = 10 (1516-1518). Direct summation for the true accelerations: 25k s
  (1065). Hardware: one node, 16 Intel Xeon E5-2670, AVX, gcc 4.8.2 (1040); double precision throughout, z = z_ses, p <=
  20 (1048).
- Conditions: "In any practical application there is, of course, no possibility to check on the actual error, so it is
  important to test how well it is reflected by the parameter eps" (1105). Constraining da/a costs slightly more than
  da/f, because f > a and f is easier to estimate (1058, 1066); the estimate of a can be avoided by using the previous
  step (1066).
- Cannot do: "This study reports only on one particular implementation aimed at high accuracy" (1048).
- Depends on: P16-28, P16-29.
- Place: sections 6.1.3-6.3, 1038-1105; conclusions 1508-1518.

## P16-31. Scaling with N, and which phase costs what (X-117 dehnen2014)
- What it is: "The overall cost ... is dominated by the computation of all node-node interactions during the dual tree
  walk" (1107-1137). With a simple geometric criterion FMM is O(N) "because distant interactions contribute less than
  O(N), so that the overall costs are dominated by the local interactions only" (1139-1149). Conclusions: "Almost all
  distant particle -> particle interactions are 'caught' by fewer than O(N) cell -> cell interactions"; with the tree
  code "the distant interactions require O(N ln N) computations and dominate"; FMM's predominance of local interactions
  suits machines "where communications (required by distant interactions) are increasingly more costly than
  computations" (1498).
- Law: total cost "very well fit by the power law N^0.87 for N > 10^4" (1157); abstract: "~ N^0.87" at relative errors
  ~10^-7 (9). Dehnen (2002), mass-dependent opening angle: "N^0.93" (1156). Tree building grows faster than linear (N ln N
  expected), up and down passes roughly linear, f-estimation and walk less than linear (1157).
- Sizes: Table 2 (p = 10, eps = 10^-6.25, criterion 16b), seconds for t_tree, t_ffmm, t_up, t_walk, t_down and errors
  rms, 99.99%: N = 10^4: 0.0004, 0.0011, 0.0012, 0.0317, 0.0005, 2.81e-7, 1.32e-6; 10^5: 0.0019, 0.0042, 0.0097, 0.2131,
  0.0044, 3.61e-7, 2.51e-6; 10^6: 0.0290, 0.0245, 0.0957, 1.5366, 0.0431, 3.85e-7, 3.32e-6; 10^7: 0.2559, 0.1897,
  0.8870, 11.358, 0.3999, 4.05e-7, 2.20e-6 (1070-1100). Errors then comparable to sapporo on a GPU (1156). FMM
  "out-performs a GPU-based direct summation with comparable force errors for N [>~] 10^5" (9, 1526); GPU an NVIDIA
  K20M (1155).
- Conditions: footnote 6: sapporo timings include neighbour finding and listing, negligible at large N, and with GPU
  latency the cause of deviation from N^2 at small N (1159). "I am not aware of theoretical estimates for the complexity
  for the case of more sophisticated multipole-acceptance criteria" (1156).
- Cannot do: "FMM is inherently difficult to parallelise and this study considered only a multi-threaded implementation
  with a task-parallel dual tree walk" (1498).
- Depends on: P16-21, P16-28.
- Place: section 6.4, 1102-1159; conclusions 1498.

## P16-32. Vectorisation and task-parallel threads (X-117 dehnen2014)
- What it is: FMM kernels "do not (usually) relate adjacent elements", so vectorising them is "well beyond compiler
  optimisation"; K M2L kernels are computed together after loading K source cells' multipoles into an aligned buffer
  "similar to transposing a matrix", then the K field tensors are added back; "this loading and storing (which cannot be
  vectorised) reduces the speed-up" (1053, 1043). Direct summation vectorises fully, speed-up K (1044). All phases are
  multi-threaded by "hierarchical task-based parallelism" with tbb, "an open source task parallel library with a
  work-stealing scheduler"; tree building and dual walk similar to Taura et al. (2012) (1046).
- Law: strong-scaling factor "t1 / (n tn)" (1163).
- Sizes: vector sizes 16 (SSE), 32 (AVX), 64 (MIC) bytes, K = 2, 4, 8 double operations (1053). Strong scaling "drops
  to 80% for 16 cores", N = 10^7, p = 10, eps = 10^-6.25 (1161-1163).
- Conditions: the drop is "presumably caused by imbalances at synchronisation points, of which the implementation has
  many. Most of these are not algorithmically required, but allow for a much easier implementation" (1163).
- Cannot do: "any massively parallel implementation needs to address this issue to retain good scaling for large
  numbers of processors" (1163). A GPU FMM is "certainly a challenging task, given that FMM is algorithmically more
  complex than direct summation or a tree code" (1549).
- Depends on: P16-21.
- Place: sections 6.1.1-6.1.2 and 6.5, 1043-1053, 1161-1163; conclusions 1549.

## P16-33. Individual accuracies, adaptive order, subsets, softening, derivatives (extensions) (X-117 dehnen2014)
- What it is: (a) individual accuracy parameters eps_b, by replacing eps min{ab} with min{eps_b ab} (1166). (b) adapt
  p per interaction: "using the lowest p <= pmax for which the multipole-acceptance criterion is satisfied" (1167). (c)
  Softening: replacing the Green's function by h^-1 phi(|r|/h) (eq. 17-18) makes it non-harmonic; Cartesian FMM
  (Dehnen 2002) works but cost "grow[s] faster with expansion order p"; if softening is confined to |r| < h, harmonic
  FMM serves sources at |r| >= h and direct summation the neighbours, "sensible only if the number of neighbours is
  sufficiently bounded", e.g. kept nearly constant by adaptive softening lengths (1175-1232). Each cell carries h_z >
  rho_z, and an interaction A -> B is allowed only if "|zA - sB| > h_z,A + rho_s,B"; the same restricts FMM to each
  particle's far field outside radius hb (1233-1234). (d) Jerk and higher derivatives with stationary expansion centres
  (eq. 19-20) (1235-1340). (e) The tidal tensor from the order-2 terms (eq. 21-22, 24) and the step criterion of P16-35
  (1400-1494).
- Law: as quoted; jerk "j = -(Re{Psidot_1^1}, Im{Psidot_1^1}, Psidot_1^0)" (1340).
- Sizes: "acceleration plus jerk are twice as costly as just acceleration" in M2L; P2M and L2P grow "quadratically with
  the order of time derivative", acceptable "since those kernels are only needed once per particle, while the M2L kernel
  is typically used 100 times more often" (1376-1398).
- Conditions: small approximation errors "are hardly required in situations where gravitational softening is employed"
  (1232). Cost multiples hold "as a direct consequence of not allowing cell-centre velocities" (1384-1388).
- Cannot do: tidal-tensor accuracy "is lower than that for the acceleration" (1467). Proposals (a), (b) are not measured.
- Depends on: P16-28.
- Place: section 7 and 7.2-7.4, 1164-1494.

## P16-34. Forces for a subset of particles under block time steps (BT-F) (X-117 dehnen2014)
- What it is: with Makino's (1991) block steps "the forces of all active particles are computed synchronously"; active
  are those with step below a threshold that varies between force computations (1169, 1191). FMM then considers only
  interactions with sink cells containing an active particle; "If the fraction of active particles in such cells is small
  (but non-zero), FMM becomes much less efficient per force computation. Fortunately, however, active particles are
  typically spatially correlated (because the time steps of adjacent particles are similar), such that the fraction of
  active particles is either zero or large" (1193).
- Law: interaction and downward-pass cost "decrease roughly like Na^0.87 for Na [>~] 10^4"; for "Na/N [<~] 0.01, the
  costs are almost completely dominated by the preparation phase, and hence independent of Na" (1195-1220).
- Sizes: test N = 10^7, active particles those within a distance from the origin, same p and eps as Fig. 12 (1189,
  1195). Preparation (tree building, upward pass) "largely independent of Na"; slight rise at large Na because s and
  rho_s are computed only for cells with active particles (1195).
- Conditions: "The precise point of this transition depends on N and the FMM parameters. For smaller N and/or more
  accurate forces, the relative contribution of the tree-walk phase increases and the transition occurs at smaller Na"
  (1222-1228). "For large N, this is still significantly faster than direct summation" (1545).
- Cannot do: "There is certainly some room for improvement by, e.g. using a smaller expansion order p than is optimal for
  Na = N and/or re-cycling the tree structure from the previous time step. Both measures reduce the costs of the
  preparation phase and increase that of the interaction phase (at given eps), but shall reduce the overall costs if Na
  << N" (1230; not measured).
- Depends on: P16-21, P16-31.
- Place: section 7.1, 1168-1230; conclusions 1526-1547.

## P16-35. A time-step criterion from the tidal tensor (X-117 dehnen2014)
- What it is: the Hessian of the potential, computed by FMM from the order-2 terms, gives a step criterion suggested
  for individual particle time steps in collisionless modelling (Dehnen & Read 2011) (1400-1477).
- Law: "tau_b <= eta ||T_b||^(-1/4)" (eq. 23, 1469) "with dimensionless parameter eta << 1" (1473); ||T_b|| from the
  Psi_2^m terms (eq. 24, 1488-1492); tr(T) = 0 (1467).
- Sizes: none stated.
- Conditions: T accuracy lower than the acceleration's (1467).
- Cannot do: none stated.
- Depends on: P16-33.
- Place: section 7.4, 1400-1494.

## P16-36. Obstacles to use in collisional codes, as the author states them (X-117 dehnen2014)
- What it is: "the force between close neighbours is always computed directly (in double precision)", so close
  encounters can be treated as now; but "the long marriage of existing collisional N-body techniques with direct
  summation" hinders application: "Methods, such as the Ahmad-Cohen neighbour scheme, to reduce the need for the costly
  far-field force summations are not necessary with FMM, and the existing N-body tools are not well suited for an
  immediate application of FMM" (1551).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: no actual collisional simulation with FMM is run in the paper ("would be very interesting", 1551).
- Depends on: none.
- Place: section 8, 1549-1551.

---

# X-116 dehnen2002: Dehnen 2002, "A hierarchical O(N) force calculation algorithm" (D02)

Read: the whole UTF-8 copy `accounts/plain/dehnen2002.utf8.txt` (982 lines; the same text as `text.txt`, 1080 lines,
with Greek letters kept), lines 1-982. **Places for this text are line ranges of the UTF-8 copy.** The text was
fetched for BH-4 (updating a tree as bodies move) and BH-5 (individual time steps); it holds neither: the tree is
built per force computation (408) and time stepping is not treated. What it holds is written below.

## P16-37. Mutual cell-cell interaction by a symmetric Cartesian expansion: third law by construction (X-116 dehnen2002)
- What it is: the Green's function between a body in cell A and one in cell B is Taylor-expanded about the separation
  of the two centres of mass; inserting it gives, for every point in A, a field from B's multipoles (eq. 2-5). "The
  symmetry between x and y of the Taylor expansion (2) has the important consequence that, if equations (3) and (4) are
  used to compute grad Phi_B->A and grad Phi_A->B, Newton's third law is satisfied by construction. For instance, the
  sum over all forces of N bodies vanishes within floating point accuracy" (90-93). Both nodes of an interaction are
  "sink and source simultaneously", which "substantially reduces the computational effort" (716). The standard tree
  code is the case x = zA (body sinks) (96-97).
- Law: "g(x - y) = sum_{n=0}^p (1/n!) (x - y - R)^(n) . grad^(n) g(R) + Rp(g)", R = zA - zB (eq. 2, 32-40); eq. 3-5
  (52-86). "the highest-order multipole moments, M^(n=p), contribute only to the coefficients C^(0,p), and hence affect
  only Phi but not grad Phi"; they may be ignored (93-95). Coefficients for p = 3 (eq. 6, 100-141); scaled coefficients
  C~ = MA C obey "C~2_B->A = C~2_A->B and C~3_B->A = -C~3_A->B (for p = 3)", so considering both directions "substantially
  reduces the operational effort" (188-249).
- Sizes: p = 3, octopoles M3 ignored; the dipole vanishes by construction (centres of mass) (100).
- Conditions: expansions centred on the cells' centres of mass (32, 691).
- Cannot do: the potential is "compromised" by omitting octopoles (711).
- Depends on: P16-39.
- Place: section 2 and 2.1, 23-249; section 6, 716.

## P16-38. Accumulate coefficients per cell, then pass them down and evaluate (X-116 dehnen2002)
- What it is: each cell sums the coefficients of all its interactions; then each body's Taylor series is formed by
  translating the series of every cell that contains it to a common centre and adding (251-291). Algorithm 2 walks
  down from the root: take the cell's own series, translate the inherited series to the cell's centre of mass, add,
  evaluate at each body child, recurse into cell children; "the coefficients of the Taylor-series that is eventually
  evaluated at some body's position have been added up from all hierarchies of the tree" (451-469).
- Law: translation "C1^(m,p) = sum_{n=0}^{p-m} (1/n!) (z0 - z1)^(n) . C0^(m+n,p)" (eq. 8, 293-307); "In contrast to
  expansions in spherical harmonics, the translation of the Cartesian expansion ... is straightforward" (293).
- Sizes: none stated.
- Conditions: because interactions are mutual, coefficients "cannot [be] accumulate[d] ... 'on the walk', but each node
  must accumulate the coefficients of all its interactions in its own private memory"; cells store C~0 to C~3, bodies
  only C~0 and C~1 (420). An interaction done by direct summation leaves cell coefficients untouched and adds to the
  bodies' C~0 and C~1 (405).
- Cannot do: none stated.
- Depends on: P16-37, P16-42.
- Place: section 2.2, 251-307; section 3.2.2, 451-469; 405, 420.

## P16-39. Acceptance by bounding radii (X-116 dehnen2002)
- What it is: convergence needs |x - y - R| < |R| for every body pair caught by one interaction; each node gets an upper
  limit r_max on any body's distance from its centre of mass, and a critical radius r_crit = r_max/theta; two nodes are
  well separated when their critical spheres do not overlap (311-321). Fig. 1 shows r_max and r_crit circles for theta =
  0.5 (50).
- Law: r_max = the smaller of "the distance from the cell's center of mass to its most distant corner" and "max over
  child nodes i of {r_i,max + |z - z_i|}" (eq. 9, 311-317); bodies have r_max = 0; well separated if "|R| > r_A,crit +
  r_B,crit with r_crit = r_max/theta" (eq. 10, 319-321), giving "|x - y - R| < theta |R| for all x in A and y in B" (319).
- Sizes: none beyond theta.
- Conditions: r_max, r_crit, M, z and the specific quadrupole are computed recursively from the children (417).
- Cannot do: none stated.
- Depends on: P16-41.
- Place: section 2.3, 311-321; 417.

## P16-40. Mass-dependent opening angle: balance absolute, not relative, errors (X-116 dehnen2002)
- What it is: with constant theta "the relative error introduced by every single interaction is approximately
  constant", but in three dimensions "this practice results in larger absolute errors for interactions with bigger and
  hence on average more massive cells. This implies that these interactions will dominate the total error of any body's
  acceleration. It is, therefore, expedient to balance the absolute errors of the individual interactions", by a
  mass-dependent tolerance (374-388). "By slightly increasing the tolerance parameter for less massive cells, we obtain
  (approximately) equal absolute errors, resulting in a lower total force error than the traditional method for the
  same number of interactions. Thus, at the same error, we require less interactions" (718).
- Law: "|Rp(grad Phi_B->A)| <= (p+1) theta^p MB / ((1 - theta)^2 R^2)" (eq. 11, A.7) "propto theta^(p+2) /
  (1-theta)^2 r_B,max^(d-2) propto theta^(p+2)/(1-theta)^2 MB^((d-2)/d)" assuming MB propto r^d (eq. 12, 329-362).
  "theta^(p+2)/(1-theta)^2 = theta_min^(p+2)/(1-theta_min)^2 (M/Mtot)^((2-d)/d)" (eq. 13, 390-396), theta_min =
  theta(Mtot) the new parameter. Appendix A: remainder bounds A.1-A.7 with "theta > (r_A,max + r_B,max)/R" (731-801).
- Sizes: "theta propto M^(-1/15) for d = 3, p = 3 and theta << 1" ("a very weak decrease of theta with increasing mass")
  (398).
- Conditions: approximately constant absolute errors "If r_A,max ~ r_B,max and MA ~ MB" (398). A stricter limit using
  the first p+1 multipoles could be turned into a criterion; eq. 13 "is (i) much simpler and (ii) overcomes already the
  main disadvantage of theta = const, the variations of the absolute individual errors" (399-402).
- Cannot do: see conditions.
- Depends on: P16-39.
- Place: section 2.3, 329-402; section 6.1, 718-724; appendix A, 731-801.

## P16-41. Direct summation wherever it is cheaper at equal accuracy (X-116 dehnen2002)
- What it is: "For small N the exact force computation via direct summation is not only more accurate than approximate
  methods but also more efficient", so it replaces the approximation "whenever the latter results in higher accuracy at
  the same efficiency" (404). Appendix B gives the decision for an interaction between nodes of N1 and N2 bodies: (1) if
  N1 N2 < N_pre, direct; else (2) if well separated, use eq. 6; else (3) if N1 N2 < N_post, direct; else (4) split. A
  cell self-interaction is direct if N1 < N_cs, otherwise split. Body-body interactions are elementary gravity; body
  self-interactions are ignored (803-892).
- Law: the four-step rule above (806-858, 892).
- Sizes: "N_cb^pre = 3, N_cc^pre = 0, N_cb^post = 128, N_cc^post = 16, N_cs = 64" (eq. B.1, 928-953), found "after some
  experiments" to give the most efficient code at given accuracy, "but this certainly depends on the implementation
  details" (922-926). "cell-body interactions with as many as 128 bodies in the cell hardly ever occur, since the
  interaction algorithm favors interactions between roughly equally sized nodes" (955).
- Conditions: thresholds differ for cell-body (cb) and cell-cell (cc) interactions (886-888).
- Cannot do: none stated.
- Depends on: P16-39, P16-43.
- Place: section 2.4, 404-405; appendix B, 803-955.

## P16-42. Tree building, linking and leaf size (X-116 dehnen2002)
- What it is: a tree of cubic cells built as in Barnes & Hut, "albeit cells containing s or less bodies are not
  divided"; the tree is linked so that each cell holds the number of cell children, a pointer to its first cell child,
  the number of body children and of all body descendants, and a pointer to the first body child; cell and body children
  are contiguous in memory, arranged with "tiny copies of the bodies, called 'souls', that only hold a pointer to their
  body and its mass, position, acceleration and potential", giving "fast and easy access to all cell and body children
  of any given cell and to all bodies contained in it" (408-416).
- Law: none stated.
- Sizes: s = 6 in the performance tests (539, 547, 711).
- Conditions: the tree is built anew in the first stage of each force computation (408); tree building is O(N log N)
  and causes the slow rise of time per body at large N (631).
- Cannot do: no tree update between steps is described.
- Depends on: none.
- Place: section 3.1, 408-417; footnote 4, 631.

## P16-43. The mutual (dual) tree walk: split the bigger node (X-116 dehnen2002)
- What it is: the standard tree walk and the usual FMM accumulation "contain an inherent asymmetry between sinks and
  sources, and thus cannot be used"; the forces are computed in an interaction phase (eq. 4) and an evaluation phase
  (eq. 3) (419). Algorithm 1, Interact(A, B), starts with the root for both: try the interaction; if it cannot be
  performed, a self-interaction (A = B) is split into all pairs of children, otherwise the node with the larger r_max
  is split (420-448). "In practice, we use a non-recursive code incorporating a stack of interactions" (450). "the
  generic algorithm ... is not restricted to long-range force approximations, but can be used for any task that
  incorporates mutuality, for instance neighbor and collision-partner searching" (716).
- Law: Algorithm 1 (422-448).
- Sizes: a split mutual interaction creates "up to eight new mutual interactions", a split self-interaction "up to 36"
  (450).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P16-39, P16-41.
- Place: section 3.2-3.2.1, 419-450; section 6, 716.

## P16-44. Two kinds of error: estimation and approximation; how far theta may be raised (X-116 dehnen2002)
- What it is: in collisionless simulations the error "is dominated by the noise in the distribution of the bodies"
  (9). The estimation error (smooth field against forces from N sampled bodies) falls with N and careful softening, but
  at fixed N "cannot be decreased below a certain optimum value"; the approximation error can be made almost any size
  "at the price of increasing computational effort", and "it is sufficient to reduce it well below the level of the
  estimation error" (472-473). The total-error experiment measures the mean averaged squared error over ensembles
  (520-536).
- Law: "MASE(F) = (1/Mtot) < sum_i mu_i |F^_i - F(x_i)|^2 >" over random realizations (eq. 16, 520-534).
- Sizes: Hernquist samples N = 10^4, 10^5, 10^6; 10^7/N ensembles; optimum softening; "even for theta = 0.9, the
  approximation error contributes less than one per cent" (536). Sum restricted to |x_i| > eps/2 because of the central
  singularity (100 % force error at r = 0) (541).
- Conditions: "the distribution of approximation errors is not normal, and the rms error, which is essentially measured
  by (the square root of) the MASE(F), may well underestimate the danger of using large theta. We therefore cannot
  recommend using theta_min [>~] 0.7" (536).
- Cannot do: see conditions.
- Depends on: P16-40.
- Place: section 1, 9; section 4 and 4.2, 471-541.

## P16-45. Approximation error against CPU time, constant against mass-dependent theta (X-116 dehnen2002)
- What it is: forces for a Hernquist galaxy and a group of five galaxies, against direct summation, with constant and
  mass-dependent theta (475-509).
- Law: relative error "eps = |a_approx - a_direct| / a_direct" (eq. 15, 503-507). At constant theta "the total error of
  some body's force scales with the inverse square root of the number of individual interactions contributing, which
  increases with N" (511).
- Sizes: N = 10^4, 10^5, 10^6 (direct sums for the first 10^5 bodies at N = 10^6) (487, 503); theta, theta_min = 0.3 to
  0.9 in steps of 0.1 (501); Pentium III 933 MHz, Linux, gcc 2.95.2 (509). "At the same operational effort ... the
  mass-dependent tolerance parameter ... results in smaller errors than theta = const, for N > 10^4. This advantage
  becomes more pronounced for larger N", because absolute errors of interactions vary more with the larger range of cell
  masses (517). "a relative error of eps_99% of a few per cent or [mean] eps of a few 10^-3 at N = 10^5, which is
  commonly accepted to be sufficient in astrophysical contexts, requires a tolerance parameter theta = const ~ 0.65 or
  theta_min ~ 0.5" (518). Collisionless dynamics often needs only "a relative force error of few 10^-3" (19).
- Conditions: errors decrease with N "For the same theta = const and stellar system" (511).
- Cannot do: none stated.
- Depends on: P16-40.
- Place: section 4.1, 475-518; Fig. 2 caption 499-501.

## P16-46. Cost rising as N or slower: why (X-116 dehnen2002)
- What it is: the tree code costs O(N log N), "a rising straight line" of time per body; this code shows "a turn-over
  at N ~ 10^4, above which the CPU time per body approaches a constant (for theta = const) or even decreases with N
  (for theta = theta(M))" (628). Explanation: eight-folding N places eight copies of the old root in the octants, so
  interactions go from N_I to 8 N_I + N_+; in the tree code every body needs a constant number of extra interactions (N_+
  propto N), giving N ln N; here "N_+ grows sub-linear for large N, since a constant number of cell-cell interactions
  accounts for most new interactions of all bodies", so "the inter-domain interactions are negligible at large N when
  compared to the intra-domain interactions" (629-643). With mass-dependent theta, "additional interactions, arising when
  increasing N, occur at ever less massive cells and hence at ever larger tolerance parameters" (724).
- Law: "dN_I/dN ~ N_I/N + N_+/(N 8 ln 8)" (eq. 17, 630); "N_I ~ c0 N + (N/(8 ln 8)) integral N_+/N^2 dN" (eq. 18, 641);
  FMM-like count: ~8^l cells of mass ~8^-l per level, n(M) propto M^-2, each with propto theta^-3 interactions,
  "N_I propto integral dM / (M^2 theta^3)" (eq. 19, 644-654); "for theta = const, N_I propto 1/M_min propto N, while a
  shallower scaling results if theta(M) increases towards smaller masses" (656). Empirically, for N > 30000, force time
  without tree building "propto N^(0.929+-0.001)" (656-657).
- Sizes: Table 1 (theta_min = 0.5, s = 6, galaxy group): N = 1000, 3000, 10^4, 3x10^4, 10^5, 3x10^5, 10^6, 3x10^6 with
  N_cells = 370, 1090, 3558, 10607, 35282, 106065, 353342, 1060650 (549-568); the interaction columns (B-B, C-B app/dir,
  C-C app/dir, total) lose their alignment in the plain copy (570-626) and are not copied here. Tests at theta = 0.65
  constant and theta_min = 0.5, s = 6 (539).
- Conditions: "The transition value of N will depend on the tolerance parameter theta and the distribution of bodies"
  (643); sub-linear rise for N [>~] 10^4 "depending on the accuracy requirements" (724). The slow rise at large N "can be
  entirely attributed to the tree-building, which is an O(N log N) process" (631).
- Cannot do: none stated.
- Depends on: P16-40, P16-43.
- Place: section 5.1, 538-657; section 6.1, 717-724.

## P16-47. Against direct summation, tree code and special hardware (X-116 dehnen2002)
- What it is: time per body against N for several techniques on the same equipment (Fig. 4, 637; 659-689).
- Law: none stated.
- Sizes: direct summation on a general-purpose computer is slower "for any N [>~] 100"; GRAPE-5 gains "~ 100 times" by
  hard-wired gravity and is fastest for N [<~] 10^4; this code "outperforms the popular tree code by a factor of 10 and
  more" (tree code at theta = 0.8, p = 3; this code theta = 0.65 and theta_min = 0.5) (637, 688-689). For "30000 [<~] N
  [<~] 3x10^7, the only technique that requires less CPU time is a combination of the tree code with a GRAPE-5 board";
  its speed-up falls short of direct GRAPE "because of tree-building and other overheads that cannot be done on the
  GRAPE board" (689). Hard-wiring eq. 6 should give a speed-up "comparable to that of tree to GRAPE tree, i.e. a factor
  ~ 50" (726).
- Conditions: accuracy requirements of the approximate methods "adapted for astrophysical applications" (637).
- Cannot do: "unlike the tree code, our code cannot be combined with the current GRAPE hardware" (726).
- Depends on: P16-46.
- Place: section 5.2, 659-689; section 6.2, 725-726.

## P16-48. Against a traditional adaptive FMM: order and opening angle chosen together (X-116 dehnen2002)
- What it is: the code is a variant of FMM differing in five ways: (i) expansions about centres of mass, (ii) a
  Cartesian Taylor series, (iii) partners chosen by an acceptance criterion rather than grid position, (iv) mutuality
  fully exploited, (v) p fixed and accuracy controlled by theta (691). Traditional FMM, non-adaptive and built for high
  accuracy, "cannot compete with the tree code" in stellar dynamics (19). Tested against Cheng, Greengard & Rokhlin on
  their own case (bodies uniform in a cube, Sun UltraSPARC 167 MHz, their potential error measure) (692-705).
- Law: "E = (sum_i (Phi_i - Phi~_i)^2 / sum_i Phi_i^2)^(1/2)" (eq. 20, 694-703). "maximal efficiency at given accuracy
  is obtained at a unique choice of (p, theta). Apparently, low orders p are optimal for low accuracies, while high
  accuracies are most efficiently obtained with high orders, instead of an increasing number of interactions
  (decreasing theta)" (712).
- Sizes: Table 2, N = 20000, 50000, 200000, 500000, 1000000: FMM time 13.3, 27.7, 158, 268, 655 s, their direct 233,
  1483, 24330, 138380, 563900 s, E 7.9e-4, 5.2e-4, 8.4e-4, 7.0e-4, 7.1e-4; this code (theta = 1, s = 6) 0.97, 2.64,
  10.77, 29.42, 58.34 s, own direct 136, 924, 14694, 91134, 366218 s, E 3.7e-4, 3.3e-4, 3.4e-4, 3.7e-4, 3.5e-4
  (665-686, 711). "On average our code is faster by more than a factor of ten and twice as accurate" (711). Footnote 1:
  Cheng et al.'s FMM "does still not show clear O(N) behavior at N = 10^6" (44).
- Conditions: direct-summation timings are similar on both sides, ruling out hardware and compiler (712). "our code
  cannot compete with the Cheng et al. FMM in the regime E [<~] 10^-6" (712). Cheng et al. "do not give the more
  relevant error of the accelerations" (705).
- Cannot do: "a code for which p and theta can be adapted simultaneously would be superior to both" (not built, 713);
  a high-order version "remains to be seen" against traditional FMM (725).
- Depends on: P16-37, P16-40.
- Place: section 1, 18-20, 44; section 5.3, 691-713; section 6.2, 725.

---

## What these three texts add to or change in FIELD-TREE-barnes-hut.md (names only, no judgment)

- BT-A (opening rule per cell): B26's eq. 9 with its 2/sqrt3 guarantee and the self-visit check (P16-3, P16-4); D02's
  r_max/r_crit rule (P16-39); D14's rule by estimated error per interaction (P16-25, P16-28).
- BT-B (shared lists): B26 appendix A with N_share, the abort at 20000, and its measured speed and accuracy (P16-18,
  P16-19).
- BT-C (relative rule): D02's mass-dependent angle (P16-40) and D14's criteria 16a/16b with last-step or low-order
  scales (P16-28, P16-29) are rules of the same kind with their laws.
- BT-D (threading): B26 section 2.4 (P16-5); D02's linked contiguous children ("souls") (P16-42).
- BT-E (rebuild or update): none of the three texts describes an update procedure; D02 builds per force computation;
  D14 names "re-cycling the tree structure from the previous time step" as untested room for improvement (P16-34).
- BT-F (individual time steps): D14 7.1, forces for active subsets under block steps, with the Na/N ~ 0.01 transition
  (P16-34); D14 7.4 step criterion from the tidal tensor (P16-35); D14 5.1 on why exact third-law obedience gives no
  momentum conservation with individual steps (P16-27).
- New, not in the account: random tree coordinate systems per step (P16-1, P16-13 to P16-17); cell-cell (FMM) dual
  walk and its O(N) cost (P16-20, P16-21, P16-31, P16-43, P16-46); error measures and the energy-error law (P16-23).
