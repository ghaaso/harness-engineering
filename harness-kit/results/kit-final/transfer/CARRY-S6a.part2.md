
## Many copies read at random: redundancy, coverage and the wait for one item

Three texts: X-006 (`arxiv-2501.12274-dna-storage-random-access`), X-007 (`arxiv-1004.5587-coverage-statistics`) and
X-016 (`arxiv-2305.05656-dna-storage-coverage`). All three are mathematics of sampling; none holds a laboratory method.
In all of them "log" is the natural logarithm unless a base is written.

### S6a-11. Work drawn at random with repeats: the law of collecting one of each
- From: `FIELD-GENETICS.md` B4 items 1, 2 and 4 (A1-037, A1-038, A1-040); `ACC-P01-genetics.md` P01-1, P01-3; X-006
  lines 28 to 66; X-007 lines 22 to 30; X-016 lines 10 to 215, 302 to 317, 663 to 671.
- In the field: information is written as n short strands "stored in an unordered manner"; reading "produces
  multiple noisy copies of each designed strand, and these copies are retrieved in a completely unordered fashion"
  (X-006 lines 30 to 34); the cost is the coverage depth, "the ratio between the number of sequenced reads and the
  number of designed strands" (lines 45 to 47) [opened]. Each read is one of the n at random, with repeats. Law:
  reads until each of n has been seen once, "E[ν1(n, k = n)] = nHn = n log n + γn + O(1)", γ about 0.577; until k
  distinct of the n have been seen, "E[ν1(n, k)] = n(Hn − Hn−k)", about n log(n/(n − k)) when n − k grows (X-016
  lines 313 to 317) [opened]. The older account, and the paper it read, give this without the factor n ("is Hn -
  Hn-k", X-006 line 64 [opened]). The factor belongs: the count is the sum of the waits n/(n − i), i from 0 to
  k − 1 (X-016 lines 663 to 671 [account]; the sum checked [mine]). At a mean depth c a share e^(-c) of the items
  has not been drawn: the older account's own step from the Poisson law [account; mine: it is the limit of
  (1 − 1/n)^(cn)]. Condition: every item as likely as any other at each read; reads without error; the source of
  each read known (X-016 lines 169 to 194) [account]. Sizes: an earlier diluted experiment still decoded at
  "roughly 1300 reads per strand" (X-016 lines 87 to 92) [account]; the other figures are prices (list (b)).
- In the kit: three things are drawn without control: (i) which place a worker takes, where nothing is handed out;
  (ii) which fault a look brings up; (iii) the order in which results come back. For (i) the record says that a
  list handed out by a program leaves nothing undone (its 4.1, B4).
- Law carried [mine]: picks to cover N places with no hand-out: N H_N: 29 for 10 places, 519 for 100, 7,486 for
  1,000 (2.9, 5.2 and 7.5 picks per place), against N by a list. Share left undone at c picks per place: e^(-c):
  37 % at 1, 5 % at 3, 0.7 % at 5; for less than one place in 100 left, c above 4.6. For (ii): if each of n faults
  is as likely as any other to be brought up by a look, r looks find n(1 − e^(-r/n)) of them and the last cost the
  most: of 100, the first 90 take 226 looks, 99 take 419, all take 519; the last ten cost 56 % of the looks. n
  becomes the count of places or of faults; a read becomes a pick or a look.
- Condition carried: equal chances: broken wherever a model's attention is uneven (S6a-13). Reads without error:
  broken, each look misses (S6a-14). A hand-out by a program is not a random draw at all; there the law says what
  the alternative costs.
- Size carried: as above. To be measured for (ii): whether the count of distinct faults found, against the number
  of looks, follows n(1 − e^(-r/n)) (list (e)).
