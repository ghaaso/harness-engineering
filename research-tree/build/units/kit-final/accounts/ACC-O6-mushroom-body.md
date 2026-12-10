# ACC-O6, the mushroom body: Litwin-Kumar and others 2017, methods (reader O6, step 2 of the kit's final-design round)

In the field's own terms only; no judgment, no design. Existing accounts: `research-tree/build/units/kit-redo/FIELD-TREE-mushroom-body.md`
(MB-A to MB-E; it quotes LK only through the round-2 file) and the round-2 file `research-tree/build/units/context-tree-2/FIELD-MUSHROOM-BODY.md`
(short name LK; read "Summary to Discussion whole; not read: the methods section with the derivations"). The entries
here are that methods section. Main-text results already held (round-2 M2, MB-A): best 4 to 8 inputs per cell at a
fixed total of connections; gain in dimension stops at 10 to 50 times as many cells as inputs.

The text: Litwin-Kumar, Harris, Axel, Sompolinsky, Abbott 2017, "Optimal degrees of synaptic connectivity", Neuron
93(5):1153-1164 (author manuscript), folder `research-tree\build\teaching\context-tree\mushroombody-litwinkumar2017\`.
The row in STEP2-PARTLY-READ.jsonl names no file. `text.txt` (977 lines) is the paper from Summary to the end of the
Discussion without the methods; `text.full.txt` (1,784 lines) is the whole page, and its headings place the unread part
at "STAR Methods", lines 1082 to 1740 (METHOD DETAILS 1145 to 1725; quantification and software 1726 to 1740). Lines
1741 to 1784 (supplement link, acknowledgements, footnotes) were not read: class R. The key resources table (1084 to
1138) lists only software: TensorFlow, the Adam optimiser, and the authors' code. Equations are flattened in the copy
(fractions and powers run together, for example "dim(h)=11M+1N" for 1/(1/M + 1/N)); they are given below "(read as)"
with the flattening undone where the structure is unambiguous.

Notation of the text: N input channels; M mixed-layer neurons (the expansion layer); K inputs per mixed-layer neuron
(the synaptic degree); J the M x N weight matrix; f the coding level (fraction of mixed-layer neurons active); P the
number of patterns.

| id | key | file | lines in plain copy | lines read | entries |
|---|---|---|---|---|---|
| X-198 | mushroombody-litwinkumar2017 (Litwin-Kumar 2017) | text.full.txt | 1784 | 1082-1745 | O6-1 to O6-14 |

## O6-1. How likely all mixed-layer neurons draw distinct input sets (X-198, methods, combinatorics)
- What it is: drawing M items with replacement from R possibilities; with K inputs chosen from N channels, R is the
  number of possible input sets, and the probability gives the chance that no two mixed-layer neurons share the same
  input set.
- Law: (7) p = R(R−1)(R−2)...(R−M+1)/R^M = R!/((R−M)! R^M); "setting R = (N choose K) yields the probability of all
  mixed-layer neurons being distinct" (read as).
- Sizes: none here.
- Conditions: draws with replacement, uniform.
- Cannot do: none stated.
- Depends on: none.
- Place: text.full.txt lines 1147 to 1158.

## O6-2. The neuron model, with global inhibition and the balance point (X-198, methods)
- What it is: binary threshold units; inhibition is one global term, an outer product of a vector onto the mixed layer
  and a vector from the input layer. The inhibition strength is set to the value that minimises correlations between
  input currents.
- Law: (8) m = Θ(J s − θ), Θ the Heaviside step applied element-wise. With inhibition J = J+ + J−, J− = J^m (J^s)^T;
  J^m has M entries each −α; J^s has N entries each 1 (homogeneous inhibition) or (1/N_I) Σ_i w_(I,i) (heterogeneous
  inhibition, w_I drawn like the excitatory weights, N_I inhibitory neurons). "When α = K/N, inhibition and excitation
  are balanced." "For all analyses of dimension, we choose the value of α that minimizes input-current correlations;
  this value ... is less than K/N except for homogeneous weights." The model "is insensitive to the mean of the
  distribution of input activities": if s_j ← s_j + μ, "the thresholds may be redefined as θ_i ← θ_i + μ Σ_j J_ij".
- Sizes: heterogeneous weights log-normal with μ = −.702, σ = .936 ("consistent with neocortical data"), or μ = 0, σ =
  0.438 ("leading to a CV of 0.46 consistent with data from cerebellar granule cells") (lines 1197 to 1204).
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: O6-11 (the α that minimises correlations).
- Place: text.full.txt lines 1160 to 1204.

## O6-3. Dimension as the participation ratio of the covariance (X-198, methods)
- What it is: the dimension of a population's activity is computed from the eigenvalues of its covariance; it equals a
  ratio of the mean diagonal and the mean squared off-diagonal entries, so it is fixed by how large and how correlated
  the responses are.
- Law: (9) dim(x) = (Tr C)^2 / Tr C^2 = M ⟨C_ii⟩^2 / (⟨C_ii^2⟩ + (M − 1) ⟨C_ij^2⟩) (read as), C = ⟨(x − ⟨x⟩)(x −
  ⟨x⟩)^T⟩. For binary mixed-layer responses with equal coding levels, ⟨C_ii⟩ = f(1 − f), Var(C_ii) = 0, and the
  expression "reduces to Equation 3 when M is large" (equation 3 is in the main text, read earlier).
- Sizes: none.
- Conditions: the distribution of C_ij is exact for homogeneous weights and estimated by sampling for heterogeneous
  weights (lines 1233 to 1236).
- Cannot do: none stated.
- Depends on: none.
- Place: text.full.txt lines 1206 to 1236.

## O6-4. A Hebbian read-out's signal-to-noise ratio is dimension times a noise factor over the number of patterns (X-198, methods)
- What it is: a Hebbian classifier on the mixed layer; P stored patterns with labels v^μ; noisy test patterns at
  mean-squared (Hamming / M) distance d from the training patterns. The noise in the read-out comes from overlaps
  between random patterns' responses, whose variance equals Tr C^2; so the SNR is set by the dimension of the mixed
  layer.
- Law: w = Σ_(μ=1..P) (m^μ − f) v^μ; g^μ = w · (m̂^μ − f); (10) ⟨v^μ g^μ⟩ = M (f(1 − f) − d/2); for large P, Var(v^μ
  g^μ) ≈ P Var(O_μν), O_μν = (m^ν − f)·(m^μ − f), "Gaussian distributed with mean zero"; (12) Var(O_μν) = Tr C^2 (via C
  = lim (1/Q) M M^T and O = M^T M); (13) SNR = ⟨v g⟩^2 / Var(v g) ≈ M^2 (f(1 − f) − d/2)^2 / (P Tr C^2); with fixed
  coding level Tr C = M f(1 − f), so (14) SNR ≈ (Tr C)^2 (1 − d/(2f(1 − f)))^2 / ((Tr C^2) P) = dim(m) · (1 − Δ)^2 / P
  (read as; Δ stands for d/(2f(1 − f))).
- Sizes: none.
- Conditions: "random and uncorrelated patterns and noise"; P large; equal coding levels in training and test (lines
  1245 to 1247, 1265 to 1268).
- Cannot do: none stated.
- Depends on: O6-3.
- Place: text.full.txt lines 1238 to 1317.

## O6-5. Unsupervised tuning of input weights and thresholds: normalise each channel, hold each neuron's activity share (X-198, methods)
- What it is: with input channels of unequal variance, a learning period adjusts each connection's weight to the
  inverse of its channel's running standard deviation, and each neuron's threshold so that every neuron reaches the same
  target coding level. Error rate is measured before and after, with learning off during measurement.
- Law: (15) u_ij(t) = (1 − α) u_ij(t − 1) + α (s_j(t))^2, u_ij(0) = 1; J_ij(t) = (u_ij(t))^(−1/2). (16) θ_i(t) =
  θ_i(t − 1) + η if neuron i is active, θ_i(t − 1) − η f_t/(1 − f_t) otherwise (read as). "This learning rule ensures
  that each neuron approaches a target coding level of f_t = 0.1."
- Sizes: 1,000 presentations of random patterns; channel j Gaussian, mean 0, σ_j uniform between 0.25 and 1.75; α =
  0.01; η = 0.01; initial thresholds equal, set for an average coding level of 0.1 (which gives unequal coding levels
  across neurons at the start); target f_t = 0.1.
- Conditions: weights and thresholds modified "During this learning period, but not during the calculation of error
  rate" (lines 1324 to 1326).
- Cannot do: none stated.
- Depends on: O6-2.
- Place: text.full.txt lines 1319 to 1359.

## O6-6. Supervised Hebbian learning of the input weights, with targets that mix input and valence (X-198, methods)
- What it is: compared with input weights drawn from a standard Gaussian: weights set by Hebbian association of each
  input pattern with a target mixed-layer pattern. Signs are not constrained.
- Law: (17) J = Σ_(μ=1..P) (t^μ − f)(s^μ)^T. Targets are random binary patterns of coding level f, or (18) t^μ =
  Θ(J_0 s^μ + J_v v^μ − θ_t), θ_t set so each neuron is active for a fraction f of targets.
- Sizes: J_0 is M x N with zero-mean Gaussian entries of variance 1/N; J_v an M-vector with zero-mean Gaussian entries
  of variance 100 (lines 1386 to 1391).
- Conditions: "we did not require the elements of J to be positive" (lines 1366 to 1367).
- Cannot do: none stated.
- Depends on: O6-2.
- Place: text.full.txt lines 1361 to 1391.

## O6-7. Dimension of the input currents with equal weights: shared inputs limit it (X-198, methods)
- What it is: with zero-mean, uncorrelated input patterns the current covariance is C = J J^T; each row has K ones at
  random places; two neurons share a hypergeometric number of inputs; the shared inputs make currents correlated and
  cap the dimension.
- Law: (19) C_ij = J_i ⟨s s^T⟩ J_j^T, = J J^T when ⟨s s^T⟩ = I; (20)-(22) dim(h) = (Σ λ_i)^2 / Σ λ_i^2 = (Tr C)^2/Tr
  C^2 = M ⟨C_ii⟩^2 / (⟨C_ii⟩^2 + Var(C_ii) + (M − 1)(⟨C_ij⟩^2 + Var(C_ij))). Equal weights: C_ii = K, Tr C = MK, C_ij ~
  Hypergeom(N, K, K); (23) ⟨C_ii⟩ = K, Var(C_ii) = 0, ⟨C_ij⟩ = K^2/N, Var(C_ij) = (K^2/N)(1 − K/N)(N − K)/(N − 1); (24)
  dim(h) = M K^2 / (K^2 + (M − 1)(K^4/N^2 + (K^2/N)(1 − K/N)(N − K)/(N − 1))); (25) for M, N ≫ K: dim(h) = 1 / (1/M +
  (1/N)(1 + (K − 1)^2/N)); (26) for M ≫ N ≫ K: dim(h) = N / (1 + (K − 1)^2/N) (all read as).
- Sizes: none.
- Conditions: zero-mean, uncorrelated inputs, "This is the case we analyze" (line 1411); averages over the population of
  mixed-layer neurons (line 1432).
- Cannot do: none stated.
- Depends on: O6-3.
- Place: text.full.txt lines 1393 to 1472.

## O6-8. Balanced inhibition removes the mean correlation (X-198, methods, equal weights with equal inhibition)
- What it is: inhibition proportional to summed input activity, the same as a negative offset −α on all weights. At
  balance the rows of J sum to zero and the mean current correlation vanishes; the (K − 1)^2/N penalty goes.
- Law: (27) ⟨C_ii⟩ = K(1 − α)^2 + (N − K)α^2, Var(C_ii) = 0, ⟨C_ij⟩ = K^2/N − 2Kα + Nα^2, Var(C_ij) as in (23). At α =
  K/N, "excitation and inhibition are 'balanced'", ⟨C_ii⟩ = K(1 − K/N), ⟨C_ij⟩ = 0; (28) dim(h) = M K^2(1 − K/N)^2 /
  (K^2(1 − K/N)^2 + (M − 1)(K^2/N)(1 − K/N)(N − K)/(N − 1)); (29) for M, N ≫ K: dim(h) = 1/(1/M + 1/N) (read as).
- Sizes: α = K/N at balance.
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: O6-7.
- Place: text.full.txt lines 1474 to 1500.

## O6-9. Unequal weights: dimension falls with the weights' spread (X-198, methods)
- What it is: each nonzero weight drawn from a distribution w; the moments of w enter the dimension through the ratio
  ⟨w⟩^2/⟨w^2⟩ (correlations) and ⟨w^4⟩/⟨w^2⟩^2 (the spread of each neuron's own variance).
- Law: (30) ⟨C_ii⟩ = K⟨w^2⟩, Var(C_ii) = K(⟨w^4⟩ − ⟨w^2⟩^2); (31) ⟨C_ij⟩ = ⟨w⟩^2 K^2/N, Var(C_ij) = (K^2/N)(⟨w^2⟩^2 +
  ⟨w⟩^4(−1 + (1 − K/N)(N − K)/(N − 1))); (32) the full form; (33) for M, N ≫ 1: dim(h) = 1 / ((1/M)((1/K)⟨w^4⟩/⟨w^2⟩^2 +
  (K − 1)/K) + (1/N)(1 + ((K − 1)^2/N)(⟨w⟩^2/⟨w^2⟩)^2)); (34) for M ≫ N ≫ K: dim(h) = N / (1 + ((K − 1)^2/N)(⟨w⟩^2/
  ⟨w^2⟩)^2) (read as).
- Sizes: none here (weight distributions in O6-2).
- Conditions: number of shared nonzero terms again Hypergeom(N, K, K) (lines 1511 to 1513).
- Cannot do: none stated.
- Depends on: O6-7.
- Place: text.full.txt lines 1502 to 1537.

## O6-10. Unequal weights with equal inhibition: balance at α = K⟨w⟩/N (X-198, methods)
- What it is: the negative offset −α added to heterogeneous weights; the variance of C_ij is found by conditioning on
  the number of inputs two neurons share and applying the law of total variance.
- Law: (35) ⟨C_ii⟩ = K⟨w^2⟩ − 2K⟨w⟩α + Nα^2; Var(C_ii) = K(⟨w^4⟩ − ⟨w^2⟩^2 − 4α⟨w^3⟩ + 4α⟨w⟩⟨w^2⟩ + 4α^2⟨w^2⟩ −
  4α^2⟨w⟩^2); ⟨C_ij⟩ = (K^2/N)⟨w⟩^2 − 2Kα⟨w⟩ + Nα^2. (36) conditional mean and variance given n shared inputs; (37)
  Var(C_ij) with n_ij ~ Hypergeom(N, K, K). "When α = K⟨w⟩/N, inhibition balances excitation and ⟨C_ij⟩ = 0. In this
  case and in the limit of N ≫ K", (38) ⟨C_ii⟩ = K⟨w^2⟩, Var(C_ii) = K(⟨w^4⟩ − ⟨w^2⟩^2), Var(C_ij) = K^2⟨w^2⟩^2/N, so
  dim(h) = 1 / ((1/M)(1 + (1/K)(⟨w^4⟩/⟨w^2⟩^2 − 1)) + 1/N) (read as).
- Sizes: none.
- Conditions: N ≫ K for (38).
- Cannot do: none stated.
- Depends on: O6-8, O6-9.
- Place: text.full.txt lines 1539 to 1571.

## O6-11. Unequal weights onto the inhibitory neuron leave a residual correlation (X-198, methods)
- What it is: global inhibition whose input weights from the input layer are heterogeneous (mean ⟨w_I⟩, variance
  Var(w_I)) and whose output weights onto the mixed layer are equal. The best α then leaves a mean correlation that
  vanishes only if the inhibitory input weights are all equal.
- Law: (39) ⟨C_ij⟩ = (K^2/N)⟨w⟩^2 − 2Kα⟨w⟩⟨w_I⟩ + Nα^2⟨w_I^2⟩; (40) minimised at α = K⟨w⟩⟨w_I⟩/(N⟨w_I^2⟩); (41) then
  ⟨C_ij⟩ = (K^2⟨w⟩^2/N)(1 − ⟨w_I⟩^2/⟨w_I^2⟩); (42) ⟨C_ii⟩ = K⟨w^2⟩ − K⟨w⟩^2⟨w_I⟩^2/(N⟨w_I^2⟩) (read as).
- Sizes: none.
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: O6-2, O6-10.
- Place: text.full.txt lines 1573 to 1604.

## O6-12. From current correlations to response correlations: the threshold per neuron and a one-dimensional integral (X-198, methods)
- What it is: for Gaussian input patterns and the same coding level f in every mixed-layer neuron, each neuron's
  threshold is set from its own current variance; the covariance of two binary responses follows from the two currents'
  variances and covariance by splitting each current into a private and a shared Gaussian part.
- Law: ⟨h_i⟩ = 0, Var(h_i) = Σ_k J_ik^2; θ_i = √(2 Var(h_i)) erfc^(−1)(2f); Cov(h_i, h_j) = J_i · J_j. With h_(i,j) =
  √(σ_(i,j)^2 − η_(i,j)^2) x_(i,j) + η_(i,j) y, η_i = √|ρ| σ_i/σ_j... (as printed: "ηi=∣ρ∣σi/σj and
  ηj=sign(ρ)∣ρ∣σj/σi", the root signs lost), "The x_i and y variables represent the independent and common components";
  (43) ⟨Θ(h_i − θ_i)Θ(h_j − θ_j)⟩ = ∫ Dy (1/4) erfc((θ_i − η_i y)/√(2(σ_i^2 − η_i^2))) erfc((θ_j − η_j y)/√(2(σ_j^2 −
  η_j^2))), Dy = dy e^(−y^2/2)/√(2π) (read as). Equal weights: shared inputs n_ij ~ Hypergeom(N, K, K); without
  inhibition σ_i^2 = K and ρ = n_ij; with it σ_i^2 = K(1 − K/N) and ρ = n_ij − K^2/N. Unequal weights: C_ij sampled by
  generating random rows of J and applying (43).
- Sizes: none.
- Conditions: Gaussian patterns; "For non-Gaussian patterns, we compute the dimension by direct simulation" (lines
  1625 to 1626).
- Cannot do: closed form for non-Gaussian inputs.
- Depends on: O6-3, O6-7, O6-8.
- Place: text.full.txt lines 1606 to 1664.

## O6-13. A spatial model of the cerebellar input wiring, sized to one Purkinje cell (X-198, methods)
- What it is: an anatomical model in which connections form by distance between mossy-fibre rosettes and granule cells
  (after Billings and others 2014), extended from an 80 μm sphere to the whole region of granule cells that feed one
  Purkinje cell; used to compare local wiring with random wiring in the main text.
- Law: each granule cell connects to the K rosettes whose distances to it are closest to the typical dendritic length;
  no granule cell takes two rosettes of the same mossy fibre; first rosette of each fibre placed uniformly, later
  rosettes displaced by exponentially distributed steps along x, y, z.
- Sizes: Purkinje dendritic tree about 250 μm across, so a cylinder 250 μm in diameter; 209,000 granule cells per
  Purkinje cell (rat); granule-cell density 1.9 x 10^6 per mm^3, giving a cylinder length of 2,240 μm, against a
  reported parallel-fibre extent of 2,000 to 3,000 μm; "greater than half" of passing parallel fibres connect; glomerular
  density 6.6 x 10^5 per mm^3; mossy fibres about 20 rosettes in total, 2 to 3 in the 80 μm sphere, 10 assumed in the
  region ("varying this number does not influence our qualitative results"), giving 7,257 distinct mossy fibres (Marr's
  estimate 7,000; another 13,000); mean rosette displacements 2 μm, 58 μm, 21 μm in x, y, z; K = 4 rosettes per granule
  cell; dendritic length 15 μm.
- Conditions: assumes all parallel fibres passing through the dendritic tree connect (lines 1689 to 1692).
- Cannot do: none stated.
- Depends on: none.
- Place: text.full.txt lines 1666 to 1724.

## O6-14. How results are averaged, and the code (X-198, methods)
- What it is: "Results for dimension, error, and other quantities are first averaged over random input patterns for a
  fixed network architecture, then over random network architectures."
- Law: none.
- Sizes: "Unless otherwise noted, the standard error of the mean across network architectures for the plotted
  quantities is smaller than the width of the marks" (lines 1730 to 1732).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: text.full.txt lines 1726 to 1739 (software in Julia and Python, code published by the authors).
