# What each calibration and risk-control step can and cannot do: temperature, conformal risk control, shift, the cost rule

Learning sprint LS2 of the model build (2026-12-02), for the unit mb-CALIB (rows C27 to C29 of
`research-tree/build/model-build/facts/INVENTORY.md`) and the specification's writer. Compiled by the sprint session
from teaching material it read itself. The lens is the owner's (rule 9): what each mechanism can and cannot do, with
the counterexample and the page. No leaderboard figures, no "X beat Y". Where the material leaves a choice of ours
open, the mechanisms on each side are given and nothing is chosen. Read in full before building or specifying mb-CALIB.

## Sources

All downloaded on 2026-12-02 into `C:/research-runs/learning-2026-12-02/ls2/src/` (outside the repository), read as
text from `pdftotext -enc UTF-8`; page numbers below are the source's own printed numbers (slides: slide number in the
PDF). Short names in brackets.

1. **[G] Angelopoulos and Bates, "A Gentle Introduction to Conformal Prediction and Distribution-Free Uncertainty
   Quantification"** (arXiv 2107.07511 v6, Dec 2022), https://export.arxiv.org/pdf/2107.07511, 5,360,733 bytes, 51
   pages. A tutorial written to teach ("This hands-on introduction is aimed to provide the reader a working
   understanding", p. 1). Read: in full. Scope: split conformal, its finite-sample bound and how to check it,
   conformal risk control with the multilabel miss-share example, covariate shift and drift weighting, learn-then-test
   for non-monotone risks. That is the whole of C29 and its checks.
2. **[CRC] Angelopoulos, Bates, Fisch, Lei, Schuster, "Conformal Risk Control"** (arXiv 2208.02814 v4, Jun 2025),
   https://export.arxiv.org/pdf/2208.02814, 1,623,636 bytes, 19 pages (with appendix). A paper, read only for what [G]
   does not teach: the risk-control theorem's exact conditions and tightness, and its extensions to covariate shift
   and drift for a risk (G 4.5 and 4.6 state them for coverage only, which the design marks "assumption", PD 342).
   Read: in full, for mechanisms; no results table used.
3. **[CS] Silva Filho, Song, Perello-Nieto, Santos-Rodriguez, Kull, Flach, "Classifier calibration: a survey on how to
   assess and improve predicted class probabilities"** (arXiv 2112.10327; Machine Learning 2023), grown from their
   ECML-PKDD 2020 tutorial, https://export.arxiv.org/pdf/2112.10327, 3,029,526 bytes, 57 pages. Written to teach the
   notions, measures and methods of calibration. Read: in full. Scope: what calibrated means, how it is measured
   (reliability diagrams, ECE and its faults, proper scoring rules), parametric maps (Platt / logistic, temperature,
   beta, Dirichlet), and the cost threshold that a calibrated probability supports. That is C27 and the base of C28.
4. **[B] Bishop, "Pattern Recognition and Machine Learning"** (Springer 2006; the free copy from Microsoft Research),
   https://www.microsoft.com/en-us/research/uploads/prod/2006/01/Bishop-Pattern-Recognition-and-Machine-Learning-2006.pdf,
   18,090,775 bytes, 758 pages. A textbook. Read: section 1.5, "Decision theory" (pp. 38-48), in full; nothing else.
   Scope: minimum expected loss with a loss matrix, the reject option, inference versus decision. That is the cost rule
   C28 with its three actions (body, pointer, nothing).
5. **[U11], [U12], [U13], [U3], [U4] University of Pennsylvania CIS 7000 "Trustworthy Machine Learning" (Bastani and
   Alur, spring 2024), lecture slides**, https://www.engineering.upenn.edu/~obastani/cis7000/spring2024/docs/lectureN.pdf:
   lecture 11 "Calibrated prediction" (2,342,723 bytes, 57 slides), 12 and 13 "Conformal prediction" (1,397,478 bytes,
   58 slides; 2,600,202 bytes, 63 slides), 3 and 4 "Distributional robustness" (2,646,166 bytes, 55 slides; 537,427
   bytes, 48 slides). Course teaching material. Read: in full, as text (slides that are only pictures say so below).
   Scope: a second teacher's account of the same steps, and the shift and importance weights from the course's side.
6. **[M] MAPIE 1.6.0 manual (scikit-learn-contrib)**, https://mapie.readthedocs.io/en/v1.6.0/: the API page of the
   risk-control module (`api/risk-control/`, 537,892 bytes of HTML), the user guide's risk-control page
   (`content/risk-control/`, 89,956 bytes) and its theory page (`content/risk-control/theory/`, 104,521 bytes), and two
   worked examples (multi-label risk control, 189,344 bytes; custom risk, 192,250 bytes). The library's manual, for
   mechanics only. Read: the risk-control parts in full. Installed: nothing.

[G], [CRC] and [CS] were read by the sprint's first run; [B], [U] and [M] by its follow-on run (2026-12-02), which
also wrote sections 8, the MAPIE section, the [U] additions and section 9 as it now stands. Which run read what, and
what is still unread: "Reading status" at the end. Deck slides are cited as "U12 slide 22" (the PDF page).

Why the scope fits: [G] with [CRC] covers every step of C29 (the bound, its assumptions, the weights); [CS] with [B]
covers C27 and C28 (the map from logits to probabilities, how it is measured, the cut from costs); [U] covers the same
steps from a course; [M] answers the install question of `MODEL-BUILD-ORCH.md` section 4.

---

## 1. Split conformal prediction: what the finite-sample bound is and what it rests on

**1.1 The recipe.** A fitted model gives any heuristic score s(x, y) (larger = worse agreement). On n calibration
points "unseen during training" compute the scores, take q̂ as the ⌈(n+1)(1−α)⌉/n empirical quantile (not the plain
1−α quantile), and return C(x) = {y : s(x, y) ≤ q̂}. Then P(Y_test ∈ C(X_test)) ≥ 1−α, and ≤ 1−α + 1/(n+1) when
the scores have no ties. (G pp. 4-6, Theorem 1; proof G appendix D, p. 50)
- Can: hold for any model, however bad, and any distribution, at any n: "the guarantee always holds, the usefulness
  of the prediction sets is primarily determined by the score function" (G p. 6).
- Cannot: make a bad score useful. **Counterexample:** random-noise scores give sets that are a random sample of the
  label space, large enough to cover: valid and useless (G p. 6).
- Cannot: hold when the calibration points were used to fit or tune the score. The proof's one step is that the
  test score is "equally likely to fall anywhere between the calibration points" (G p. 50), which needs the n+1
  scores exchangeable; a score fitted on the calibration points breaks that symmetry (G p. 5, "fresh i.i.d. pairs
  ... unseen during training"; full conformal, G p. 27, allows fitting on the data only with a fit symmetric in all
  n+1 points, refitted per candidate label).

**1.2 The guarantee is marginal, over the draw of the calibration set and the test point.** With one fixed calibration
set, the coverage on an infinite test set is a random number distributed Beta(n+1−l, l), l = ⌊(n+1)α⌋. (G pp. 14-15)
- Can: be sized. G Table 1 (p. 15), α = 0.1, δ = 0.1: slack ε = 0.1 needs n of about 22; 0.05, about 102; 0.01, about
  2,491.
- Cannot: promise the level for the one calibration set in hand. **Counterexample:** with n = 100 the realised
  coverage of a correct implementation spreads visibly around 0.9 (G figure 11, p. 15).
- The course teaches the same split as two guarantees: "traditional" conformal "combines ε and δ, called a marginal
  guarantee" (exchangeability proof); "training-conditional" or PAC prediction sets give, with probability ≥ 1 − δ
  over the calibration set, coverage ≥ 1 − ε (U12 slides 20-23). PAC sets pick the largest τ with at most k
  calibration errors, k chosen for (ε, δ) (U12 slide 32); with k = 0 the failure chance is at most (1 − ε)^n ≤
  e^(−εn), so n ≥ log(1/δ)/ε (U12 slides 51-57). Whoever needs the level to hold for *this* calibration set needs
  the PAC form (or LTT, entry 5.1 / section 5), not the marginal one.

**1.3 Marginal is not conditional.** P(Y ∈ C(X)) ≥ 1−α averages over inputs; P(Y ∈ C(X) | X) ≥ 1−α cannot be
guaranteed in general. (G pp. 12-13)
- **Counterexample:** groups A (90 %) and B (10 %); sets always cover in A and never in B: 90 % coverage overall,
  none for B (G p. 13).
- Can: be checked by the feature-stratified coverage (the lowest coverage over named groups) and the size-stratified
  coverage (the lowest over set-size bins) (G pp. 13-14). Can be enforced per group by running the procedure
  separately in each group, with that group's n(g) points (G pp. 16-17, Proposition 1); the price is the smaller n.

**1.4 How an implementation is checked.** Cache all scores; R times split at random into calibration and validation;
calibrate; record coverage C_j. The mean of the C_j should be 1 − l/(n+1); the C_j are beta-binomial; Var(C̄) is
O(1/(R min(n, n_val))). "If the simulated average empirical coverage does not align well with the coverage observed
on the real data, there is likely a problem in the conformal implementation." (G p. 15, figure 12; appendix C,
pp. 49-50)
- Can: catch an off-by-one in the quantile or a wrong direction, because the expected value is known exactly.
- Cannot: catch a broken exchangeability that the random split itself removes: splitting at random makes the pieces
  exchangeable by construction, so a shift between calibration and use never shows in this check.