- Group: 1 (point 4: how work is handed out; touches 3, the count of looks).
- Competes with, depends on: a hand-out by list (the record's group 1, point 4); S6a-12; S6a-13.
- Opened: X-006 lines 28 to 130; X-007 lines 12 to 30; `X-016-utf8.txt` lines 300 to 319.

### S6a-12. Spares cut the long wait for the last few: any k of n are enough
- From: `ACC-P01-genetics.md` P01-6, P01-7, P01-9; X-016 lines 495 to 534, 663 to 718, 881 to 968.
- In the field: n coded strands are written for k of information so that any k of the n are enough; reading stops
  at the k-th distinct strand. Laws [account]: Claim 2, "E[ν1p(n, k)] ≤ E[ν1p(C)], where equality is obtained if and
  only if C is an MDS code" (lines 522 to 523): no code of the same n and k needs fewer reads. Claim 1, "For all
  n ≥ k, E[ν1(n, k)] > E[ν1(n + 1, k)]" (lines 499 to 514): every added spare lowers the count. Theorem 2: at a
  constant rate R = k/n the reads per information strand tend to "(1/R) log(1/(1−R))", and to 1 as R falls to 0
  (lines 676 to 718). Lower tail, Lemma 1: "P[νt(n, k) ≤ n log(n/(n−k)) − nc] ≤ e^(−c)(1 + 1/(n−k))" (lines 888 to
  891): fewer reads than the mean succeed with a chance that falls exponentially. The floor is printed, in the copy
  with symbols, as "bounded from below by k log e if k/n = Θ(1)" (lines 491 to 493; the k stands on the line
  above, and the account printed "n = Θ(1)") [opened]. Condition: uniform draws; no errors; the code is made of
  sums of strands. Sizes: none beyond the constants.
- In the kit: wherever n interchangeable things are prepared and any k finishing is enough: the variants of one
  place (k = 1), the starts armed for one stretch (S6a-1), a set of faults of which a stated number may be left.
- Law carried [mine]: draws per needed item at R = k/n: (1/R) ln(1/(1 − R)): 5.2 with no spare at k = 100 (that is
  H_100), 2.56 at R = 0.9, 1.39 at R = 0.5, 1.15 at R = 0.25, 1.05 at R = 0.1. Exact at k = 100, n = 200:
  200(H_200 − H_100) = 138, or 1.38 per needed item. So doubling what is prepared takes random draws from 5.2 to
  1.4 per needed item, and a list takes them to 1 with no spare. At the cell's own ratio of S6a-1 (R = 0.2 to 0.3)
  the law gives 1.12 to 1.19. What has no counterpart: the code. A coded strand is a sum of others; a piece of
  code text cannot be had as a sum of other pieces. "Any k of n" holds in the kit only where the n are
  interchangeable from the start.
- Condition carried: interchangeable items: met for variants of one place and for starts on one stretch; broken
  for distinct places. Uniform draws: S6a-13.
- Size carried: as above. Where k = 1 this law and the record's group 4, point 2 (the number of variants from the
  pass share) count the same event from two sides.
- Group: 2 (excess; touches 4, point 2).
- Competes with, depends on: a hand-out by list; S6a-1; S6a-14.
- Opened: `X-016-utf8.txt` lines 484 to 495 (the wording of the floor); the rest account only.

### S6a-13. Even draws need the fewest; what is drawn rarely holds up the end
- From: `ACC-P01-genetics.md` P01-5; X-016 lines 18 to 19, 536 to 671.
- In the field: Theorem 1: "For any p, E[ν1p(n, k)] ≥ E[ν1(n, k)]", with equality only for the uniform
  distribution (lines 539, 670 to 671); "the expected number of reads ... is minimized when the channel follows a
  uniform distribution" (lines 18 to 19) [account]. Condition: proved for one read per strand (t = 1) with an
  any-k-of-n code; other distributions are open (lines 2075 to 2076). Sizes: none.
- In the kit: whatever picks at random (a worker choosing work, a look choosing what to examine) does best when
  every item is as likely as any other; any skew adds draws.
- Law carried: the theorem as it stands, a read becoming a pick or a look and p_i the chance that it falls on item
  i. At the extreme the wait for the rarest item alone is 1/p_min: with one item of 100 drawn a tenth as often as
  the rest, about 1,000 picks for that one, against 519 for all hundred when the draws are even [mine]. A hand-out
  by a program is beyond the uniform case: one each.
