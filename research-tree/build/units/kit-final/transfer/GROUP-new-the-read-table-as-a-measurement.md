# Group new: the read table as a measurement

2 blocks, from: S6a S8a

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

### S8a-24. The table of contacts as a measurement: a sum over many cells, corrected by balancing, read against a base
- From: `FIELD-TREE-chromatin.md`: A9-092 (CH5, line 84), A9-098 (CH11, line 90). `ACC-P18`: P18-1 (lines 65 to 75,
  118 to 122), P18-15 (lines 253 to 267), P18-16 (lines 269 to 286), P18-32 (lines 248 to 281), P18-33 (lines 286
  to 293, 374 to 383), P18-40 (lines 29 to 38, 135 to 143), P18-42 (lines 172 to 177), P18-43 (lines 114 to 132,
  180 to 193), P18-44 (lines 196 to 270), P18-46 (lines 273 to 397).
- In the field: a contact is that two places were near "in one cell"; the map is their sum "from millions of
  cells"; it is "a continuous signal" that "cannot be reduced faithfully to a set of isolated peaks", and "the
  strength of a peak ... does not indicate the temporal stability of the underlying interactions" (P18-1).
  **Law of correction:** "Oi,j = Bi Bj Ti,j where the sum of all relative contact probabilities Ti,j for each bin
  equals 1. The biases are only assumed to be multiplicative. This is solved by matrix balancing, or proportional
  fitting by an iterative correction algorithm" (`mit-6047-compiled` chapter 22, lines 276 to 281) [opened; the
  multiplication signs are lost in the copy]. The other way names each bias (the piece's length, its letter
  content, its uniqueness) as a factor (lines 271 to 275) [opened]. The advice: use both, "as this eliminates the
  possibility of making a discovery that is dependent on the type of bias-removal method" (P18-44). **Resolution:**
  the size of the cut pieces sets it (one cut every 4^6 = 4,096 letters, about a million pieces); counts are then
  pooled in bins of 1 kb to 1 Mb for "a more robust and less noisy signal ... at the expense of resolution"
  (P18-40); what is seen changes with it: domains at about 100 kb, dots and stripes only finer, two kinds at a
  megabase and many at kilobases (A9-092) [account]. **Noise:** 22 % and 12 % of the pairs between chromosomes in
  two runs lay evenly over the pieces and were dropped (P18-43). **A neighbour effect:** one specific contact
  brings its neighbours near too, so "only the highest peak should be considered" (P18-42). **A specific contact**
  is "an enrichment of observed contact frequency over the baseline established by the compartmentalization and
  extrusion-mediated patterns" (P18-15). **From the table back to a shape:** contact and distance are "strongly
  anticorrelated" and their relation "remains unknown" (P18-16); it "is an inverse problem" (P18-33); "Likely,
  there does NOT exist a single chromatin conformation"; a population of structures is fitted, and "Not every
  single structure needs to be compatible with the observed data ..., but rather the full population" (P18-46)
  [account]. The old account's count of pairs needed by resolution (A9-098: 10 million at 1 Mb, 200 to 300 million
  at 40 kb, 5 billion at 5 kb) is from round-2 texts that are not in this round's folder: looked for, not found,
  not carried as a size.
- In the kit: the table of registered reads: for a worker at place i, each place j it read, summed over requests
  and jobs (the record's 9 (d) names it as the kit's contact map). As rules: the raw count is corrected for each
  place's own visibility before any ratio is read; a specific link is what stands above the base of distance and
  kind; a high count does not say how often the link is used within one job; a finding has to stand under two
  corrections.
- Law carried: O_ij = B_i B_j T_ij with every row of T summing to 1 carries as it stands, counts being counts: B_i
  becomes a place's own readiness to be read (its length, its being an entry point, its being read by every
  worker), T the relative need. The base against which a link is judged is S8a-17's power of distance and
  S8a-22's kinds. The peak rule and the two-corrections rule carry as rules of reading.
- Condition carried: bias that multiplies per place: assumed in the field, not shown for reads of code. A table
  large enough for the bins used: the finer the place (a symbol against a file), the more jobs it takes; the
  field's counts were not opened. The table gives no single structure: what depends on what, read from it, is a
  population over jobs.
- Size carried: an even background of 12 to 22 % of the far pairs in the field. Nothing can be computed for the
  kit before a table exists (list e, 2).
- Group: new: the read table as a measurement.
- Competes with, depends on: the record's 9 (d) and its measurement 14 (reads inside a border against reads
  across), which this corrects (list c); S7's new group on measuring the result; S8a-17; S8a-19; S8a-22.
- Opened: `tree\chromatin\mit-6047-compiled\text-ch22-chromatin-interactions.txt` lines 266 to 281.

