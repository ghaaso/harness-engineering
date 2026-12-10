# ACC-P01, genetics: the texts X-016 and X-005, read whole

Reader P01, step 2 of the kit's final-design round, 10 December 2026. Brief: `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`.
In the field's own terms only; nothing is carried over to any design. Existing account: `research-tree/build/units/kit-redo/FIELD-GENETICS.md`
(its B3 covers the B-cell and memory pages of the same course; its B4 covers two other coverage papers and names X-016 as unread).

| id | key | lines in the plain copy | lines read | entries written |
|---|---|---|---|---|
| X-016 | `arxiv-2305.05656-dna-storage-coverage` | 2806 (`text.txt`) | 1 to 2806 (all) | P01-1 to P01-17 |
| X-005 | `immune-kaiser-t4` | 100 (`text.txt`; `wc -l` 99, no final line end) | 1 to 100 (all) | P01-18 to P01-25 |

**Plain copy of X-016.** `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\genetics\arxiv-2305.05656-dna-storage-coverage\text.txt`
is in ISO-8859-1 and has lost every Greek letter and math sign (nu, tau, epsilon, gamma, rho, the sums). A UTF-8 copy was made with
`pdftotext -layout -enc UTF-8` into `research-tree/build/units/kit-final/accounts/plain/X-016-utf8.txt`; it has the same 2806 lines,
line for line, so every place below is valid in both. Formulas are quoted from the UTF-8 copy; where the extraction scattered a
fraction or root over several lines, the reading of it is said. Symbols: n strands written (encoded), k information strands, R = k/n
(the rate), t reads needed per strand, nu_t(n,k) the number of reads until k distinct strands each have t reads, tau_i(C) the number
of reads until information strand i can be decoded, H_n the n-th harmonic number. The text is a coding-theory paper (Bar-Lev, Sabary,
Gabrys, Yaakobi, Technion and UCSD, v3 29 Nov 2023, IEEE ISIT 2023 in part). No laboratory method is in it.

## P01-1. The coverage depth: many noisy copies, sampled at random, read until decoding is possible (X-016, arxiv-2305.05656)
- What it is: data is written as n short strands; the writing makes "several noisy copies per encoded strand"; all copies sit in one
  tube; reading samples M of them at random, each read a noisy copy of some strand. The cost and the latency are set by the coverage
  depth, "the ratio between the number of reads that are sequenced and the number of designed strands". The paper's problem is the
  least sample size M that guarantees decoding, as a function of the channel, the error-correcting code and the retrieval algorithm.
- Law: the read count is a random variable nu_p(C) (or nu_p(n,k) for an MDS code) governed by a categorical distribution
  p = (p_1, ..., p_n), "p_i is the probability to sample a read of x_i" (lines 175 to 177, 246 to 252).
- Sizes: sequencing costs "roughly $120/GB, which is dramatically more expensive than reading from existing archival storage" (lines
  12 to 14); writing makes "strands that are up to a length of 300 bases" (line 54); world data "doubling from 30 to 64 zettabytes in
  just three years", 180 zettabytes expected by 2025 (lines 32 to 33); a diluted earlier experiment cut the maximal coverage depth "down
  to roughly 1300 reads per strand" and still decoded perfectly thanks to its code (lines 87 to 92).
- Conditions: the source strand of every read is assumed known ("encoding the index i within the strand", lines 169 to 171); the
  grouping of reads into clusters by source "is accomplished error-free" (lines 190 to 194); p is taken to depend on the channel only,
  not on the strands' design (lines 178 to 180). Reads may arrive one after another (Nanopore) or all at once (NGS); the analysis is
  for the sequential case, and its distribution also gives the success probability for a fixed batch of M (lines 171 to 174, Remark 2
  lines 217 to 223).
- Cannot do: an inner code inside each strand is outside the study (Remark 1, lines 182 to 188).
- Depends on: P01-2.
- Place: Abstract and sections I to II, lines 10 to 215.

## P01-2. The per-strand threshold of t reads (X-016, arxiv-2305.05656)
- What it is: the retrieval algorithm decodes a strand from several noisy copies of it; the paper models it by one integer t: "each
  strand x_i can be retrieved given t reads ... and cannot be retrieved given less than t reads". t = 1 is the noiseless channel.
  The code then decides which sets of retrieved strands suffice (for an [n,k] MDS code, "any k strands").