- Condition carried: t = 1 and interchangeable items, as in S6a-12. For looks by a model the distribution p over
  the kinds of fault is exactly what is not known (Q10).
- Size carried: none in the field; the example is mine. To be measured: how uneven looks are over planted faults of
  each kind (the record's measurement 10 gives it).
- Group: 1 (touches 3, point 2: a look's miss share is not one number where its attention is uneven).
- Competes with, depends on: S6a-11.
- Opened: account only.

### S6a-14. Each item needs t reads: the budget when reads fall at random, and planning it ahead
- From: `ACC-P01-genetics.md` P01-2, P01-4, P01-8, P01-10, P01-11, P01-12; X-016 lines 198 to 212, 270 to 271, 319
  to 358, 720 to 880, 972 to 1200, 2204 to 2498.
- In the field: a strand is decoded from several noisy copies of it; the text models this by one whole number t:
  a strand "can be retrieved given t reads ... and cannot be retrieved given less than t reads" (lines 198 to 212);
  in practice the chance of decoding "is a function that returns a value between 0 and 1 and increases with t"
  (lines 270 to 271) [account]. Laws [account unless said]:
  - no spares, t each: "E[νt(n, k = n)] = n log n + n(t − 1) log log n + nCt + o(n)" (line 329); the count is
    tightly concentrated about its mean (lines 332 to 335);
  - with spares, a budget that fails with vanishing chance: "r(n, k, t) = n log(n/(n−k)) + nt log log n +
    2n log(t + 1)" (line 745), with "P[νt(n, k) ≤ r(n, k, t)] ≥ 1 − ε" for n above e^(6t 2^(t−1)/ε) and above 16
    (lines 765 to 769);
  - the mean per written strand lies between log(1/(1−R)) and "log(1/(1−R)) + O(t log log n)" (lines 977 to 983,
    1062 to 1067);
  - planning ahead: fix the number of reads r so that the expected number of strands short of t reads is at most
    n − k; sufficient is r ≥ n(t − 1) − n ln 2 · ln(1 − R) + n(t − 1)√(−(2 ln 2/(t − 1)) ln(1 − R)) (lines 2464 to
    2475; the root and the fractions are printed on separate lines; read from the lines before it, y = r/(n(t − 1))
    ≥ 1 + √(2u) + u with u = −(ln 2/(t − 1)) ln(1 − R), lines 2455 to 2468) [opened];
  - a read that is clean only with chance α: "E[ωα(n, k)] = (n/α)(Hn − Hn−k)" (line 1200): every stage is
    stretched by 1/α.
  Sizes: a simulation with "n = 100,000 urns, R ∈ {0.5, 0.8}, k = Rn, and t = 5", 1,000 runs per budget: "the
  success rate of both values ... are 1" (lines 1141 to 1182). Condition: uniform draws; an any-k-of-n code; n
  large (the bound needs n above e^(6t 2^(t−1)/ε)); t a constant; the planned budget guarantees the mean number
  short, not its chance.
- In the kit: every place needs t independent looks, or t usable attempts, before it is settled, and the looks
  fall at random. t is the record's count of looks (group 3, point 2).
- Law carried [mine]: the field's formulas with n the places prepared, k the places needed, R = k/n, t the looks
  per place, a read one look, α the share of looks that return something usable. The planned budget per prepared
  place: (t − 1) − ln 2 · ln(1 − R) + (t − 1)√(−(2 ln 2/(t − 1)) ln(1 − R)). At R = 0.5: t = 3 gives 3.87 per
  prepared and 7.7 per needed place; t = 5 gives 6.44 and 12.9. By a list the same cover costs t per needed
  place: 3 and 5. So looks handed out by a program cost about 2.6 times less than looks that fall at random with
  as many spares as places, at these sizes. With a usable share α both budgets are divided by α.
- Condition carried: the threshold t is the text's simplification, and its own footnote describes the kit's case
  (each look misses with some chance, and the chance of a settled place rises with t). Large n: broken for a job
  of tens of places; the bounds are asymptotic, and the figures above use the planning formula far below the size
  at which the text tested it (100,000).
- Size carried: the ratio of about 2.6 at R = 0.5 and t = 3 to 5, as arithmetic on the planning formula. It is not
  a result for the kit.
- Group: 3 (point 2; touches 1).
- Competes with, depends on: looks assigned by a program; S6a-28 (looks in a row, each with a reset); S6a-12.
- Opened: `X-016-utf8.txt` lines 2452 to 2475; the rest account only.

### S6a-15. The wait for one named item when reads cannot be addressed
- From: `FIELD-GENETICS.md` B4 item 3 (A1-039); `ACC-P01-genetics.md` P01-13, P01-15; `ACC-O5-genetics.md` O5-1,
  O5-3; X-006 lines 72 to 89, 123 to 223; X-016 lines 1203 to 1333, 1492 to 1515.
- In the field: the user wants one of the k information strands and can only draw at random. Laws: with no code
  each read is the wanted strand with chance 1/k: "E[τi] = n and Tmax = Tavg = n" for n = k, and "P[τi > r] =
  (1 − 1/n)^r" (X-016 lines 1226 to 1255) [account]. The code that is best for reading everything gives nothing
  here: for a systematic any-k-of-n code "E[τi(C)] = k" (X-016 lines 1514 to 1515) [account]; "This is as good (or
  bad) as not using any code at all" (X-006 lines 73 to 76) [opened]. A code that holds no plain copy of the
  strand is worse: "(k/R) log(1/(1−R)) > k" (X-016 lines 1498 to 1508) [account]. The classical families do no
  better: "Hamming, simplex, systematic MDS, Golay, Reed-Muller, the random access expectation is k" (X-006 lines
  217 to 218) [account]. The general formula counts the subsets that give the strand back: E[τi(G)] = nHn − Σ
  α_s^i(G)/C(n − 1, s), s from 1 to n − 1, α_s^i the number of s-subsets of the columns whose span holds the
  strand (X-006 lines 209 to 216) [opened in the copy with symbols, where the sum, α and "n−1" over "s" stand on
  separate lines; the binomial is the account's reading and fits what is printed]. For general sizes the problem
  is "an open and intriguing question" (X-006 lines 195 to 196). Condition: uniform draws with repeats; no errors;
  codes over a field of q elements, q a prime power.
- In the kit: a worker or a program that needs one named fact and can take only what comes: a store without an
  index, results that return in no order, a text searched by reading through it.
- Law carried [mine]: with k items in the pool and no way to address them, the wait for a named one is k reads on
  average, and the chance of still waiting after r reads is (1 − 1/k)^r: 37 % after k reads, 5 % after 3k. An
  index makes it 1. The field's finding carries whole: spares arranged for getting everything back do not shorten
  the wait for one thing.
- Condition carried: "cannot be addressed" is a condition the kit breaks by choice wherever a program keeps a map
  (the record's part 1); there the limit does not bind and S6a-16 buys nothing. It holds where the kit has no key:
  the order in which the results of a round come back, and what a model finds by reading through a long text.
- Size carried: a factor k between reading through and looking up: 100 for a pool of 100 items.
- Group: new: locating (S1's group; touches 9 (a)).
- Competes with, depends on: S6a-16.
- Opened: X-006 lines 28 to 130; `arxiv-2501.12274-dna-storage-random-access.utf8.txt` lines 796 to 804.

### S6a-16. Mixed copies: a named item got back from combinations before its own copy comes
- From: `ACC-P01-genetics.md` P01-14, P01-16, P01-17; `ACC-O5-genetics.md` O5-2, O5-4, O5-5, O5-6, O5-8, O5-9,
  O5-10; X-016 lines 1280 to 2051; X-006 lines 131 to 141, 192 to 205, 228 to 369, 488 to 873.
- In the field: each strand is written plainly and also in small sums with others. A strand is then got back from
  its own copy or from any set whose span holds it ("x1 = −x2 + (x1 + x2)", X-006 lines 131 to 132; only the span
  of what was drawn matters, lines 138 to 141) [account]. Laws and sizes [account unless said]:
  - one parity strand does nothing: a (k + 1, k) code has E = k (X-016 lines 1342 to 1360, 1471 to 1476);
  - four strands and their four neighbour sums: "E[τ1] = 403/105 ≈ 3.838 = 0.9595k" (X-016 lines 1526 to 1587);
    blocks of this code keep the ratio (lines 1632 to 1749);
  - twice as many written as wanted (rate 1/2): below 0.9456k as k grows; the limit is (8√3π − 18)/27 (X-006 lines
    200 to 202), which is 0.9456 [mine: 8 x 1.7321 x 3.1416 = 43.53; less 18; over 27];
  - two strands, solved in closed form: the best is 0.914 x 2, with plain and mixed copies in a fixed proportion
    (X-006 lines 297 to 333; in X-016, lines 1775 to 1858, the share of plain copies is 2 − √2 = 0.586);
  - three strands: 0.8815 x 3, at 0.834 plain copies of each strand per mixed copy of each pair (X-006 lines 556
    to 565); four: at most 0.8638 x 4, at 0.95 (lines 613 to 617, 722);
  - any number: at most π²/12 = 0.8225 per strand in the limit, with plain copies and pair sums drawn alike
    (X-006 lines 741 to 756, 833 to 836); the bound uses the symmetric choice, which the authors' own
    computations say is not the best (lines 737 to 740);
  - the floor: "T_max ≥ (k+1)/2" for any code (X-016 lines 1889 to 1912); with the rate, n − (n(n − k)/k)(Hn −
    Hn−k) (X-016 lines 1919 to 1998; X-006 prints the same bound with its factor flattened, line 2893 of its copy
    with symbols [opened]); by rate, 1/R + ((1 − R)/R²) log(1 − R), which is 1/2 as R goes to 0 and 1 as R goes
    to 1 (X-016 lines 2002 to 2036);
  - balance: making the numbers of copies equal across the strands, and across the mixed forms, lowers both the
    worst and the mean wait (X-006, Lemmas 2 and 3, lines 264 to 296); that the even pattern is the best in general
    is conjectured, and proved for two strands only (lines 859 to 866);
  - the picture: strands are points and pair sums are lines between them; a strand is got back "if and only if" its
    point "belongs to a connected component ... that contains a cycle", a drawn point counting as a cycle of
    length 1 and a pair drawn in two forms as a cycle of length 2 (X-006 lines 514 to 525).
  Condition: uniform draws; no errors; sums exist (a field); many columns (the limits are for large numbers of
  copies); the wait per strand does not rise when the message is made longer, "T(ak)/(ak) ≤ T(k)/k" (X-006 lines
  203 to 204).
- In the kit: where a named fact cannot be looked up, facts held in combination (a check on a pair of places) can
  settle it before its own check returns.
- Law carried [mine]: for one named item under unaddressed reads, the gain from any arrangement of spares lies
  between a factor 1/2 (the floor (k + 1)/2k) and the best known, 0.82; an index gives a factor 1/k (S6a-15). So
  the field's own sizes say what mixing is worth against addressing: less than 2 against k. The picture carries in
  part: with a check per place (a point) and a check per join (a line), a place is settled when its component of
  passed checks holds a cycle, if a join check fixes one side once the other is known. That "if" is the property
  of a sum over a field, and code text does not have it in general: a join that passes with one side right shows
  that the other side fits at the border, not that it is right. It holds for the facts a join does determine (a
  signature, the type of a field). What has no counterpart: the sums, the size of the field, the best proportions.
- Condition carried: unaddressed reads: broken by choice in most of the kit (S6a-15). A join that determines:
  holds for some facts only; which ones is a question for the field on the structure of code.
- Size carried: 0.82 to 0.95 of k against 1/k. Nothing further can be computed for the kit.
- Group: new: locating (touches 3: which look can settle which place).
- Competes with, depends on: S6a-15 (an index); the record's whole check (group 1, point 3).
- Opened: `arxiv-2501.12274-dna-storage-random-access.utf8.txt` lines 2351 to 2355 and 2889 to 2894; the rest
  account only.

### S6a-17. Overlapping pieces laid down at random: the count in flight, and a base against which unevenness shows
- From: `FIELD-GENETICS.md` B4 item 6 (A1-041); `ACC-O5-genetics.md` O5-19, O5-20, O5-21, O5-22; X-007 lines 12 to
  30, 109 to 293.
- In the field: pieces start at random places at a rate ρ and have lengths drawn from a distribution μ; X is the
  number of pieces covering a point. Laws [opened]: the pieces are "a non-homogeneous Poisson process" in the plane
  of (start, length) (Theorem 3.0.1, lines 133 to 134); the mean cover is ρ ∫ μ((s, ∞)) ds, the rate times the
  mean length (lines 135 to 143); with exponential lengths of rate λ it is ρ/λ, and X is "a birth-and-death
  process with birth rate" ρ "and death rate" λk (lines 148, 160 to 161); "we lose the Markov property when μ is
  not exponential" (line 162). At cover k the next change is a rise with chance ρ/(ρ + λk) (lines 176, 188); the
  rises and falls of an excursion form a tree in which a vertex at height k has n children with the chance of "n
  failures before the first success", success being λk/(ρ + λk) (lines 177 to 182). For any μ the chance of a
  rise is a quantity p(k) (lines 201 to 213); for pieces all of one length L, with θ = ρL: p(k) = 1 − (k/θ)
  p(k − 1) for k ≥ 2, with p(1) = 1 − 1/θ + e^(−θ)/θ (lines 250 to 252; the fractions are flattened in the copy;
  I checked the recursion against the integral of lines 238 to 243, p(k) = θe^(−θ)∫ w^k e^(θw) dw over 0 to 1:
  integration by parts gives it). The use: "a null model for detecting deviations from random coverage" (lines 17
  to 19); real pieces drawn by (position, length) make bias "immediately visible" (lines 263 to 269) [lines 259 to
  293 account]. Condition: starts are a stationary Poisson process; for a general μ the jump chain is "A reasonable
  approximation" (line 213) whose error the text does not bound; the uniform assumptions "are violated in actual
  experiments" (lines 27 to 29). Sizes: none for the law.
- In the kit: two readings. (i) Workers in flight: starts at a rate ρ, each lasting a time L. (ii) The table of
  reads: every read is a piece (where in the code, how long); the law says what the table would look like if reads
  fell evenly.
- Law carried [mine]: (i) if starts come at random, the number in flight is Poisson with mean θ = ρ x (the mean
  time of a worker), whatever the spread of the times. At θ = 4 it is 8 or more 5.1 % of the time and zero 1.8 %
  of the time; the chance that the next change is one more worker falls with the number already out: 0.75, 0.62,
  0.53, 0.47, 0.42 at 1 to 5 in flight, for workers of one length. A dispatcher that starts a worker when a slot
  comes free is not this process and holds its cap exactly; the law gives the overshoot and the idle share of
  starting without looking. (ii) Reads counted per stretch of code have, under even reading, a Poisson count with
  mean (reads per unit of length) x (mean span); stretches far above or below it are the bias. The plot by (place,
  length) is the field's device for seeing it.
- Condition carried: Poisson starts: holds for work that arrives from outside, not for a dispatcher's own starts.
  Even reading of code is known to be false (a change reads what it depends on): the law is the base, and the
  departure from it is the measurement.
- Size carried: the figures at θ = 4 are arithmetic on the law. For (ii): from transcripts already kept; no new
  run.
- Group: new: the read table as a measurement (S8a's group; touches 5 for (i)).
- Competes with, depends on: the record's measurement 14 (reads inside a border against reads across it) uses the
  same table; S8a-24.
- Opened: X-007 lines 12 to 30 and 105 to 260.
