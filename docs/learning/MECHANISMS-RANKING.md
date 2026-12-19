# What each ranking step can and cannot do: boosted-tree ranking, ranking losses with sampled and weighted wrong answers, cross-fitting

Compiled 2026-12-02 by learning sprint LS1 (stage P2 of `research-tree/build/MODEL-BUILD-ORCH.md`) from teaching material
it read itself. The lens is the owner's (CLAUDE.md rule 9): only what a mechanism can and cannot do, with the
counterexample that shows the limit, and the source's page or slide. No leaderboard figures, no "X beat Y". This file
holds no choice for our designs; where the material leaves one of our choices open it says so and gives the mechanisms
on each side. The units it serves: mb-MERGE (C17, C18, C20), the first stage and trees arm of mb-GCOL (C32, C34), the
losses of mb-GMODEL (C35 to C43, with C33).

## Sources

Downloaded 2026-12-02 into `C:/research-runs/learning-2026-12-02/ls1/` (outside the repository) with
`curl --ssl-no-revoke`, text taken with `pdftotext -layout`; HTML and reStructuredText read as text. Short names are
used below. Why the scope fits: the task has three parts (A: ranking with boosted trees and query groups; B: ranking
losses with sampled and weighted wrong answers; C: cross-fitting). No single teaching text covers all three; the set
below is chosen so that each part is covered whole by at least one teaching source, with a library manual for the
mechanics of the two named libraries. Part A is covered whole by **B** with **T** and **L**; part B by **R** with
**L**, **H** and **TF**; part C by **OX** with **AH** and **SK**.

| short | source | URL | bytes | pages | read | scope |
|---|---|---|---|---|---|---|
| **B** | Burges, "From RankNet to LambdaRank to LambdaMART: An Overview", Microsoft Research tech report MSR-TR-2010-82 (a self-contained tutorial overview) | https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/MSR-TR-2010-82.pdf | 164,244 | 19 | in full | part A whole: pairwise cost, lambdas, the swap-weighted gradient, MART, Newton leaf values, LambdaMART's algorithm, query-level computation |
| **T** | Tunys (Czech Technical University), "LambdaMART Demystified", lecture deck hosted by the Northeastern IR course | https://khoury.northeastern.edu/home/vip/teach/IRcourse/6_ML/slides/Lecture-8-1-LambdaMart-Demystified.pdf | 666,328 | 43 | in full | part A: gradient boosting of trees step by step, then LambdaMART, what the lambdas optimise |
| **L** | Tie-Yan Liu, "Learning to Rank for Information Retrieval", WWW 2009 tutorial deck, hosted by the Northeastern IR course | https://khoury.northeastern.edu/home/vip/teach/IRcourse/6_ML/slides/T7A-LEARNING%20TO%20RANK%20TUTORIAL.pdf | 2,759,490 | 67 | in full | parts A and B: pointwise, pairwise and listwise families, their losses and failure modes, query-level normalisation, theory of surrogate losses |
| **H** | Hager (University of Amsterdam), "Supervised learning to rank" tutorial deck, 2023 | https://philipphager.github.io/assets/slides/2023-supervised-ltr-tutorial.pdf | 1,202,766 | 76 | in full | parts A and B: the three families in present form, softmax cross-entropy, LambdaRank and LambdaLoss, what each loss bounds |
| **R** | Rendle, "Item Recommendation from Implicit Feedback" (a tutorial chapter, arXiv 2101.08769) | https://arxiv.org/pdf/2101.08769 | 310,214 | 28 | in full | part B whole: pointwise, pairwise and softmax losses over many wrong items, sampled negatives, importance weights and their bias |
| **TF** | TensorFlow, "Candidate Sampling Algorithms Reference" (library reference note) | https://www.tensorflow.org/extras/candidate_sampling.pdf | 218,270 | 9 | in full | part B: sampled softmax, negative sampling, NCE, the log Q correction, removing accidental hits |
| **XG** | XGBoost manual, tutorial "Learning to Rank" (source file of the docs, master) | https://raw.githubusercontent.com/dmlc/xgboost/master/doc/tutorials/learning_to_rank.rst | 20,154 | 1 file | query groups, objectives, pair construction, cross-validation (not the click-data part) | part A mechanics: query groups, pair construction, truncation, position bias, cross-validation by group |
| **LG** | LightGBM manual, `Parameters.rst` at tag v4.6.0 (the newest tag fetched; the design names 4.7.0) | https://raw.githubusercontent.com/microsoft/LightGBM/v4.6.0/docs/Parameters.rst | 81,107 | 1 file | the lambdarank objective and its parameters, query data, init_score, bagging_by_query, the ranking metric parameters (the other blocks, including weights, were not read) | part A mechanics for the library the design names |
| **OX** | Oxford, APTS course notes, chapter 20 "Double Machine Learning" (Evans) | https://www.stats.ox.ac.uk/~evans/APTS/double-machine-learning.html | 39,584 | 1 page | in full | part C: why a stage must not be fitted and used on the same data, sample splitting, cross-fitting |
| **AH** | Ahrens, Chernozhukov, Hansen, Kozbur, Schaffer, Wiemann, "An Introduction to Double/Debiased Machine Learning" (arXiv 2504.08324, an introduction written for teaching) | https://arxiv.org/pdf/2504.08324 | 1,083,184 | 60 | in part (window limit): pp. 1-4, sections 2.2-2.3 (own-observation bias, cross-fitting, remarks 1-2), fold count and repetition (section 6), the clustered example (section 5) | part C whole: own-observation overfitting bias, cross-fitting, folds, repeated splits, clustered and dependent data |
| **SK** | scikit-learn manual, `cross_validation.rst` and the stacking section of `ensemble.rst` (main) | https://raw.githubusercontent.com/scikit-learn/scikit-learn/main/doc/modules/cross_validation.rst ; .../ensemble.rst | 42,081 ; 74,753 | 2 files | the passages on cross_val_predict, grouped data and stacking | part C mechanics: out-of-fold predictions for a later stage, group folds, time-series splits |