- Law: decoding succeeds when k distinct strands each have at least t reads (urn form: "a set of k urns where each urn has at least t
  balls", lines 772 to 774).
- Sizes: none stated.
- Conditions: footnote 1: "in practice, the probability that the retrieval algorithm succeeds is not binary ... it is a function that
  returns a value between 0 and 1 and increases with t" (lines 270 to 271).
- Cannot do: the conclusion names a success probability rising (or falling) with cluster size as an open extension (lines 2078 to
  2082).
- Depends on: P01-1.
- Place: section II, lines 198 to 212, 270 to 271.

## P01-3. The coupon-collector base: one of each, or any k of n (X-016, arxiv-2305.05656)
- What it is: with no code (k = n) and uniform sampling, reading until every strand has one read is the coupon collector's problem;
  with an [n,k] MDS code, reading stops at the k-th distinct strand, so the long wait for the last few strands is cut away.
- Law: "E[nu_1(n, k = n)] = nH_n = n log n + gamma n + O(1)", gamma ~ 0.577 (lines 313 to 314); "E[nu_1(n, k)] = n(H_n - H_{n-k})"
  (line 316, from Flajolet and others, ref. [15]); when n - k goes to infinity, "E[nu_1(n, k)] ~ n log(n) - n log(n - k) =
  n log(n/(n-k))" (line 317); written also as the sum over i = 0 to k-1 of n/(n-i) (Corollary 1, eq. 5, lines 663 to 671).
- Sizes: none beyond the constants.
- Conditions: uniform p, noiseless (t = 1). The approximation needs n - k to grow (footnote 2: there is 0 < a < 1 with k < an, line 372).
- Cannot do: not stated.
- Depends on: P01-1, P01-2.
- Place: section III-B, lines 302 to 317; Corollary 1 lines 663 to 671.
- Against the existing account: B4 of FIELD-GENETICS.md (from a different paper) writes the expected reads to recover all k as
  "H(n) - H(n-k)"; this text writes it with the factor n: n(H_n - H_{n-k}) (line 316, and again lines 987, 992).

## P01-4. t copies of each: the urn problem and its concentration (X-016, arxiv-2305.05656)
- What it is: when every strand needs t reads, the count is the "double dixie cup" or urn problem; the count is tightly concentrated
  about its mean.
- Law: for k = n, uniform: "E[nu_t(n, k = n)] = n log n + n(t - 1) log log n + nC_t + o(n), where C_t is a constant that depends on t"
  (line 329, Newman ref. [23]); Erdos and Renyi: "when drawing n log n + n(t - 1) log log n + nx times, the probability to have at
  least t copies for n coupons is asymptotically equal to e^(-e^(-x)/(t-1)!)" (lines 332 to 335; restated as a tail bound, lines 733 to
  737). For general p and k of n, Flajolet and others give an exact integral, eq. (1) (lines 337 to 348), which "for practical
  purposes ... [is] not easy to calculate or to work with" (lines 351 to 353).
- Sizes: none stated.
- Conditions: n large; the full distribution P[nu_p(n,k) > m] is "still open" in general (lines 355 to 358).
- Cannot do: eq. (1) gives no closed form.
- Depends on: P01-3.
- Place: section III-B, lines 319 to 358; section V, lines 729 to 737.

## P01-5. Even sampling needs the fewest reads (X-016, arxiv-2305.05656)
- What it is: if some strands are drawn more often than others, the rare ones hold up completion; the expected read count is least
  when every strand is equally likely to be drawn.
- Law: Theorem 1: "For any p, E[nu^p_1(n, k)] >= E[nu_1(n, k)]", equality if and only if p = p_u (lines 539, 670 to 671); proof by
  Lagrange multipliers and induction on n (lines 541 to 658). The abstract states it as "the expected number of reads ... is minimized
  when the channel follows a uniform distribution" (lines 18 to 19, 399 to 400).
- Sizes: none stated.
- Conditions: the theorem as proved is for the noiseless case nu_1 (t = 1) with an MDS code (lines 536 to 539).
- Cannot do: other distributions ("e.g. the normal distribution") are an open problem (lines 2075 to 2076).
- Depends on: P01-3, P01-6.
- Place: section IV, Theorem 1, lines 536 to 671.

## P01-6. The code that lets any k suffice is the best for reading everything (X-016, arxiv-2305.05656)
- What it is: the more k-subsets of strands that suffice to decode, the sooner a random sample decodes; an MDS code makes every
  k-subset sufficient, so no code of the same length and dimension needs fewer reads on average.
- Law: Claim 2: "E[nu^p_1(n, k)] <= E[nu^p_1(C)], where equality is obtained if and only if C is an MDS code" (lines 522 to 523);
  reason: "if |J| < k then it is impossible to successfully decode ... when |J| >= k, any [n, k] MDS code can decode ... while if C is
  not an MDS code there exists J of size k from which the stored information can not be decoded" (lines 525 to 534).
- Sizes: none stated.
- Conditions: noiseless channel, any p (Claim 2), fixed n and k. The solution of Problem 2 is said to be full only "for the noiseless
  channel with uniform distribution" (lines 426 to 431).