## 2. Conformal risk control: bounding the expected miss share

**2.1 The procedure.** Sets C_λ(x) grow with λ ("larger λ values yield more conservative outputs"); a loss
ℓ(C_λ(x), y) ∈ (−∞, B], non-increasing in λ. Choose λ̂ = inf{λ : R̂_n(λ) ≤ α − (B − α)/n}, the same as
inf{λ : n/(n+1) · R̂_n(λ) + B/(n+1) ≤ α}. Then E[ℓ(C_λ̂(X_test), Y_test)] ≤ α. (G pp. 18-19, eq. 12, Theorem 2)
- Can: control the false negative rate of a multilabel set: Y ⊆ {1..K}, C_λ(x) = {k : f(x)_k ≥ 1 − λ}, loss
  1 − |Y ∩ C_λ(x)|/|Y|, the share of true classes missed (G p. 18; section 5.1, p. 23). That is the form of C29,
  spans in place of classes.
- Can: recover ordinary conformal prediction with the loss 1{Y ∉ C} (G p. 18).
- Cannot: control a loss that is not monotone in λ. **Counterexample:** selective accuracy (accuracy among the
  predictions kept above a cut) is not monotone in the cut; it needs Learn then Test (G p. 26, section 5.5).
- **The direction matters.** The rule picks the *smallest* λ only because a larger λ gives *larger* sets. If a
  parameter enters so that a larger value gives smaller sets, the risk grows with it, the set {λ : R̂ ≤ α} is a lower
  interval, and "the smallest λ" in it is the bottom of the search grid: everything sent, the bound met trivially, no
  error raised. (G p. 18, condition (13) with the definition of C_λ; see section 9, point 1) The course names the
  trivial solution outright: one "can always take τ̂ = −∞ to satisfy PAC guarantee! Goal: construct 'smallest' PAC
  prediction sets" (U12 slide 22); the search is "arg max τ subject to err(τ) ≤ k", the largest cut that still meets
  the bound (U12 slide 32). Which end of the grid is "safe" and which is "useful" must be fixed before the search.

**2.2 What the bound is about.** The expectation is over the calibration sample and the test point together, as in
1.2: a bound on the *average* loss, not on the loss of a given question or of a given repository (G p. 18, eq. 11,
with 1.2 and 1.3).

## 3. When the calibration sample and the use differ (coverage form)

**3.1 Covariate shift, known.** Calibration X ~ P, test X ~ P_test, the same Y | X. Weight calibration score i by the
likelihood ratio w(X_i) = dP_test/dP(X_i), normalised with the test point's own weight in the denominator
(p_i = w(X_i) / (Σ_j w(X_j) + w(x))), and take the weighted 1−α quantile. Then coverage ≥ 1−α. (G pp. 20-21,
Theorem 3)
- Can: correct for a known change in how often each kind of input occurs. **Example:** calibrated on 50 % infants,
  used on 5 % (G p. 20).
- Cannot: correct a change in Y | X (the relation itself); needs w known: "a somewhat restricted case—that of a known
  covariate shift" (G p. 21).
- Stated for coverage; the risk version is entry 4.4.
- From the course (U3 slides 25-36; U4 slides 3-23): the importance weight w = q(x, y)/p(x, y) makes
  E_Q[ℓ] = E_P[ℓ · w] "by definition", which needs the support of Q inside the support of P (U3 slide 36). Under
  covariate shift w depends on x only (U4 slides 3-7) and can be *estimated* without labels: train a discriminator
  to tell calibration inputs (b = 0) from new inputs (b = 1), equal numbers of each, and set w(x) = 1/r(b = 0 | x) − 1
  (U4 slides 8-22). Can: give a per-input weight, not just an overall size of shift (U4 slide 23). Cannot: work when
  new inputs fall outside the calibration support, and "importance weights are large if P(x, y) is small" (U4 slide
  23): the n_eff of entry 3.2 again. An estimated w is not the known w of G Theorem 3 (entry 4.4).
