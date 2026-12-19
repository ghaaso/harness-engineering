# ACC-O5: genetics, the mathematics of many copies read at random (step 2 of the kit's final-design round)

Reader O5, 10 December 2026. Field: how massively parallel copying and reading of coded information is organised and
made accurate (coverage, redundancy, error and the cost of checking). Existing account: `kit-redo/FIELD-GENETICS.md`
(entries B4, B5 and B11 hold what was read of these texts before). In the texts' own terms; nothing is carried over.

**Line numbers.** All places are line numbers of `text.squeezed.txt` in each text's folder under
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\genetics\`, the numbering used by
`STEP2-PARTLY-READ.jsonl` and by `FIELD-GENETICS.md`. That copy is Latin-1 and loses Greek letters, square roots and
the bars of fractions. For symbols only, a UTF-8 copy made with `pdftotext -enc UTF-8` was consulted:
`research-tree/build/units/kit-final/accounts/plain/<key>.utf8.txt` (its line numbers differ and are not used as
places). Where a formula is still flattened in both copies it is given as far as it can be read and marked
"(flattened)"; a reading that is the reader's own is marked "(reader's reading)".

| id | key | lines (squeezed copy) | lines read now | entries |
|---|---|---|---|---|
| X-006 | arxiv-2501.12274-dna-storage-random-access | 1069 | 131-998 (868; 1-130 read before; 999-1069 reference list not read) | O5-1 to O5-10 |
| X-008 | arxiv-1504.02494-proofreading-thermodynamics | 766 | 171-722 (552; 1-170 read before; 723-766 acknowledgements and references not read) | O5-11 to O5-18 |
| X-007 | arxiv-1004.5587-coverage-statistics | 354 | 181-293 (113; 1-180 read before; 294-354 acknowledgements, contributions, references not read) | O5-19 to O5-22 |

---

## X-006. Boruchovsky and others, "Making it to first: the random access problem in DNA storage" (arXiv 2501.12274)

Already in B4: the setting, H(n) - H(n-k) for recovering all, the k = 2 example 1.917, "the code best for all is not
best for one". The entries below are the part not read before.

## O5-1. The random access problem as a sampling problem over the columns of a generator matrix (X-006, arxiv-2501.12274)
- What it is: k information strands are encoded by a k x n generator matrix G over the field F_q; each stored strand
  is a column. A read draws a column uniformly at random with repetition. Strand i is "recovered" when the drawn
  columns span the basis vector e_i. The cost of getting one named strand is the number of draws until that happens.
- Law: "Let τi(G) denote the random variable that counts the minimum number of columns of G that are drawn, until the
  standard basis vector ei ∈ F_q^k is in their F_q-span." Goals: "Tmax(G) := max_{i∈[k]} E[τi(G)] < k" and
  "Tq(n, k) := min Tmax(G)" over rank-k G; "Tq(k) := lim inf_{n→∞} Tq(n, k)"; "T(k) := lim inf_{q→∞} Tq(k)" (lines
  145 to 163). A vector appearing n_x times as a column "has a probability of n_x/n to be selected at each draw"
  (lines 166 to 169). Problem 2 restates it as a probability distribution over the projective points of PG(k-1, q);
  "T̄q(k) = Tq(k)" because any distribution is approached by rational ones realised by a large enough n (lines 171 to
  189).
- Sizes: none beyond the definitions.
- Conditions: Tq values are defined "only when q is a prime power" (line 165). Reads are taken as uniform and
  error-free (from the part read before, B4 item 5).
- Cannot do: the text names determining Tq(n, k) "for general parameters" as "an open and intriguing question" (lines
  195 to 196).
- Depends on: O5-2 (only the span matters).
- Place: section 2, Problems 1 and 2; lines 143 to 191.

## O5-2. Only the span of what was drawn matters (X-006, arxiv-2501.12274)
- What it is: recovering strand i is "equivalent to sampling a collection of columns for which the i-th standard basis
  vector, ei, lies in their F_q-span" (lines 133 to 137). So the order of columns does not matter, and a column can be
  replaced by any multiple of it without change.
- Law: Remark 1: "the order in which the columns show up in the matrix does not matter, and replacing any column by a
  collinear column will result in the same expected number of samples to recover any information strand" (lines 138
  to 141). Example 1's recovery: "if the last two encoded symbols are sampled, the strand x1 can be recovered as x1 =
  -x2 + (x1 + x2)" (lines 131 to 132).
- Sizes: none stated.
- Conditions: linear codes over a field.
- Cannot do: none stated.
- Depends on: none.
- Place: section 2, Example 1 and Remark 1; lines 131 to 141.

## O5-3. The formula for the expected reads to one strand, by counting the subsets that recover it (X-006, arxiv-2501.12274)
- What it is: the expectation for strand i is fixed by how many s-subsets of columns span e_i, for each s. From it,
  many classical code families turn out to give no gain at all for one strand.
- Law: Lemma 1 (quoted from [18]): "α_s^i(G) = |{S ⊆ [n] : |S| = s, ei ∈ ⟨gj : j ∈ S⟩}|" and "E[τi(G)] = nHn −
  Σ_{s=1}^{n−1} α_s^i(G) / C(n−1, s)" (equation 2; lines 209 to 216; the binomial C(n−1, s) is the reader's reading
  of the flattened denominator).
- Sizes: "for various families of codes, e.g. Hamming, simplex, systematic MDS, Golay, Reed-Muller, the random access
  expectation is k" (lines 217 to 218). Earlier: "the identity code, the simple parity code, and MDS codes ... E[τi(G)]
  = k for every i" with a systematic generator matrix; "Tq(k, k) = k" (lines 192 to 195). A geometric construction for
  k = 3: maximum expectation "upper bounded by 0.8822 · 3"; its exact value with optimal parameters "about 0.881542 ·
  3" (lines 219 to 223).
- Conditions: "A significant challenge in the random access problem lies in the difficulty of directly computing
  Tmax(G)" (line 206); for k = 4 the counts are closed-form but "computing its exact value remains challenging"
  (lines 613 to 615).
- Cannot do: see conditions.
- Depends on: O5-1.
- Place: section 2, Lemma 1; lines 192 to 223.

## O5-4. Known bounds before this paper: codes below k, a scaling law, two lower bounds (X-006, arxiv-2501.12274)
- What it is: what earlier work established about how far below k the expected reads for one strand can go.
- Law: "T(k = 2) ≤ 0.914 · 2, T(k = 3) ≤ 0.89 · 3 and for arbitrary k which is a multiple of 4 ... for large enough q:
  Tq(n = 2k, k) ≤ 0.95k" (lines 197 to 200). The rate-1/2 conjecture "below 0.9456k as k → ∞" was resolved; the
  limit "lim_{k→∞} Tq(n=2k,k)/k ≤ (8√3π − 18)/27" (lines 200 to 202; flattened; the reader's reading gives 0.9456,
  matching the conjectured figure). Scaling: "for all positive integers a and k ... T(ak)/(ak) ≤ T(k)/k, showing that
  the per-strand expectation does not increase when the message length is scaled" (lines 203 to 204). Lower bounds:
  "Tq(n, k) ≥ n − [flattened factor in n and n−k] (Hn − Hn−k) and Tq(n, k) ≥ (k+1)/2" (lines 204 to 205; the
  first is flattened in both copies; the second read as (k+1)/2).
- Sizes: 0.914, 0.89, 0.95, 0.9456 (fractions of k), as above.
- Conditions: the 0.95k result for k a multiple of 4 and large q; rate 1/2 means n = 2k.
- Cannot do: the lower bounds "remain well below the best upper bounds currently known" (lines 867 to 870).
- Depends on: O5-1.
- Place: section 2; lines 192 to 205; restated at lines 867 to 870.

## O5-5. Two strands, solved exactly: balance the copies, then choose the share of mixed columns (X-006, arxiv-2501.12274)
- What it is: for k = 2 the best code is found in closed form. The expected reads to a strand depend only on how many
  columns are each strand itself (x1, x2) and how many are each of the q − 1 mixed forms (1, α^i) (a_i). Making the
  counts symmetric lowers both the worst and the average expectation; then the one free share is optimised.
- Law: Claim 1: "E[τ1(G)] = 1 + x2/(x − x2) + Σ_{i=0}^{q−2} a_i/(x − a_i)" (equation 3) and the same with x1 for
  τ2 (equation 4), by conditioning on the first draw, after which the wait is geometric "with success probability
  (x − x2)/x" (lines 247 to 263). Lemma 2: if x1 > x2, the matrix G' = [G | Ĝ] (Ĝ with the two unit columns
  swapped) has "Tmax(G') < Tmax(G) and x1(G') = x2(G')" (lines 264 to 281). Lemma 3: the same for unequal a_i, a_j,
  the difference being "x(−a_i² − a_j² + 2a_i a_j)" over a positive denominator, negative when a_i ≠ a_j (lines 283
  to 294). "both Lemma 2 and Lemma 3 reduce not only the maximum random-access expectation but also the average"
  (lines 295 to 296). With x1 = x2, a := a_i, x = 2x1 + (q − 1)a: "Tmax(G) = 1 + x1/(x1 + (q − 1)a) + (q − 1)a/(2x1 +
  (q − 2)a)" (equation 5, lines 297 to 301). The optimum share a* is linear in x1 (equation 7, lines 305 to 310;
  the coefficient is flattened in both copies). Theorem 1: "Tq(2) = 1 + (2q² − q(√2+1) − 2 + √2) / (q²(1+√2) −
  q(2+√2))" (line 303 to 304; read from the derivation's last line, line 327 to 329). Corollary 1: "T(2) = lim inf_{q→∞}
  Tq(2) = 1 + 2/(√2+1) ≈ 0.914 · 2" (line 333; the root signs are partly lost; the value 1.828 = 0.914 · 2 checks).
- Sizes: Figure 1 plots Tq(2)/2 between about 0.91 and 0.96 for prime powers q from 2 to 157 (lines 336 to 345).
  The result "confirms the optimality of the construction in [4, Theorem 12]" (lines 331 to 332).
- Conditions: a* "is not generally an integer"; x1 can be chosen so that a* is "arbitrarily close to an integer"
  (lines 312 to 313). The symmetrising step doubles the number of columns (G' is 2 x 2n).
- Cannot do: for general k it is not proven that the symmetric (uniform) structure is optimal (lines 859 to 866).
- Depends on: O5-2 (only non-collinear columns need be considered, lines 237 to 240).
- Place: section 3, Claim 1, Lemmas 2 and 3, Theorem 1, Corollary 1, Figure 1; lines 228 to 345.

## O5-6. Recovery completeness and the graph picture: a strand is recovered exactly when its component holds a cycle (X-006, arxiv-2501.12274)
- What it is: a code whose columns have weight 1 (a strand alone) or weight 2 (a combination of two strands) is read
  as the complete graph K_k: weight-1 columns are vertices, weight-2 columns are edges. If two distinct edges between
  the same pair, or one edge from each side of any cycle, always let the strands on the cycle be solved, then whether
  a strand is recovered depends only on the shape of what has been collected.
- Law: Definition 1 (recovery complete): "1. For any i, j ∈ [k], given two distinct columns g, g' ∈ E_{i,j}, it is
  possible to recover the basis vectors ei and ej" and "2. Suppose we collect one column each from E_{j1,j2},
  E_{j2,j3}, ..., E_{jm,j1} so all the ji's are different and the edges ... form a cycle in K_k of length m ≤ k. Then,
  it is possible to recover the basis vectors corresponding to the indices j1, ..., jm" (lines 361 to 367). A collected
  vertex counts as "a cycle of length 1", an edge collected twice (non-collinear) as "a cycle of length 2" (lines 514
  to 516). Claim 3: "The information strand corresponding to the vertex Vi ∈ K_k can be recovered if and only if Vi
  belongs to a connected component in T that contains a cycle" (lines 518 to 519); proof by backtracking along a path
  from the cycle: "Using u and the edge of P incident to u, we can recover the preceding vertex on P" (lines 520 to
  525).
- Sizes: Figure 2 shows six recovery sets for strand 1 over K_3; Figure 3 shows some (not all) over K_4 (lines 505 to
  547).
- Conditions: columns of weight 1 or 2 only (line 350).
- Cannot do: "the scenarios in Figure 3 are not all of the possibilities for recovering V1 in K4" (lines 529 to 530).
- Depends on: O5-7 (a construction that is recovery complete).
- Place: section 4 opening and 4.2 opening; lines 346 to 369, 495 to 547.

## O5-7. Building recovery-complete codes: sum-free sets and B_{k-1} sequences fix the field size (X-006, arxiv-2501.12274)
- What it is: each edge column is (1, β^s) on its pair of coordinates, β a primitive element. Choosing the exponents s
  from a set with no additive coincidences makes every required determinant non-zero, so the code is recovery
  complete. The size of that set sets how large the field must be.
- Law: k = 3: the matrix G3(x) has the 3 unit columns and x columns in each of E_{1,2}, E_{1,3}, E_{2,3}
  (equation 8, lines 371 to 385). Claim 2: if the 3x exponents are distinct and "s ≢ r + ℓ mod (q − 1)" for all
  distinct s, r, ℓ, G3(x) is recovery complete (lines 386 to 408); the cycle determinant is "β^s + β^(r+ℓ)" (line 405).
  This "is identical to the construction of sum-free sets"; over an abelian group of order n odd "there exists a
  sum-free set of size at least n(1/3 − 1/(3n))" (lines 409 to 413; the fraction is the reader's reading of the
  flattened "13n"). General k, Construction 1: a set S of size at least x·C(k,2) such that "ε1 i1 + ε2 i2 + ... + εk' ik'
  ≢ 0 mod (q − 1)" for any k' ≤ k distinct elements, each ε ∈ {−1, 1}, at least one positive and one negative
  (equation 10, lines 420 to 424); Gk(x) = [I_k | E_{1,2} | ... | E_{k−1,k}] (equation 11, lines 425 to 436). Theorem 2
  (from [7]): for q = 2^(tk) there exist 2^t + 1 integers whose (k−1)-fold sums "are all different mod q − 1" (a
  B_{k−1} sequence; lines 437 to 443). Lemma 4: with "q = 2^(tk), where t = ⌈log2(x·C(k,2) − 1)⌉" such S exists and
  Gk(x) is recovery complete (lines 444 to 487; the cycle determinant at lines 476 to 485).
- Sizes: the field may be taken of characteristic 2 "allowing us to disregard signs" (lines 384 to 385). For k = 3
  "our construction still ensures q = O(x)", against the optimal "x ≤ (q−1)/2" of [19] (lines 415 to 418). For general
  k the field size is q = 2^(tk) as above.
- Conditions: q a power of 2 in the construction (line 412); exponents in {0, ..., q − 2}.
- Cannot do: for k = 3 the requirement on q is weaker than that of [19] ("superior to ours", lines 415 to 417).
- Depends on: O5-6.
- Place: section 4.1, Claim 2, Construction 1, Theorem 2, Lemma 4; lines 370 to 487.

## O5-8. Extra plain copies of each strand lower the expectation; the best ratio of plain to mixed copies (X-006, arxiv-2501.12274)
- What it is: in Gk(x) each strand appears once alone. Appending y − 1 more copies of the identity gives Gk(x, y) with y
  plain copies of each strand and x mixed columns per pair. The plain copies can be added without breaking recovery
  completeness, and they lower the expected reads; there is a best ratio α = y/x.
- Law: "by repeating these columns multiple times, we can reduce the random access expectation. Importantly, such
  repetition does not affect the recovery completeness of the matrix" (lines 488 to 492). k = 3, Lemma 5: an upper
  bound on lim_{x→∞} Tmax(G3(x, αx)) as a rational function of α (line 555; flattened; proved in Appendix A, lines 875
  to 997, from Corollary 4.8 of [19], each of five terms taken to its limit as x → ∞). "the minimum of this expression is
  attained at approximately α = 0.834"; Corollary 2: "Tmax(G3(x, 0.834x)) ≤ 2.645 = 0.88166 · 3" (lines 556 to 559).
  The exact limit from [6] is a ratio of polynomials in α of degree 5 (lines 560 to 563; flattened); "the optimal value
  of α is 0.833968 and for that value lim_{x→∞} Tmax(G3(x, αx)) ≈ 0.881542 · 3" (lines 564 to 565). k = 4: Lemma 6
  gives closed-form counts α_s^i(G4(x, y)) in five ranges of s, from α_1^i = y to α_s^i = C(6x+4y, s) "for 3x + 3y + 1 ≤ s
  ≤ 6x + 4y − 1" (lines 566 to 612): "any s-set for s ≥ 3x + 3y + 1 will recover e1" (line 610), and the counts "did not
  depend on e1" (lines 611 to 612). Proposition 1: "T(4) ≤ 0.863814 · 4" (line 617), obtained with the computer
  algebra system Magma (lines 613 to 616).
- Sizes: Figure 4 plots Tmax(G4(x, y))/4 for x = 5, 10, 100, 1000 against α = y/x from 0 to 2, values between about
  0.86 and 0.92 (lines 626 to 635). Proposition 1 uses α = 0.95 (line 722). In [19] y = x (α = 1) gave 0.8822 · 3
  (lines 549 to 553).
- Conditions: asymptotic in x (many columns); y must scale with x ("y = αx") for the strict gain (lines 552 to 553).
- Cannot do: exact Tmax(G4(x, y)) "remains challenging" (lines 613 to 615).
- Depends on: O5-6, O5-7, O5-3.
- Place: section 4.1 end, 4.2.1, 4.2.2, Appendix A; lines 488 to 494, 548 to 617, 875 to 997.

## O5-9. Any number of strands: a tree-counting bound gives π²/12 per strand in the limit (X-006, arxiv-2501.12274)
- What it is: for general k, reads are treated as drawing vertices (probability P each) and edges (probability p
  each) of K_k. A strand fails to be recovered after r draws only if nothing touching it was drawn, or it sits in a tree
  (a component without a cycle). Counting those trees with Cayley's formula bounds the expected reads.
- Law: "Each edge is collected with probability p = x/(ky + C(k,2)x), and each vertex with probability P = y/(ky +
  C(k,2)x)" (lines 636 to 641). "E[τ1] = 1 + (1 − P) + Σ_{r≥2} Pr(τ1 > r)" (equation 13, line 643). Observation 1: "as
  we are interested in the asymptotic behavior ... we can assume that the same copy of an edge cannot be collected
  twice ... by taking x to infinity, we can make the probability of collecting the same copy twice arbitrarily small"
  (lines 646 to 648). Strand 1 is not recovered at round r ≥ 2 only if "(i) Hr does not contain any components that
  involve vertex 1, or (ii) Vertex 1 belongs to a tree containing ℓ + 1 ≤ k vertices" (lines 649 to 653). Theorem 3:
  "E(Case i) = (1 − (k − 1)p − P)² / ((k − 1)p + P)" and E(Case ii) = "(k − 1)p · v(2 − v)/(1 − v)² + Σ_{ℓ=2}^{k−1}
  C(k−1, ℓ)(ℓ + 1)^(ℓ−1) ℓ! p^ℓ / (1 − u)^(ℓ+1)" with "v = C(k−2, 2)p + (k − 2)P and u = C(k−ℓ−1, 2)p + (k − ℓ − 1)P"
  (lines 655 to 661; the binomials and powers are the reader's reading of the flattened text, guided by the proof at
  lines 676 to 720); "T(k) ≤ min_{p,P : kP + C(k,2)p = 1} 1 + (1 − P) + E(Case i) + E(Case ii)" (equation 14, lines 664 to
  667). Cayley's formula: "there are (ℓ + 1)^(ℓ−1) distinct trees" on ℓ + 1 vertices, "collected in (ℓ)! different
  orders" (lines 687 to 689). Corollary 3, with the symmetric choice "p = P = 1/(k + C(k,2)) = 2/(k² + k)" (line 741):
  an explicit bound on T(k) (lines 743 to 752), with E(Case i) = (k − 1)²/(2(k + 1)), which "goes to k/2" (lines 761 to
  764), the first part of Case ii going "to k/8" (line 773; flattened "18 k"), and "lim inf_{k→∞} T(k)/k ≤ π²/12 ≈
  0.822467" (lines 753 to 756, 833 to 836). The limit is taken inside the sum by dominated convergence, each summand
  tending to "1/(2(ℓ + 1)²)" (lines 798 to 832): 1/2 + 1/8 + (π²/12 − 5/8) = π²/12.
- Sizes: Theorem 3 with k = 4, α = 0.95 gives "T(4) ≤ 0.86375 · 4", slightly below Proposition 1's 0.863814 · 4
  because it assumes no copy is drawn twice; "as x → ∞ ... the two bounds converge" (lines 722 to 726). Figure 5:
  T(k)/k bound for k = 100, 500, 1000, 5000 against α from 1 to 100, values about 0.79 to 0.82 (lines 727 to 736).
  Figure 6: T(k)/k bound from Corollary 3 for k from 20 to 200, values from about 0.88 down toward 0.82 (lines 839 to
  850).
- Conditions: asymptotic in x (Observation 1). "Computations in Magma suggest that the optimum of the expression in
  equation 14, is achieved when p ≠ P (as can be seen in Figure 5). Unfortunately, such asymmetric choices make the
  analysis cumbersome" (lines 737 to 740): the stated bound uses the symmetric choice, not the optimum.
- Cannot do: the bound is an upper bound; the optimum over p and P is left open (lines 871 to 873).
- Depends on: O5-6, O5-7, O5-8.
- Place: section 4.2.3, equation 13, Observation 1, Theorem 3, Corollary 3, Figures 5 and 6; lines 620 to 850.

## O5-10. What the paper leaves open (X-006, arxiv-2501.12274)
- What it is: the conclusion's list of unsettled questions about the random access expectation.
- Law: "1. ... we wonder whether it holds that T(k+1)/(k+1) ≤ T(k)/k for all k? If that is true, what is the limit of
  T(k)/k"; "2. In all existing constructions that achieve a small random-access expectation ... the marginal
  distribution of vectors of weight m is uniform. However, it had not been formally proven that this uniformity is the
  optimal structure ... For k = 2, we have shown that the optimal matrix adheres to this uniform structure"; "Even when
  we restrict ourselves to matrices whose columns have weight at most two ... it is still unknown whether the symmetric
  pattern is truly best. We conjecture that it is"; "3. ... these bounds remain well below the best upper bounds";
  "4. ... optimize p and P given k" (lines 851 to 873).
- Sizes: none beyond O5-4.
- Conditions: none stated.
- Cannot do: as listed.
- Depends on: O5-4, O5-5, O5-9.
- Place: section 5; lines 851 to 873.

---

## X-008. Rao and Peliti, "Thermodynamics of accuracy in kinetic proofreading: dissipation and efficiency trade-offs" (arXiv 1504.02494)

Lines read now: 171 to 722 (552 lines; 1 to 170 read before, in B5; 723 to 766 acknowledgements and references not
read). Already in B5: the irreversible step and its entropy cost, energetic against kinetic discrimination, "one
network, several regimes", the general scheme, the named limit of uncorrelated steps. Symbols: ε driving force, ω
overall rate scale, γ energetic discrimination constant (difference of binding free energy, right against wrong), δ
kinetic discrimination constant (difference of activation free energy), F catalytic rate, ξ error rate, τ mean step
time, η efficiency (lines 295 to 312; Greek letters from the UTF-8 copy).

## O5-11. Where discrimination lives: in the rate constants, not in the network's shape; the final step does not discriminate (X-008, arxiv-1504.02494)
- What it is: the worker undergoes the same reactions with any candidate, so the network's layout is the same for
  right and wrong; the difference sits only in the rate constants, either as a binding-energy difference (energetic) or
  as a lower activation energy for the right one (kinetic). The final catalysis step is taken as the same for all
  candidates. A second kind of correlation, "relay proofreading", is named.
- Law: "the network topology does not discriminate ... the substrates discrimination is embedded in the rate
  constants" (lines 174 to 178); energetic: "differences of chemical complex binding energies (the typical example is
  DNA replication and RNA transcription ...)"; kinetic: "the activation energies related to the reaction involving the
  right substrate are lower" (lines 178 to 187). Final catalysis: "these rates are the same for all the substrates,
  since there is no substrate discrimination in this step ... the region of the enzyme involved in the discrimination
  is located far from that involved in the final binding" (lines 188 to 192). Relay proofreading: after proofreading
  the worker passes to "a lower free-energy enzyme state. From this lower energy state, the reaction continues without
  proofreading, but when the enzyme catalyses the final reaction, the high-energy state is restored ... an effective
  reduction of the error rate can be achieved without increasing the energetic discrimination constant by properly
  tuning the rate constants" (lines 165 to 172).
- Sizes: none stated.
- Conditions: assembly with competing candidates; the first kind of correlation (several candidates in a queue inside
  the network) is at lines 159 to 164.
- Cannot do: none stated.
- Depends on: none.
- Place: section 2; lines 165 to 192.

## O5-12. The three kinetic measures, read off the steady state (X-008, arxiv-1504.02494)
- What it is: the process is a Markov jump process on the worker's states; it settles to a unique steady state, and the
  error rate and the mean time per step are computed from the steady-state flows into wrong and right product.
- Law: master equation "ṗi(t) = Σ_{j(≠i)} [kij pj(t) − kji pi(t)]" (equation 2, lines 193 to 199); "this kind of
  processes evolves towards a unique steady state" (lines 200 to 201). Error rate "ξ ≡ (rate of wrong catalysis: Jw) /
  (total rate of catalysis: Jw + Jr)" (equation 3, lines 211 to 214). Mean step time "τ ≡ 1 / (total rate of catalysis:
  Jw + Jr)", from "mean first passage time of absorption in the final product state" (equation 4, lines 215 to 220).
- Sizes: none stated.
- Conditions: steady state only; "we shall not describe ... the transient initial stochastic dynamics" (lines 201 to 203).
- Cannot do: the transient.
- Depends on: O5-11.
- Place: section 2; lines 193 to 220.

## O5-13. The thermodynamic account per step, and a measure of efficiency between 0 and 1 (X-008, arxiv-1504.02494)
- What it is: the energy cost of checking is counted as entropy per completed step: what is lost irreversibly
  (production), what is exchanged with the reservoirs (flow), and the order gained in the product (change). Their ratio
  defines an efficiency of proofreading.
- Law: entropy production "Ṡi ≡ ½ Σ' [kij pj − kji pi] ln(kij pj / kji pi)" ("probability flux" times "affinity") and
  flow "Ṡe ≡ −½ Σ' [kij pj − kji pi] ln(kij / kji)" (equations 5 and 6, lines 228 to 236); "The primed sums ... exclude
  the final catalysis transition" (line 237). Balance "−d/dt Σ pi ln pi = Ṡi + Ṡe − Ṡc" (equation 7, lines 238 to 241).
  Per step: "∆iS ≡ τ Ṡi" (8), "∆eS ≡ τ Ṡe" (9), "∆cS ≡ τ Ṡc" (10) (lines 247 to 259). "the fewer errors occur, the more
  ordered is the final state, and the smaller is ∆cS" (lines 262 to 263). Efficiency: "η ≡ ∆cS/∆eS = 1 + ∆iS/∆eS"
  (equation 11, lines 267 to 270); "Since both ∆cS and ∆eS are negative and ∆iS is positive, this expression yields a
  value lying between 0 and 1" (lines 271 to 272). For the plain scheme "∆cS = −1/(p̄r + p̄w) [p̄r ln(p̄r/p̄&) + p̄w
  ln(p̄w/p̄&)]" (equation 18, lines 335 to 337).
- Sizes: none stated.
- Conditions: the irreversible catalysis steps are left out of production and flow, since "these transitions merely
  describe the succession of the enzymatic assembly steps and do not take part in the discrimination itself" (lines 223
  to 227); had they been included "its contribution to the entropy production would have been finite" (lines 279 to
  281). The processes are exothermic, so ∆eS < 0 (lines 254 to 256).
- Cannot do: none stated.
- Depends on: O5-12.
- Place: section 2, "Thermodynamic description"; lines 222 to 281.

## O5-14. One check, no proofreading (Michaelis-Menten): speed helps in one regime and hurts in the other, and the two discriminations do not add (X-008, arxiv-1504.02494)
- What it is: the worker binds a candidate and completes. With energetic discrimination, error falls as the process is
  slowed toward equilibrium; with kinetic discrimination, error falls as it is driven faster, at a rising energy cost.
  The best error uses only the larger of the two discriminations.
- Law: rates "k+r = ω e^(δ+ε), k−r = ω e^δ, k+w = ω e^ε, k−w = ω e^γ" (equation 12, line 295 to 296). Steady state
  equations 13 to 15 (lines 313 to 324). Error rate "ξ ≡ F p̄w / (F p̄w + F p̄r) = (e^δ ω + F) / ((e^γ + 1) e^δ ω + (e^δ + 1)
  F)" (equation 16, lines 325 to 329; the reader's reading of the flattened fraction, which gives 1/(e^γ + 1) as F → 0
  and 1/(e^δ + 1) as F → ∞). Mean step time "τ ≡ 1/(F p̄w + F p̄r)" (equation 17, lines 330 to 332). The error is
  monotonic in F, so F is eliminated and time, dissipation and efficiency are written as functions of the error (lines
  338 to 344). Energetic regime "(γ > δ), ξ monotonically increases for increasing catalytic rate. The minimum error rate
  is thus achieved in a quasistatic condition, i.e., vanishing catalysis, F → 0. In this limit, the mean step time
  diverges, the dissipation vanishes and the efficiency reaches unity" (lines 345 to 348). Kinetic regime "(δ > γ), ξ is
  monotonically decreasing with increasing F ... the faster the process, the more discriminating it becomes, but this
  is accompanied by a larger dissipation" (lines 351 to 354). "ξmin = 1/(e^max{δ,γ} + 1) ≃ e^(−max{δ,γ})" (equation 19,
  line 356); "Since only the maximum between the δ and γ contributes ... there is no way of enhancing the
  discriminatory power of the model by combining the discrimination factors" (lines 357 to 359). "the efficiency-error
  trade-off in the kinetic discrimination regime exhibits a maximum in correspondence to the relative minimum of the
  dissipation. As the kinetic discrimination constant increases this maximum tends to one" (lines 362 to 365). "In the
  simple MM scheme, all the dissipated energy is spent to drive the process faster and not to proofread the outcome"
  (lines 367 to 368).
- Sizes: Figure 3 (lines 374 to 407): γ = 3, ε = 10, ω = 1 with δ = 0 (purely energetic), δ = 6 and δ = 12 (mainly
  kinetic); panel (d) δ = 6, 8, 10. Axes: error rate from about 10^-5 to 0.1 or 1; mean step time from about 10^-3 to
  10^3; efficiency from 0.80 to 1.00 (a, c) and 0.93 to 1.00 (d). The time-error and dissipation-error trade-offs "are the
  same of those obtained by copolymerization models [16]" (lines 360 to 361).
- Conditions: two competing candidates, no correlation between steps; the analysis "essentially reproduces that of
  [16]" (lines 289 to 291).
- Cannot do: "In order to overstep the error rate thresholds obtained with the MM one needs a chemical mechanism in
  which the chemical energy provided by the environment is exploited to proofread the outcome" (lines 369 to 372).
- Depends on: O5-12, O5-13.
- Place: section 3, equations 12 to 19, Figure 3; lines 282 to 407.

## O5-15. A driven proofreading pathway (Ninio-Hopfield): the error is squared, the discriminations of the proofreading step add, and the best error still needs zero speed (X-008, arxiv-1504.02494)
- What it is: a chemical force is coupled to a cycle (free worker, bound, activated, back to free through the
  proofreading exit), so that energy from outside drives rejection, more likely for the wrong candidate. Discrimination
  can act at the first binding and at the proofreading exit.
- Law: the cycle consumes "A + εi + εp" per turn (lines 413 to 415, 427 to 428). Rates of the second and proofreading
  reactions: "h+r = ωi e^εi, h−r = ωi, K+r = ωp e^(−δp), K−r = ωp e^(εp−δp)"; "h+w = ωi e^εi, h−w = ωi, K+w = ωp,
  K−w = ωp e^(εp+γ)" (equation 20, lines 436 to 439). "in the purely energetic discrimination regime the minimum
  achievable error rate equals the square of that obtained by the MM model (i.e., the equilibrium value)" (lines 492 to
  494). With kinetic discrimination too: "ξmin ≃ e^−(max{γ,δ}+γ+δp)" (equation 21, line 497). "although the
  discrimination factors of the first reaction pathway do not mix to reduce the error rate, those of the proofreading
  reaction do" (lines 499 to 501). "The presence of the kinetic factor also speeds up the assembly at the price of a
  larger free-energy consumption ... the process becomes more efficient, too" (lines 503 to 505). "the minimum error rate
  is always achieved in the vanishing catalysis rate limit. In this regime all the free energy provided to the system is
  spent to proofread at the expense of the process speed. Hence, both the mean step time and the dissipation diverge
  approaching the minimum error rate" (lines 506 to 509).
- Sizes: Figure 5 (lines 447 to 488): ε = 10, ω = 1, γ = 3 and (δ, δp) = (0, 0), (6, 0), (0, 6), (6, 6); the other
  constants ωi, ωp, εi, εp "are those which minimize the error-rate function ξ", "consistent with the values predicted by
  Hopfield". Axes: error rate about 10^-7 to 0.01; mean step time to about 10^11; dissipation per step to about 10^8;
  efficiency 0 to 1. The dashed curve is "the equilibrium error rate for γ = 3". "kinetic and energetic discrimination
  regimes yield a resulting lower error rate only when they cooperate in the proofreading pathway"; "when the kinetic
  discrimination predominates on the first pathway the process becomes faster, more dissipative and more efficient";
  "high efficiency at lower error rates appears as a general trait of the kinetic discrimination for simple models"
  (lines 480 to 488).
- Conditions: "the chemical forces are equal for any substrate and the related affinity A is the same" (lines 415 to
  416). The result differs from [16] owing to "a different design of the free enthalpy landscape" (lines 501 to 503).
- Cannot do: the least error is reached only as speed goes to zero (above).
- Depends on: O5-14.
- Place: section 4, equations 20 and 21, Figures 4 and 5; lines 366 to 509.

## O5-16. Many driven cycles in a ladder (Murugan-Huse-Leibler): each cycle multiplies accuracy, and each costs time, energy and efficiency (X-008, arxiv-1504.02494)
- What it is: N forces of equal affinity drive N cycles of a "railroad" network, pushing toward product on one chain
  and back toward the free worker on the other; each rung discriminates. More cycles give exponentially lower least
  error, at rising time and dissipation per step and falling efficiency.
- Law: "the minimal error rate (with given value of the energetic discrimination constant γ) depends on the network
  topology, i.e., on the number of cycles appearing in the reaction graph" (lines 513 to 515); the railroad scheme "as
  the most efficient one among a large class of reactions" (lines 516 to 517). Rates "ur = ωu e^(εU+δ), dr = ωu e^δ,
  f+ = ωf, f− = ωf e^(−εf)"; "uw = ωu e^εu, dw = ωu e^γ, b+ = ωb, b− = ωb e^(−εb)" (equation 22, lines 532 to 534); the
  first stage is taken as non-discriminating, "k+r = k+w = ω e^ε and k−r = k−w = ω" (lines 526 to 528). Energetic:
  "the minimum error rate decreases exponentially as the number of cycles increases (ξmin ∼ e^−(N+1)γ). However, when the
  number of cycles increases, both the mean step time and the dissipation per step increase, for equal values of the
  discrimination constants and error rate ... the efficiency ... accordingly decreases" (lines 541 to 545). Kinetic: "The
  network needs at least two cycles to achieve error rates lower than that of the MM model, for equal values of the
  constants (ξmin ∼ e^−Nδ)" (lines 547 to 548). "the most effective proofreading action is thus the result of the
  optimal combination of the network topology and discrimination regime" (lines 549 to 550).
- Sizes: Figure 7 (lines 563 to 604): N = 1, 2, 3; panels (a to c) γ = 3, δ = 0, εu = εf = εb = 8 (other constants
  minimising ξmin); panel (d) γ = 0, δ = 3, ω = 1, ε = 10, with εu = 8, εf = 9, εb = 9, ωu = 0.1, ωf = 10, ωb = 10.
  Axes: error rate about 10^-6 to 1; mean step time to about 10^10; dissipation to about 10^13; efficiency 0 to 0.25.
- Conditions: the one-cycle model "is very similar to Hopfield scheme, except for the non-discriminating pathways &
  ⇋ ys0. We thus suppose that these last pathways, detaching the free enzyme state from the part of the network
  performing the proofreading, spoil the discrimination in the kinetic regime" (lines 598 to 601). Energetic and
  kinetic regimes are analysed separately "to simplify" (lines 538 to 540).
- Cannot do: the mixed regime in the many-cycle model is not analysed (lines 538 to 540).
- Depends on: O5-15.
- Place: section 5, equation 22, Figures 6 and 7; lines 510 to 604.

## O5-17. When an error lowers the next step's discrimination: the loss is small (X-008, arxiv-1504.02494)
- What it is: consecutive steps are made dependent: after a wrong product the worker returns to a "wrong" free state
  whose discrimination constants are smaller. The overall error and costs come out close to those of the plain scheme
  with the "right" state's constants.
- Law: two copies of the plain network joined by the catalysis steps; "the discrimination constants related to the
  wrong network, γw and δw, are smaller than those for the right network, γr and δr" (lines 555 to 617). Error rate
  "(p̄(w)w + p̄(r)w) / (p̄(w)w + p̄(w)r + p̄(r)w + p̄(r)r)" and mean step time "1 / (F (p̄(w)w + p̄(w)r + p̄(r)w + p̄(r)r))"
  (equation 23, lines 619 to 623). "ξmin = (e^γw + 1)/(e^(γr+γw) + 2e^γw + 1) ≃ ((1 + e^γw)/e^γw) e^(−γr)" in the
  energetic regime and the same with δ in the kinetic regime (equation 24, lines 631 to 641). "the discrimination loss
  due to a wrong outcome only slightly influences the global behavior ... for high values of γr and δr the difference
  between the nearest-neighbor and the simple MM model becomes negligible" (lines 678 to 681). In a proofreading scheme
  with such correlations the influence is expected to be smaller still, since wrong incorporations are fewer (lines
  682 to 686).
- Sizes: Figure 9 (lines 642 to 677): energetic γw = 2, γr = 5; kinetic δw = 2, δr = 5; ε = 10, ω = 1; error rate axis
  0.01 to 1. "Remarkably, the reduction of the network discriminatory power is small."
- Conditions: catalytic rate F the same for all four outcomes (lines 611 to 613). "we cannot express the error rate as
  a function of the catalytic rate in the general case (with four discrimination parameters). We will thus limit our
  analysis to the cases of purely energetic and purely kinetic discrimination" (lines 625 to 628).
- Cannot do: the mixed case. The result is "not in contradiction with the effective role of correlations in biological
  systems": in template-assisted assembly they "can influence the internal rate constants when interaction with
  multiple substrates is taken into account" (lines 686 to 692).
- Depends on: O5-14.
- Place: section 6, equations 23 and 24, Figures 8 and 9; lines 551 to 692.

## O5-18. The competing requirements and the regime that serves two at once (X-008, arxiv-1504.02494)
- What it is: the conclusions: an assembly process must keep error under a threshold, duration short and energy use
  low at once; a kinetic discrimination step was found to improve both speed and efficiency for a given error.
- Law: "The error rate should be lower than a threshold, the average duration of the process should not be too long,
  and the free-energy consumption should not be too large. It is likely that the detailed mechanisms of naturally
  occurring processes have evolved to optimize some combination of these quantities" (lines 695 to 699). "the
  correlations do not significantly modify the performance of the mechanism" (lines 704 to 705). "We have identified a
  regime in simple proofreading models in which the introduction of a kinetic discrimination step improves both the
  speed and the efficiency of the process for a given discrimination rate" (lines 709 to 711).
- Sizes: none stated.
- Conditions: "simple proofreading models" (line 710).
- Cannot do: "We can however envisage more general situations, in which hidden correlations show up"; extension to
  external species of varying concentration, driving the system "out of equilibrium in several modes", is future work
  (lines 705 to 719).
- Depends on: O5-14, O5-15, O5-16, O5-17.
- Place: section 7; lines 693 to 722.

---

## X-007. Evans, Hower and Pachter, "Coverage statistics for sequence census methods" (arXiv 1004.5587)

Lines read now: 181 to 293 (113 lines; 1 to 180 read before, in B4; 294 to 354 acknowledgements, author contributions
and references not read). Already in B4: pieces starting at random form a Poisson coverage with mean (start rate) x
(mean length); with exponential lengths coverage is a birth-and-death process; the uniform assumptions fail in
practice. Symbols: ρ the rate at which fragments start, μ the fragment-length distribution, λ the rate when μ is
exponential, X the coverage function, X0 its value at a fixed point (Greek letters from the UTF-8 copy).

## O5-19. The rises and falls of coverage form a branching tree with a geometric number of offspring per level (X-007, arxiv-1004.5587)
- What it is: an excursion of the coverage function from 0 back to 0 is read as a tree: each time the coverage rises
  from k to k + 1 a child is added at height k + 1. With exponential lengths, the number of children of a vertex at
  height k is geometric, so the tree is a Galton-Watson tree whose offspring law changes with the height.
- Law: "P{a vertex at height k has n offspring} = (ρ/(ρ + λk))^n · λk/(ρ + λk), which is the probability of n failures
  before the first success in a sequence of independent Bernoulli trials where the probability of success equals
  λk/(ρ + λk)" (lines 179 to 182; the first factor's exponent read from the sentence that follows it). "The resulting
  tree is a Galton-Watson tree with generation-dependent offspring distributions" (lines 176 to 178).
- Sizes: none stated.
- Conditions: exponential fragment lengths (section 3.1; transition probabilities at lines 165 to 170, part read before).
- Cannot do: none stated.
- Depends on: B4 item 4 (the birth-and-death coverage).
- Place: end of section 3.1; lines 171 to 182 (171 to 180 read before; given here because the law ends at 182).

## O5-20. Any length distribution: the chance that coverage rises next, from the empty wedge of the planar Poisson process (X-007, arxiv-1004.5587)
- What it is: fragments are points of a Poisson process in the plane of (start, length). Given coverage k at a point,
  the next change is a rise if no covering fragment ends before the next fragment starts. That chance, p(k), gives an
  approximate jump chain and again a Galton-Watson tree, now with offspring law p(k)^n (1 − p(k)).
- Law: "if μ is exponential with rate λ, then conditional on X0 = k this is ρ/(ρ + kλ)" (lines 187 to 188). "Let T
  denote the time until the next segment comes along. This random variable has an exponential distribution with rate
  ρ and is independent of X0" (lines 189 to 190). The k covering fragments lie in "A := {(t, l) : −∞ < t ≤ 0, −t < l <
  ∞}" and are distributed by "ρ m ⊗ μ(B) / ρ m ⊗ μ(A)" (lines 191 to 200); for a rise none may lie in "{(t, l) : −∞ < t ≤
  0, −t < l < T − t}" ("these segments end before time T"), probability "(∫_T^∞ μ((u,∞)) du / ∫_0^∞ μ((u,∞)) du)^k"
  (lines 201 to 207). So "p(k) = ∫_0^∞ (∫_t^∞ μ((u,∞)) du / ∫_0^∞ μ((u,∞)) du)^k ρ e^(−ρt) dt" (lines 207 to 213; the
  limits are the reader's reading of the flattened integral). Jump chain: "P(i, j) = 1 if i = 0 and j = 1; p(i) if i ≥
  1 and j = i + 1; 1 − p(i) if i ≥ 1 and j = i − 1; 0 otherwise" (lines 213 to 222). "P{a vertex at height k has n
  offspring} = p(k)^n (1 − p(k))" (lines 223 to 225).
- Sizes: none stated.
- Conditions: stationarity ("We observe X at some fixed 'time' – which might as well be 0 because of stationarity",
  lines 185 to 186); the chain is "A reasonable approximation to the jump skeleton Z of X" (line 213), not exact.
- Cannot do: the text does not bound the error of that approximation (none stated).
- Depends on: O5-19.
- Place: section 3.2, Figure 3; lines 184 to 225.

## O5-21. All fragments of one length L: a closed recursion in the mean coverage θ = ρL (X-007, arxiv-1004.5587)
- What it is: with fixed length L the rise probability depends only on the mean coverage θ and on k; it falls as k
  grows, by a simple recursion.
- Law: "μ((u, ∞)) = 1 for u < L, 0 for u ≥ L", "∫_t^∞ μ((u, ∞)) du = L − t for t < L, 0 for t ≥ L" (lines 226 to 233).
  "p(k) = θ e^(−θ) ∫_0^1 w^k e^(θw) dw for k ≥ 1, where θ := ρL = E[X0]" (lines 234 to 243). By parts "p(k) = θ e^(−θ)
  q(k)" with "q(k) = e^θ/θ − (k/θ) q(k − 1) for k ≥ 2" (lines 243 to 249), giving "the recursion p(k) = 1 − (k/θ) p(k −
  1), k ≥ 2, with p(1) = 1 − 1/θ + e^(−θ)/θ" (lines 250 to 252; the reader's reading of the flattened fractions, checked
  against the integral). The explicit solution is a finite alternating sum in θ^j/j! plus a term in e^(−θ) (lines 253
  to 257; flattened: "p(k) = (k!/θ^k) Σ_{j=0}^{k} (−1)^(k−j) θ^j/j! + (−1)^(k−1) k! e^(−θ)/θ^k" is the reader's reading).
- Sizes: none stated.
- Conditions: all fragment lengths equal L ("μ is the point mass at L", line 226).
- Cannot do: none stated.
- Depends on: O5-20.
- Place: section 3.2, Example 3.2.1; lines 226 to 257.

## O5-22. The (position, length) picture as a null model for finding bias (X-007, arxiv-1004.5587)
- What it is: since randomly sequenced fragments should form a planar Poisson process in (position, length), drawing
  real fragments in that plane shows departures from uniform sampling by eye; and trees built from real coverage can
  be tested against the Galton-Watson trees expected under the null.
- Law: "randomly sequenced fragments from a genome form a planar Poisson process in (position, length) coordinates"
  (lines 260 to 261); "it is easy to 'see' deviations from the Poisson process" (lines 263 to 264); "Bias in the
  sequencing is immediately visible, likely due to non-uniform PCR amplification [11] and other effects" (lines 268 to
  269). "we have provided a detailed probabilistic analysis that can be used to construct a null hypothesis for
  coverage-based test statistics ... computing test statistics [16] based on the trees constructed from coverage
  functions and comparing those to the statistics expected from the Galton-Watson trees" (lines 276 to 279). The
  "shape" of coverage functions "was motivated by persistence ideas from topological data analysis" (lines 274 to 275).
- Sizes: one sequencer is quoted as able "to sequence 25Gb per day" (lines 286 to 289); "the majority of sequencing is
  in fact being used for sequence census experiments" (lines 290 to 291).
- Conditions: the comparison in Figure 4 is one paired-end RNA-Seq experiment against a simulation with the same
  length distribution and uniform positions (lines 264 to 273).
- Cannot do: the tree statistics are envisioned, not computed ("we envision", line 278); higher-dimensional
  generalisations and pooled experiments "where fragments may be sequenced from different genomes simultaneously" are
  named as further uses, not done (lines 279 to 282).
- Depends on: O5-19, O5-20.
- Place: section 4, Figure 4; lines 259 to 293.