- Cannot do: for reading one named strand the same code is no help (P01-12).
- Depends on: P01-3.
- Place: section IV, Claim 2, lines 516 to 534; Corollary 1, lines 663 to 671.

## P01-7. More written redundancy, fewer reads; the cost per information strand (X-016, arxiv-2305.05656)
- What it is: for fixed k, writing more coded strands lowers the expected reads; as the rate falls to zero the reads per information
  strand fall to one.
- Law: Claim 1: "For all n >= k, E[nu_1(n, k)] > E[nu_1(n + 1, k)]"; the difference is the sum over i = 0 to k-1 of
  i/((n - i)(n + 1 - i)) > 0 (lines 499 to 514). Theorem 2: for constant 0 < R < 1, "lim_{n->inf} E[nu_1(n, k = floor(nR))]/k =
  (1/R) log(1/(1-R))"; for MDS codes with k_i/n_i -> 0, "lim E[nu_1(n_i, k_i)]/k_i = 1" (lines 676 to 718). Also: E[nu^p_1(n,k)] "is
  bounded from below by k log e if n = Theta(1)" (lines 491 to 493, as extracted).
- Sizes: none stated (the worked values: rate R = 0.5 gives (1/0.5) log 2 by the formula; not computed in the text).
- Conditions: uniform p, noiseless, MDS code.
- Cannot do: not stated.
- Depends on: P01-3, P01-6.
- Place: section IV, Claim 1 lines 495 to 514; Theorem 2 lines 673 to 718.

## P01-8. A read budget that succeeds with high probability when each strand needs t reads (X-016, arxiv-2305.05656)
- What it is: a closed-form number of reads beyond which failure (fewer than k strands with t reads) has vanishing probability. The
  proof counts the strands still short of t reads; by linearity of expectation "regardless if the urns are independent or not" its
  mean is small, and Markov's inequality bounds the chance that n - k + 1 or more are short.
- Law: eq. (6): "r(n, k, t) = n log(n/(n-k)) + nt log log n + 2n log(t + 1)" (line 745). Theorem 3: "For any epsilon and n, such that
  epsilon > 0, n > e^(6t 2^(t-1)/epsilon) >= 16, ... P[nu_t(n, k) <= r(n, k, t)] >= 1 - epsilon" (lines 765 to 769); the proof bounds
  the per-urn chance by 6t (2^(t-1)/log n) (n-k)/n and the failure probability by E[Y]/(n-k+1) < 6t 2^(t-1)/log(n) (lines 771 to 860).
  For fixed rate k = Rn the log log n term can be replaced by any f(n) -> infinity: eq. (7) "r_f(n, k = Rn, t) = n log(1/(1-R)) +
  ntf(n) + 2n(t + 1)", Theorem 4: "P[nu_t(n, k) > r_f(n, k, t)] <= 6t (2 f(n))^(t-1)/e^(t f(n)) (1 - R)" (lines 866 to 880; proof
  Appendix A, lines 2231 to 2253). Theorem 14: "P[nu_t(n, k) > h r(n, k, t)] < epsilon h^(t-1)/log^(t(h-1))(n)" for any integer
  h >= 1 (lines 2257 to 2362).
- Sizes: the bound on n: n > e^(6t 2^(t-1)/epsilon) and n > 16 (lines 765 to 767; Claim 6 needs n > 16 and t > 1, lines 2204 to 2229).
- Conditions: uniform p, MDS code, k < n; "n large enough" throughout; "the case of our interests" is n > t (line 833).
- Cannot do: the bound needs very large n for small epsilon (the stated condition); non-uniform p not treated.
- Depends on: P01-2, P01-4.
- Place: section V, lines 720 to 880; Appendices A and B, lines 2204 to 2362.

## P01-9. Fewer reads than the coupon count rarely suffice (X-016, arxiv-2305.05656)
- What it is: a lower tail: reading c n fewer than n log(n/(n-k)) gives success only with probability falling exponentially in c.
- Law: Lemma 1: "For any c > 0, and any t >= 1 it holds that, P[nu_t(n, k) <= n log(n/(n-k)) - nc] <= e^(-c) (1 + 1/(n-k))"
  (lines 888 to 891); proof through nu_t(n,k) >= nu_1(n,k) and the generating function of a sum of geometric variables at
  x = e^(-1/n) (lines 894 to 968).
- Sizes: none stated.
- Conditions: uniform p, MDS code.
- Cannot do: not stated.
- Depends on: P01-3.
- Place: section V, Lemma 1, lines 881 to 968.

## P01-10. The expected reads per written strand, bounded on both sides (X-016, arxiv-2305.05656)
- What it is: P01-8 and P01-9 together pin the mean read count per written strand between the noiseless value and that value plus a
  term growing as t log log n.