- The course's conformal form with weights (U13 slides 4-13) is the PAC form: known weights → rejection-sample the
  calibration set into one drawn from Q, then the plain PAC set (U13 slide 5); weights known only as intervals
  [w_min, w_max] → take the most conservative weight in each interval (U13 slides 6-12); weights must be bounded by a
  B (U13 slide 4). Theorem: (ε, δ)-PAC with respect to Q (U13 slide 13). Exact intervals can be had under label
  shift; under covariate shift intervals "need to use heuristics" (U13 slide 16).

**3.2 Drift, unknown, with fixed weights.** Calibration points from different distributions P_i; fixed weights
w_i ∈ [0, 1]; normalised w̃_i = w_i / (w_1 + ... + w_n + 1); weighted quantile. Then coverage ≥ 1 − α − 2 Σ w̃_i ε_i,
ε_i the total-variation distance between point i's distribution and the test point's. (G pp. 21-22, Theorem 4)
- Can: lose nothing when there is no shift, whatever the weights (ε_i = 0). Can shrink the loss by down-weighting the
  points that differ most.
- Cannot: give a number in practice: "The ε_i are never known exactly in advance" (G p. 22); in the worked weather
  example "we cannot get a formal coverage bound" (G p. 25). The weights are a heuristic: a window of the last K, or
  a decay 0.99^(n−i+1) (G p. 22).
- **Cost:** the effective sample size n_eff = (Σ w_i)² / Σ w_i² sets the spread; "the variance of the weighted
  conformal procedure can explode when n_eff is small" (G p. 22). **Counterexample for us:** five recent tasks of one
  repository at weight 20 beside 2,000 older points at weight 1 do not behave like 2,005 points; n_eff tells how many
  they behave like.
- The schedule w_1..w_n is given before the scores ("some weight schedule", G p. 21); a weight chosen by looking at
  the calibration scores is outside the theorem (entry 4.4 has the same condition for a risk).

## 4. Conformal risk control, exact conditions (from the paper)

**4.1 The theorem's four conditions.** The losses are random functions L_i(λ) of λ, i = 1..n+1, *exchangeable*;
each is non-increasing in λ, right-continuous, bounded above by B, and **L_i(λ_max) ≤ α almost surely**, λ_max being
the largest λ on the grid (the most conservative set). λ̂ = inf{λ : n/(n+1) R̂_n(λ) + B/(n+1) ≤ α}; if no λ
qualifies, λ̂ = λ_max. Then E[L_{n+1}(λ̂)] ≤ α. (CRC p. 3, Theorem 1 and eq. 4; proof p. 3)
- Can: follow from one argument: the oracle λ̂′ computed with all n+1 losses is a symmetric function of them, so the
  test loss at λ̂′ averages to R_{n+1}(λ̂′) ≤ α; λ̂ ≥ λ̂′ because the unseen loss is at most B. (CRC p. 3)
- Cannot: hold when the most conservative set still loses more than α for some example. **Counterexample for us:** if
  a needed span is outside the shortlist, no λ sends it; that question's miss share at λ_max is above 0 and can be 1.
  The condition L_i(λ_max) ≤ α fails, the proof's oracle may not exist, and the bound is no longer a theorem; the
  code still returns λ_max or some λ̂. (CRC p. 3, condition 5; see section 9, point 2)
- Cannot: keep its meaning if the loss is not bounded by the B used in the formula. The miss share is bounded by 1,
  so B = 1; a weighted loss (entry 4.3) is bounded by B · max w, and that is the B the formula needs.

**4.2 Tight, but only to O(1/n), and only without jumps.** If the L_i are i.i.d., non-negative and have a jump at any
fixed λ with probability 0, then E[L_{n+1}(λ̂)] ≥ α − 2B/(n+1). (CRC p. 4, Theorem 2)
- Can: show the procedure is not wasteful when n is large. Can serve as a test: in simulation with continuous scores
  the mean miss share over many splits lies in [α − 2/(n+1), α]; outside it, the implementation is wrong (the same
  logic as entry 1.4, here for risk; CRC pp. 5-9 report risk over 1,000 random splits for each example).
- Cannot: be expected with very few calibration units: with n = 20 the window is [α − 0.095, α]; the term B/(n+1) =
  0.048 alone eats most of an α of 0.1.

**4.3 Not monotone means no control.** For any ε there is a non-monotone loss with E[L_{n+1}(λ̂)] ≥ B − ε.
(CRC pp. 4-5, Proposition 1, proof p. 17) "Monotonizing" each loss, L̃_i(λ) = sup over λ′ ≥ λ of L_i(λ′), restores the
guarantee for the monotonized loss (Corollary 1), useful only when the loss is near-monotone.
- **Counterexample for us:** if the set at a larger λ is not a superset of the set at a smaller λ, the miss share is
  not monotone. That happens when the cut moves something other than one common shift (for example, if the per-span
  thresholds t/(t+C) are recomputed with a C that changes with λ, or when λ changes which spans the second pass reads,
  so that pass-2 logits differ at different λ). The theorem needs nested sets: C_λ1 ⊆ C_λ2 for λ1 ≤ λ2 for every
  input (CRC p. 5: "any nested family of sets will work").

**4.4 A shift with a known weight.** Goal: the risk under P_test with calibration from P_train. If w(x, y) =
dP_test/dP_train is known and bounded, run the procedure on w(X, Y) · L (CRC p. 10, eqs. 9-10). Under covariate shift
(same Y | X) with known w(x): λ̂(x) = inf{λ : (Σ_i w(X_i) L_i(λ) + w(x) B) / (Σ_i w(X_i) + w(x)) ≤ α}, then
E[L_{n+1}(λ̂(X_{n+1}))] ≤ α (CRC p. 10, Proposition 2; proof p. 18 via Lemma 3 of the covariate-shift paper).
- Can: carry the weighted conformal method from coverage to any monotone risk. The test point's own weight w(x)
  appears in the denominator and with B in the numerator; dropping it is not the same procedure.
- Cannot: use an estimated w with a proven guarantee: "We leave the full investigation of weighted conformal risk
  control with an estimated covariate shift for future research." (CRC p. 10) The course has a route for *coverage*
  in the PAC form: bound the weights in intervals with high probability (Hoeffding on the confusion matrix and the
  new-domain output shares, carried through w = C⁻¹q by interval arithmetic) and pay δ twice: an (ε, 2δ)-PAC set
  (U13 slides 17-28). It is exact only under label shift; for covariate shift the intervals are heuristic (U13
  slide 16). It is stated for coverage, not for a risk such as the miss share.
