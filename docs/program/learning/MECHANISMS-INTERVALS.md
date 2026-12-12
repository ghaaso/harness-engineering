# What an interval can and cannot do: clustered, weighted samples, paired differences, few clusters, repeated looks

Compiled 2026-12-02 by learning sprint LS3 (an Opus analyse session of the model build, stage P2) and completed the
same day by its follow-on run (sections 2.7 to 2.10, 5 and 6, the points for mb-EVAL, the sources), each from teaching
material it read itself. The lens is the owner's (rule 9 of `CLAUDE.md`; `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`):
only what a mechanism can and cannot do, with the counterexample that shows the limit. No leaderboard figures; no
published gain is a reason here. This file holds no choice for our designs; where the material leaves a choice open it
says so and gives the mechanisms on each side. The unit that rests on it is mb-EVAL (`research-tree/build/MODEL-BUILD-ORCH.md`
section 3; section 6, sprint LS3). Cited as `I x.y`.

Raw files: `C:/research-runs/learning-2026-12-02/ls3/` (outside the repository).

## Sources

Nine sources read in full and one textbook read in the chapters the task needs (table). The first run read SH, KO, SV
and MNW; the follow-on read JE, G16, M18, R14, R20 and KIM. Downloaded and NOT read, so nothing below rests on them:
the gsDesign vignette "A gentle introduction to group sequential design" (37,376 bytes HTML; a library manual, not
needed once JE, G16 and M18 were read). Downloaded but not material: `ramdas-icml2.pdf` (4,375,950 bytes; damaged,
the text extractor cannot rebuild it), `usu-gsd.pdf` and `yiannoutsos-l7.pdf` (HTML pages saved under a PDF name: a
staff page and a course portal's sign-in page), `athens-lab8.html` (the same portal), `jennison-bath.html` (a home
page). Not obtained: Mashreghi, Haziza and Leger (2016), "A survey of bootstrap methods in finite population sampling"
(the publisher page answered with a bot check, which was not worked round). Cited but not read: Kim et al. (2006) and
Park and Kim (2019) on replication variance under two-phase sampling (KIM pp. 135, 144); Jennison and Turnbull (1989)
on repeated confidence intervals (R14 p. 1). The URLs of JE, G16, M18, R14 and R20 were not recorded by the first run;
the file names under the raw folder are given instead.

All sources have a scope equal to or wider than the task's (rule 9): the group sequential decks and the confidence
sequence notes cover decisions at one and at several looks in general; KIM covers design-based variance estimation
for stratified, multistage and two-phase samples, of which our stratified two-phase draw of clusters is a case.