Tried and not kept: the University of Virginia CS 4780 learning-to-rank deck (the server answered 403); the Stanford
CS276 lecture 15 deck (connection reset); The Elements of Statistical Learning, section 8.8 on stacking (both of the
authors' hosts refused the connection).

---

## 1. Ranking with boosted trees: RankNet, LambdaRank, MART, LambdaMART

**1.1 The pairwise cost works inside a query group.** "The training data is partitioned by query." For one query,
every pair of items with different labels is scored by the same model; the probability that i is above j is a sigmoid
of the score difference, sigma(s_i - s_j), and the cost is the cross entropy against the known order:
C = log(1 + exp(-sigma (s_i - s_j))) when i should be above j. (B section 2, pp. 2-3)
- Can: work from preferences alone, with no graded label, even inconsistent ones (a judge who says 1 > 2, 2 > 3,
  3 > 1). Keeps a margin: two items with different labels and equal scores still cost log 2 and are pushed apart.
  (B pp. 3-4)
- Cannot: learn anything from a query whose items all carry the same label: such a query has no pair, so no gradient.
  Pairs are never formed across queries: a score is only compared with scores of the same query.
- **Counterexample.** A question whose candidates are all wrong (no right file reached the shortlist) adds nothing to
  a pairwise or lambda fit; it still counts in an evaluation that averages over questions.

**1.2 Lambdas: the pair gradients summed per item.** The gradient of a pair factorises as lambda_ij times the
difference of the two items' score gradients; summing per item gives one number lambda_i per item (all pairs where it
is the better one, minus all where it is the worse one). Accumulating these per query before updating made training
"close to linear" in the number of items per query instead of "close to quadratic". (B section 2.1, pp. 4-5)
- Can: be read as forces: a direction (up or down) and a length per item, computed from all pairs it belongs to.
- Cannot: be computed for one item alone; it needs the whole query's items and current scores together, so a training
  set that drops part of a query's candidates changes every remaining item's lambda.

**1.3 The measures we care about give no gradient.** MRR, MAP, ERR and NDCG, "viewed as functions of the model
scores, ... are everywhere either discontinuous or flat". NDCG@T = DCG@T / maxDCG@T with
DCG@T = sum over the first T positions of (2^l_i - 1) / log(1 + i); T is the truncation level. A query with no
relevant item has maxDCG = 0 and its NDCG is undefined. (B section 3, p. 5)

**1.4 LambdaRank: write the gradient, not the cost.** RankNet optimises a smooth bound on the number of wrongly
ordered pairs. LambdaRank multiplies each pair's lambda by |Delta NDCG|, the change in the measure if the two items
swapped places with all others fixed, computed "after the urls have been sorted by their scores". To aim at another
measure (MRR, MAP), replace |Delta NDCG| by that measure's change. (B section 4.1, pp. 7-8)
- **Counterexample (B Fig. 1, p. 7).** Moving the top relevant item down three places and the bottom relevant item up
  five cuts the wrongly ordered pairs from thirteen to eleven, yet a measure that weights the top places gets worse.
  A pairwise count is not the measure; the swap weight is what ties the fit to the top of the list.
- Can: aim the fit at any rank measure whose swap change can be computed, including one truncated at T.
- Cannot: be shown to be the gradient of one fixed cost: for a given sort a cost exists (the RankNet cost times
  |Delta Z|), but it changes whenever the sort changes, because the lambdas are computed after the sort. That the
  result optimises NDCG is shown empirically, by a one-sided Monte Carlo test around the learned weights (necessary,
  not sufficient: a saddle point passes it). (B sections 4.2-4.3, pp. 9-11)

**1.5 MART: boosting is gradient descent in function space with least-squares trees.** The model is a weighted sum of
regression trees; each new tree is fitted, by least squares, to the gradients of the cost with respect to the current
scores at every training point; each leaf gets a value; a learning rate multiplies every leaf value. "Taking a step
that is smaller than the optimal step size ... acts as a form of regularization." The user chooses the number of trees,
the learning rate and the number of leaves, using training and validation sets. Whatever the task, the trees
themselves are least-squares regression trees. (B section 5, pp. 11-12)

**1.6 Leaf values by one Newton step.** The leaf value is the sum of first derivatives over the leaf's examples
divided by the sum of second derivatives. For logistic loss: gamma = sum y~_i / sum |y~_i| (2 - |y~_i|). The sigmoid's
scale sigma makes no difference: the step scales as 1/sigma and cancels. (B section 6, pp. 13-15)
- **Weights enter both sums.** For unbalanced classes the balanced loss divides each positive by n+ and each negative
  by n-; the Newton step then carries the weights in numerator and denominator, and "this is not the same as the
  previous Newton step with y~_i replaced by z~_i" (B section 6.1, p. 15). A weight applied only to the gradient is a
  different algorithm from a weighted loss.