- Law: Theorem 5: for any epsilon > 0 there is n_epsilon such that for n > n_epsilon, "log(1/(1-R)) + f_c(n, R) <= E[nu_t(n, k)/n]
  <= (log(1/(1-R)) + t log log n + 2 log(t + 1)) (1 + 2 epsilon)", with f_c(n,R) = O(1/n^2) given through Bernoulli numbers (lines 977
  to 983); the upper side simplifies to "log(1/(1-R)) + O(t log log n)" (lines 1062 to 1067).
- Sizes: gamma ~ 0.5772156649 (line 1009).
- Conditions: t a constant with respect to n (line 972); uniform p; MDS code.
- Cannot do: not stated.
- Depends on: P01-8, P01-9.
- Place: section V, Theorem 5, lines 972 to 1069.

## P01-11. Planning the read count in advance: enough reads that on average at most n - k strands are short (X-016, arxiv-2305.05656)
- What it is: "it is sometimes required to plan ahead and sample the number of reads that guarantees successful decoding with high
  probability"; instead of the count to success, the paper fixes r and bounds the expected number X(r) of strands with fewer than t
  reads, using a Chernoff bound with the Kullback-Leibler divergence and the Lambert W function.
- Law: per strand, P[short] <= e^(-r D((t-1)/r || 1/n)) for r >= n(t-1), "D(a||p) = a log2(a/p) + (1 - a) log2((1-a)/(1-p))"
  (lines 1083 to 1094); E[X(r)] = np (eq. 9, line 1104). Theorem 6: "For any r >= r_E(n, k, t), we have that E[X(r)] <= n - k"
  (line 1123), with eq. (11) (line 1121). Appendix C gives the sufficient condition as "r >= n(t - 1) - n ln 2 ln(1 - R) +
  n(t - 1) sqrt(-(2 ln 2/(t-1)) ln(1 - R))" (line 2473 with lines 2456 to 2466; the root sign and fraction are on separate lines of the
  extraction, read here from y = r/(n(t-1)) >= 1 + sqrt(-(2 ln 2/(t-1)) ln(1-R)) - (ln 2/(t-1)) ln(1-R)). Two views of one event:
  the read count with the shortfall fixed (nu_t, Theorem 3) and the shortfall with the read count fixed (X(r), Theorem 6); when both
  are tightly concentrated "one would expect these two quantities to coincide" (lines 1125 to 1140).
- Sizes: simulation with "n = 100,000 urns, R in {0.5, 0.8}, k = Rn, and t = 5", "1,000 simulations ... per r"; "the success rate of
  both values presented in Theorem 3 (r(n, k, t)) and Theorem 6 (r_E(n, k, t)) are 1" (lines 1141 to 1182, Fig. 2).
- Conditions: r >= n(t - 1) (Claim 3, line 1109); uniform p; the guarantee is on the expectation of X(r), not on its probability.
- Cannot do: not stated.
- Depends on: P01-2, P01-8.
- Place: section V, lines 1071 to 1182; Appendix C, lines 2364 to 2475.

## P01-12. A read is clean only with probability alpha: the count scales by 1/alpha (X-016, arxiv-2305.05656)
- What it is: a variant relevant to fountain-type schemes: one noiseless copy of each of k of n strands is needed; each read is
  noiseless with a fixed probability 0 < alpha < 1; every phase of the collection is stretched by 1/alpha.
- Law: Theorem 7: "For any k <= n, E[omega_alpha(n, k)] = (n/alpha)(H_n - H_{n-k})" (line 1200; proof Appendix D, lines 2478 to 2498:
  the chance of a new clean strand after i-1 is alpha (n - i + 1)/n).
- Sizes: none stated. Related experimental note: an earlier fountain scheme took the total reads as fixed and negative-binomially
  distributed, and "only considered reads of the design length and thus the error rates were reduced" (lines 1158 to 1189).
- Conditions: uniform p; independence of cleanliness from the strand.
- Cannot do: not stated.
- Depends on: P01-3.
- Place: section V end, lines 1191 to 1200; Appendix D, lines 2478 to 2498.

## P01-13. Reading one named strand: without a code it takes k reads; a non-systematic code makes it worse (X-016, arxiv-2305.05656)
- What it is: random access: the user wants only u_i. Without coding each read is u_i with probability 1/k, so the wait is geometric.
  If the code has n = k but no strand that is u_i itself, u_i needs all the strands of its one minimal retrieval set, a small coupon
  collection.
- Law: Lemma 2: "E[tau_i] = n and T_max = T_avg = n"; "P[tau_i > r] = (1 - 1/n)^r" (lines 1226 to 1255). Claim 4: for any set J of
  size rho, "E[tau_J(C)] = nH_rho" (lines 1265 to 1278). Claim 5: for n = k, "T^C_max >= T_max = n and T^C_avg >= T_avg = n, where
  equality is obtained if and only if C is systematic"; E[tau_i(C)] = nH_rho_i with rho_i the size of the smallest retrieval set
  (lines 1302 to 1333).