| short | source | URL | bytes | pages | read | why its scope fits |
|---|---|---|---|---|---|---|
| SH | Shalizi, *Advanced Data Analysis from an Elementary Point of View*, ch. 6 "The Bootstrap" (CMU 36-402 course text, 2024 lecture version) | https://www.stat.cmu.edu/~cshalizi/uADA/24/lectures/ch06.pdf | 1,240,154 | 30 (book pp. 139-168) | in full | the bootstrap principle, the three interval forms, resampling cases vs model, dependent data, where it fails and how to check coverage by simulation: the whole resampling side of the task |
| KO | Kolenikov, "Resampling inference with complex survey data", lecture slides (University of North Carolina; used in a University of Helsinki survey-analysis course, spring 2014) | https://wiki.helsinki.fi/xwiki/bin/download/SocStats/Otanta-aineistojen%20analyysi%2C%20kev%C3%A4t%202014/WebHome/Resampling_inference_with_complex_survey_data.pdf?rev=1.2 | 86,878 | 18 (36 slides) | in full | stratified, multistage (cluster) designs with weights, and every replication method for them: linearization, jackknife, BRR, the naive and the rescaled bootstrap, with their bias for few clusters per stratum |
| SV | svrep R package, vignette "Bootstrap Methods for Surveys" (a library's own manual) | https://cran.r-project.org/web/packages/svrep/vignettes/bootstrap-replicates.html | 187,632 (HTML) | one page | in full | the mechanics: which survey bootstrap handles multistage, without-replacement and unequal-probability designs, replicate weights, the number of replicates and its simulation error, two-phase designs |
| MNW | MacKinnon, Nielsen, Webb, "Cluster-robust inference: a guide to empirical practice" (a guide written for practitioners at the request of a journal board; arXiv 2205.03285v1) | https://arxiv.org/pdf/2205.03285 | 835,486 | 57 | in full: text pp. 1-51; reference list pp. 51-57 skimmed | the cluster side at the task depth or deeper: why the cluster is the unit, few clusters, very unequal cluster sizes, leverage and influence of single clusters, the pairs cluster bootstrap and its limits, what to report |
| KIM | Kim, *Statistics in Survey Sampling* (Iowa State course text; arXiv 2401.07625v4) | arXiv 2401.07625v4; file `kim-survey.pdf` | 1,201,848 | 215 | in part, the chapters the task needs, in full: ch. 7.1-7.2 (pp. 79-82, two-stage sampling and its variance), ch. 10 (pp. 119-130, variance estimation: simplified, linearization, random group, jackknife), ch. 11.1-11.2 (pp. 131-136, two-phase sampling, two-phase for stratification) and the replication notes in 11.3 (pp. 138, 143-144). Not read: ch. 4 (stratified sampling; ch. 10 uses only its variance form) and the rest | design-based variance for stratified, multistage and two-phase designs: what a replicate must carry for our draw |
| JE | Jennison, "Group Sequential Designs and Sample Size Re-estimation" (University of Bath; course talk, Goettingen, March 2024) | not recorded; file `jennison-2024.pdf` | 449,248 | 50 slides | in full | joint distribution of estimates over looks, boundaries, error spending, combination tests, changing the sample size midway |
| G16 | Gillen and Kittelson, SISCR 2016 (Summer Institute in Statistics for Clinical Research, University of Washington), session 3 "Evaluation of Group Sequential Designs" | not recorded; file `siscr-9-3.pdf` | 1,495,092 | 117 slides | in full | boundary families, boundary scales including error spending, the sampling density under a stopping rule, inference at the boundary |
| M18 | May and Gillen, SISCR 2018, Day 2 session 6 "Group Sequential Monitoring" | not recorded; file `siscr18-05-6.pdf` | 925,884 | 62 slides | in full | why fixed-sample methods fail at repeated looks (simulation), the stopping density, bias at the boundary, decisions as what an interval rules out |
| R14 | Ramdas, CMU 36-771 (Fall 2018), "Martingales 1: Confidence sequences" lecture notes | not recorded; file `ramdas-L14.pdf` | 122,793 | 4 | in full | the definition and guarantees of confidence sequences, their cost and what they cannot correct |
| R20 | Ramdas, CMU 36-771 (Fall 2018), "Martingales 2: Sequential testing, always valid p-values" lecture notes | not recorded; file `ramdas-L20.pdf` | 161,333 | 2 | in full | the duality of confidence sequences, always-valid p-values and sequential tests |

---

## 1. The bootstrap: what a resampled interval is

**1.1 The principle and its three errors.** The bootstrap approximates the sampling distribution of a statistic by
recomputing it on surrogate data; resampling the data itself (it "treats the original data set as a complete
population") avoids trusting a model. Three errors remain: simulation error (finite replicates; brute force removes
it), statistical error (the resampled world is not the true one), specification error (the surrogate data do not
follow the real sampling process). (SH 6.2, 6.3 pp. 141-155)
- Cannot: remove the third error. If the resampling does not copy how the sample was really drawn, more replicates
  only give a more exact answer to the wrong question.

**1.2 Three interval forms.** Basic (pivotal): `[2t - q(1-a/2), 2t - q(a/2)]`, the replicate quantiles with their
roles swapped; it rests on `t* - t` behaving like `t - truth`. Percentile: `[q(a/2), q(1-a/2)]`, easier, "not as
accurate". Studentized: divide by a standard error per replicate, which needs an inner bootstrap; more accurate, more
work. Coverage is the real probability that the interval holds the truth; above the stated level is conservative,
below is anti-conservative. (SH 6.2.3 pp. 146-148 and note 5)
- Left open for our measure. MNW adds that inverting a test whose resampling imposes the null tends to be better
  again, at the cost of iteration. (MNW 5.1 pp. 29-30) Every form read, with what it assumes and where it fails: 6.

**1.3 What is resampled decides what is assumed.** Model, residual and case resampling trust the model less in that
order and give wider intervals in that order; case resampling "just assumes that each data point (row in the data
frame) is an independent observation". (SH 6.8 pp. 166-167)
- **Counterexample (dependence).** When points depend on each other, "just re-sampling individual data points destroys
  the dependence, so it won't do". (SH 6.5 p. 164) The resampled row must be the independent unit: for clustered
  data, the whole cluster (2.5).

**1.4 Where it fails, and the check that shows it.** Resampling needs the statistic to change little when a few points
are added or removed. **Counterexample:** for the maximum of uniform data a nominal 95 % basic interval covered the
truth about 88 % of the time (1,000 simulated samples of 100). The remedies given: learn the theory, or "set up a
simulation experiment like this one". (SH 6.7 pp. 164-165)