- Cannot: help when Y | X changes (a different repository's coding habits change which spans are needed for the same
  question features): that is not covariate shift.

**4.5 Unweighted control under an arbitrary shift degrades by a total-variation sum.** E[L_{n+1}(λ̂)] ≤ α + B Σ_i
TV(Z_i, Z_{n+1}). (CRC pp. 10-11, Proposition 3)
- Can: say that a small shift costs a little.
- Cannot: be computed (TV distances unknown), and the sum is over all n points, so it is vacuous unless the shift is
  tiny per point. **No weighted drift theorem for risk is in either source.** The time-weighted form of G 4.6
  (fixed weights favouring recent data) is proved there for coverage only (G Theorem 4); CRC 4.1 covers a known
  likelihood ratio and this unweighted TV bound. The design's "recent same-repository tasks weighted higher" for the
  miss share (PD 328-329) therefore rests on no theorem in the material read; PD 342 already marks it "assumption".
  (See section 9, point 4.)
- What can be checked instead of computed: whether a shift is there at all. The course's classifier two-sample test
  trains a discriminator between calibration inputs and new inputs and declares a shift when its held-out accuracy
  is at least 1/2 + ε, ε set from the Binomial(n, 1/2) tail so that a false alarm has chance at most α (U4 slides
  42-47). Can: tell, with a stated false-alarm rate, that a new repository's questions differ from the calibration
  set. Cannot: say how large the effect on the miss share is; low accuracy means a small shift only "assuming
  sufficient capacity" (U4 slide 44). The course's bound for evaluation under covariate shift,
  E_Q[ℓ] ≤ E_P[ℓ] + K · W(P(x), Q(x)), needs a loss Lipschitz in x with constant K and a Wasserstein estimate from a
  Lipschitz-bounded discriminator (U4 slides 30-41): an extra assumption about the loss that the miss share (a step
  function of the cut) does not obviously meet.

**4.6 Several risks at once, and a quantile instead of a mean.** For a family of losses L(λ; γ), each with its own
level α(γ), take λ̂ = sup over γ of λ̂_γ (the most conservative of the separate cuts); every risk is then controlled
(CRC p. 11, Proposition 5). For the β-quantile of the loss rather than its mean: control the indicator 1{L_i(λ) > α}
at level 1−β (CRC p. 11, Proposition 4).
- Can: control the miss share per kind of question with one shared λ (γ = kind), or bound the chance that a question
  misses more than a set share (the quantile form).
- Cannot: give each kind its own λ under Proposition 5; per-kind λ needs the procedure run per kind, with that kind's
  n (as G 4.1 does for coverage, entry 1.3).

**4.7 Two stages, and a level chosen after seeing the data (from the course).** For retrieval followed by an answer
model, the course composes the two: a set for the retrieval step at error ε_retrieval and one for the answer step at
ε_QA, the whole covering with error ε = ε_retrieval + ε_QA (a union bound), the split between them chosen on a
separate optimisation set to make the final sets small (U13 slides 32-36). For a level chosen after looking, the
course's "uniformly valid" form bounds the whole empirical CDF at once (the DKW inequality, sup |F̂ − F| ≤
√(log(2/δ)/2n)) and so holds "for all ε" together with probability ≥ 1 − δ (U13 slides 58-61).
- Can: give the shortlist's own misses a budget of their own: the first stage at ε₁, the reader's cut at ε₂, the
  total at most ε₁ + ε₂; this is one answer to the L(λ_max) ≤ α condition of entry 4.1 (section 9, point 2).
- Can: let α be read off the calibration data afterwards (as PD 328 does) without losing the guarantee, in the
  uniform form, at the price of a wider margin (√(log(2/δ)/2n) in place of about 1/n).
- Cannot (in the material): either form for a *risk*. Both are taught for coverage in the PAC form; the miss share
  of a set of spans is not covered by them as taught. The choice of ε₁ and ε₂ on held-out data is the course's;
  "optimise them by Bayesian optimisation" (U13 slide 36) is a search on a separate split, not a rule.

## 6. Calibrated probabilities: what the word means and how it is measured

**6.1 Definition.** A binary scorer is calibrated if P(Y = + | f(X) = s) = s for every s: among all spans given 0.3,
three in ten are needed. It is a property of a long run of forecasts, never of one (CS pp. 3-6, the Met Office quote
and the definition on p. 6).
- Can: make a threshold mean something: with calibrated p the Bayes-optimal cut for a false-positive cost share
  c = C(+|−) / (C(+|−) + C(−|+)) is p ≥ c; if costs or class ratios change, the threshold moves by formula, with no
  refit (CS p. 6: false positives four times as costly as false negatives gives a threshold of 0.8). That is the base
  of C28 (entry 8).
- Cannot: be had from a poorly calibrated scorer by a default threshold: "for a poorly calibrated classifier the
  optimal thresholds cannot be obtained without optimisation" (CS p. 2).
- Cannot: say anything about ranking (refinement). **Counterexample:** a scorer that always outputs the base rate is
  perfectly calibrated and useless; ECE is 0 for it (CS p. 20; p. 23 for the multiclass case). The course gives the
  same pair: a model right every time that always says 20 % or 80 % is miscalibrated; a model that guesses at random
  and always says 50 % is perfectly calibrated (U11 slide 19).
- Why the course wants it: "If making decisions purely based on p̂(x), you can act as if p̂(x) is the true
  probability", because among all x with p̂(x) = p exactly a share p are positive, so the expected payoff is the one
  planned (U12 slide 8). That is the step from 6.1 to the cost rule of section 8, and it holds only for decisions
  that depend on x through p̂ alone. Its stated limit: for structured outputs, "probabilities of different portions
  of the output can be highly correlated" (U12 slide 9); spans of one question are such portions.

**6.2 Proper scoring rules and their two parts.** Log-loss and the Brier score are strictly proper: their expectation
is minimised only by the true probabilities. Expected loss = calibration loss (divergence between the score and the
true share among inputs with that score) + refinement loss (loss from giving equal scores to different classes).
(CS pp. 11-14)
- Can: tell whether a recalibration helped without bins: a map fitted on calibration data that lowers held-out
  log-loss lowered the calibration part (the refinement part is unchanged by any strictly increasing map of the score).
- Cannot: be gamed, which is why the survey's closing advice is to train with a proper rule and evaluate with one
  next to ECE (CS pp. 24, 47-48).
- Log-loss "can be dominated by cases where the true class is predicted with low probability" (CS p. 12): one needed
  span scored near 0 dominates the mean.

