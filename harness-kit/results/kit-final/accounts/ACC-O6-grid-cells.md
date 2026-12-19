# ACC-O6, grid cells: Wei, Prentice and Balasubramanian 2015, methods and appendix (reader O6, step 2 of the kit's final-design round)

In the field's own terms only; no judgment, no design. Existing accounts: `research-tree/build/units/kit-redo/FIELD-TREE-grid-cells.md`
(GC-A to GC-F; it lists "the methods and appendix of Wei 2015 (the derivation of the nested reading's optimum)" as
unread) and the round-2 file `research-tree/build/units/context-tree-2/FIELD-GRID-CELLS.md`, whose G13 holds the main
text's result (a constant ratio, about 1.44 to 1.65 in two dimensions; base e; flat optimum). Entries here are the
derivations behind G13 and what the methods and appendix add.

The text: Wei, Prentice, Balasubramanian 2015, "A principle of economy predicts the functional architecture of grid
cells", eLife (10.7554/eLife.08362), folder `research-tree\build\teaching\context-tree\gridcells-wei2015\`. The row in
STEP2-PARTLY-READ.jsonl names no file; the unread part was identified as follows: `text.txt` (130 lines) is a byte
prefix of `text.full.txt` (240 lines; checked with cmp), and the methods begin at `text.full.txt` line 131. Appendix 1
is in neither plain copy (both only cite it, lines 117, 119); it is in `src.xml` (`<app id="app1">`) and was made into
a plain copy, tags stripped and folded at 110 characters: `research-tree\build\units\kit-final\accounts\plain\gridcells-wei2015-appendix1.txt`
(91 lines). Greek letters and sub- and superscripts are flattened in both copies (for example "λiσi" is lambda_i /
sigma_i); formulas are given below with the flattening undone only where the surrounding words fix the reading, marked
"(read as)".

| id | key | file | lines in plain copy | lines read | entries |
|---|---|---|---|---|---|
| X-197 | gridcells-wei2015 (Wei 2015) | text.full.txt | 240 | 131-240 (the part not in text.txt) | O6-1 to O6-9 |
| X-197 | same | plain/gridcells-wei2015-appendix1.txt (from src.xml) | 91 | 1-91 | O6-10, O6-11 |

## O6-1. The best base of a place-value code of space is e (X-197, methods, base-b)
- What it is: to resolve location with precision l on a track of length L, with resolution R = L/l, a "base-b"
  hierarchical scheme "will roughly require N = b log_b R neurons". The base that minimises N is found by setting the
  derivative to zero.
- Law: (1) "∂N/∂b = ∂(b ln R / ln b)/∂b = ln R (ln b − 1)/(ln b)^2" (read as); "Setting ∂N/∂b=0 gives ln b − 1 = 0.
  Therefore, the number of neurons is extremized when b = e. It is easy to check that this is a minimum."
- Sizes: b = e.
- Conditions: "the base of a number system is usually taken to be an integer, so the argument should be taken as
  motivating the more detailed treatment"; "Neurons are of course not constrained to organize the periodicity of their
  tuning curves in integer ratios" (line 138).
- Cannot do: as quoted (a motivating argument only).
- Depends on: none.
- Place: text.full.txt lines 133 to 138.

## O6-2. Winner-take-all decoder: fixed product of ratios, least sum of cells, ratio e (X-197, methods)
- What it is: with a winner-take-all decoder, choosing the ratios of adjacent scales in one dimension "is equivalent to
  minimizing the sum of a set of numbers (N = d Σ_{i=1..m} r_i) while fixing the product (R_1 = Π r_i) to take the value
  R". Lagrange multipliers on H(r_1 ... r_m, β) = N − β (ln R_1 − ln R).
- Law: (2) ∂H/∂r_i = d − β/r_i = 0 so r_i = β/d ≡ r (all equal); (3) m ln r − ln R = 0 so r = R^(1/m); then H = N =
  d m R^(1/m), or N = d r ln R / ln r = d r log_r R; (4) ∂H/∂r = d ln R [1/ln r − (1/ln r)^2] = 0 so ln r = 1; (5) "r =
  e, for the optimal ratio between adjacent scales in a hierarchical, grid coding scheme for position in one dimension,
  using a winner-take-all decoder" (read as).