- Sizes: none stated.
- Conditions: uniform, noiseless (lines 1209 to 1210).
- Cannot do: retrieving a subset larger than one, and noisy or non-uniform random access, are open (lines 2084 to 2090).
- Depends on: P01-14.
- Place: section VI-A, lines 1203 to 1333.

## P01-14. Retrieval sets: which sets of written strands give back one information strand (X-016, arxiv-2305.05656)
- What it is: the code's structure fixes, for each information strand, all sets of written strands from which it can be decoded; the
  expected wait for that strand follows from the sizes and overlaps of these sets. "This concept is similar to recovery sets in locally
  repairable codes as well as the ones with availability" (lines 1280 to 1283).
- Law: Definition 1: J is a retrieval set of u_i "if it is possible to decode the information strand u_i from the encoded strands whose
  indices belong to J"; D(i) all of them, the minimal ones by inclusion (lines 1287 to 1290). A code is systematic if every u_i has a
  retrieval set of size one (lines 1292 to 1295). Theorem 8: if D(i) = {A, B}, disjoint, "E[tau_i(C)] = n (H_|A| + H_|B| -
  H_{|A|+|B|})" (lines 1365 to 1469, by inclusion-exclusion and Euler's integral for H). Corollary 3: for v mutually disjoint sets,
  E = n times the alternating sum over s = 1 to v of (-1)^(s+1) H_(|A_j1| + ... + |A_js|) (lines 1482 to 1490). Example 1 and
  Corollary 2: the simple parity code (k + 1, k) gives "E[tau_i(C)] = k and T^C_max = T^C_avg = k": a parity strand does not shorten
  the wait for one strand (lines 1342 to 1360, 1471 to 1476).
- Sizes: Example 1, (4,3) parity code: E[tau_1] = 1 + 3 (1/3) + 3 (1/3) = 3 (lines 1351 to 1360).
- Conditions: disjoint retrieval sets; uniform, noiseless. The extension to more than two sets is stated with its proof "omitted"
  (lines 1478 to 1480).
- Cannot do: not stated.
- Depends on: P01-13.
- Place: section VI-A and VI-B, lines 1280 to 1490.

## P01-15. The code best for reading everything is no better than no code for reading one (X-016, arxiv-2305.05656)
- What it is: same mechanism as B4's point 3 of FIELD-GENETICS.md ("The code that is best for recovering all is not the code that is
  best for recovering one"), from this paper's own proofs. A non-systematic MDS code makes one strand cost a k-of-n collection, more
  than k; a systematic MDS code gives exactly k, the same as no code.
- Law: non-systematic MDS: "T^C_max = E[tau_i(C)] = sum_{j=0}^{k-1} n/(n-j) ~ n log(n/(n-k))", and for constant R, "n log(n/(n-k)) =
  (k/R) log(1/(1-R)) > k" (lines 1498 to 1508). Theorem 9: "Let C be a systematic [n, k] MDS code. For any i in [k] we have that
  E[tau_i(C)] = k and hence T^C_max = T^C_avg = k" (lines 1514 to 1515; proof by generating functions and the digamma function,
  Appendix E, lines 2500 to 2680). Abstract: "the expected retrieval time is at least k for [n, k] MDS codes as well as for other
  families of codes" (lines 24 to 25).
- Sizes: none stated.
- Conditions: uniform, noiseless.
- Cannot do: not stated.
- Depends on: P01-6, P01-13, P01-14.
- Place: section VI-B, lines 1492 to 1515; Appendix E, lines 2500 to 2680.

## P01-16. Codes that bring the wait for one strand below k (X-016, arxiv-2305.05656)
- What it is: writing each information strand plainly and also in several small sums with neighbours gives each strand many small
  disjoint and overlapping retrieval sets, so it tends to be decodable before itself is drawn; repeating the information strands many
  times and adding MDS parity does the same at vanishing rate. A block of such codes side by side keeps the ratio.