**6.3 The reliability diagram and ECE.** Bin the scores; per bin plot the mean score against the observed share;
binary ECE = Σ_m (|B_m|/N) |ȳ(B_m) − s̄(B_m)|; MCE = the largest gap. (CS pp. 15-20, Definitions 1-2)
- Can: show where the scorer is over- or under-confident.
- Cannot: be read without its bins: equal-width or equal-count bins and their number change the value; "there is no
  standard method to decide which type of binning ... or what number of bins to use" (CS p. 48). **Counterexample:**
  placing a bin's marker at the bin centre rather than at its mean score shows a calibrated scorer as off by up to
  half a bin and an uncalibrated one as calibrated (CS p. 17, figure 6).
- MCE is ruled by bins with few points (one instance can set it) (CS p. 20).
- ECE is a sample estimate (the survey calls it "estimated", not "expected", CS p. 19); a hypothesis test against "the
  scorer is calibrated" is done by resampling labels from the predicted probabilities and comparing (CS p. 46,
  Algorithm 1), or by the Hosmer-Lemeshow test, which needs samples over about 400 (CS pp. 44-45).

## 7. Calibration maps: Platt (logistic), temperature, and their limits

**7.1 Logistic (Platt) calibration.** c(s) = 1 / (1 + exp(−w s − b)) on a real score s (a logit), two parameters,
fitted by log-loss (logistic regression) on held-out data. (CS pp. 8, 32, eqs. 8-9) The design's
p = sigmoid((z − b − λ)/T) is this map with w = 1/T and intercept −(b + λ)/T.
- Can: fix under-confidence (scores bunched near the middle): the sigmoid pulls them out (CS p. 7, figure 3a; p. 32).
  It is convex to fit and fast (CS p. 32).
- Can: be derived from "within each class the uncalibrated scores are normally distributed with the same variance"
  (CS p. 9): that is the assumption the map carries.
- Cannot: produce an inverse-sigmoid map. **Counterexample:** an over-confident scorer needs probabilities pushed
  toward the middle; the logistic fit is poor and "using this logistic curve as a calibration map is likely to make
  matters worse" (CS p. 9; figure 15, p. 33). Applying logistic calibration to an already calibrated scorer
  decalibrates it unless the fit lands on the identity (CS p. 9).
- Beta calibration (three parameters, on ln s and ln(1−s)) includes the identity and inverse sigmoids (CS pp. 9,
  33-35); it needs scores in (0, 1), not raw logits.

**7.2 Temperature scaling.** One parameter t for all classes: softmax(z/t), fitted by log-loss on held-out data;
t = 1 is the plain softmax (CS pp. 36-37, eqs. 12-13). Vector scaling adds a scale and an intercept per class; matrix
scaling a full linear layer (CS pp. 37-39).
- Can: avoid overfitting a small calibration set with one parameter (CS p. 37). Does not change the order of scores
  (a positive scale is monotone), so ranking measures are untouched.
- Cannot: fix a miscalibration that differs by region or by class. **Counterexample:** on the survey's three-class
  MLP it improves one score region and "makes things worse elsewhere", because "Temperature scaling applies the same
  calibration map to all three classes despite them having different class-wise reliability diagrams" (CS p. 36,
  figure 17). For us the classes are our kinds of question: one T for all kinds has this limit; a T and b per kind
  (the design's choice, PD 321) is the vector-scaling idea and pays for it with each kind's smaller sample.
- Temperature alone (no intercept) cannot move the point where p = 0.5; a base-rate difference needs the intercept b.
- The course's account (U11 slides 37-44): recalibration is a one-dimensional map q = φ(p̂) fitted on held-out data,
  which "works well since φ is a 1D transformation"; histogram binning sets each bin to its calibration accuracy
  (empirical ECE zero on the calibration set, so the held-out ECE is the one to read; U11 slides 38-40); isotonic
  regression chooses bin edges and values jointly under a monotone constraint (U11 slide 41); temperature "only fits
  a single parameter", chosen to minimise NLL, by grid search if need be, and "works best when ordering of
  probabilities is good" (U11 slides 42-43). Binning needs classes × bins parameters; temperature calibrates all
  classes at once (U11 slide 44). Can: be fitted from a few hundred points. Cannot: repair a bad ordering: no
  monotone map changes which span ranks above which.

**7.3 Fitting the map without fooling oneself.** The map is fitted on data the model did not train on; with small
data Platt's own scheme is cross-fitting: three folds, model on two, map on the third, average the three pairs at use
(CS p. 25). Calibration maps "do not improve robustness against out-of-distribution inputs" (CS p. 48, open
problem); the survey's scope excludes distribution shift other than class prior or cost change (CS p. 3).
- Cannot: transfer to a new repository by itself: if the share of needed spans among shortlisted spans differs by
  repository (a prior change), CS p. 6 gives the threshold shift for a known prior ratio r′/r. **Correction from the
  course:** an unknown prior change can be estimated without labels if it is a *label shift* (p(x | y) the same,
  only p(y) moves): with the calibration confusion matrix C_ij = P(f(x) = i, y = j) and the new domain's output
  shares q_i = P_Q(f(x) = i), q = C w, so w = C⁻¹ q (U3 slides 30-55). Can: give the new repository's prior ratio
  from its unlabelled shortlists. Cannot: hold if what a needed span looks like also changes between repositories
  (then p(x | y) moves and it is not label shift); C must be invertible and well estimated (U13 slides 17-23 put
  Hoeffding intervals on it). Which assumption, label shift or covariate shift, fits a new repository is open; the
  material shows each, not which holds.
- Calibration under covariate shift, from the course: minimise the importance-weighted NLL to fit the temperature,
  or the importance-weighted calibration error for binning, with weights from unlabelled new inputs (U11 slides
  48-55, after Park et al., AISTATS 2020). Can: aim the map at the new domain. Cannot: escape the limits of entry 3.1
  (support, large weights); the weights must be estimated (U4 slides 8-22).
- Isotonic calibration (non-parametric, minimises the Brier score) can fit any monotone map but gives flat steps,
  ties (more grouping loss), and 0 or 1 at the ends, which log-loss and a cost rule must clip (CS pp. 30-32).

## 5. Learn then Test: a different guarantee, for risks that are not monotone

**5.1 LTT.** For each λ on a grid, test the null "R(λ) > α" with a valid p-value (Hoeffding exp(−2n(α − R̂)²₊), or
the stronger Hoeffding-Bentkus), and keep the λ rejected by a family-wise error procedure (Bonferroni; fixed-sequence
testing in an order fixed before the data when the risk is near-monotone). Guarantee: with probability ≥ 1−δ over the
calibration set, R(λ̂) ≤ α. (G appendix A, pp. 39-45, Theorem A.1)
- Can: control any risk, several risks at once, and a λ of several coordinates (G appendix B.2, pp. 46-48: two
  thresholds, two risks, union null with p = max(p1, p2)).
- Differs from CRC: "(α, δ)", "high-probability" over the calibration draw, not in expectation (G p. 40). Whoever
  needs "with probability 1−δ this calibration set gives a safe cut" needs LTT; CRC gives only the average over draws.
- Cannot: test many λ at level δ each. **Counterexample:** |Λ| true nulls each tested at δ give a family-wise error of
  1 − (1−δ)^|Λ|, near 1 on a fine grid (G p. 44).

## 8. The cost rule (from [B] section 1.5, pp. 38-48, with [CS] p. 6)

**8.1 Inference, then decision.** Bishop splits the job in two: inference learns p(C_k | x); the decision stage turns
it into an action, and "the decision stage is generally very simple, even trivial, once we have solved the inference
problem" (B p. 38). With a loss matrix L_kj (row k the true class, column j the action taken; B p. 41, figure 1.25:
a missed cancer costs 1,000, a false alarm 1), the rule that minimises the expected loss
E[L] = Σ_k Σ_j ∫_{R_j} L_kj p(x, C_k) dx (B eq. 1.80) assigns each x to the action j that minimises
Σ_k L_kj p(C_k | x) (B eq. 1.81, p. 42). The columns need not be classes: any finite set of actions works, one column
each. Minimising the misclassification rate is the special case L = 1 − identity, which gives "the largest
posterior" (B pp. 39-40).
- Can: give the cut for C28 with no tuning. Two rows (span needed, not needed), one column per action. With two
  actions (send the body, send nothing) and costs t (body, either row), C + t (nothing, needed), 0 (nothing, not
  needed), (1.81) gives send when t ≤ p (C + t), i.e. p ≥ t/(t + C): PD 330's rule. [CS] p. 6 gives the same cut in
  its two-class form.