- Sizes: r = e (about 2.7, figure 5 caption, line 199).
- Conditions: "we employed the sleight of hand that N and m can be treated as continuous variables, which is
  approximately valid when N is large. This condition obtains if the required resolution R is large" (line 151).
- Cannot do: integer N and m are treated separately (O6-3).
- Depends on: O6-1.
- Place: text.full.txt lines 140 to 151.

## O6-3. With whole numbers of scales the ratio still tends to e (X-197, methods, "Integer N and m")
- What it is: by the arithmetic-geometric mean inequality the sum Σ r_i at fixed product is least when all r_i are
  equal, r = R^(1/m), so N = m d R^(1/m) (7). The best whole m is one of the two integers around the continuous optimum.
- Law: "Suppose R = e^z + ϵ, where z is an integer, and ϵ ∈ [0, 1)" (as printed; the next lines treat it as R =
  e^(z+ϵ)); N is minimised at m = z + ϵ; "since m is an integer the minimum will be achieved either at m = z or m = z +
  1"; (8) r = e^((z+ϵ)/z) or r = e^((z+ϵ)/(z+1)) (read as). "when z is large (and therefore R, N and m are large), r →
  e."
- Sizes: none beyond.
- Conditions: m R^(1/m) "is monotonically increasing between 0 and z + ϵ and is monotonically decreasing between z + ϵ
  and ∞" (as printed, line 159).
- Cannot do: none stated.
- Depends on: O6-2.
- Place: text.full.txt lines 153 to 161.