- Law and sizes:
  - Example 2, (8,4) code X = (u1, u2, u3, u4, u1+u2, u2+u3, u3+u4, u4+u1): D(1) has seven minimal sets of sizes 1, 2, 2, 3, 3, 4, 4;
    "any set of 6 or more unique strands is a retrieval set of u1"; "E[tau_1(C(8,4))] = 403/105 ~ 3.838 = 0.9595k" (lines 1526 to 1587).
  - Construction 1, (2k, k): X = (u1, ..., uk, u1+u2, ..., u_{k-1}+u_k, u_k+u1) (lines 1591 to 1595); Theorem 10: E[tau_j] = 1 + the
    sum over i = 1 to 2k-3 of B(k,i) (2k)/((2k - i) C(2k,i)), with B(k,i) = C(2k-1,i) + 2B(k-1,i-1) - B(k-2,i-2) for k >= 2, i >= 2, and
    stated boundary values (lines 1604 to 1620; Appendix F, lines 2683 to 2806, by counting subgraphs without a one-colour path).
  - Computed for 2 <= k <= 100; Conjecture 1: "For any k >= 4 ... E[tau_j(C(2k,k))] < k. Moreover, the ratio E[tau_j(C(2k,k))]/k
    decreases with k and lim ... < 0.9456" (lines 1621 to 1630); "for k > 3, E[tau_i(C(2k,k))]/k <= 0.9456" (lines 1751 to 1755).
  - Definition 2 and Theorem 11, the gamma-block code (gamma copies of C side by side): "E[tau_i(C_gamma)] = gamma E[tau_i'(C)]", so
    the normalised wait E/k is unchanged (lines 1632 to 1742); Corollary 4: 0.9595 gamma k for blocks of the (8,4) code (lines 1744
    to 1749).
  - Construction 2: each information strand repeated pn/k times, plus (1-p)n parity strands of a systematic MDS code (lines 1762 to
    1773); Theorem 12: k = 2, "E ~ 1.83 = 0.9143k", minimised at p = 2 - sqrt(2); k = 3, "~ 2.67 = 0.89k" (lines 1775 to 1858).
    Simulation: k in {1, ..., 10} and {20, 30, ..., 100}, p in {0.2, 0.4, 0.6, 0.8}, n = 10^8, 10,000,000 runs per pair: "the optimal
    value of p is around 0.6", and the normalised wait "decreases as k increases" (lines 1860 to 1880, Fig. 3).
  - At rate R = 0.5 (Fig. 5): the Theorem 10 code is "roughly 55% lower than the k-non systematic MDS code and roughly 10% lower than a
    systematic MDS code" (lines 2043 to 2051).
- Conditions: uniform, noiseless. Construction 2 needs np divisible by k (line 1762) and its rate vanishes; "even though such codes
  are not applicable, they allow us to gain insights about the achievable values" (lines 1881 to 1883).
- Cannot do: the recursion of Theorem 10 is not solved in closed form (lines 1621 to 1623); k > 3 for Construction 2 is not evaluated
  rigorously (lines 1860 to 1861).
- Depends on: P01-14.
- Place: section VI-C, lines 1517 to 1883; Appendix F, lines 2683 to 2806.

## P01-17. The floor under the wait for one strand (X-016, arxiv-2305.05656)
- What it is: each new distinct read can make at most one more information strand decodable, so across all k strands the waits sum to
  at least 1 + 2 + ... + k; with the rate taken into account the floor rises.
- Law: Lemma 3: "For any (n, k) code C, T^C_max >= (k+1)/2" (lines 1889 to 1912). Theorem 13: "T^C_max >= (n/k) sum_{i=0}^{k} (k-i)/(n-i)
  = n - (n(n-k)/k)(H_n - H_{n-k})" (lines 1919 to 1998). Corollary 6: for rate R, "lim T^Ci_max/k_i >= 1/R + ((1-R)/R^2) log(1 - R)";
  "if R approaches zero, one, then the latter expression approaches 1/2, 1, respectively" (lines 2002 to 2036); stated in the summary
  as "when R approaches zero, T^C_max >= k/2, and when R approaches one, the lower bound approaches k from below" (lines 469 to 473).
- Sizes: none beyond the limits 1/2 and 1.
- Conditions: any code; uniform, noiseless. Lemma 3's bound "is not tight" in most cases (lines 1914 to 1915); Corollary 6's is tighter
  than Lemma 3's in most cases, and the rate above which it is tighter "decreases with k" (lines 2038 to 2041, Fig. 4).
- Cannot do: not stated.
- Depends on: P01-13, P01-3.
- Place: section VI-D, lines 1885 to 2051.

## X-016: what the text says it does not cover
The conclusion lists as open (lines 2071 to 2090): distributions other than uniform for Problem 1; a success probability that varies
with the number of copies instead of the threshold t; random access to subsets larger than one (files); random access on noisy or
non-uniform channels. Related work: random access by different primers per strand or separate containers "incur high costs" (lines
379 to 384); an LDPC scheme of another group trades writing cost against reading cost, with the zero-copy event of a strand treated as
an erasure approximated by a Poisson variable (lines 93 to 102, 360 to 377). Acknowledgements and references, lines 2092 to 2201:
read, no mechanism.

# X-005: Kaiser, Microbiology (LibreTexts), 12.3C "T4-Lymphocytes (T4-Cells)"