- Can: be revised when the costs change, with no retraining, if the model outputs posteriors: "we can trivially
  revise the minimum risk decision criterion by modifying (1.81)" (B pp. 44-45). A different C per repository or per
  kind moves the cut by formula.
- Cannot: give the minimum expected loss from a p that is not the posterior. (1.81) is exact only for the true
  p(C_k | x); with a miscalibrated p the cut is in the wrong place by the miscalibration (entries 6.1, 7.2). Bishop's
  approach (c), a discriminant that maps x straight to a decision, has no posterior and "any change to the loss
  matrix would require that we return to the training data" (B pp. 43-45). **Counterexample:** a reader trained to
  output send / not send at one C must be retrained when C is measured again; a reader that outputs a calibrated p
  needs only the new cut.

**8.2 Three actions: one loss matrix, one argmin.** The reject option (B pp. 42, 45, figure 1.26) is a third action
taken where the posteriors are close; with a loss matrix "we can easily extend the reject criterion to minimize the
expected loss ... taking account of the loss incurred when a reject decision is made" (B p. 42). The pointer of C28
is such a third column: a cheap action for the uncertain middle. For a span with probability p of being needed, put
the costs in one matrix:

| action | span needed | span not needed | expected cost |
|---|---|---|---|
| body | t | t | t |
| pointer | s + r | s | s + p r |
| nothing | C + t (the design's "C + t later") | 0 | p (C + t) |

(1.81) takes the action with the smallest expected cost among the three. Pairwise, pointer beats nothing when
p ≥ s / (C + t − r), body beats nothing when p ≥ t / (t + C), body beats pointer when p ≥ (t − s) / r.
- Can: decide all three actions from one p and four measured costs, and move all cuts together when a cost moves.
- **Two checks against the design (C28; not repaired here, they are the specification's to settle):**
  1. *Sequential rules are not the argmin.* PD 322-323 sends the body if p ≥ t/(t + C), "a pointer ... if
     p ≥ s/(C − r) and the body rule fails; else nothing". (1.81) also compares body with pointer. **Counterexample:**
     t = 3,000, C = 1,900, s = 30, and an exact read that costs the body (r = t; r has no value in the design, so this
     is an assumption for the example), p = 0.7. The body rule holds (0.7 ≥ 3,000/4,900 = 0.61), so the design sends
     the body: expected cost 3,000. The pointer's expected cost is 30 + 0.7 × 3,000 = 2,130; nothing's is
     0.7 × 4,900 = 3,430. Minimum expected loss sends the pointer. With r = t, the pointer wins over the body for every
     p < (t − s)/t, which for large spans is nearly every p.
  2. *One matrix or two.* The design's pointer cut s/(C − r) is what (1.81) gives if "nothing, needed" costs C; its
     body cut t/(t + C) is what it gives if that cell costs C + t. One matrix has one entry in that cell. Which is the
     true cost of a missed span (is the body read after the search counted in C or added to it?) is a fact to measure,
     and then both cuts follow from the same cell.
- Cannot: say which costs belong in the cells; r and s have no values (INVENTORY C28). The matrix only makes the
  rule consistent once they are measured.

**8.3 Mean or median of C.** The decision minimises an *expected* loss (B eq. 1.80): an average over the joint
distribution. If the cost of a miss varies from case to case, the cell that enters (1.81) is its expectation given
what is known about the case, i.e. a (conditional) mean. The median minimises a different thing: it is the estimate
that minimises the expected *absolute* error of a point estimate of C (B p. 48: the Minkowski loss with q = 1 gives
the conditional median; q = 2 the conditional mean). So:
- What the material settles: the cut that minimises expected tokens uses E[C | what is known about the span], not the
  median. PD's count (PD 528: median 1,908, mean 10,205) makes the difference large: with t = 3,000 the cut
  t/(t + C) is 0.61 with the median and 0.23 with the mean.
- What it leaves open (the design's to state): whether the objective is expected tokens. The mechanisms on each side:
  the mean is the objective's own quantity but, with a heavy tail (75th percentile 6,337, mean five times the median),
  its estimate from 124 tasks has a large spread and a few very long searches set it; the median is stable but
  optimises a different objective (closer to the typical task than to the total). A trimmed or conditional mean (C
  per kind of question, per file size) is a third form, closer to the "given x" of (1.81). Not chosen here.
- Cannot: make one constant C right per span. (1.81) has the loss given x; a C that is the same for a 60-token helper
  and a 3,000-token class assumes the cost of missing them is the same. PD 317 makes this point for the sending side
  (t per span); the rule uses one C for the missing side, which is untested.

**8.4 Priors that differ between calibration and use.** If the share of needed spans differs (a balanced training
set, or another repository), the posteriors are corrected by dividing by the training class fractions, multiplying by
the target's and normalising (B p. 45, "Compensating for class priors"). [CS] p. 6 gives the same as a threshold
shift for a prior ratio.
- Can: correct a known change of base rate without refitting.
- Cannot: correct an unknown one, nor a change in p(x | C_k) (what needed spans look like); and it needs posteriors,
  not a discriminant (B p. 45).

**8.5 The cost rule and the conformal shift together.** (1.81) puts the cut where expected cost is least *given a
calibrated p*; CRC's λ (entries 2.1, 4.1) moves every cut by one shift until the miss share is at most α. The two
answer different questions (least expected tokens; a bound on the average miss share), and the shift moves the cut
away from the least-cost point whenever the bound binds. Neither source teaches how to combine them (a constrained
minimisation: least expected tokens subject to miss share ≤ α). The design's "α is the miss share the cost rule gives
on the calibration repositories" (PD 328) ties them by definition, which makes α a function of the same data
(section 9, point 3). Open; not chosen here.

## MAPIE 1.6.0: what its risk-control classes take and assume (for ORCH section 4)

Read in full: the API page (https://mapie.readthedocs.io/en/v1.6.0/api/risk-control/, with the source shown on it),
the user guide's risk-control page and its theory page, and the prose of the two worked examples. Installed: nothing.

**The fact, in short.** The class whose loss has our form (`MultiLabelClassificationController`, risk "recall",
method "crc") takes **a fixed label matrix, one threshold on the probability shared by all labels, and no weights**,
and assumes **exchangeable** calibration and test points. It does not take, as documented: candidate sets that differ
per question, a threshold per item, or weights. Each in turn, with the page:

1. **Candidate sets that differ per question: no, not as documented.** `calibrate(X, y)` and `compute_risks(X, y)`
   take "y: NDArray of shape (n_samples, n_classes)", and `predict` returns "NDArray of shape (n_samples, n_classes,
   n_alpha)" (API page, MultiLabelClassificationController). Every question has the same columns. A shortlist of a
   different length per question fits only by padding to a common width; the source runs `self._check_all_labelled(y)`
   before computing risks, so a question with no needed span is refused (the check's own text is not on the page; its
   name is). A needed span outside the shortlist can only enter as a column the model scores, so the condition
   L(λ_max) ≤ α of entry 4.1 is ours to keep: the class does not check it.
2. **A threshold per item: no, one threshold for all labels.** The source shown: `y_pred = (y_pred_proba_array_repeat
   > self.predict_params).astype(int)`, and at prediction `y_pred_proba_array > self.best_predict_param`; the grid
   `predict_params` defaults to `np.arange(0, 1, 0.01)` (API page). So the set is {k : p_k > λ}, one λ on the
   probability scale, and a larger λ gives a *smaller* set (the reverse of [G]'s λ; the choice of λ̂ is made in
   `find_best_predict_param`, whose source is not on the page, so how the class handles the direction is not shown). Our rule, per-span cuts t/(t + C) moved together by one λ
   on the logit scale, is one threshold only after a change of score: send when (z − b)/T − logit(t/(t + C)) ≥ λ/T,
   so a score u = sigmoid((z − b)/T − logit(t/(t + C))) thresholded at one level gives the same nested sets. Passing u
   as `predict_function`'s output would make the class compute our sets. That is our reading of the code shown, not a
   documented use; the grid must cover the u range at the resolution needed, and the class's own checks on the input
   are not documented on the page.
3. **Weights: none.** The constructor, `compute_risks` and `calibrate` have no weight argument; `r_hat` is the plain
   mean of the per-question risks (`self._risks.mean(axis=0)` for precision; recall goes through `get_r_hat_plus`,
   whose source is not on the page). The weighted forms of entries 3.1, 3.2 and 4.4 (the test point's own weight in the
   denominator, with B) are not there. **Counterexample:** repeating a recent question's rows to weight it (the class
   concatenates batches of `compute_risks`) inflates n, so the term B/(n + 1) shrinks as if there were more
   independent questions, and the test point's weight term is missing: that is not the weighted procedure of CRC
   Proposition 2.
4. **What it assumes.** The class docstring: it "guarantees (under the hypothesis of exchangeability) that a risk is
   at least 1 - alpha"; for now "we consider the recall as risk" (API page). The theory page's table: CRC, "Type of
   control: Expectation", assumption "Exchangeable"; RCPS and LTT "Probability", "i.i.d."; "For multi-label
   classification: CRC, AA-CRC, and RCPS are used for recall control, while LTT is used for precision control"
   (content/risk-control/theory/). CRC there is stated as "Controls any monotone and bounded loss" with
   λ̂ = inf{λ : n/(n+1) R̂_n(λ) + B/(n+1) ≤ α}, the form of entry 4.1; RCPS needs nesting
   (λ1 < λ2 ⇒ T_λ1(x) ⊂ T_λ2(x)) and a loss that does not grow as the set grows (theory page 2.1).

**The other classes, for completeness.**
- `ConditionalExpectedRiskController` (AA-CRC, Blot et al. 2025) learns λ(x) per input from an embedding with a
  PyTorch head, so each question gets its own cut; risk "recall" or "miscoverage" or a custom `RiskLoss` that "must be
  monotone with respect to the prediction parameter"; its guarantee is "approximate conditional" under exchangeability
  (theory page 2.3, table). It needs PyTorch (`pip install mapie[conditional]`), and "the clipped predictor does not
  strictly retain that theoretical guarantee" when the parameter is bounded (API page). It has no weight argument
  either. This is a mechanism the design does not use (PD chooses one global λ); noted, not proposed.
- `BinaryClassificationController` (LTT, probability guarantee, i.i.d.) treats each sample as one binary decision and
  can take several thresholds as a multi-dimensional λ through a `predict_function(X, *params)` returning 0 or 1 (API
  page). With spans as samples, its recall is pooled over spans (a risk "defined by an occurrence and a condition"),
  not the mean per-question miss share of C29: a different loss, and spans of one question are not independent.

**What this means for the install decision (stated, not decided):** the CRC step itself is one line of arithmetic on
a matrix of per-question losses (entry 4.1); what the class adds is the grid search and checks for a fixed label
matrix without weights. The pieces C29 needs beyond that (per-question shortlists, per-span cuts, weights with the
test point's term, the λ_max check, n_eff) would be our code around it or instead of it. Whether that makes the
install worth 573,257 bytes is the orchestration's call.

## 9. What mb-CALIB must get right

Each point: the mistake that passes silently, the entry it rests on, and the check that shows it. Where the
material leaves the choice open, the mechanisms on each side are named and nothing is chosen.

1. **The direction of λ** (entry 2.1; U12 slides 22, 32). PD 327 takes "the smallest shift" with
   p = sigmoid((z − b − λ)/T); there a larger λ gives *smaller* sets, so the miss share rises with λ and "smallest"
   returns the grid's bottom: send everything, bound met, a number returned. MAPIE's own grid runs the same way as
   ours (a larger threshold, a smaller set; MAPIE section, item 2). Check: in simulation the chosen λ must move when
   α moves; assert the loss is non-increasing along the search direction on every calibration question.
2. **L(λ_max) ≤ α** (entry 4.1; composition, entry 4.7; MAPIE item 1). Needed spans outside the shortlist cannot be
   sent at any λ; a miss share counted against all needed spans breaks the theorem's condition. Check: report the
   miss share at λ_max per question. Open for the specification, with the mechanisms on each side: count only
   reachable spans (the theorem holds, but says nothing about the first stage's misses); count all (no theorem); or
   give the shortlist a miss budget of its own and add the two (entry 4.7: taught for coverage in the PAC form, not
   for a risk).
3. **Exchangeable units and data used twice** (entries 1.1, 1.2, 2.2, 3.2, 4.7). Questions inside a repository are
   not exchangeable with a new repository's questions; T, b fitted on the same calibration questions that set λ
   break the symmetry; α taken from "the miss share the cost rule gives on the calibration repositories" (PD 328) is
   computed from the same data. Check: a simulation with repository effects in which questions-as-units under-covers
   and repositories-as-units holds; T, b and α fitted on a split disjoint from λ's. Open: the unit (question: larger
   n, no theorem across repositories; repository: the theorem, n of a few dozen, B/(n + 1) large, entry 4.2), and
   whether α is fixed before the data (entry 1.1) or read off it under a uniform bound (entry 4.7, coverage only).
4. **The weights** (entries 3.1, 3.2, 4.4, 4.5; MAPIE item 3). The recent-task weighting for a risk has no theorem
   in the material; the test point's weight belongs in the denominator with B; n_eff falls fast; an estimated weight
   (U4 slides 8-22) is not the known weight of the theorems. MAPIE takes no weights, and repeating rows is not the
   weighted procedure. Check: report n_eff with every λ; a simulation with drift where the bound is checked, labelled
   an assumption; a classifier two-sample test between calibration and new questions (entry 4.5) to report whether a
   shift is there at all.
5. **Temperature per kind, and the base rate of a new repository** (entries 7.1, 7.2, 7.3). One T cannot fix
   kind-wise miscalibration; T without b cannot move the midpoint; no monotone map repairs a bad ordering; a map
   fitted on training repositories is optimistic. Check: per-kind reliability with a proper score on held-out
   repositories; recover a known T and b from simulated logits (ORCH's landing test) *and* a known per-kind pair.
   Open: how a new repository's base rate is handled (a known prior ratio, entry 7.3 and 8.4; label shift estimated
   by w = C⁻¹q, entry 7.3; importance-weighted NLL under covariate shift, entry 7.3); which shift assumption holds is
   not shown by the material.
6. **Nested sets** (entry 4.3; MAPIE theory page, RCPS nesting). Any λ-dependent change other than one common shift
   (pass 2 re-reading, C varying with λ) breaks monotonicity, and then CRC gives no control at all. Check: for every
   question, C_λ1 ⊆ C_λ2 on the grid.
7. **The simulation test itself** (entries 1.4, 4.2; U12 slide 22). "The miss share stays under its bound" is
   passed by a procedure that sends everything. Check: the mean over many random splits lies in [α − 2/(n + 1), α]
   with continuous scores, and set sizes and tokens sent are reported beside it.
8. **The three actions as one decision** (entries 8.1, 8.2). Sequential cuts (body rule, then pointer rule) are not
   the minimum expected cost: they never compare body with pointer, and the design's two cuts imply two different
   costs for a missed span. Check: compute the three expected costs per span and assert the action taken is their
   argmin; derive both cuts from one cost table. The costs r and s are to be measured, not set.
9. **C as mean or median** (entry 8.3). The rule that minimises expected tokens takes the (conditional) mean of C;
   the median is a different objective. Open for the specification: the objective, and with it mean, median,
   trimmed or per-kind C. Check whichever is chosen: report the cut it gives beside the cut of the other (0.61
   against 0.23 at t = 3,000 with PD 528's figures), so the reader sees what the choice moves.
10. **The cost rule and the bound together** (entry 8.5). The shift λ moves every cut off the least-cost point when
    the bound binds; the material teaches each step alone, not the combination. Check: report expected tokens at
    λ = 0 and at λ̂, so the price of the bound is visible.

Not covered by the material read: weighted drift for a risk; a risk bound with estimated likelihood ratios; λ chosen
per repository online (PD 329); a composed (two-stage) bound or a uniform bound for a risk rather than coverage; how
to combine least expected cost with a risk bound.

## Reading status

All sources in `C:/research-runs/learning-2026-12-02/ls2/src/`, read as text (`pdftotext -enc UTF-8`; the [M] pages
as text taken from their HTML).

- First run: [G], [CRC], [CS] in full.
- This run (the follow-on): [B] section 1.5, pp. 38-48, in full (section 8); the five [U] decks in full (lecture 11,
  12, 13, 3, 4), added where they teach what an entry rested on a paper for (entries 1.2, 2.1, 3.1, 4.4, 4.5, 4.7,
  6.1, 7.2, 7.3); [M] the risk-control API page, the user guide's risk-control page and its theory page in full,
  and the prose of the two worked examples (their code cells and the embedded scikit-learn reference text skimmed,
  not read line by line). No fetch was needed: every page used was among the downloads.
- Corrections made from this reading: entry 3.1 pointed to "entry 4.3" for the risk version, which is entry 4.4;
  entry 4.5 pointed to "section 9, point 6", which is point 4; entry 7.3 said an unknown prior change "is not
  covered", which the course corrects (label-shift estimation, U3 slides 30-55).
- Slides that are only pictures (no text to read): U11 slides 3, 4, 6, 10, 31, 33, 34, 45, 46; U12 slides 34, 36;
  U13 slides 14, 15, 38, 39, 42, 53, 54, 55, 62. They are result plots and examples; no mechanism above rests on
  them.
- Not read: the rest of [B] (outside the brief); the MAPIE source of `get_r_hat_plus`, `find_best_predict_param`
  and `_check_all_labelled` (not on the manual's pages; would need the package, which is not installed).
- Sections are numbered as written; 5 stands after 7 in the file.

DONE: 10 sources read in full ([G], [CRC], [CS], [B] section 1.5, the five [U] decks, the [M] risk-control pages
counted as one).