**1.5 How many replicates.** Simulation error falls with B. For a p-value near 0.01, 10^4 replicates give a binomial
error near 10^-3. (SH p. 153) For a variance, the simulation coefficient of variation is `CV(E2)/sqrt(B)` with
`E2 = (t* - t)^2`; estimate it on a large run and solve for B rather than take 500 or 1,000 by habit. (SV, "Choosing the
number of bootstrap replicates") For tests, choose B so that `a(B + 1)` is whole; 9,999 is common. (MNW 5.1 p. 28) The
rescaled survey bootstrap gained little beyond B = 100 for a variance in its authors' simulations. (KO slide 26)
- Cannot: make a decision at an interval's edge stable: a lower end near zero can change sign between seeds.

**1.6 Several intervals at once.** Two 95 % intervals read together cover both truths with a probability "anywhere from
95% all the way down to 90%"; for joint coverage raise each level or build one region. (SH note 15 p. 159)

## 2. A weighted sample of clusters (design-based)

**2.1 The weighted average is a ratio.** The weighted total of the measure over the weighted total of the weights: a
smooth function of two totals, its variance reached by linearization (the "sandwich") or by replication; the ratio
estimator is biased to order `1/n`. (KO slides 4, 11-13) Without inclusion probabilities no weights exist (D 3.2).
- So each replicate recomputes both totals with its own weights and forms the ratio again; the whole estimation is
  repeated on each surrogate, "treating each simulation run the same as the original data". (SH 6.4.2 p. 160)

**2.2 Stages of sampling add variance.** In a multistage sample `V = V1[E2] + E1[V2]`. (KO slides 8-10) Replication
methods resample the primary units (clusters) within each stratum; a jackknife replicate omits "the whole PSU", and
this simple treatment needs first-stage sampling with replacement or a small sampling fraction. (KO slide 14; SV table
"Designs covered by each bootstrap method")

**2.3 The naive bootstrap is too narrow when a stratum has few clusters.** Drawing `n_h` of the `n_h` clusters with
replacement gives a variance short by `(n_h - 1)/n_h`: "biased down, inconsistent". **Counterexample:** two clusters
per stratum halve it. The Rao-Wu rescaled bootstrap draws `m_h` and rescales values around the stratum mean;
`m_h = n_h - 1` is the "correct" size; with `n_h = 2` it becomes balanced repeated replication. It still showed
one-sided coverage errors for nonlinear statistics such as a ratio. (KO slides 21-26)

**2.4 Replicate weights, and which method handles what.** A survey replicate is a weight vector (weight times an
adjustment factor); any statistic is recomputed with each. Rao-Wu handles multistage samples only with a
with-replacement or small-fraction first stage, and neither large without-replacement fractions nor unequal
probabilities; Rao-Wu-Yue-Beaumont handles all three; the generalized bootstrap draws factors whose covariance is a
textbook variance estimator's quadratic form, covering two-phase designs (double-expansion estimator). Named exception:
one cluster in a stratum. (SV, "Basic bootstrap methods", "Generalized survey bootstrap")
- Our draw is stratified and two-phase (`stratum`, `cluster_id`, `p_incl` = phase 1 x phase 2; DATA-CONTRACT section 5).
  What a scheme must carry for that draw, and the mechanisms on each side: 2.7 to 2.10.

**2.5 Why the cluster is the unit.** Independence is assumed across clusters, any dependence allowed inside. Ignoring
within-cluster correlation makes an error growing with the square of cluster size; with equal size M and correlation
r the true variance is `1 + (M - 1) r` times the naive one (Moulton). (MNW 2.1 pp. 3-6) "The fundamental unit of
inference ... is not the observation but the cluster"; report G. (MNW 7 p. 39)
- **Counterexample.** Placebo regressors with no effect were rejected 46 to 62 % of the time at a nominal 5 % without
  clustering, and 19 to 32 % when clustered too finely. (MNW 8.2, table 4, p. 49)

**2.6 At which level to cluster.** Too fine: inconsistent, over-rejects, worse as the sample grows. Too coarse: loses
power, mostly with few coarse clusters. Picking the level by a test first is pre-testing and over-rejects. (MNW 3.3
pp. 11-13)

**2.7 Stages add variance; the first stage carries it.** In two-stage sampling `V = V_PSU + V_SSU`: the variance of
drawing clusters plus the expected variance of drawing within them. (KIM 7.2, (7.2)-(7.3) p. 80) The "simplified"
estimator that treats the first stage as drawn with replacement, `sum_h n_h/(n_h - 1) sum_i (w_hi Y_hi - mean_h)^2` over
estimated cluster totals (10.4), applies directly to multistage designs and needs no joint inclusion probabilities;
its bias is conservative and small when the first-stage sampling fraction is small (relative bias `n/(N - n)` under
simple random sampling, (10.3)). (KIM 10.1 pp. 120-121)
- **Counterexample (the exact estimator).** The unbiased Horvitz-Thompson variance estimator can be negative: in
  KIM's Example 10.1 (N = 3) two of four samples give -90 and -394 while the true variance is 85. (KIM p. 119) An
  interval needs a variance that is stable and never negative, not only unbiased. (KIM 10.1 p. 119)
- Cannot: the simplified form overstates the variance when a large share of the clusters is drawn (`n/N` not small).

**2.8 The jackknife and linearization for a ratio, in strata of clusters.** A delete-one-cluster jackknife replicate
drops cluster `j` of stratum `g` and multiplies the weights of the rest of that stratum by `n_g/(n_g - 1)`; other strata
keep their weights. For a smooth function such as a ratio, `V_JK = sum_h (n_h - 1)/n_h sum_i (theta(-hi) - theta)^2`
(10.20). For a total it is algebraically the simplified estimator (Theorem 10.3); for a smooth function it is
asymptotically the linearization estimator (p. 129), which for a ratio is the variance of the residual totals
`e_i = y_i - R x_i` divided by the squared denominator (10.6). (KIM 10.2, 10.4 pp. 121-130) The random group method
(split the sample into G groups that each copy the full design) is easy but unstable when G is small, and needs a
partition with the design's structure, which a complex design does not always allow. (KIM 10.3.1 pp. 124-126)
- Cannot: give a stable variance with two or three clusters in a stratum (each stratum's term rests on `n_h - 1`
  degrees of freedom; 2.3, 4.1).

**2.9 Two-phase: the second draw depends on the first.** In a two-phase design the first phase measures cheap
variables on a sample; the second phase draws from that sample with probabilities set by what the first phase
measured. The overall inclusion probability `E1[pi_i|A1(2)]` cannot be computed from one realised first phase, so the
plain Horvitz-Thompson theory does not apply; the double expansion estimator weights by `1/(pi_i(1) pi_i|A1(2))` and is
unbiased. Its variance has two parts: the variance of the first phase's estimator as if every first-phase unit had
been measured, plus the expected variance of the second phase given the first (11.3). Under invariance (a second
stage that does not depend on the first stage's outcome) it reduces to the two-stage case. (KIM 7.1 p. 79; 11.1
pp. 131-133)
- Two-phase for stratification: strata known only after the first phase, `w_h = n_h/n` estimated, `r_h` drawn per
  stratum. The variance is a between-stratum term at the first-phase size `n` plus a within-stratum term at `r_h`
  ((11.5)-(11.6) p. 134), estimable from the second-phase data alone ((11.7) p. 135; a jackknife alternative is in
  Kim et al. 2006, not read). A jackknife for a two-phase regression estimator must carry the first phase's
  variability (p. 138); replicate weights replace the weights of both phases, and the second phase's estimate is
  recomputed inside each replicate (pp. 143-144; Park and Kim 2019, not read).
- **Counterexample (derived here from (11.5)-(11.6)).** Treat the second-phase strata as fixed design strata with known
  shares and the between-stratum term disappears: the interval is too narrow by that term, the more so the more the
  strata means differ. Nothing in a single run shows it.

**2.10 Which resampling scheme fits a stratified two-phase draw of clusters.** Our draw (DATA-CONTRACT section 10):
phase 1 from the list, stratified by activity and the number of people pushing; phase 2 by size, history length,
language and age measured on the phase-1 sample, small and short repositories over-drawn; `p_incl` = phase 1 x phase 2
per cluster. It is KIM's two-phase design with second-phase strata (2.9), on clusters (2.5). Then `test`, `valid`,
`merge_fit`, `calib` are drawn as whole clusters from every stratum (DATA-CONTRACT section 9): a further subsample whose
probability is not in `p_incl` as written. What the material fixes, for any scheme: whole clusters are the resampled
unit (1.3, 2.5); both phases' variance parts appear (2.9); every replicate recomputes the weights and the ratio (2.1).
The schemes on each side, left open:
- Delete-one-cluster jackknife within strata (2.8; MNW's CV3, 4.4): no simulation error, equals the simplified
  estimator; misses the between-stratum term if the second-phase strata are taken as fixed (2.9), unstable with few
  clusters per stratum (2.8).
- Rao-Wu rescaled bootstrap within strata (2.3): corrects the naive bootstrap's `(n_h - 1)/n_h`; needs a
  with-replacement or small-fraction first stage; the same omission as the jackknife if the strata are the phase-2
  strata held fixed (2.9).
- Generalized survey bootstrap for the double expansion estimator (2.4, SV): built for two-phase designs; needs the
  quadratic form of a variance estimator of that estimator, i.e. both phases' joint probabilities.
- Replicating both phases (KIM pp. 143-144): replicate the first-phase weights, then recompute the second phase within
  each replicate; the method of the two papers not read.
- Open as well: whether the group draw (`valid` from every stratum) enters the weights, and whether the 500 questions
  per repository are a further stage (point 13 below).

## 3. The paired difference

**3.1 Bootstrap the difference itself.** The statistic may be any functional, "difference in MSEs" among the examples
(SH 6.8 p. 166); the pairs cluster bootstrap resamples each cluster's data as one unit (MNW 5.2 p. 30). For two
checkpoints on the same questions: the difference of the two weighted averages, on the same replicate (same clusters,
same weights) for both.
- Derived here, not stated by the material: the variance of a difference subtracts twice the covariance; independent
  replicates per checkpoint throw it away and widen the interval. Resampling questions keeps the pairing but loses the
  clustering (2.5).

## 4. Few clusters, unequal clusters

**4.1 No safe number.** "There is no magic number for G": fair at G = 20 in favourable cases, unreliable at G = 200 in
unfavourable ones; cluster heterogeneity, above all size, decides. (MNW 4.3 pp. 23-24)

**4.2 One large cluster.** **Counterexample:** with half the sample in one cluster, rejection at a nominal 5 % rose with G
toward 50 % at G = 201. Tiny clusters do no harm: 25 large and 15 tiny behave like 25. (MNW 4.3.1 pp. 24-25) The
central limit theorem across clusters needs no dominant cluster; heavy tails worsen it. (MNW 4.1 pp. 19-22)
- Derived here: in a weighted average a cluster's pull is its weight times its question share, so unequal weights act
  like unequal sizes.

**4.3 The pairs cluster bootstrap's limits.** Replicates keep G clusters but vary in size; large clusters are over- or
under-represented; it can over- or under-reject severely; a bootstrap distribution with several modes signals one or
two clusters unlike the rest. (MNW 5.2 pp. 30-31)

**4.4 Single-cluster diagnostics.** Leave each cluster out and recompute; `(G-1)/G * sum (t(g) - t)^2` is the cluster
jackknife (CV3), more reliable than the plain form in simulations though it can under-reject. Report the leave-one-out
estimates, cluster sizes (minimum, median, maximum) and the effective number of clusters. (MNW 3.4, 7, 9 pp. 13-15,
39-41, 50-51)

**4.5 The wild cluster bootstrap.** For regressions: each cluster's score times a random sign, cluster sizes fixed in
every replicate, given as why it beats the pairs form; with small G only `2^G` replicates exist and can be enumerated;
it under-rejects when the effect sits in very few clusters. (MNW 5.3 pp. 31-35)
- Open for us: a weighted average is a regression on a constant, so it applies in principle; the evidence is on
  regressions, not a ranking measure. Mechanisms on each side: 4.3 and 4.5.

## 5. One look and several looks

**5.1 One interval at one planned look** claims coverage of the true value at the stated rate over repetitions of the
sampling, at that look (SH 6.2.3 p. 146), and only if the resampling copies the real draw (1.1, 2.2-2.10) and the
statistic is smooth enough (1.4). A decision reads what the interval has ruled out: stop for benefit when harm is ruled
out; stop for futility when important benefit is ruled out; "the hypotheses that have been ruled in/out are given by
the interval estimate". (M18 6:13; G16 3:6-3:8)
- Cannot: say anything about a rule that reads it again later (5.2).
- **Counterexample (absence of evidence).** An interval whose lower end is at or below zero has not ruled out a gain;
  a wide one rules out nothing. Stopping on "lower end not above zero" stops for lack of evidence, not because an
  important gain was ruled out. (Derived from M18 6:13.)

**5.2 A fixed-sample interval read at several looks.** Each look alone keeps its rate; the rule over all looks does
not. **Counterexample:** normal data, four equally spaced looks (25, 50, 75, 100 observations), a nominal two-sided
5 % test at each, 100,000 simulations with no effect: each look alone rejected about 5 % of the time, at least one look
12.7 %. (M18 6:15-6:18) Monitoring "using inferential methods that assume a fixed sample" is known to inflate the type I
error substantially (R14 p. 1, citing Armitage et al. 1969). Analysing because results look good overestimates the
effect. (M18 6:5)
- The check this gives: simulate the whole rule under no effect and count how often it acts (the method of M18 6:18).

**5.3 What a group sequential boundary assumes.** The estimates at looks `1..K` are approximately multivariate normal
with `Cov(theta_k1, theta_k2) = Var(theta_k2)` for `k1 < k2`; the standardised statistics have
`Cov(Z_k1, Z_k2) = sqrt(I_k1/I_k2)`, where `I_k = 1/Var(theta_k)` is the information; the score statistics have
independent increments and behave as Brownian motion with drift observed at `I_1..I_K`. This holds for normal means,
normal linear models and maximum-likelihood estimates in large samples (and Cox models, log-rank tests). (JE sl. 7-11)
Boundaries are then computed by numerical integration of this joint law, or of the recursive density of the stopping
time and partial sum. (JE sl. 12-13; M18 6:19-6:20; G16 3:67-3:68) Boundary shapes: constant on the Z scale (Pocock),
constant on the partial-sum scale, hard to cross early (O'Brien-Fleming); a family with one shape parameter spans them.
(M18 6:24-6:25; G16 3:42-3:43) With an O'Brien-Fleming boundary the four-look simulation of 5.2 rejected 5.0 % in all.
(M18 6:22)
- Cannot: apply where the looks are not successive estimates of one parameter from accumulating data. There is no
  uniformly most powerful group sequential test: the boundary is a design choice. (G16 3:69)
- **Counterexample (derived here, not in the material).** Our more-hours rule (CP M8) reads, at each look, the gain over
  the last two hours on the same fixed questions and the same repositories: the data do not accumulate, and the
  parameter changes from look to look (a different pair of checkpoints). The covariance `sqrt(I_k1/I_k2)` has no
  meaning there; the shared sample makes the errors of successive gains correlated in a way the canonical law does not
  describe.

**5.4 Error spending.** The cumulative type I error allowed by look `k` is `f(I_k/I_max)`, a function fixed in advance;
the boundary at look `k` is set so that the probability of first crossing at `k` equals `f(I_k/I_max) - f(I_k-1/I_max)`.
Computing it needs only the information levels so far, not future ones, so looks may fall at unplanned times; the
study continues until a boundary is crossed or `I_max` is reached; if a maximum of K looks is set, all remaining error
is spent at look K. A one-sided test spends type II error with a second function. (JE sl. 17-23; G16 3:108-3:110)
- Assumes: the canonical joint distribution (5.3), an information scale with a known end (`I_max` or K), and, for the
  futility boundary as computed, that it is binding (JE sl. 20). Plugging in an estimated information gives a small
  inflation of the type I error. (JE sl. 34)
- Cannot: spend error over an end that is not fixed. Our rule's number of extensions is not fixed in advance (each is
  put to the owner while jobs are rising; CP M8).

**5.5 Confidence sequences: a guarantee over all looks and any stopping rule.** A confidence sequence is a sequence of
intervals with `P(for all t: theta in CI_t) >= 1 - alpha`. By R14's Lemma 1 this is the same as coverage at every
stopping time, and at every random time even if not a stopping time. Properties: valid at every sample size without
asymptotics; no final sample size needed; any stopping rule, "even one not formally defined". Cost: wider intervals;
the discrete mixture bound stays within a factor of two of the fixed-sample normal interval over five orders of
magnitude of time. (R14 pp. 1-2) They are dual to always-valid p-values and to sequential tests: stopping and rejecting
`theta = theta_0` the first time it leaves the interval keeps the type I error at `alpha`. (R20 pp. 1-2)
- Assumes: a stream of observations, a fixed quantity `theta`, and the concentration conditions of the bound used
  (sub-Gaussian, bounded, or weak moment or symmetry conditions). (R14 pp. 1-2)
- Cannot: correct the bias that adaptive stopping puts into the estimate, without assuming a rigid stopping rule
  (R14 p. 2; 5.6).
- Derived here: Lemma 1 holds for any sequence of events. So any family of intervals with simultaneous coverage over
  all the looks and all the jobs that a rule may read (one region, 1.6) keeps its guarantee whatever the rule and
  whoever applies it. Whether such a family is built by a union bound over the looks or from the joint replicate
  distribution of all the gains is not in the material.

**5.6 The estimate at the look where a rule acts is biased.** The sampling density of what is reported depends on the
stopping rule; it is not shift-invariant, has jumps, and needs numerical integration. **Counterexample:** under
O'Brien-Fleming and Pocock boundaries the mean of the estimate at stopping was 4.21 and 4.38 when the true effect was
3.92, and -0.29 and -0.48 when it was 0. (M18 6:30) Point estimate, interval and p-value adjusted for the rule come from
the density of (stopping look, statistic) under that rule; "observed" and "adjusted" values at the boundary differ.
(G16 3:66-3:67, 3:70, 3:77, 3:116)
- Cannot: be adjusted when the rule actually followed is not the one written down (the density is the rule's).
- For us (derived): the "gain each rising job made" shown to the owner, and the forecast that the next two hours gain
  no more than the last two (CP 400-403), are read at the look where the rule fired.

**5.7 Changing the design from interim results.** A combination test splits the data into stages: under no effect
the stage-wise p-values are independent uniform, the second conditionally on the first stage's data and the second
stage's design, so stage 2 may be redesigned from stage 1 and the error is kept; the inverse normal combination needs
weights fixed in advance ("essential that w1 and w2 are pre-specified and not changed in response to observed data").
(JE sl. 25-30) Re-estimating the sample size from a nuisance variance: a plug-in gives a small inflation of the type I
error; a blinded estimate almost none. (JE sl. 31-34) Raising the sample size in response to the observed effect: the
decision rule must take the data-dependent sizes into account; the estimate then plays a double role (current data
and assumed effect), which makes the rule very sensitive. (JE sl. 35, 43) Both kinds need a commitment to the maximum
size the design implies. (JE sl. 50)
- Cannot (derived): a combination test needs stage-2 data independent of stage 1. Rereading the same fixed questions at
  a later look does not give that.
- For us: the comparison plan's refutation clauses change the design from interim results: the validation sample grows
  if its interval is wider than the gains (CP 373-374: sized from a spread, the nuisance kind) and the bar is raised to
  twice the interval if a bought extension gains less than its interval (CP 410-411: from the observed effect).

**5.8 What more looks cost.** For a given sample size, adding looks lowers power; for a given power, it raises the
maximum size. Fewer looks and more early conservatism bring the properties back toward the fixed sample, at a larger
expected size. Stopping for futility only, efficacy only, or both changes which side's power and expected size move.
(G16 3:13-3:22, 3:86; M18 6:61-6:62)

**5.9 Our rule against these mechanisms: what is open.** The more-hours rule has five features no form read covers as a
whole: the sample is fixed and the parameter moves (5.3); there are six jobs at each look (1.6); the number of looks is
open (5.4); a person decides on the rule's output (5.5); the design is changed from interim results (5.7). The
mechanisms on each side, left open for the designs:
- Nominal intervals at each look, with the whole rule's error measured by simulation on flat curves (5.2, 1.4):
  narrowest; the claim is only what the simulation shows, for the curves simulated.
- A boundary that spends error over planned looks (5.4): needs a fixed end and a joint law of the gains; the canonical
  law does not hold (5.3); a joint law from the same replicates at every look is not in the material.
- Simultaneous intervals over all looks and jobs (1.6, 5.5): any reading rule keeps the guarantee, the owner's
  included; wider; needs the number of looks bounded or a sequence construction.
- What the interval stands for (derived here, not in the material): resampling repositories gives the uncertainty of the
  gain between two fixed checkpoints over the population of repositories. It does not contain the training run's own
  noise: two checkpoints of a flat run differ on the population too, and the interval can rightly exclude zero for that
  difference. "Still rising" is a claim about the run, not the pair.

## 6. Interval forms: what each assumes and where it fails

**6.1 Normal interval with a design-based variance:** `theta +- z sqrt(V)`, `V` from linearization, the jackknife or
replicates (KIM 10.1-10.4; KO slides 11-14). Assumes: the estimator near normal across clusters (MNW 4.1) and a stable,
non-negative `V` (KIM p. 119; 2.7). Fails: few clusters per stratum (2.3, 2.8), a dominant cluster (4.2), the ratio's
`1/n` bias with small samples (2.1).

**6.2 Percentile:** the replicate quantiles. Assumes the replicate distribution has the right centre and shape;
"not as accurate" (SH 6.2.3). Fails: the rescaled survey bootstrap showed one-sided coverage errors for a ratio (KO
slide 26).

**6.3 Basic (pivotal):** assumes `t* - t` behaves like `t - truth` (SH 6.2.3). Fails: a statistic that is not smooth;
the maximum of uniform data covered 88 % at a nominal 95 % (1.4).

**6.4 Studentized:** each replicate divided by its own standard error; more accurate, needs an inner resampling (SH
6.2.3). Fails (derived): when the per-replicate standard error is itself unstable, which few clusters make it.

**6.5 Inverting a test that imposes the null:** tends to be more accurate again; costs iteration (MNW 5.1 pp. 29-30).
The wild cluster bootstrap is built this way for regressions (4.5).

**6.6 Interval adjusted for a stopping rule:** from the density of (stopping look, statistic) under the rule (5.6;
G16 3:66-3:67, 3:77). Assumes the canonical joint law (5.3) and the rule followed as written. Fails: either assumption
broken (5.3 counterexample; 5.7).

**6.7 Confidence sequence:** uniform over time and any stopping rule (5.5). Assumes a stream and a fixed quantity, and
the bound's conditions. Fails to correct the estimate's selection bias; wider, up to about twice the fixed-sample width.

**6.8 Several intervals read together:** joint coverage below each one's rate (1.6); one region, or raised levels,
restores it (SH note 15); the same holds over looks (5.5).

Left open for the designs: which form, which B, and whether the 30-minute and more-hours readings use per-look,
adjusted or simultaneous intervals. Mechanisms on each side: 6.1 to 6.8 and 5.9.

---

## What each unit must get right

mb-EVAL (the locked evaluation package; ORCH section 3; INVENTORY C48, C49, C50, C59, C63). Each point: the entry it
rests on, the mistake that would pass silently, and the check that shows it.

1. **Resample whole clusters (`cluster_id`, forks together) within strata, never questions** (I 1.3, 2.5, 2.6, 2.10).
   Silent: an interval too narrow by up to the Moulton factor buys hours and names winners on noise. Check: a
   simulation with a known cluster effect where the interval covers the true weighted average at its stated rate
   (1,000 runs at 95 %: about 93.6 to 96.4 %).
2. **Weights inside every replicate** (I 2.1, 2.4, 2.9; D 3.2). Silent: weighting once and resampling unweighted values,
   or normalising weights over the full sample. Check: a hand case where weighted and unweighted averages differ.
3. **Both phases' variance in the replicates** (I 2.9, 2.10). Silent: phase-2 strata treated as fixed design strata;
   the between-stratum term is lost and the interval is too narrow. Check: the coverage simulation drawn by the real
   two-phase design from a synthetic list (phase 1, then phase-2 strata from the phase-1 values, unequal `p_incl`),
   and the replicate variance set beside KIM's (11.7) on the same sample.
4. **Few clusters per stratum** (I 2.3, 2.8, 4.1). Silent: a naive within-stratum bootstrap, short by
   `(n_h - 1)/n_h`, or a jackknife term resting on one degree of freedom. Check: the coverage simulation with the
   valid group's real stratum counts.
5. **A dominant cluster** (I 4.1-4.4). Silent: one large or heavily weighted repository decides a gain's sign. Check:
   report G, size times weight per cluster, leave-one-out estimates, modes of the bootstrap distribution; rerun the
   simulation with one dominant cluster.
6. **Paired on the same replicate** (I 3.1). Silent: independent replicates per checkpoint, too wide, gains unseen,
   the pod stops early. Check: on simulated checkpoints with a known gain the paired interval is narrower and still
   covers.
7. **Interval form and B** (I 1.2, 1.5, 6.1-6.5). Open in the design. Silent: a lower end near zero that flips with the
   seed. Check: rerun the decision with several seeds; report the simulation error.
8. **Several looks and six jobs** (I 1.6, 5.2-5.5, 5.9; C50). Silent: each interval at 95 % while the rule buys hours
   far more than 5 % of the time when nothing rises (12.7 % at four looks for one job in M18's simulation). Check:
   simulate the whole rule, all looks and all six jobs, on flat curves; count extensions bought. The correction is
   open (5.9).
9. **What "still rising" stands for** (I 5.9, derived). Silent: two checkpoints of a flat run differ on the
   population; the interval rightly excludes zero for the pair and the rule reads a rise. Check: before any card run,
   the gain and its interval between two checkpoints of a stretch known to be flat (or two saves a few steps apart)
   set beside the gains the rule must see.
10. **The gain shown at the firing look** (I 5.6; CP 400-403). Silent: the gain reported to the owner, and the forecast
    of the next two hours, are biased upward because they were read where the rule fired. Check: in the whole-rule
    simulation, the mean reported gain among the looks where the rule fired against the true gain.
11. **Stopping a job** (I 5.1, 5.8). Silent: with a wide interval, "lower end not above zero" stops jobs still rising
    (no important gain was ruled out). Check: the whole-rule simulation on curves rising by the smallest gain worth two
    hours; count stops. Whether a stop needs the upper end below that gain is open in the design.
12. **Changes made from interim results** (I 5.7; CP 373-374, 410-411). Silent: the rule's error is measured for the rule
    as written, then the sample grows or the bar moves and the measured rate no longer holds. Check: the whole-rule
    simulation includes those changes as written in CP.
13. **What the 500 fixed questions stand for** ("500 fixed validation questions from every validation repository",
    CP 355-356; INVENTORY C48 open) (I 2.7, 2.10). The questions within a repository are a further stage; resampling
    whole repositories carries that stage's variance as long as each repository's questions travel with it (2.7).
    The interval speaks for the population only through the weights of the clusters the valid group was drawn from,
    including the group draw (2.10). Open in the design; not to be picked silently. Check: the coverage simulation
    draws the questions inside each simulated repository the way the 500 are drawn.
14. **The full reading at 7:30** (I 1.6, 4.1, 6.8; C49). Silent: many measures, per repository, per kind of question
    and per segment, each with its own interval, read as if alone; a segment with a handful of clusters read as firm.
    Check: report G per segment beside every segment's interval; say which readings are joint.
15. **The shuffle test** (I 5.1, 2.1; C59). One interval at one look. Silent: "chance" taken as a single number when
    our measure's chance level depends on each repository's number of right and candidate files. Check: chance computed
    per repository and averaged with the same weights, the shuffled model's interval set beside it. Which model and
    which measure define chance is open (INVENTORY C59).
16. **The test scored once** (D 6.1; C63). No interval on the test group steers a choice; every later job checks the
    package's hash.

Open choices left by the material: the replication scheme for the two-phase draw (2.10: delete-one-cluster jackknife,
Rao-Wu within strata, generalized survey bootstrap, replication of both phases; with pairs cluster 4.3 and wild cluster
4.5 for the cluster side); the interval form and B (6); the treatment of several looks and six jobs (5.9: nominal
intervals with a simulated rule error, error spending, simultaneous intervals); the futility side of the rule (5.1);
what the 500 questions and the group draw stand for (2.10).

DONE: 9 sources read in full (SH, KO, SV, MNW, JE, G16, M18, R14, R20) and 1 read in the chapters the task needs (KIM:
7.1-7.2, 10, 11.1-11.2, notes of 11.3).