Plain copy `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\E\immune-kaiser-t4\text.txt`, 100 lines (`wc -l`
counts 99: the last line has no line end), read 1 to 100. An undergraduate course page (Gary Kaiser, CC BY 4.0, page dated 31 Aug
2023). Lines 1 to 29 are the site's navigation and metadata; lines 30 to 34 the learning objectives; lines 37 to 38 and 81 to 84 links;
lines 85 to 100 a summary that repeats the body. No numbers beyond those quoted below. Existing account: B3 of FIELD-GENETICS.md
covers the B-cell and memory pages of the same course; where this page touches the same mechanism (two signals, memory), the entry
takes B3's subject and adds only what is new.

## P01-18. Search by brief contact: many presented targets sampled, the unmatched cells move on (X-005, immune-kaiser-t4)
- What it is: unactivated ("naive") helper cells travel through the lymph node; adhesion molecules make them bind "transiently" to
  the presenting (dendritic) cells; "This transient binding allows time for the TCRs ... to sample large numbers of MHC-II/peptide
  complexes on the antigen-presenting dendritic cells" (line 36); the summary: they "sample large numbers of MHC-II/peptide complexes
  ... for ones that 'fit'" (line 91). "Those naive T4-lymphocytes not activated ... exit the lymph node ... and eventually re-enter the
  bloodstream" (line 39).
- Law: none stated.
- Sizes: none stated ("large numbers").
- Conditions: recognition needs both the receptor and the CD4 molecule against a peptide held in an MHC-II molecule (lines 35, 89).
  Line 36 names "the T8-lymphocyte" in a caption about T4 cells: the page's own wording, copied as it is.
- Cannot do: not stated.
- Depends on: P01-21 (each cell carries one specificity).
- Place: lines 35 to 36, 39, 91.

## P01-19. Activation needs three successive signals from one kind of presenting cell (X-005, immune-kaiser-t4)
- What it is: B3 point 2 of FIELD-GENETICS.md ("Two signals to start", for B cells) names a helper cell activated separately; this
  page gives that helper's own start. First signal: receptor and CD4 detect the matching complex "on a mature dendritic cell". Second
  signal, "that promotes survival": co-stimulatory molecules on the dendritic cell bind CD28 on the helper cell. Third: the dendritic
  cell's cytokines "contribute to proliferation ... and their differentiation into effector T4-lymphocytes" (line 39).
- Law: none stated (an order of steps: first, next, finally; line 39).
- Sizes: none stated.
- Conditions: only the mature dendritic cell starts a naive cell: "Macrophages and B-lymphocytes are antigen-presenting cells but they
  do not activate naive T4- and T8-lymphocytes" (line 76, a heading posed as a question; the answer is not on the page).
- Cannot do: the page does not say why macrophages and B cells present targets (line 76 asks it and leaves it open).
- Depends on: P01-18.
- Place: lines 39, 76, 91 to 92.

## P01-20. Expansion by a growth signal the cell makes for itself; release only after differentiation (X-005, immune-kaiser-t4)
- What it is: co-stimulation makes the activated cell "synthesize the cytokine interleukin-2 (IL-2) as well as a high-affinity IL-2
  receptor"; its binding "allows for cell proliferation and formation of a clone of thousands of identical T4-lymphocytes after
  several days", and also supports survival and differentiation (line 40). The activated cells "remain in the lymph node as they
  proliferate (clonal expansion) and only leave ... after they have differentiated into effector T4-lymphocytes" (line 39).
- Law: none stated.
- Sizes: "a clone of thousands of identical T4-lymphocytes after several days" (line 40).
- Conditions: needs the CD28 co-stimulation (second signal, P01-19) (line 40).
- Cannot do: not stated.
- Depends on: P01-19.
- Place: lines 39 to 40.

## P01-21. One cell, one specificity, fixed during development (X-005, immune-kaiser-t4)
- What it is: "During its development, each T4-lymphocyte becomes genetically programmed to produce a TCR with a unique specificity
  that is able to bind an epitope/MHC-II complex on an APC ... possessing a corresponding shape" (line 90). Targets from outside cells
  are taken in by presenting cells, cut into peptides and shown in MHC-II molecules (line 35). The cells are made in the bone marrow
  and "require interaction with the thymus for their maturation" (line 86).
- Law: none stated.
- Sizes: none stated on this page (B3 of FIELD-GENETICS.md gives the repertoire sizes from the B-cell page).
- Conditions: the receptor reads peptides "from exogenous antigens bound to MHC-II molecules" (line 89).
- Cannot do: not stated.
- Depends on: none.
- Place: lines 35, 86, 88 to 90.

## P01-22. Memory from the same activation (X-005, immune-kaiser-t4)
- What it is: B3 point 4 of FIELD-GENETICS.md ("The second response") from the memory page; this page adds only that memory helper
  cells come from the same expansion: "some of the T4-lymphocytes differentiate into circulating T4-memory cells", which "allow for a
  more rapid and greater production of effector T4-lymphocytes upon subsequent exposure to the same antigen" (line 40, repeated line
  93).