**1.7 LambdaMART.** MART with the lambdas as the gradients and the Newton step
gamma = sum lambda / sum of |Delta Z_ij| rho_ij (1 - rho_ij) over the leaf. "Each tree models the lambda_i for the
entire dataset (not just for a single query)": splits and leaf values use all the data that falls to a node, so
LambdaMART "is able to choose splits and leaf values that may decrease the utility for some queries, as long as the
overall utility increases." (B section 7, pp. 16-17)
- Can: start from a base model: F_0(x_i) = BaseModel(x_i), the trees then add to those scores ("model adaptation").
  This is the mechanism for a score that is a baseline plus a learned correction in a trees model.
- Cannot: protect any one query: the sum over queries is what improves. A query with many differently labelled pairs
  contributes more lambda mass than one with few (each lambda is a sum over pairs).
- **Counterexample.** A repository with a hundred candidates per question and many right files contributes more pairs,
  hence more pull on every split, than a repository with one right file in a short list; unless weights say otherwise,
  the fit follows the large one.

**1.8 Combining rankers by training on their scores.** The best linear mix of two rankers for any measure can be found
exactly by sweeping the mixing weight (the measure changes only a finite number of times); "a similar goal" is reached
"by simply training a linear (or nonlinear) LambdaRank model using the previous model scores as inputs". (B section
7.1, p. 18)
- Cannot, as stated in the source: say where the earlier scores come from. If the earlier ranker scored its own
  training items, the later stage learns from scores better than any it will see on new data (section 6 below).

**1.9 The risk is an average over queries; the pair loss is a sum over pairs.** Learning to rank is written as
minimising R[f] = (1/Q) sum over queries of a loss on that query's ranking, the loss measuring the gap between the
model's order and the judgements (T slides 5-6). The pairwise loss inside it is a sum over the query's pairs
(T slide 7, slide 13).
- Cannot (by this form alone): give each query the same say. A query's share of the summed pair loss grows with its
  number of pairs (right items times wrong items with a different label), while the measure it is judged by gives it
  one share in 1/Q. Section 2.5 has the remedy named in the teaching material.

**1.10 The three steps of one LambdaMART round, as the deck lays them out** (T slides 19-23): (1) sort the query's
documents by the current model; (2) compute each pair's lambda = -|Delta Z_ij| / (1 + exp(f(x_i) - f(x_j))) and sum
per document; (3) fit a least-squares regression tree to the lambdas over all queries; (4) set each leaf by one Newton
step, sum of lambdas over sum of their derivatives; (5) add the tree times the shrinkage. Shrinkage below 1 is a
setting of its own (slides 28-31 show training at 1.0, 0.5, 0.1 and 0.01; these slides are plots without text).
- The order in which a pair is put into the lambda formula is not arbitrary: it "(silently) assumes" i is the more
  relevant one; with a sign S_ij in {+1, -1} the formula holds for any pair. (T slide 36)
- **The Newton denominator is approximate.** The second-derivative sum used in implementations equals the exact one
  only "if no two documents from the same query end up in the same leaf"; trees have few leaves (under ten) and
  queries many documents, so the gap "can be substantial (hypothesis)". Its effect: the step is shrunk, slower in the
  right direction, smaller in a wrong one. (T slides 37-41)
- LambdaMART weighs each wrong pair by how badly the model orders it (the margin term) and by how much the measure
  cares about that pair's order (|Delta Z|). (T slide 26)
- Pointwise and pairwise losses have been shown to bound 1 - NDCG from above (T slide 9, citing Chen et al. 2009).
  A bound is not equality: a fit can lower the bound without moving the measure.

---

## 2. The three families of ranking loss

**2.1 What a rank measure is.** "Query-level: every query contributes equally to the measure"; computed on the
documents of one query, bounded for each query, averaged over queries. "Position-based": top positions matter more;
"non-continuous and non-differentiable" in the scores. (L slide 17) The measures in the deck: P@k, AP and MAP; NDCG@k
with gain 2^l - 1 and discount 1/log(j + 1). (L slides 15-16)

**2.2 The pointwise family** (regression, classification, ordinal regression on single documents; L slides 31-38).
- Can: reuse every existing theory and algorithm (L slide 123).
- Cannot (L slide 39): (a) see which documents belong to the same query: "When the number of associated documents varies
  largely for different queries, the overall loss function will be dominated by those queries with a large number of
  documents"; (b) see positions: the loss "may unconsciously emphasize too much those unimportant documents". Its
  bound on 1 - NDCG exists but with constants "too large" to say much (L slides 78-79).
- **Counterexample (L slide 66).** Ground truth g(A)=6, g(B)=4, g(C)=3; f gives 3, 0, 1 (order A C B), h gives
  4, 6, 3 (order B A C). By squared distance and by cosine of the score vectors, h is closer to g; by pairs the two
  tie; by NDCG f is closer (it has the top item right). A score that is close pointwise can be worse as a ranking.

**2.3 The pairwise family** (document pairs with a preference; L slides 40-47). The losses differ only by the
function of the score difference: RankNet cross entropy (slide 43), fidelity (FRank, slide 44), exponential
(RankBoost, slide 45), hinge (Ranking SVM, slide 46).
- Can: predict relative order, "closer to the nature of ranking than predicting class label or relevance score"
  (slide 49).
- Cannot: (a) keep the grade of a pair: "category information has been lost: different pairs of labels are treated
  identically" (slide 47); (b) see positions (slide 123); (c) give queries equal weight: "the distribution of document
  pair number is more skewed than the distribution of document number" across queries (slide 49).
- **Remedy named: query-level normalisation.** IR-SVM divides each query's pairwise loss by its number of pairs (a
  query-level normaliser) so each query carries one share (slide 50). The query-level stability bound of the ranking
  SVM "is much looser than that for IRSVM" (slide 97). Removing one query and its documents is the unit of stability
  analysis (slide 95): the query, not the document, is the sample.