## O6-4. The general winner-take-all problem: every constraint binds, the ratio is e whatever the constants (X-197, methods)
- What it is: choose periods λ_i, field widths l_i (1 ≤ i ≤ m) and m to minimise cells, under an accuracy constraint
  (the smallest module's field width fixes accuracy), a range constraint (the largest period covers the range), and an
  ambiguity constraint (each next period must exceed a multiple of this scale's field width). Solved by
  Karush-Kuhn-Tucker conditions at fixed m, then over m.
- Law: (9) N = d Σ λ_i / l_i, "where d is the fixed coverage factor in each module"; (10) c_1 l_m = A; (11) λ_1 ≥ L;
  (12) λ_(i+1) ≥ c_2 l_i, "where c_2 depends on the tuning curve shape and coverage factor"; (13) the Lagrange function
  ℒ = d Σ λ_i/l_i + α(c_1 l_m − A) − β_0(λ_1 − L) − Σ β_i(λ_(i+1) − c_2 l_i); (14)-(18) stationarity and complementary
  slackness; (19) β_i = d c λ_i / l_i^2 = d / l_(i+1) (as printed); "It follows that β_i ≠ 0", so (20) λ_1 = L, (21)
  λ_i = c_2 l_(i−1): every constraint is active; (22) r_i ≡ l_(i−1)/l_i = l_i/l_(i+1) = r_(i+1), "the scale factor r
  is the same for all modules"; (23) A = c_1 r^(−m) L, so m = ln(c_1 L/A)/ln r; (24) N = d c_2 ln(c_1 L/A) r / ln r.
  "Optimizing with respect to r gives the result r = e, independent of d, c_1, c_2, L, and R." (all read as)
- Sizes: r = e.
- Conditions: fixed coverage factor d across modules (line 165).
- Cannot do: none stated.
- Depends on: O6-2.
- Place: text.full.txt lines 163 to 181.

## O6-5. Probabilistic decoder: cells per module, the shrinking posterior, and the optimum ratio 2.3 (X-197, methods, one dimension)
- What it is: a decoder that pools all the information of each module into a posterior over position. Assumptions:
  "the firing of different grid cells is weakly correlated, that noise is homogeneous, and that the tuning curves in
  each module i provide dense, uniform, coverage of the interval λ_i" (line 185). Each module's likelihood P(x|i) is a
  series of Gaussian bumps of standard deviation σ_i at spacing λ_i. Combining modules from the largest period down,
  Q_i(x) ∝ Π_(j≤i) P(x|j), with a uniform prior; multiplying periodic likelihoods "will tend to suppress all peaks
  except the central one, which is aligned across scales", so Q_i is taken as one Gaussian of standard deviation δ_i.
- Law: cells per module n_i = d λ_i / l_i; l_i/σ_i = g(d), monotonic in d; "In the special case where the grid cells
  have independent noise g(d)∝d, so that σi/li∝1/d—that is, the precision increases as the inverse square root of the
  cell density" (as printed; the words give square roots that the copy lost: read as g(d) ∝ √d, σ_i/l_i ∝ 1/√d). "if
  the neurons have correlated noise, g(d) may scale substantially slower". So n_i = (d/g(d)) λ_i/σ_i = c λ_i/σ_i and N
  = c Σ λ_i/σ_i. By dimensional analysis δ_i = δ_(i−1) / ρ(λ_i/σ_i, σ_i/δ_(i−1)); δ_m = δ_0 / Π ρ_i, with δ_m fixed by
  the behavioural resolution and δ_0 by the behavioural range, "Thus, there is a constraint on the product Π ρ_i".
  Minimise N subject to R = Π ρ_i. By symmetry under permuting i, take all λ_i/σ_i, σ_i/δ_(i−1), ρ_i equal: N = c m
  (λ/σ), R = ρ^m, so N ∝ (λ/σ)/ln ρ (the copy prints "N = c(1/lnρ)(λ/σ)"); for fixed λ/σ maximise ρ over σ/δ to get
  ρ_max(λ/σ), then minimise N = c (λ/σ)/ln ρ_max(λ/σ) over λ/σ. "It turns out to be ρ*_max = 2.3." And ρ_i = r_i =
  λ_i/λ_(i+1): in the product δ_(i−1)/δ_i = (δ_(i−1)/σ_i)(σ_i/λ_i)(λ_i/λ_(i+1))(λ_(i+1)/σ_(i+1))(σ_(i+1)/δ_i), the
  factors independent of i cancel (line 204).
- Sizes: r* = 2.3 in one dimension; "The optimization also predicts λ* = 9.1σ" (line 206). With independent noise "σ =
  β d^(−1/2) l, where l is a measure of grid field width, d is the density of neurons in a module, and β is a
  dimensionless number that depends on noise (given the integration time) and tuning curve shape" (line 206).
- Conditions: the single-Gaussian approximation of Q_i, checked in O6-8; "it will turn out that the precise value or
  meaning of δ_0 is unimportant" (line 193); same coverage factor across modules (line 189).
- Cannot do: the relation λ* = 9.1σ becomes one between period and field width only "given specific measurements of
  tuning curves, noise levels, and cell density in each module" (line 206).
- Depends on: O6-8 (the formula for ρ).
- Place: text.full.txt lines 183 to 206 (figure 5 caption at 197 to 202).

## O6-6. Why the two decoders give different ratios, and how flat the optimum is (X-197, methods and figure 5)
- What it is: "the function ρ_max(λ/σ) is effectively ρ_max ∝ λ/σ in the winner-take-all analysis, but in the
  probabilistic case, it is more nearly a linear function with a positive offset ρ ≈ α^(−1)(λ/σ + β)". "Conceptually,
  the optimal probabilistic scale factor is smaller in order to suppress side lobes that can arise in the combined
  likelihood across modules (Figure 2). Such side lobes were absent in the winner-take-all analysis."
- Law: figure 5 (B): "In both models, the ratio N_r/N_min is independent of resolution, R. For the winner-take-all
  model, N_r ∝ r/ln r, while the curve for the probabilistic model is derived numerically."
- Sizes: winner-take-all r = e ≈ 2.7; probabilistic r ≈ 2.3; "The minima of the two curves lie within each others'
  shallow basins" (line 199).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O6-2, O6-5.
- Place: text.full.txt lines 199, 206.

## O6-7. In two dimensions: cells grow with the square of period over bump width (X-197, methods)
- What it is: the module posteriors are two-dimensional sums of Gaussians on the lattice's vertices; Q_i again one
  Gaussian.
- Law: n_i = d (λ_i/l_i)^2 with d the density of grid fields; l_i/σ_i = g(d), increasing; so n_i = (d/g(d)^2)
  (λ_i/σ_i)^2; with independent noise "the density d cancels out in this expression", and n_i = c (λ_i/σ_i)^2 (read as).
  "the form of the function ρ changes ... but the logic of the above derivation is otherwise unaltered."
- Sizes: "In the optimal grid, we find that λ* ≈ 5.3σ (or equivalently σ ≈ 0.19λ*)" (line 210).
- Conditions: independent noise, or the same density across modules (line 210).
- Cannot do: none stated.
- Depends on: O6-5, O6-8.
- Place: text.full.txt lines 208 to 210.

## O6-8. Computing ρ: the combined posterior as a mixture, and when it is close to one Gaussian (X-197, methods)
- What it is: P(x|i) as a periodic sum of 2K+1 Gaussians; Q_(i−1) as one Gaussian of standard deviation δ_(i−1); the
  animal at x = 0. Their normalised product Q_i is a mixture of Gaussians; its variance gives δ_i and ρ = δ_(i−1)/δ_i.
- Law (read as): (25) P(x|i) = (1/(2K+1)) Σ_(n=−K..K) (2πσ_i^2)^(−1/2) exp(−(x − nλ_i)^2 / 2σ_i^2); (26) Q_(i−1)(x) =
  (2πδ_(i−1)^2)^(−1/2) exp(−x^2/2δ_(i−1)^2); (27) Q_i(x) = Σ_n π_n (2πΣ^2)^(−1/2) exp(−(x − μ_n)^2/2Σ^2) with Σ^2 =
  (σ_i^(−2) + δ_(i−1)^(−2))^(−1), μ_n = (Σ/σ_i)^2 λ_i n; (28) π_n = (1/Z) exp(−n^2 λ_i^2 / 2(σ_i^2 + δ_(i−1)^2)); (29)
  δ_i^2 = Σ_n π_n (Σ^2 + μ_n^2); (30) ρ = (1 + δ_(i−1)^2/σ_i^2)^(1/2) (1 + (1 + σ_i^2/δ_(i−1)^2)^(−1) (λ_i/σ_i)^2 Σ_n
  n^2 π_n)^(−1/2). The trade-off: the first factor of (30) grows as σ/δ falls (a narrower central peak), but Σ n^2 π_n
  grows too, lowering ρ; "the second factor describes the ambiguity from multiple peaks" (line 226). Two dimensions
  (31): the same with peaks on the lattice generated by (λ_i u, λ_i v), δ_i^2 ≡ (1/2)⟨|x|^2⟩, a factor 1/2 in the second
  term and Σ_(n,m) |n u + m v|^2 π_(n,m), π_(n,m) = (1/Z) exp(−|n u + m v|^2 λ_i^2 / 2(σ_i^2 + δ_(i−1)^2)).
- Sizes: "if λ_i^2 ≫ σ_i^2 + δ_(i−1)^2, then π_n ≪ π_0 for |n| ≥ 1"; at the optimum "π_1 = 1.3 × 10^−3 π_0. So our
  approximation is self-consistent" (line 218). "For the calculations reported in the text, we took K = 500" (line 224).
- Conditions: noise independent across scales (line 216); the secondary peaks of P(x|i) well into the tails of
  Q_(i−1) (line 218).
- Cannot do: none stated.
- Depends on: O6-5.
- Place: text.full.txt lines 212 to 230.

## O6-9. The measured ratios, and how they were taken from published figures (X-197, methods, reanalysis; adds sizes to G2)
- What it is: ratios of adjacent grid scales re-read from other papers' figures with a digitising program (GraphClick).
  For one data set, grids of one animal were grouped when their periods "differed by less than 20%", the group mean
  called a scale; an animal with only one cell recorded was excluded.
- Law: none.
- Sizes: Barry et al. 2007: six rats; two scales in four, three in one, one in one (excluded); "6 ratios from five
  rats. The mean and variance of the ratio were 1.64 and 0.09, respectively (n = 6)" (line 234). Stensola et al. 2012:
  ratios from 16 rats pooled, "mean and variance of the ratio were 1.42 and 0.17, respectively (n = 24)" (line 236; the
  round-2 file gives 0.17 as "a spread"; the text calls it the variance). Giocomo et al. 2011: period over field radius
  3.26 ± 0.07 (wild type) and 3.32 ± 0.06 (knock-out mice), halved to period over field diameter (line 238).
- Conditions: grouping threshold 20% (line 234).
- Cannot do: values read off images, not raw data.
- Depends on: none.
- Place: text.full.txt lines 232 to 240.

## O6-10. Range beyond the largest period, paid for in cells (X-197, appendix 1)
- What it is: the main text takes the largest period "comparable to the behavioral range". If periods are
  incommensurate, location can be resolved over a larger range, and the predicted ratios "are not simple rational
  numbers". The unambiguous range "depends on the ratios λ_i/σ_i. Increasing this ratio will tend to increase the range
  of unambiguous representation, but at the cost of increasing the number of cells in each module."
- Law: none in closed form; an illustration.
- Sizes: four modules, ratio 2.7, λ_max = 1000, range examined (−3λ_max, 3λ_max). At λ_i/σ_i near 9.1 (the predicted
  optimum) the pooled likelihood "shows substantial ambiguity over this range because of secondary peaks"; at λ_i/σ_i =
  30 the four modules represent location "at least within the range (−3λ_max, 3λ_max)", that is [−3000, 3000] (lines 13
  to 32).
- Conditions: "If there is a biological limitation to the largest period possible in a grid system, and if the
  organism must represent very large ranges without grid remapping, it may prove beneficial to add neurons to expand
  range" (lines 33 to 35).
- Cannot do: "Analyzing this trade-off requires knowledge of the range, biophysical limits on grid periods, and the
  degree of ambiguity (the maximum heights of secondary peaks in the probability of position) that can be behaviorally
  tolerated. This information is not currently available for any species, and so we do not attempt the analysis"
  (lines 35 to 38).
- Depends on: O6-5.
- Place: plain/gridcells-wei2015-appendix1.txt lines 1 to 38.

## O6-11. What losing one module does, nested against similar periods (X-197, appendix 1)
- What it is: "In a hierarchical scheme, losing a grid module produces location ambiguities that increase in size with
  the period of the missing module. In the alternative scheme ... lesions of a module produce periodic ambiguities that
  are sporadically tied to the missing period" (lines 42 to 45). A simple place-cell model, linear pooling of grid cells
  of one phase, threshold and exponential: f(x) ∝ exp(Σ_(1..4) g_i(x)) − c·m, m the maximum activation; a lesion sets g_i
  = 0. Hierarchical: "lesioning the smallest grid module increases the place cell width, while lesioning the largest
  grid module leads to increased firing in locations outside the main place fields" (lines 72 to 73); the closing
  sentence says instead that in the hierarchical scheme "lesioning the largest scale leads to an expansion of place
  fields rather than an increase in the number of fields" (lines 90 to 91); both as printed. Similar periods: "lesioning
  any grid module leads to qualitatively similar effects ... they all lead to the emergence of several place fields"
  (lines 88 to 89).
- Law: f(x) ∝ exp(Σ g_i(x)) − c·m (line 67); the model is "a simplified description" that "does not reflect many aspects
  of the known physiology" (lines 59, 68 to 69).
- Sizes: hierarchical: 4 modules, λ_i/λ_(i+1) = 2.7, λ_i/σ_i = 9.1, threshold c = 0.3 (lines 48 to 49, 63 to 68).
  Similar periods: 1/105, 1/70, 1/42, 1/30 of the whole range; Gaussian width 1/210 of the range, range [−5000, 5000];
  threshold 0.35 (lines 52 to 54, 83 to 87). Truncated Gaussians used ("a full Gaussian mixture model gives similar
  results but the truncated model is easier to handle numerically", line 62).
- Conditions: "lesions of dorsal-ventral bands are not a direct test—multiple grid modules co-exist in each location
  along the dorsal-ventral axis" (lines 75 to 76).
- Cannot do: "This is a testable prediction in future experiments" (line 74): not tested in the paper.
- Depends on: O6-5.
- Place: plain/gridcells-wei2015-appendix1.txt lines 38 to 91.