- Law: none stated.
- Sizes: none stated on this page.
- Conditions: none stated.
- Cannot do: not stated.
- Depends on: P01-20.
- Place: lines 40, 93.

## P01-23. The coordinator does not act itself: it regulates others through the signals it emits, split into five kinds (X-005, immune-kaiser-t4)
- What it is: "The primary role of T4-lymphocytes is to regulate the body's immune responses through the production of cytokines"
  (line 87). Effector helper cells are divided "based on the cytokines they produce"; "Immune reactions are typically dominated by five
  primary types" (line 42), each named for what it coordinates:
  - TH1: "Coordinate immunity against intracellular bacteria and promote opsonization": activate macrophages (which "greatly enhances
    their antimicrobial effectiveness"), promote coating antibodies, kill chronically infected cells so the released bacteria are
    eaten, make IL-2 for T-cell proliferation, attract macrophages (lines 43 to 50).
  - TH2: "Coordinate immunity against helminths and microbes that colonize mucous membranes": promote IgE, attract and activate
    eosinophils and mast cells, promote neutralising antibodies, make B-cell growth factors (lines 52 to 58).
  - TH17: promote a local inflammatory response that recruits neutrophils, and the integrity of skin and mucous membranes (lines 60 to
    62).
  - Treg: "Suppress immune responses" (P01-24) (lines 63 to 69).
  - TFH: located in lymphoid follicles; "now thought to be the primary effector T-lymphocytes that stimulate antibody production and
    isotype switching by B-lymphocytes"; they produce cytokines "characteristic of both TH2 cells and TH1 cells" (lines 70 to 74).
- Law: none stated.
- Sizes: five primary types (line 42).
- Conditions: the type is set by the cytokines of the starting dendritic cell (line 39 names IL-6, IL-4, IL-12 and TGF-beta as
  contributing to differentiation; the page does not map which gives which type).
- Cannot do: the page does not say what decides the type a given cell takes.
- Depends on: P01-19, P01-20.
- Place: lines 41 to 74, 87, 94 to 99.

## P01-24. Mutual inhibition and a suppressor class keep the response bounded (X-005, immune-kaiser-t4)
- What it is: the two main coordinating types hold each other down: TH1 "Produce cytokines that block the production of TH2 cells"
  (line 51); TH2 "Produce cytokines that block the production of TH1 cells" (line 59). A separate class suppresses: Treg cells "Produce
  inhibitory cytokines ... that help to limit immune responses and prevent autoimmunity by suppressing T-lymphocyte activity", protect
  the gut's normal flora, help sustain pregnancy, control "established inflammation" (lines 64 to 69); the page also lists "Promoting
  anamnestic response (immunologic memory)" under Treg (line 66). Imbalance is named as the fault: "An imbalance in the relationship
  between proinflammatory TH17 cells and inflammation-suppressing Treg cells appears to increase the risk of inflammatory autoimmune
  diseases, while an imbalance between TH1 and TH2 cells seems to contribute to the risk of allergies and asthma" (line 79).
- Law: none stated.
- Sizes: none stated.
- Conditions: "appears to", "seems to" (line 79): stated as evidence, not settled.
- Cannot do: not stated.
- Depends on: P01-23.
- Place: lines 51, 59, 63 to 69, 79.

## P01-25. The setting of the suppressors comes from outside the body: resident microbes (X-005, immune-kaiser-t4)
- What it is: genes of the gut's resident microbes "may play a significant role in regulating the human immune responses by providing
  a series of checks and balances that prevent the immune system from being too aggressive ... while still remaining aggressive enough
  to recognize and remove harmful pathogens" (line 78). One worked case: a common colon bacterium makes a molecule that dendritic cells
  "engulf, process and present to naive T4-lymphocytes"; this "stimulates the differentiation of the naive T4-lymphocytes into
  anti-inflammatory Treg cells that suppress the activity of proinflammatory TH17 cells. Without colonization ... the proinflammatory
  TH17 cells are not suppressed" (line 79). Germ-free mice are "much more susceptible to allergic asthma and autoimmune diseases";
  feeding them commensals or nematode eggs as newborns "reduces the occurrence" (line 79); germ-free mice accumulate iNKT cells in colon
  and lungs, and colonisation as newborns protected them (line 80).
- Law: none stated.
- Sizes: coevolution "over the past 200,000 year" (lines 78, 100).
- Conditions: lowered exposure (less contact with mud and faeces, antibiotics, sanitation, diet, caesarean births, food processing)
  is named alongside a "dramatically increased" rate of allergies and autoimmune disease in developed countries (line 78): stated as
  growing evidence ("may", line 78).
- Cannot do: not stated.
- Depends on: P01-24.
- Place: lines 77 to 80, 100.