**2.4 The listwise family** (L slides 51-76). Two branches.
- Direct optimisation of the measure: soften it (SoftRank: scores as Gaussian random variables, expected NDCG, slides
  55-58), bound it (SVM-MAP: structural SVM with a slack per query that bounds 1 - AP, slides 59-62; the most violated
  constraint found by sorting and interleaving, O(m log m)), or boost on it (AdaRank: a distribution over queries
  re-weighted to emphasise the queries ranked badly, slide 63).
- Listwise losses on permutations (slides 67-75): the Luce (Plackett-Luce) model gives a permutation the probability
  prod_j phi(s_pi(j)) / sum_{k >= j} phi(s_pi(k)); with phi = exp it is invariant to adding a constant to every score.
  ListNet is the KL divergence between the permutation distributions of the truth and of the model, O(m * m!) in full,
  polynomial with a top-k Luce model, which loses information when k is small. ListMLE is the negative log likelihood
  of the true permutation, O(m). With graded labels or pairs, the truth is a set of equivalent permutations (slide 75).
- Can: take "all the documents associated with the same query as the learning instance", positions visible (slide 76).
- Cannot: escape complexity; "the use of the position information is insufficient" (slide 76).

**2.5 What the losses bound.** With weights per position, the pairwise losses of the ranking SVM, RankBoost and RankNet
are cost-sensitive surrogates that upper bound a "unified loss", hence 1 - NDCG; so does ListMLE with weights (L
slides 80-82, after Chen et al.). The deck's own caveats (slide 85): "Upper bounds may not mean too much"; "Directness
vs. Consistency": a surrogate can be as direct as wanted (SoftRank with small sigma) or never direct on some inputs
(SVM-MAP, slide 84). Generalisation is defined for the surrogate; whether its risk converges to the risk of the true
ranking loss is a separate question (consistency, slide 100).

**2.6 The query is the sample.** The query-level framework assumes queries are i.i.d.; pointwise analysis further
assumes documents i.i.d. within a query, pairwise analysis documents or pairs i.i.d. (L slides 91-94). "The
generalization ability in ranking can be understood as whether the ranking model learned from the training set can
have a good performance on new test queries" (slide 88). Analyses at document or pair level are "not consistent with
the evaluation in information retrieval" (slide 90).
- Consequence for any split or fold: the unit held out is the query with all its documents (section 6).

**2.7 Features may be other rankers' scores.** "Even if a feature is the output of an existing retrieval model, one
assumes that the parameter in the model is fixed, and only learns the optimal way of combining these features." (L
slide 22) This assumption is what fails when the earlier model was fitted on the same queries (section 6).

**2.8 How a benchmark chose its candidates.** LETOR kept the top 1000 documents per query returned by BM25 for one
corpus and all judged documents for another (L slide 105): the candidate set is itself the output of a first stage, and
the learned ranker can only reorder what that stage let through.

**2.9 A lower pointwise loss can be a worse ranking (H slides 12-14).** Labels 1, 0, 0, 0, 0. Scores 0.6, 0.5, 0.5,
0.5, 0.5: squared loss 1.16, MRR 1, nDCG 1. Scores 0.2, 0.2, 0.2, 0.2, 0.1: squared loss 0.97, MRR 0.2, nDCG 0.39.
The loss fell and the ranking collapsed. The same deck names what pointwise does give: "calibrated output scores", and
two solvable faults: class imbalance from few relevant documents, and the need to normalise features "since feature
distribution can differ greatly per query" (H slide 11).

**2.10 The pairwise form in one line and what it ignores** (H slides 15-18). L = sum over pairs with y_i > y_j of
phi(s_i - s_j); phi is hinge (ranking SVM), exponential (RankBoost) or logistic (RankNet). Implemented with target
probabilities in {0, 1}, "any differences in relevance labels is treated equally". Pairwise scores are "notoriously
uncalibrated (careful with downstream applications)" (H slide 31).

**2.11 LambdaRank written as a loss** (H slides 24-26). Split NDCG into a gain G_i = (2^y_i - 1)/maxDCG and a discount
D_i = log(1 + rank_i); the swap change is |Delta NDCG(i, j)| = |G_i - G_j| |1/D_i - 1/D_j|; the loss is
sum over y_i > y_j of |Delta NDCG(i, j)| log(1 + exp(-(s_i - s_j))). LambdaMART is this with boosted trees. Its
theory came late: it optimises a lower bound on nDCG, a special case of the LambdaLoss framework (H slide 26, citing
Wang et al. 2018).
- The swap weight is zero for two items with the same label (G_i = G_j): with binary labels only right-wrong pairs
  carry weight, and their weight depends on where each currently sits.

**2.12 Softmax as the top-one listwise loss** (H slides 27-29). Plackett-Luce picks the first item with probability
phi(s_i) / sum_j phi(s_j); with phi = exp this "becomes a softmax function". ListNet in practice computes only the
top-one permutation probabilities, which is a softmax cross entropy over the list. ListMLE scores the ideal
permutation, which "can get difficult with categorical labels since multiple permutations are possible".

**2.13 Mixing a listwise and a pointwise loss** (H slide 30). Pairwise and listwise scores are not calibrated, a
problem where the score itself is used later. A weighted sum alpha L_ListNet + (1 - alpha) L_CrossEntropy has
"conflicting objectives"; a combined form (ListCE) that aligns the two exists (cited, Bai et al. 2022).
- For our designs: a score that is ranked by one loss and later turned into a probability by calibration needs that
  step to be fitted separately (sprint LS2's subject).

**2.14 Trees and networks on ranking features** (H slide 40). Boosted trees: strong on raw tabular features, "prone to
overfitting", less natural for non-tabular inputs. Networks: take text and embeddings, but are hurt by unscaled or
non-smooth features. The deck also warns against one library's LambdaMART implementation (RankLib) (H slide 41):
implementations of the same method differ.

---

## 3. Wrong answers that are sampled and weighted

**3.1 Three losses over all wrong answers** (R section 3, pp. 7-9). With positives S and every other item a weak
negative:
- pointwise: sum over all context-item pairs of alpha(c, i) l(y^(i|c), y(c, i)), with l square, logistic or hinge, and
  a weight alpha per pair (R eq. 9-10);
- pairwise: sum over positives (c, i) and all items j of alpha(c, i, j) l(y^(i|c) - y^(j|c), 1) (R eq. 11);
- softmax: the negative log of exp(y^(i|c)) / sum_j exp(y^(j|c)) per positive (R eq. 12-14); an inverse temperature
  beta sharpens it towards the argmax, "aligns well with ranking metrics that focus on the top ranked positions", and
  is usually absorbed by the scale of the score (R p. 8).
- Weights in the pointwise loss can carry: lower confidence for unobserved pairs, down-weighting of popular items, and
  "reduce the weight of users with many positive interactions so that the experience is not dominated by the behavior
  of heavy users" (R p. 7). The same device gives each repository or each question its share.
- Each sum has O(|S| |I|) terms (R pp. 8-9): the cost is why wrong answers are sampled.

**3.2 For pointwise and pairwise losses, sampling and weighting are one choice.** A sampling algorithm draws m
negatives from q(j|c) per positive and steps with a weight alpha~. If q and alpha~ do not depend on the model, the loss
being optimised has alpha(c, j) = m |I_c| q(j|c) alpha~(c, j) for negatives (R eq. 15; pairwise alpha = q alpha~,
R p. 11): "a weighted loss can be either achieved by changing q or alpha~", and "fixing two of the quantities will
determine the third". (R section 4.1-4.2, pp. 9-11)
- Can: reproduce the full weighted loss in expectation, for any sampler with known probabilities, by weighting each
  sampled negative by one over its probability (the Horvitz-Thompson device of D 3.2 applied inside the loss).
- Cannot: be unbiased if the sampler's probabilities are not kept, or if they depend on the model and are treated as
  fixed: then the loss being optimised is unknown.
- **Counterexample.** Uniform sampling with no weight (BPR) optimises AUC, where moving a right item from position
  1000 to 991 is worth as much as moving one from 10 to 1; and most uniform draws are easy, so their gradient is near
  zero and progress is slow (R section 4.2.1, p. 12).

**3.3 Weight by rank, or sample by rank.** Three ways to aim a sampled pairwise loss at the top (R sections 4.2.2-4.2.4,
pp. 12-14): LambdaRank weights each pair by the swap change in the measure (needs the ranks, costly over a large
catalogue, cheap over a short list to rerank); WARP samples a wrong item that scores within a margin of the right one
by rejection, uses the number of draws to estimate the right item's rank and weights by a penalty of that rank;
rank-based sampling draws wrong items with probability falling in their current rank, weight one, so the weight is
"implicitly introduced through q". A sampler that depends on the current model changes as the model learns.

**3.4 Sampled softmax is biased for any fixed sample size.** The sample sits inside the logarithm, "That makes it
difficult to get unbiased estimates." With the correction (each sampled score shifted by - ln(m q(j|c))), sampled
softmax is unbiased only as m goes to infinity; "as long as m is constant, sampled softmax will converge to a different
solution than full softmax", however long it trains. The only exact fix is to sample from the model's own softmax;
otherwise the bias shrinks with a larger m or a sampler closer to the model's distribution. "the sample size m is an
important hyperparameter because it directly impacts what loss is optimized." (R section 4.3, pp. 14-15)
- With m = 1 the corrected sampled softmax is a pairwise logistic loss whose negative score is shifted by ln q(j|c)
  (R section 4.3.3, p. 16).
- In-batch negatives are sampling in proportion to frequency (R pp. 10-11, 15).

**3.5 The log Q correction, derived** (TF pp. 2-5). Candidates C_i = the target plus a sample S_i in which each class
y is included independently with probability Q(y|x). By Bayes, log P(t_i = y | x, C_i) = log P(y|x) - log Q(y|x) +
K(x, C_i). So the logit passed to the softmax over the candidates is F(x, y) - log Q(y|x); trained this way, F
approximates log P(y|x) up to a constant. NCE: the same shift, then a logistic loss on "came from the targets or from
the sample". Sampled logistic: as NCE, but sampled classes that are also targets are discarded; F then approximates the
log odds. Negative sampling: NCE without subtracting log Q, so F learns log P - log Q and "the results [are] highly
dependent on the choice of sampling distribution".
- Can: give a candidate that is always kept (Q = 1) a correction of zero and a candidate drawn with probability q a
  correction of -log q, inside one softmax: a design that takes some wrong answers whole and samples the rest fits this
  derivation as long as every inclusion probability is known.
- Cannot: hold if inclusion is not independent per class with known Q, or if Q depends on the target; NCE requires the
  sampler not to depend on T_i (TF p. 5).
- **Counterexample (accidental hits).** If a sampled "wrong" class is in fact another target of the same example, the
  plain softmax trains it down. Sampled softmax and sampled logistic compute over S_i - T_i: the other right answers
  are removed from the wrong side (TF table, p. 2; p. 7).

**3.6 Context-specific (hard) negatives and batch-shared negatives** (TF p. 9). A sampler may depend on the context and
give hard negatives; the reference's authors used context-free samplers (uniform, unigram) and shared one sample
across a batch for speed: the shared sample is a matrix product.

**3.7 A first stage serves a reranker: judge it by recall at the reranked depth.** "If the retrieval stage is followed by
a reranking step, metrics such as Recall with n equal to the number of candidates that will be reranked can be a better
choice than metrics that care about the ranks within the top n such as NDCG or AP." (R section 2.3, p. 5) In a two-stage
system "the primary goal of item recommendation is to achieve a high recall within the top n results because the final
ranking of these candidates is determined by the second stage ranker" (R section 2.4, p. 6). A reranker trained on a
small candidate set and applied to the whole corpus is "prone to low retrieval quality due to folding" (R p. 6).
- For our designs: the measure a first stage or a merge is tuned on, and the measure its truncation level T is set at,
  decide whether it serves the cut (section 5).

**3.8 Negative sampling as a poor estimate of a global quantity** (R section 5.1.3, p. 21). For square losses on dot
products, all negatives can be counted exactly through Gram matrices; "negative sampling rebuilds the Gramian based on
only a small sample of m negatives", a much less precise estimate. The exact route exists only for square losses, which
"can be less effective than a ranking loss such as weighted pairwise or softmax" (R p. 24).

---

## 4. The mechanics of the two libraries

**4.1 Query groups are positional.** LightGBM takes the query as a list of group sizes: `group = [27, 18, 67]` means
rows 1-27 are one query, 28-45 the next, 46-112 the last; "data should be ordered by the query" (LG, Query Data).
XGBoost takes a `qid` per row, with rows "sorted based on their query index in a non-decreasing order" (XG, the data
example).
- **Counterexample.** Rows reordered after the group sizes were computed still train without an error: every lambda is
  then computed over a mixture of questions, and pairs compare files of different questions (1.1).

**4.2 LightGBM's lambdarank settings** (LG, objective and the lambdarank block). `label_gain` gives the gain of each
integer label (default 0, 1, 3, 7, 15, ... = 2^l - 1); every label must be below its length. `lambdarank_truncation_level`
(default 30) "controls the number of top-results to focus on during training", the truncation T of 1.3; the manual
ties it to the k of the NDCG@k aimed at and puts it "slightly higher than k (e.g., k + 3)". `lambdarank_norm` (default
true) normalises the lambdas "for different queries" for "unbalanced data"; false gives the original algorithm.
`init_score` gives each row a starting score (the BaseModel of 1.7). `bagging_by_query` samples whole queries when
bagging. `eval_at` sets the k of the NDCG@k or MAP@k reported.
- Not stated in the parts read: exactly how `lambdarank_norm` scales a query's lambdas, and how a per-row `weight`
  enters the lambdarank gradient. These are facts of the library to be read in its code or checked on a fixture
  (section 7, mb-MERGE point 3).

**4.3 XGBoost's pair construction** (XG, pair methods). `mean`: sample `lambdarank_num_pair_per_sample` pairs per
document over the whole list; `topk`: about k x |query| pairs, each top-k document paired with the others. The choice
depends on "effective pairs": with binary labels and few right answers per query there are few. XGBoost adds its own
normalisation of lambdas, switched off by `lambdarank_normalization`. Two libraries named LambdaMART differ in which
pairs they form and how they normalise.

**4.4 Cross-validation of a ranker keeps queries whole.** The manual's example passes the query id as `groups` to a
grouped K-fold (XG, the scikit-learn example). (Section 6.)

---

## 5. The cut and the first stage, as the material frames them

**5.1 A first stage is judged at the depth the next stage reads.** Recall at the reranked depth, not NDCG inside it
(3.7). LETOR's candidates were a first stage's top 1000 (2.8): what the first stage drops, no later stage recovers.

**5.2 Truncation in training and the cut are separate numbers.** The lambdarank truncation level sets which pairs
carry weight in training (4.2, 1.3); the shortlist cut sets which files a reader sees. The material ties the first to
the measure's k; it says nothing about a cut set by a token budget (C18).
- **Left open by the material, for our designs:** whether the merge is trained to put right files at the very top
  (NDCG@T, small T) or to keep them anywhere above the cut (T at or just above the cut, or a recall-like target).
  Mechanisms on each side: 1.4 and 4.2 (swap weights fall with position, so pairs below T carry no weight; T just above
  the cut puts the weight where the cut is); 3.7 (when a later stage reorders, recall at its depth is what matters,
  and order inside the top is replaced by the reader).

**5.3 A linear first stage.** No source read here treats a linear ranker apart from the families of section 2: a linear
score trained by any of those losses inherits that loss's limits (2.2 to 2.5); unlike trees (1.5) it represents no
interaction between columns unless a column is built for it.

---

## 6. Cross-fitting: a later stage never trains on scores a model gave to its own training examples

**6.1 Own-observation (overfitting) bias.** An estimated first step is "a random function of the data"; when the same
data fit it and evaluate the next step, its error is correlated with those observations, and the product of the two
errors "will generally not be mean zero, even if either term in the product is mean zero when considered in
isolation". Data-adaptive learners "amplify the risk". (AH pp. 4, 14)
- In our terms: a first-stage score of a training question, from a fit that saw that question, carries that fit's
  memory of it; a merge or reader trained on such scores learns to trust them more than it should, and the trust fails
  on new questions, where no score carries memory.

**6.2 Cross-fitting.** Split the units into K folds at random; for each fold k fit the first step on the other folds
and use it only on fold k; rotate so every unit gets a score from a fit that never saw it. Because the fit "uses only
observations not in subsample k", its error "is independent of observations in subsample k". Rotating restores the
efficiency a single split loses. (AH section 2.3.2, pp. 19-20; OX: "splitting the data into separate components and
using each to predict the other")
- Can: give every training unit an honest score, and as a by-product out-of-fold errors equal to K-fold
  cross-validated errors, for judging the first step (AH p. 21).
- Cannot: remove the dependence when dependent units are split across folds (6.3).
- Number of folds: theory holds for any fixed K and suggests "relatively small values"; K = 5 or 10 "work well in many
  settings"; choose "a simple round number informed by available computational resources". The split adds randomness:
  repeat the cross-fitting and summarise; large variation across repetitions is a warning. (AH section 6)

**6.3 The fold unit is the unit of dependence.** In panels "the sample is partitioned by cross-sectional units,
preserving the full time series per unit"; extensions exist for clustered and time-series dependence (AH remark 1,
p. 21). The applied example cross-fits "by recruiter, assigning all observations from a given recruiter to the same
fold" (AH section 5). scikit-learn: where the process "yields groups of dependent samples", all samples of a validation
fold must "come from groups that are not represented at all in the paired training fold"; a model that learns
group-specific features "could fail to generalize to new subjects" and grouped folds detect it (SK, grouped data).
Ranking theory makes the query the sample (2.6).
- **Counterexample.** Folds drawn over rows (one row per question-file pair) put files of one question in both the
  fitting and the scored fold: the fit has seen that question's other candidates and its label, and the held-out
  row's score is not honest.
- **Left open by the material, for our designs:** whether the fold unit is the question, the unit of work (steps that
  share one weight, C33) or the repository. Mechanism: the fold must hold the whole unit of dependence (AH remark 1,
  SK); the coarser the unit, the fewer units per fold. Which units are dependent is a count on our data. Time order is
  a separate constraint (D 7.1): group folds do not by themselves keep a fit before the question's moment.

**6.4 Stacking is cross-fitting for prediction.** scikit-learn's stacking fits the base estimators "on the whole
training data" and uses those fits at prediction; "To generalize and avoid over-fitting, the final_estimator is trained
on out-samples using cross_val_predict internally." `cross_val_predict` returns for each element the prediction made
"when it was in the test set", accepts only splitters that test every element exactly once, and "is not an appropriate
measure of generalization error" because its predictions come from several models pooled; it is meant for "Model
blending: When predictions of one supervised estimator are used to train another estimator". (SK)
- **The mismatch this leaves.** The later stage trains on out-of-fold scores from fits on (K-1)/K of the data, then
  runs on scores from the full fit. The material accepts this; it is a reason K is not tiny.
- Burges's training "using the previous model scores as inputs" (1.8) and Liu's features that are "the output of an
  existing retrieval model" (2.7) are both this step; neither says where the scores come from; 6.1 is why it matters.

---

## 7. What each unit must get right

Each point: what to get right; the mistake that would pass the unit's tests silently; the check that would show it;
the entries it rests on. Where the designs leave a choice open, the point says so and does not choose.

### mb-MERGE (C17 the LightGBM merge, C18 the cut, C20 cross-fitted frozen shortlists)

1. **Every score the merge trains on is out-of-fold.** Each channel score and each relative feature (rank, share of the
   repository's best, z-score) on a training question comes from a first-stage fit that did not see that question;
   shortlists for the training groups are cut from those scores; questions outside the fitting groups use the full fit.
   *Silent mistake:* channel fits trained on all of the training group, then used to score that same group; the merge
   learns to trust the channels, its own validation (on the same kind of scores) looks fine, and the readers train on
   shortlists better than any they will meet. *Check:* the unit's planted-feature test (ORCH section 3) and, beside it,
   the gap between a channel's measure on its own training questions and on its out-of-fold scores; an out-of-fold
   table whose measure equals the in-sample one means the folds leak. (6.1, 6.2, 6.4, 1.8, 2.7)
2. **Folds hold whole units of dependence and respect time.** No question's candidate rows are split across folds; the
   unit above the question (unit of work, repository) is a choice the designs leave open (6.3); folds by group do not
   by themselves keep fits before the question's moment (D 7.1). *Silent mistake:* `KFold` over rows. *Check:* for each
   fold, the set of question ids (and of the chosen unit) in its fitting part and in its scored part are disjoint;
   assert it in code. (6.3, 2.6, 4.4)
3. **Query groups match the row order, and the library's per-query handling is known.** `group` sizes follow the
   order of rows; rows are sorted by question before the sizes are computed. What `lambdarank_norm` and per-row
   weights do to the gradient was not stated in the manual's parts read. *Silent mistake:* a shuffle after grouping,
   or weights assumed to give each repository one share when the library spreads them otherwise. *Check:* on the
   fixture, a two-question set where shuffling rows changes the fit (it must not, once regrouped), and a set where
   duplicating one question's rows changes its share of the gradient as the weights intend. (4.1, 4.2, 1.7, 1.9)
4. **Questions with no right file in the candidates carry no pairs.** They add nothing to the fit but count in any
   per-question measure; their share is a fact to report. *Silent mistake:* reporting NDCG on questions with a right
   file only, which hides what the first stages missed. *Check:* the measure is reported with and without them, and
   the count of such questions per group is in the report. (1.1, 1.3, 5.1)
5. **The truncation level and the target measure are set from the cut, not from a default.** LightGBM's truncation
   default is 30 and its `eval_at` default is 1-5; the cut is about 64 files (C18). Which target serves the cut is open
   in the designs (5.2). *Silent mistake:* the defaults train and early-stop the merge for the top five while the reader
   sees sixty-four. *Check:* the configuration names T and eval_at with a reason tied to C18; a fixture case where a
   right file at rank 40 moves above the cut must change the training loss. (1.3, 1.4, 4.2, 5.2)
6. **The cut meets its token budget exactly** (the unit's own landing check), and the files the cut drops are
   recorded, since no later stage recovers them. (5.1, 2.8)

### mb-GCOL: the linear first stage (C32) and the trees arm (C34)

1. **Both are first stages whose outputs feed later stages: cross-fit them as in mb-MERGE 1-2.** The shortlist of
   about 200 and the top 16 for the reader on training questions come from out-of-fold fits. *Silent mistake* and
   *check:* as mb-MERGE 1. (6.1-6.4)
2. **Judge and tune them at the depth the next stage reads**: recall of right files within the frozen shortlist size,
   not NDCG@small k. *Silent mistake:* early stopping on NDCG@5 keeps a model that orders the top well and drops right
   files from the shortlist. *Check:* report recall at the shortlist size and at 16 for every fit. (3.7, 5.1, 5.2)
3. **"Baseline plus a learned part" in trees is a starting score.** The untrained baseline enters as `init_score` (or
   as the base model of LambdaMART), and the trees add to it; with no trees the score is the baseline. *Silent mistake:*
   the baseline given as one more column, which the trees may ignore, so "learned part at zero" is no longer the
   baseline. *Check:* a fit with zero trees reproduces the baseline order exactly. (1.7, D 7.2)
4. **The loss the trees arm uses must be the designs' loss, or the difference named.** The designs ask that each right
   file be ranked against wrong files only and weighted per repository (C33); LambdaMART pairs every pair with different
   labels, weighted by swap change and normalised per query by the library. With binary labels right-right pairs carry
   no weight in either, but the weighting differs. *Silent mistake:* the arm "linear against trees on the same columns"
   compares two losses as well as two model forms. *Check:* state the loss and weights of each arm side by side in the
   unit's report. (1.4, 2.3, 2.11, 3.2)
5. **Per-question feature scale.** Pointwise and linear forms need features comparable across questions; raw counts
   differ by repository. The designs' "relative amounts" and the arm "raw logarithms in place of relative amounts"
   touch this. (2.9, H slide 11)

### mb-GMODEL: the losses (C35-C43, with C33's negatives and weights)

1. **The softmax over one right file and wrong files only.** For each right file, the denominator holds that file and
   wrong files; other right files of the same question are removed from it. *Silent mistake:* one softmax over all
   candidates with several right files, which pushes right files against each other; on fixture questions with one
   right file the two agree, so the test passes. *Check:* a fixture question with five right files: the loss on each
   right file must not change when another right file's score changes. (3.5 accidental hits, 2.12, record: MH M7)
2. **Sampled wrong answers carry their correction.** Candidates taken whole have inclusion probability 1 and no
   correction; sampled ones get -log q (their logit shifted) inside the softmax, or weight 1/(m q) in a pointwise or
   pairwise loss. *Silent mistake:* the probabilities written but never used, or used as a weight inside a softmax
   (which is not the derivation). *Check:* on the fixture, with a sampler whose q is known, the corrected loss's
   gradient, averaged over many draws, approaches the full softmax's as m grows; without the correction it does not.
   With finite m sampled softmax stays biased whatever is done (3.4): m is a setting that changes the loss, so it is
   fixed with a reason, not swept. (3.2, 3.4, 3.5, D 3.2)
3. **Repository and unit-of-work weights act on the loss of whole questions.** The share of a question must not grow
   with its number of candidates or right files unless the weights say so. *Silent mistake:* weights per row in a sum
   over pairs or candidates, so large repositories still dominate. *Check:* duplicate every question of one repository
   in the fixture; its share of the summed gradient must stay what the weights fix. (1.9, 2.3, 3.1, record: MH M7)
4. **Model B and the hybrid train on cross-fitted inputs too.** The exact columns are counts, but any input that is the
   output of a fitted stage (the linear stage's score, the shortlist) is out-of-fold on training questions. (6.1, 6.4)
5. **Scores are for ranking, not probabilities.** Pairwise and listwise scores are not calibrated; the calibration
   unit fits its own map later. *Silent mistake:* a threshold set on raw scores. (2.10, 2.13)
6. **Open in the designs:** the graph family reader's loss (INVENTORY part B item 4: binary cross entropy per span
   against "ranked against the wrong files only"). The mechanisms on each side: pointwise gives calibrated scores and
   sees no list (2.2, 2.9); the softmax over one right and wrong files aims at the top of the list and shares the bias
   of sampling (2.12, 3.4); the material does not decide it.

### What the material does not cover

- Cross-fitting in time order (folds that are both grouped and before the question's moment): AH names extensions for
  time series without teaching them; D 7.1 covers time splits alone.
- How LightGBM's `lambdarank_norm` and per-row weights act inside the lambdarank gradient (4.2): a fact of the code.
- Learning to rank across repositories never seen in training: the material's unit is the query; transfer across
  collections is not taught here (N 8.4 is the nearest entry).
- Gradient caching and very large contrastive batches (outside this sprint; EXISTING part 5).

DONE: 7 sources read in full (B, T, L, H, R, TF, OX); 4 read in part (XG, LG, SK, AH). 43 entries in sections 1 to 6.
