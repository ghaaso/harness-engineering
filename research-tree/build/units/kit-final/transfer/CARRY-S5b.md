# Carrying, group S5b: published, engineered systems (papers), second part

Session S5b (Fable), 10 December 2026, step 3 of the kit's final-design round. Brief:
`research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. His words (`KIT-FINAL-DESIGN-STATE.md` lines 7 to 21;
`KIT-REDO-STATE.md`, "His words for this round") outrank the brief and this file.

**Standing. Nothing was run, built, fetched, simulated or tried.** Nothing is designed, chosen, ranked or judged. Every
size given for the kit is arithmetic on a field's law or figures and is marked [mine]; none is a result.

**The accounts carried here** (`research-tree/build/units/kit-final/accounts/`): `ACC-P08-published.md` (50 entries:
X-074 the ADAM and avocado thesis, X-088 AiiDA 1.0 of 2020), `ACC-P12-published.md` (97 entries: X-068 Aviary, X-087
AiiDA of 2015, and 67 leads of the earlier round, X-110), `ACC-P13-published.md` (42 entries: X-071 the A-Lab, X-070
ChemOS, X-080 Parabricks, X-063 AiZynthFinder). 189 entries. The old account `FIELD-PUBLISHED-SYSTEMS.md` is session
S5a's; it was searched here for the systems' names only (its entries C4 and C10 are the ones these accounts add to).

**How each statement is known.** [account]: taken from the account, whose reader read the text whole; the place is the
account's. [opened]: I opened the plain copy at the lines named, in this session. [mine]: my own step, an inference or
arithmetic that no text states. [record]: `kit-redo/TRANSFER.md`, by its line numbers. Texts are under
`C:\Users\User\Documents\projects\research-runs\`; `P\` below stands for `kit-redo-2026-12-07\published-systems\` and
`B\` for `kit-arch-2026-12-01\B\`.

**The leads (P12-31 to P12-97).** They copy what a small model collected from page summaries. By the brief they are
carried only after the source is opened. Twelve are carried, each from the source's own lines opened here (S5b-23,
S5b-25, S5b-34 to S5b-38). The other 55 are in list (a) with the reason for each group.

**The kit's side** is `TRANSFER.md` section 2: the quantities Q1 to Q14 and the relations R1 (what a worker costs), R2
(throughput follows tokens per job) and R3 (width is a rate of tokens). "The record" below is that file; "v2" is the
shipped architecture it speaks of. Block ids of other sessions (S1-, S2-, S7-) point into their `CARRY-*.md` files.

Parts: 1 the ADAM and avocado thesis (S5b-1 to S5b-9) · 2 AiiDA in 2015 and 2020, and interfaces (S5b-10 to S5b-17) ·
3 Aviary, the A-Lab, ChemOS (S5b-18 to S5b-30) · 4 Parabricks, AiZynthFinder, measurement, and the leads that were
opened (S5b-31 to S5b-38) · 5 the five lists.

---

## Part 1. A genome pipeline rebuilt on a cluster engine (X-074, the thesis behind the old account's C4)

### S5b-1. Speed-up differs by stage; the bottleneck moves; a short stage gets slower as machines are added
- From: `ACC-P08` P08-1 (X-074 lines 133 to 164, 368 to 375), P08-24 (lines 1745 to 1829, 168 to 169, 412 to 413, 549
  to 550, 2013 to 2015).
- In the field: a pipeline of four steps took about 120 hours for one genome on one node. When others made the first
  and third steps 5 to 10 times faster, the four stages between them, "over 110 hours", became "the performance
  bottleneck" [account]. Rebuilt on a cluster engine, the stages speed up unequally. Table 4.1 [opened; the labels of
  the legacy tools are detached from their rows in the plain copy]: against the fastest legacy figure for each stage on
  one node (1283m, 658m, 44m50, 83m, 6m11; total 2075m1), the five stages at 128 nodes run 49, 32, 2.9, 7.9 and 4.3
  times faster, total 28; at 32 nodes 17, 10, 1.2, 2.1 and 8.6, total 9.3. On one node the rebuilt pipeline "is at best
  three times faster ... at worst, we are approximately at parity" (total 1/1.07) [opened]. The shortest stage gets
  slower with width: 0m43 at 32 nodes, 0m49 at 64, 1m20 at 128: "By increasing the number of machines we use to execute
  this query, we increase scheduling overhead, which leads to degraded performance" [opened]. Law: cost of a run =
  instances x wall time x hourly price [account]. Conditions: the machine type changes with the node count, so that
  linear speed-up "is not clear from Table 4.1" [opened]; the store writes slowly; the text prints two cost figures
  (66 % and 63 %) and two machine names for the cluster (m2.4xlarge in the sentence, r3.2xlarge in the table) [opened
  for the second].
- In the kit: the stages of a job (locating, writing, checking, landing) are the pipeline; machines are workers at
  once (p). A rule the kit could follow: width is set stage by stage from that stage's own measured speed-up, and a
  stage whose whole time is near the time of handing it out is not spread.
- Law carried: the record's group 1 bound, 1/(s + (1 - s)/p), holds stage by stage with a different s for each, and the
  job's gain is held by the stage that scales worst. For a short stage T(p) = t_work/p + t_hand-out(p), the second term
  rising with p, so its best p is small. What becomes what: machines, workers at once; scheduling overhead, the start
  of a request and the read of its prefix (Q13, Q4, Q5). No counterpart: the hourly price (the kit's price is tokens on
  the meter, R3).
- Condition carried: met: the kit's stages differ in kind (S5b-2). Broken: the field's stages are data-parallel inside;
  the kit's writing stage is so only after the cut of group 1. Not known: each stage's s (Q12) and the hand-out time of
  one request.
- Size carried: [mine, from the table's figures] from 32 to 128 nodes, four times the machines, the total falls from
  223m2 to 73m44: 3.0 times, 76 % of linear; stage by stage 2.9, 3.1, 2.3, 3.7 and 0.54. The share of the
  worst-scaling stage in the whole grows from 6 % on one node (143m of 2221m) to 21 % at 128 nodes (15m27 of 73m44).
  For the kit nothing can be computed before the stages are timed; the shape says that the stages the record counts
  into s (the whole check, the landing) take a growing share as the writing is widened.
- Group: 1 (its limits); also 5 (the bottleneck that moves).
- Competes with, depends on: the record's group 1 sizes for a job with too few pieces (lines 277 to 281); S2-5 (the
  threshold below which work is not spread); S1-7 (taken too fine it slows the work); S7-15 (overhead as a sum of
  parts). It gives S5a's C4 a second measured case of a short job slowed by width.
- Opened: `P\adam-avocado-2015\text.txt` lines 1771 to 1829.

### S5b-2. Each stage has its own unit of independence; stages that do not commute bound the reordering
- From: `ACC-P08` P08-2 (X-074 lines 339 to 366), P08-4 (lines 291 to 305, 523 to 527).
- In the field: the four steps are cut along different things. Alignment "is parallel per sequenced read"; calling "is
  typically parallel per position or region in the genome"; filtration "may be parallel per position, may involve
  complex traversals of the genomic coordinate space, or may require us to fit a statistical model to all or part of
  the dataset". Reordering stages to save shuffles, a method taken from query optimisation, is bounded: "several
  preprocessing stages cannot be transposed. For instance, reversing the order of indel realignment and base quality
  score recalibration ... will change the inferred quality score distribution". Changing between the two usual sort
  orders "entails a full shuffle and resort of the dataset". The author's reading: the shuffles are "an artifact caused
  by an abstraction inversion" that "requires that all genomic data is processed in sorted order". Law: none stated.
  Sizes: none stated. [account]
- In the kit: the unit of the cut is chosen per stage: locating by file or symbol, writing by place, a whole check not
  at all. A rule the kit could follow: two stages may change places only where neither reads what the other writes.
- Law carried: the test is S1-1's in the kit's terms: a dependence is two accesses to one location, one of them a
  write. A re-sort becomes a re-grouping of the same places under another key (by file for writing, by test for
  checking); a program does it without tokens, a model does not.
- Condition carried: met: the kit's stages do differ in unit. Not known: which pairs of the kit's stages commute (the
  check of one place and the writing of its neighbour, for one): the registered reads of S1-36 would say.
- Size carried: none in the field; none computable.
- Group: 1.
- Competes with, depends on: S1-1, S1-6 (any order that keeps every dependence pointing forward); S7-24 (choosing a
  plan under estimated cost); the record's group 6, point 5.
- Opened: account only.

### S5b-3. A manager laid over tools that were not built for it cuts and retries a second time, and passes everything through files
- From: `ACC-P08` P08-3 (X-074 lines 269 to 289, 506 to 512), P08-5 (lines 377 to 382, 1167 to 1171, 1818 to 1820).
- In the field: the standard toolkit uses map-reduce "as a programming abstraction ..., it does not use map-reduce as
  an execution strategy"; clusters run it under workflow managers "for sharding and persisting intermediate data, and
  managing failures and retries". This "is not only an inefficient duplication of work, but it is also a source of
  inefficiency during execution: the performance of iterative stages ... is bottlenecked by I/O performance". Cutting
  by hand "can lead to imbalance in work distribution and makes it difficult to run algorithms that require aggregating
  data across all partitions, and lacks the fault tolerance" of the cluster engines. The cure: the stages chained in
  one engine's memory, "eliminating three long writes to disk and an additional three long reads from disk"; "we also
  use in-memory caching to amortize write time across several stages". Law: none stated. Sizes: three writes and three
  reads. [account]
- In the kit: a coordinating session over worker sessions, each of which cuts, saves and retries in its own way; and a
  product that goes from one worker to the next through a model's window. A rule the kit could follow: a product
  passes between stages as a reference that a program applies, not as text one model writes out and another reads in;
  cutting, saving and retrying are done at one level only.
- Law carried: a hand-over through a window costs the product's tokens once as output and once as fresh input for each
  reader, and again at every later request of that reader (R1). A hand-over by reference costs none. Three writes and
  three reads removed become three such pairs. No counterpart: disk bandwidth.
- Condition carried: met: in v2 workers propose and a program applies. Broken where a stage's product is prose that
  the next stage has to read (a plan, a finding): the read stays. Not known: how many hand-overs of each kind a job
  has (Q7 by kind).
- Size carried: field: three writes and three reads. Kit: per hand-over, the product's size times (one output + one
  fresh input); where output weighs more than input on the meter the write is the larger part (Q3). Not computable
  before Q3 and Q7.
- Group: 1 (no step that every piece passes); also 8.
- Competes with, depends on: S2-7 (the central channel carries references, not values); S2-38 (large results passed as
  a handle); S5b-36 (a lead that takes every helper's product into its own window).
- Opened: account only.

### S5b-4. An order nobody wrote down, used as a short cut, fails at the corner cases
- From: `ACC-P08` P08-6 (X-074 lines 195 to 202, 514 to 527, 613 to 620, 652 to 654, 901 to 907, 931 to 940).
- In the field: tools "assume invariants about the sorted order of records on disk. This 'stack smashing'
  (specifically, the layout of data is used to 'accelerate' a processing stage) can lead to bugs when data does not
  cleanly map to the assumed sort order. Additionally, since these sort order invariants are rarely explicit and vary
  from tool to tool, pipelines assembled from disparate tools can be brittle"; "it is not clear that these invariants
  actually improve performance" [account]. Sizes: the rebuilt recalibration against the standard tool: "only 5000 of
  the 180B bases (< 0.0001%) ... differ" [opened]. Corner cases: the standard duplicate marker "mishandles" pairs that
  map to two chromosomes because its traversal "is restricted to processing linearly sorted alignments"; "The current
  best-practice implementations of the BQSR and Duplicate Marking algorithms both fail when processing certain
  corner-case alignments. These errors are caused because of the requirement to traverse reads in sorted order"
  [account]. Two wordings of the cause of the 5,000: the thesis has "due to an error in the GATK, where paired-end
  reads are mishandled if the two reads in the pair overlap" [opened]; the 2015 paper ends the same sentence on
  "overlap" (`nothaft-sigmod-2015\text.txt` lines 401 to 408, two columns interleaved) [opened by search]; the old
  account's C4 (its line 440) words it "caused by a sort order invariant", which I did not find at that place.
- In the kit: conventions that later places lean on and no text states: an order of fields, a habit of naming, where
  tests live. The record has the particular (lines 1168 to 1169): "the cut removes the context that carried such
  rules, so they have to be written". A rule the kit could follow: a convention a worker may lean on is a line of the
  shared prefix or a check run by a program; one that is in neither is not leaned on.
- Law carried: no formula. The chain: an unstated invariant, plus data that does not fit it, gives wrong output in few
  cases, silently, found only by a second implementation run beside the first. In the kit such faults pass the place's
  checks; they are not in the pass share of first attempts (Q8's q) but in the share of passing places that are still
  wrong (Q8's e0), and only a look that does not share the invariant sees them (group 3, point 3).
- Condition carried: met: a one-request worker sees only what it is given, so the context that carried a convention
  is cut. Not known: how many conventions a repository has that no check holds.
- Size carried: field: 5,000 in 1.8 x 10^11, about 3 in 10^8, for one stage; no count for the other. Kit: not
  computable; it would be measured as faults found later per landed place among places whose checks passed.
- Group: 1 (the record's C4 particular); also 8 (what the record has to hold: its failure mode A2).
- Competes with, depends on: S1-36 (a shared store punishes what a local run forgives); S5b-37 (decisions nobody
  stated); S7-16 (errors that go together).
- Opened: `P\adam-avocado-2015\text.txt` lines 928 to 940; `P\nothaft-sigmod-2015\text.txt` lines 401 to 408 and the
  old account's lines 440 and 953, by search.

### S5b-5. A shared fact copied into every record is free only where repeats are stored once; the store is cut into equal groups as it is written
- From: `ACC-P08` P08-8 (X-074 lines 668 to 676, 744 to 757, 534 to 535), P08-23 (lines 1833 to 1917, 307 to 313).
- In the field: "the schemas are fully denormalized, which reduces the cost of metadata access and simplifies metadata
  distribution"; the law given: "a denormalized schema to achieve O(1) parallel access to metadata"; a central header
  "must be replicated to all machines". It is cheap because the store's run-length and dictionary encoding "allows for
  a single object to be allocated for highly repetitive elements on read": the metadata "consumes less than 5% of space
  on disk". It fails in memory when "a poor deserializer implementation may replicate a string per field per record,
  which greatly increases the amount of memory allocated" [account]. Four years on the choice was reversed, 200 GB on
  disk having become over 5 TB in memory [record, lines 1161 to 1165; S5a's entry]. The store is cut as it is written:
  116 row groups, mean 105 MB, standard deviation 7.4 MB, one outside 105 to 110 MB; a splitter over the legacy format
  "must pick splits, which adds non-trivial overhead", and "there is no guarantee that the split is well placed. It is
  only guaranteed that the split position will not cause a functional error". Compression is bounded by the field of
  high entropy: sequence and quality take about 30 % and 60 % of the space; the gain over the legacy format is 1.25
  [account].
- In the kit: the facts every worker of a job needs (conventions, the texts of the joins, the map's summaries) and
  where they stand: in every place's text, or once in the cached prefix. The cache is the kit's store of repeats held
  once. A rule the kit could follow: a fact every worker needs is written once into the shared prefix, and a worker
  has it without asking a centre; the list of places is cut into equal pieces when the map is made, not by a later
  pass that hunts for cut points.
- Law carried: tokens for a shared fact of size F over N requests: in the prefix, F x (one write + N cached reads); in
  every place's text, N x F fresh. O(1) parallel access becomes: no request waits on a shared look-up. The field's
  failure (every copy paid in full) is the kit's case where a cached read weighs like a fresh one (Q3) or the entry has
  lapsed (Q4).
- Condition carried: met by the documentation, not exercised: a cache by exact prefix (Q4). Cannot be known yet:
  whether a request reads a prefix another wrote (Q5), and the weights (Q3). Stricter than the field's: the repeat has
  to be identical and at the start; one changed token ends the shared part (the record, group 6).
- Size carried: field: under 5 % on disk; 25 times larger at the failure (200 GB to 5 TB). Kit [mine]: N = 100 requests
  and F = 20 K give 2 M fresh tokens if copied; if a cached read weighed a tenth of a fresh token (a figure for
  illustration, not a measured weight) about 0.2 M and one write. Pieces cut at writing come out within about 7 % of
  one another (7.4 over 105).
- Group: 6 (point 1 a, text already paid for); also 1 (the cut by rule into equal pieces).
- Competes with, depends on: it sharpens the record's C4 particular (lines 1165 to 1167): the condition is the store's
  encoding, and the kit's encoding is the cache with Q3, Q4 and Q5 open. The record's competition 7 (what one request
  carries); S7-20 (keeping by temperature); S5b-38 (the platform's held start).
- Opened: account only (the reversal from the record's lines).

### S5b-6. A table for the whole job gathered per piece and merged; a rate estimated from counts under a uniform prior
- From: `ACC-P08` P08-11 (X-074 lines 944 to 1005, 395 to 400).
- In the field: each read is turned into a list of (covariate, observation) pairs, one observation being one base seen
  with or without an error; then `table <- observations.aggregate(CovariateTable(), mergeCovariates)`; the read set is
  gone through a second time and each base's quality is rebuilt from the table. "we only touch data structures from a
  single thread, and then merge structures in a reduce phase"; shared-memory programs of the field "tend to be impacted
  significantly by false sharing of data structures". Law, equation 2.1, "a Bayesian model of the mismatch probability
  with Binomial likelihood and a Beta(1, 1) prior": E(P_err | cov) = (#errors(cov) + 1) / (#observations(cov) + 2).
  The system "places no limitation on the number or type of covariates"; two are provided. Sizes: none stated.
  [account]
- In the kit: two things. (1) Any figure a job needs over all its places (names in use, which check failed where,
  faults by kind) is built as one small table per worker and merged by a program; no worker writes a shared table
  while it runs. (2) An estimate of a share from counts: the pass share of first attempts and the miss share of a
  check (Q8, Q10), by kind of place.
- Law carried: q(kind) estimated as (passes + 1)/(attempts + 2); m(check, kind of fault) as (missed + 1)/(planted + 2).
  What becomes what: covariate, the kind of place, the model, the check; observation, one attempt or one planted fault.
  No counterpart: the second pass that rewrites every base; in the kit the table re-sizes the number of variants and of
  looks (the record's groups 3 and 4).
- Condition carried: met: attempts are countable and end in a pass or a fail. Broken: the binomial model takes the
  observations of one covariate as alike and independent; attempts at one place by one model fail alike to a degree
  nobody has measured (Q9). Not known: how many kinds the kit's counts can fill; with many kinds and few attempts
  each, most estimates stay near one half.
- Size carried: [mine] nothing seen: 0.50; 3 passes of 3: 0.80; 9 of 10: 0.83; 29 of 30: 0.94. A miss share of 0.10
  can be claimed after 8 planted faults all caught, 0.05 after 18.
- Group: 1 (C1's third device: a whole-sample figure built in parts); also 3 (the counts that size the looks).
- Competes with, depends on: the record's group 3, points 2 and 6 (proof tests supply the counts); S2-26 (load and
  capacity as measured quantities); S7-17 (how the field measures accuracy).
- Opened: account only.

### S5b-7. Overlapping regions merged into maximal hulls by a fold and a merge; every item mapped to its hull; items with none spread at random
- From: `ACC-P08` P08-12 (X-074 lines 909 to 916, 1007 to 1096), P08-13 (lines 402 to 406, 1062 to 1067, 1821 to 1824,
  1976 to 1981).
- In the field: the standard tool finds the regions to be reworked "by traversing sorted read alignments. In our
  implementation, we fold over partitions where we generate targets, and then we merge the tree of targets. This
  process allows us to eliminate the data shuffle needed to achieve the sorted ordering." Each item with evidence
  gives its region; two sorted sets are merged by one rule: if the last region of the first and the first of the
  second do not overlap, join the lists, else merge those two and go on. The result "is used as an index for mapping
  reads directly to realignment targets". Law: a maximal convex hull is the largest region that is the union of
  regions each of which meets it (equations 2.2 to 2.4; symbols partly lost in the plain copy); the test "is trivial
  to check": regions on different contigs never overlap, on one contig they overlap on a line. "The performance of the
  fold depends on the efficiency of the merge function"; both sets have to be sorted. Items that map to no target "are
  randomly assigned to a 'null' target" and are not reworked; "manually randomizing the partitioning for these reads
  ... resolves load imbalance and mitigates stragglers". Not solved: "the region join ... suffers from stragglers due
  to uneven coverage across the genome". Sizes: none stated. [account]
- In the kit: the spanning piece of the record's group 1. Places whose reaches meet are gathered into one coupled set
  by a program, from the reach of each place, by merging in pairs, with no model turn and no pass that orders the
  whole; each place is then mapped to its set; places in no set are dealt out to workers at random.
- Law carried: S_i is the reach of place i (symbols, files); sets are merged while two of them intersect; what is left
  are the connected components of "their reaches meet", each one unit with one owner. What becomes what: a region on a
  line, a set of names from the map; overlap of intervals, a non-empty intersection; a contig, a part of the code with
  no edge to the rest. No counterpart: order along a line and convexity; sets of names are merged over the map's edges
  instead of by one sorted pass [mine].
- Condition carried: met: a program can list a reach for each place, over-reporting (S1-9, S1-11). Broken: code has no
  coordinate that fixes what is near (the record, lines 329 to 331); merging is transitive, so over-reported reaches
  chain many places into one component (the record's section 9, question 2). Not known: the size of the largest
  component on real jobs (the record's measurement 15).
- Size carried: none in the field; none computable.
- Group: 1 (C1's first device: what spans is gathered into a piece of its own).
- Competes with, depends on: S1-45 (a change cut by ownership, dependent edits grouped); S1-17 (statements in one slice
  only); S7-28 (items that belong to several regions: overlap, copies, or a region of their own); S2-39 (one writer
  for each item); the packing in one paired run of the record's group 10 (lines 974 to 976). For the stragglers: S2-11
  and S5a's C11.
- Opened: account only.

### S5b-8. Divergences are scored where they occur, not as whole alternatives; what lies close together is grouped by a sweeping window
- From: `ACC-P08` P08-16 (X-074 lines 428 to 477), P08-17 (lines 1206 to 1326), P08-18 (lines 1250 to 1257, 1328 to
  1508), P08-19 (lines 1510 to 1630), P08-20 (lines 1640 to 1695, 1982 to 1984).
- In the field: a small local search space "enables the use of more expensive alignment methods". The usual local
  method lists every whole alternative (h of them) and scores every read against each: creation "approximately
  O(r l_r)", elaboration "O(h max(l_h))", and the bound "comes from stage three, where cost is O(h r l_r max(l_h))"
  [opened; the formula has max(l_h), the sentence after it "min(l_h)"]. The number of alternatives grows with
  variation and with errors: h ~ f_v l_ref + l_ref c epsilon, given "solely as a motivating approximation". The
  rebuilt method tags each k-mer with its position, so that the difference between two paths that share two k-mers is
  read off the path lengths: a substitution or one insertion or deletion in O(n) "for most edits"; only "when two
  edits occur within k positions of each other" a local alignment is run, and only over the stretch that diverges,
  "O(n(d + 1))". The pooled graph of all reads is walked once by a state machine (on the reference; diverged; closed),
  "O(n) runtime cost where n = |V(G)|" against "Omega(h min l_h)" for listing alternatives, and the statistics are
  emitted during the walk, which removes the re-scoring. Conditions: no repeats (the graph has no ring); independent
  paths; overlapping variants force a second walk of shared nodes; a divergence with one loose end is dropped ("We
  concede that this may not be the best approach"). For grouping what was observed: "grouping together alleles by
  start position is not sufficient for correctness"; a join of all against all "would be sufficient for correctness"
  but "would not be performant"; instead each partition is sorted and swept with an open window that takes in what
  overlaps; the sort it needs costs "an unnecessary shuffle". Sizes: orders only. [account, but for the one place]
- In the kit: several places, each with several kept variants (the record's group 4, point 6: M^n whole results from
  n x M writes). A whole alternative is a whole combination of variants; a read is a check; a divergence is one
  place's change against the base. A rule the kit could follow: a variant is checked where it differs, against the
  base, by its own place's checks; a joint check is run only for changes whose reaches lie within one check's reach of
  each other, and over those alone; landed changes are grouped for joint checking by overlap of reach, neither place
  by place only nor all against all.
- Law carried: whole combinations cost h x r x c (h the product of the variants per place, r the checks, c one check)
  against n x M local checks plus one joint check per close pair. "Within k positions" becomes "within one check's
  reach" (a shared test, a shared signature). "No ring" becomes: no ring of dependence among the places (the record's
  section 9, question 5). No counterpart: the position index (the map's edges stand in, the record's lines 906 to
  908); the loose end (a change with nothing on one side, such as a new file).
- Condition carried: met: variants of different places are independent paths when their reaches do not meet (S5b-7).
  Broken: repeats exist in code (look-alike places; the record's E12 and v2's failure mode A12). Not known: the share
  of changes that lie "within k", that is, the share of faults that belong to two places (the record's competition 6).
- Size carried: field: orders, no figures. Kit [mine]: 10 places with 3 kept variants each are 59,049 whole
  combinations against 30 local checks and the joint ones.
- Group: 4 (point 6: kept variants used one swap at a time); also 3 (the fault that belongs to two places).
- Competes with, depends on: the record's competition 6 (batches, pairs, any order): this adds a fourth form, the sweep
  over overlapping reaches, with its own price (an ordering pass). S1-46 (a batch tested as one, a failing test rerun
  against each change); S1-18 (two variants joined by comparing slices).
- Opened: `P\adam-avocado-2015\text.txt` lines 1237 to 1248.

### S5b-9. A kind of content is left out before items are filtered
- From: `ACC-P08` P08-9 (X-074 lines 673 to 676, 408 to 410), P08-22 (lines 1919 to 1956).
- In the field: "all fields in the schema are nullable; by enforcing this requirement, we enable arbitrary user
  specified projections"; one common query "touches fewer than 10 fields, which account for less than 10% of space on
  disk" [account]. Table 4.4 [opened], speed-up by projection (columns: the full schema; sequence and flags, 40 % of
  the data; flags only, 10 %) and by predicate (rows: none; one keeping 99.06 % of records; 50 %; 0.94 %): --, 1.7,
  1.9; 1.0, 1.7, 1.7; 1.3, 2.2, 2.6; 1.8, 3.3, 4.4. "We achieve a 1.7 speedup by moving to a projection that eliminates
  the deserialization of our most complex field (the quality scores that consume 60% of space on disk), while we only
  get a 1.3 performance improvement when running a predicate that filters 50% of records. This variation can be
  partially attributed to overhead from predicate pushdown; we must first deserialize a column, process the filter,
  and then read all records who passed the pushdown filter" [opened].
- In the kit: what a worker is given (the record's group 9). Kinds of content (bodies, signatures, comments, tests,
  history) are the columns; items (files, symbols) are the rows. A rule the kit could follow: a request names the kinds
  of content it needs and is given those only; items are filtered by a program on a field already extracted, not by a
  model that reads them to decide.
- Law carried: tokens given = (the kept kinds' share of the text) x (the kept items). A filter that has to read an
  item to judge it pays for that read, so filtering a share f of the items saves less than f. What becomes what:
  field, kind of content; record, item; deserialising, a model's read (tokens) or a program's parse (none).
- Condition carried: met: a map made from syntax separates signatures from bodies (S1-29). Broken: the field's records
  do not depend on one another; an item filtered out of a worker's text may hold the one far line that matters (the
  record's limit of 9 a). Not known: the shares of the kinds in the repository's text; a program counts them.
- Size carried: field: leaving out 60 % of the bytes gave 1.7, not 2.5; filtering half the records gave 1.3, not 2.0;
  both at the extreme (10 % of the fields, 0.94 % of the records) 4.4. Kit [mine]: tokens have no fixed cost per
  record scanned, so the saving in tokens lies nearer to proportional than the field's times; the field's ratios are
  not an estimate for the kit.
- Group: 9 (a) (read only what the computation needs).
- Competes with, depends on: S1-27 and S1-28 (the place whole, its surroundings as signatures; a map in a fixed
  budget); S7-4 (opening by the error each use would add); S2-38 (disclosed on demand); S5b-25 (precision before
  recall in what a worker is given).
- Opened: `P\adam-avocado-2015\text.txt` lines 1939 to 1956.

---

## Part 2. A workflow system with a kept record, read five years apart (X-087 of 2015, X-088 of 2020), and interfaces

The same system is in the labsched accounts (the 2020 paper as X-237, with the engine's own documentation), carried by
S2 in S2-27, S2-28, S2-30, S2-33, S2-34 and S2-36. What these two accounts add: the 2015 paper, so that three choices
can be seen made and then reversed with the measured reason (polling to events, a stored table of all paths to paths
computed on demand, a row per fact to a document per entry); and the model of the record itself.

### S5b-10. The record is written first and the run is made from it; every change of data is a recorded step
- From: `ACC-P12` P12-14 (X-087 lines 68 to 100, 121 to 155, 738 to 740, 983 to 986), P12-18 (lines 175 to 183, 404 to
  457); `ACC-P08` P08-26 (X-088 lines 47 to 67, 96 to 101, 179 to 183), P08-40 (lines 418 to 428).
- In the field: "Full reproducibility of calculations requires a tight coupling of automation and storage. Decoupling
  these two aspects leaves the researcher with the error-prone task of manually uploading calculation inputs and
  outputs ..., with the additional risk of providing incomplete information. Instead, if the repository is populated
  first by the user with all the information needed to run the simulation, the process of creating the input files and
  running the calculation can be automated and easily repeated. The resulting repositories are therefore necessarily
  consistent" (2015). Five years on: "a posteriori reconstruction of provenance has become an intractable task"; the
  engine "automatically stores all data and actions in the provenance graph" as the work runs. Every change is a step:
  "Direct links between Data nodes are not allowed: any operation (even a simple copy) converting data objects to other
  data objects is a function and must thus be represented by an intermediate Calculation node". Law: "The graph is
  acyclic because links represent a causal connection, and therefore a loop is not allowed." Limit: the graph "is in
  principle fully reproducible. This of course depends on all relevant inputs being stored as well as the code that was
  ran"; the source is stored for function-shaped steps only, and for the rest "the code is referenced indirectly by
  storing both the version of AiiDA and of the relevant plugin". Sizes: "thousands of simulations or more" as the scale
  at which keeping by hand fails; graphs "containing millions of nodes or more are easily generated". [account]
- In the kit: the record of a place (the ids of its base text, prefix, margins and checks; the model and effort) and
  the request built from it. A rule the kit could follow: a program writes the place's record first and builds the
  request from the record alone; what comes back is attached to that record by the program; nothing is rebuilt
  afterwards from a session's transcript; a text derived from another (a summary, a merged variant) has a recorded
  step as its maker.
- Law carried: sufficiency by construction. If the request is a function of the record, the record holds all the
  worker was given; this is the record's group 8, point 1, obtained by the order of writing and not by care. The graph
  of makers has no ring: a product is never among its own inputs. What becomes what: calculation, one request; data
  node, a text with an id; code node, the model's name, the effort and the tools' versions. No counterpart: the same
  output on a second run; a model's output differs from run to run (the record, lines 344 to 345), so "reproducible"
  carries as "can be made again from the same inputs", not as "identical".
- Condition carried: met: v2 keeps state with the work (D92) and has programs make the places (D94). Broken: the code
  that ran is a hosted model known by name only, which is the field's own weaker case ("referenced indirectly"). Not
  known: whether all a worker uses is in what it was given; a worker that reads elsewhere through a tool adds inputs
  the record did not hold unless reads are registered (D98, S1-36).
- Size carried: field: no measured gain. Kit: none computable.
- Group: 8.
- Competes with, depends on: S2-36 (ids made from content, links that never point forward, one creator, explicit
  states); S2-6 (the unit sees only declared, unchanging inputs); S1-35; S5b-18 (the worker as a function).
- Opened: account only.

### S5b-11. Makers and orchestrators kept apart: one kind of step creates, the other only calls and returns what exists
- From: `ACC-P08` P08-31 (X-088 lines 152 to 179), P08-37 (lines 293 to 403), P08-38 (lines 405 to 437, 382 to 391).
- In the field: "calculations are defined as processes that create new data as output"; "workflows in AiiDA are solely
  tasked with the orchestration of subprocesses ... Consequently, workflows are not allowed to generate new data, but
  can only return existing data". "This distinction is critical in the design of the provenance model": it separates
  "exactly how data was generated (the data provenance) from the logical provenance that captures the why". Links are
  typed, with rules: "a data node can be created by at most one calculation, while it can be returned by multiple
  workflows; a process can be called by at most one workflow, while a workflow can call an arbitrary number of
  subprocesses"; the labels of one process's inputs are unique. Two layers follow. Data and calculations form a graph
  without rings, "because of the causality principle". The logical layer "is not acyclic": "a workflow selecting one of
  its inputs based on some criteria will have a return link to that input, which introduces a cycle". Law: the
  cardinalities (0..1 and 0..* at each link end). Sizes: none stated. [account]
- In the kit: requests that write are the makers; the dispatcher, the sorter and the selector are orchestrators: they
  call, choose and pass references. A rule the kit could follow: only a request, or a named step of a program, creates
  a text; an orchestrating step returns texts that exist and writes none; each text has at most one maker; a selection
  is recorded as "returned", not as "made".
- Law carried: the cardinalities as invariants a program checks on the ledger: made-by at most one; called-by at most
  one; input labels unique within a request. The graph of makers has no ring and is the one that says what is to be
  done again (S5b-13); the graph of orchestration may have rings and is not used for that.
- Condition carried: met: v2's "never two writers on one text"; workers propose. Broken where an orchestrator is a
  model session that also writes (a coordinator that rewrites a plan, a session that mends a merge: v2's part 8): it
  is then of both kinds and the split is gone.
- Size carried: none on either side.
- Group: 8; also 10 (one maker for each text).
- Competes with, depends on: S2-36, S2-39 (one writer for each item, settled before the run); the record's group 10,
  point 3; S5b-34 ("a planner never implements ... a worker never plans").
- Opened: account only.

### S5b-12. Content cannot change once stored and tags are kept apart; what is asked for sits in the index and what is bulky in files; the form of the store was reversed after five years
- From: `ACC-P08` P08-39 (X-088 lines 393 to 416), P08-44 (lines 772 to 886); `ACC-P12` P12-19 (X-087 lines 459 to
  600, 1255 to 1337), P12-20 (lines 567 to 578, 706 to 716), P12-22 (lines 160 to 173, 651 to 677, 749 to 784).
- In the field: "Attributes and the files in the repository are immutable once the node is stored, since together they
  define the 'content' of the node and allowing them to be changed would invalidate the provenance of descendants";
  tags that may change ("extras") are kept apart (2020; the same rule in 2015). Before storing, a node can be built and
  tried "by keeping the files in a temporary sandbox folder, and the attributes in memory"; "Only after the
  node.store() call ... no further modifications are allowed". Where things go: facts in the database buy query speed
  "at the price of disk space ... and of efficiency in regular operations"; "For large matrices, therefore, a threshold
  exists above which the advantages of faster query speed are not justified anymore" (its value is not stated); bulk
  goes to files, with name and size as queryable facts; a remote folder is a placeholder holding its path only;
  intermediate files may be deleted while their existence stays recorded. The reversal: in 2015 each fact was one row
  of a typed table ("in exchange of a few bytes of extra information for each attribute, queries become efficient"),
  and a list kept as one JSON string was rejected because a search inside it is "a task with O(n) complexity and,
  moreover, with a quite large prefactor" [account]. In 2020 that table was replaced by a native JSON column: "a
  decrease in storage space of almost two orders of magnitude" in the text, and in the figure's caption "a factor of
  1.5 compared to the raw file size and a factor of 25 compared to the EAV-based schema" [opened]; one query's total
  time "75 times smaller", its database time "roughly 6.5 times smaller" [opened]; for one kind of fact 15,352,241 rows
  (4412 MB) against 19,667 (201 MB); measured on 7,318,371 nodes with cold caches [account]. "The increased final
  speedup at the Python level is due to ... the overhead of serialising the attributes" [account].
- In the kit: the ledger's entries. A rule the kit could follow: what defines an entry (its text, the ids of its
  inputs) cannot change after it is stored; marks that change (state, tags, who looked) are kept apart from it; small
  facts a program asks for sit in the indexed store and bulk (texts, transcripts) in files named from it; a thing is
  tried in a scratch place before it is stored.
- Law carried: immutability is what gives a content key (S5b-13) and a descendant's standing their meaning: a change
  of content after storing would silently unmake all that was made from it. For the form of the store: one row per
  fact costs the number of facts per entry in rows; [mine, from the table] 13, 27 and 780 rows per entry for the three
  kinds of fact measured.
- Condition carried: met: the store is a program's, no model is in it. The ratios are for one database engine and one
  kind of data. By method part 5 of the record (the price of a limit): a job of 100 to 1,000 places makes thousands of
  entries, far below the millions at which the field's cost showed, so this limit does not bind for one job [mine]; it
  could for a ledger kept over many jobs.
- Size carried: field: 25 times in storage (the text's "almost two orders" and the caption's 25 differ as printed), 75
  times in one query's total time, 6.5 in its database time. Kit: none needed at one job's size.
- Group: 8.
- Competes with, depends on: S2-36; S2-37 (lifetimes declared for what is kept); S7-26 (recovery from a log); the
  record's group 9 (b).
- Opened: `P\aiida-2020\text.txt` lines 831 to 851 and 870 to 892 (the two statements of the saving).

### S5b-13. Equal content is found by a hash that takes in the inputs' hashes; "this very item" is a random id; a faulty input is traced to everything made from it
- From: `ACC-P08` P08-41 (X-088 lines 429 to 442, 1003 to 1045, 992 to 1000); `ACC-P12` P12-30 (X-087 lines 1022 to
  1044), P12-28 (lines 948 to 1008, 1183 to 1192), P12-26 (lines 1060 to 1097, 1107 to 1177).
- In the field: "If the engine is asked to launch a calculation, it can first check in the database if a calculation
  with the exact same inputs has already been performed. In that case, the engine can simply reuse the outputs". The
  hash covers "the immutable node attributes and the file repository contents. In addition, for a calculation node the
  hashes of all its inputs are also included, such that looking for calculations with identical inputs can be done
  merely by looking at the hash of the calculation itself"; it is computed "As soon as a node is stored and it becomes
  immutable". On a hit the engine "clones the output nodes of the existing calculation and links them to the new
  calculation", which "results in the same provenance graph as if the calculation had actually been run" [account].
  Its use after a failure: "the workflow can be fixed and simply rerun from scratch: thanks to the caching mechanism,
  it will effectively continue from where it previously failed without repeating successful calculations" [opened].
  The premise: "since the inputs are identical, we already know what the outputs are going to be". It is switched on
  per kind of calculation. In 2015 a checksum of each input file was kept "to avoid to store twice the same" file.
  Identity across stores is a second key: every node gets a random id "as soon as it is locally created", since the
  running number "is not preserved when a node is transferred to a different database"; "at import time, it is only
  verified whether a node with the same UUID already exists"; "the probability that two different UUIDs generated in
  different space and time locations can be assumed to be zero". The graph used backwards: "If a pseudopotential is
  discovered to be inaccurate, one can easily find and flag all calculations that were performed with it. One can then
  easily run again all affected calculations ... since each calculation stored in AiiDA is reproducible and the
  provenance of the data is available". Sizes: none (no share of hits, no time saved). [account]
- In the kit: (1) the record's group 6, point 6: a place whose prefix, text and joins equal those of a place already
  done is not run. (2) Two keys for two questions: a content key (are the inputs equal?) and a random id (this very
  entry, across machines and sessions). (3) When a prefix, a join text or a map entry is found faulty after places
  were written from it, the ledger's links name every place made from it.
- Law carried: key(request) = hash(the request's own fixed content, the keys of all its inputs); equal keys, the stored
  result is linked and not made again; a job run again from the start then does only what failed or changed. The set
  to be done again after a fault at X is the descendants of X in the graph of makers, no more and no fewer, if every
  read was recorded. What becomes what: calculation, request; inputs, the prefix id, the place's text, the join texts,
  the model and effort; outputs, the proposal with its check results.
- Condition carried: the field's premise is broken in the kit. "since the inputs are identical, we already know what
  the outputs are going to be" does not hold for a model. A hit is then not "the result" but "a result"; reuse stands
  for a result that passed its checks, and a failed result under the same key says nothing about a second try (the
  record's group 3, point 4, counts on second tries). Met: immutability (S5b-12). Not known: how often equal keys come
  again within a job or across jobs; a program can count it on past jobs.
- Size carried: none in the field. Kit: one whole request saved per hit; the share of hits is not known.
- Group: `new: invalidation and reuse`; 6 (point 6).
- Competes with, depends on: S2-28 (reuse by a key made from content); S1-34, S1-35 (inputs alone are not enough when
  tasks are not deterministic); S1-38; S7-30; S2-16 (attempts compared by a checksum). S5b-27 (pruning by an equal
  intermediate state) meets the same broken premise.
- Opened: `P\aiida-2020\text.txt` lines 985 to 1001 (the rerun from the start).

### S5b-14. Reachability stored for every pair against reachability computed when it is asked for
- From: `ACC-P12` P12-21 (X-087 lines 602 to 649, 721 to 723, 1339 to 1361), P12-27 (lines 185 to 200, 898 to 925);
  `ACC-P08` P08-45 (X-088 lines 821 to 919), P08-42 (lines 444 to 494, 438 to 460, 500 to 531, 1228 to 1299), P08-46
  (lines 533 to 578).
- In the field: 2015: a table of all paths, "all pair of nodes ('parent' and 'child') that are connected together in
  the graph through a chain of links", "automatically updated every time a link is added, updated or removed ... by
  means of database triggers". On a new link from A to B it adds A to B, each parent of A to B, A to each child of B,
  and each parent of A to each child of B; every row keeps the three rows it was made from, so that a removed link
  does not force the table to be made again. Its expected size: "one often creates many small graphs ... This means
  that the size of the DbPath table will remain roughly linear in the number of nodes" [account]. 2020: "the typical
  size of the TC table is significant even for moderately sized provenance graphs, and quickly has an adverse effect
  on the general performance of the database. For example, a subset of just one million nodes ... has 226 million rows
  in the TC table, corresponding to 200GB on disk"; "the time needed to store a new link also increases, as the TC is
  updated with automatic triggers at each update of the links table". It was replaced by paths "computed lazily, or
  on-the-fly ..., whenever ancestors or descendants of a node are queried for", which "greatly reduces the time
  required to store new links and does not require any disk space ..., albeit at the cost of slightly slower queries":
  "the TC-TAB is faster than the TC-OTF, albeit by just a factor of two" [opened]. Law: stored, each question is
  answered in constant time and the cost moves to storage and to every insert; lazy, one walk per question.
  Conditions: "the vast majority of nodes only have a handful of ancestors and descendants and these can be reached in
  a relatively small number of hops"; "this holds for these particular topologies ... but is not necessarily the case
  for more complex graph topologies"; "Very often ... one is only interested in the neighbours directly adjacent".
  Questions are written as a small pattern to be found in the large graph, with filters on the kinds of node and link
  and on labels, and are translated for the database; the same layer serves a stateless web interface with results in
  pages. [account]
- In the kit: the map's question "what can a change at X reach" (S1-9) and the ledger's "what was made from X"
  (S5b-13). A rule the kit could follow: reachability is computed when asked, from stored direct edges; a stored table
  of all pairs is kept only where questions far outnumber changes of edges and the graph stays shallow.
- Law carried: stored: a new edge from A to B adds (1 + ancestors of A) x (1 + descendants of B) rows, and the table
  holds the sum over nodes of their descendants. Lazy: time per question follows the size of the set reached. What
  becomes what: node, a symbol of the map or an entry of the ledger; a new link, every landed change that alters who
  uses what.
- Condition carried: the field's condition (shallow, nearly separate small graphs) is met by one job's ledger (prefix,
  place, proposal, check). For the map of a code base it is broken in kind: few components, long chains through
  shared utilities. Not known: rows per node on the repository's own map; a program counts it.
- Size carried: field: 226 rows per node and about 0.9 KB a row at one million nodes (200 GB over 226 million [mine]);
  the lazy form twice as slow per question. Kit [mine]: at the field's ratio a map of 10,000 symbols would hold about
  2.3 million rows; on a graph where most nodes reach most others the count goes toward N squared, 10^8 at that size.
  The 2015 expectation ("roughly linear") and the 2020 measurement are the same authors on the same kind of graph.
- Group: `new: locating`.
- Competes with, depends on: S1-13 (ask for one answer at one point, not all answers everywhere; summaries first,
  queries after); S1-10 (summaries per procedure make each query linear); S1-14 (a cubic worst case); S7-11 (keeping
  summaries current: build again, update, or compute on need).
- Opened: `P\aiida-2020\text.txt` lines 831 to 851 and 870 to 892.

### S5b-15. Polling replaced by events: under polling one step moves per interval; one connection per machine with a least interval
- From: `ACC-P12` P12-15 (X-087 lines 319 to 361, 885 to 889), P12-16 (lines 334 to 336); `ACC-P08` P08-27 (X-088
  lines 159 to 173, 713 to 762), P08-28 (lines 764 to 788, 730 to 738), P08-29 (lines 740 to 753, 898 to 1001), P08-30
  (lines 715 to 733), P08-36 (lines 210 to 220, 947 to 951).
- In the field: 2015: a background daemon moves each calculation through states kept in the database (new, to submit,
  with the scheduler, finished or failed, with a state for each transition and a failure state for each stage);
  "Periodically, the daemon checks the remote scheduler state"; its three tasks "are run independently"; jobs on one
  machine "are grouped in order to open only one remote connection and avoid to overload the remote cluster". 2020:
  "The key change ... has been the redesign of the engine from a polling-based to an event-based paradigm". Runners
  are separate system processes under a daemon that starts them again; a broker keeps the task queue on disk, "each
  task is only sent to exactly one runner at a time and will eventually be executed", and is kept "until it is
  explicitly acknowledged"; a runner that misses the heartbeat "twice consecutively ... is considered unreachable and
  tasks assigned to it are redistributed"; the broker is answered on a thread of its own that "has no access to the
  database"; a runner runs many processes in one thread and saves a checkpoint of each. A waiting parent is told:
  state changes "are broadcast to subscribed listeners (e.g., a parent workflow waiting for all of its subworkflows to
  finish)", "without the need to periodically poll ..., which would be much more CPU-intensive and less reactive".
  Under polling "the internal logic consists of multiple steps, where only one is processed per polling interval", and
  the old engine's chains finish "in a few discontinuous jumps" [account]. Measured [opened]: 400 chains of three
  processes each on one workstation; the old engine with four tasks at a 5 s interval; the new one held to four
  workers and a 5 s least interval between connections still ends sooner; with twelve workers and no interval it
  completes "three times faster than the old one" and "in half the time required by the constrained one"; "roughly
  35 000 processes per hour"; the old engine submits "slightly faster", "because the procedure was significantly
  simpler with no communication with remote daemon workers". Connections: "new requests are funnelled within existing
  open connections"; a new one only after "a configurable minimal time interval"; the scheduler's list of jobs is
  cached with a least time between refreshes; on the local host "an interval of zero is optimal" [account].
- In the kit: a coordinating session that waits for helpers; the dispatcher's wait for requests; the platform as the
  remote machine. A rule the kit could follow: a waiter is woken by the event (a result written, a child ended), not
  by a timer; calls to a shared service with a rate limit go through one holder with a least interval.
- Law carried: under polling a chain of k internal steps takes at least k intervals beyond its work; a model session
  that polls also pays a re-read of its window at each wake (R1; the record, lines 1232 to 1233). Under events the
  delay is near zero and nothing is re-read while waiting. What becomes what: the polling interval, the wake timer of
  a waiting session; a step, one change of a place's state; two heartbeats missed, a holder silent for two intervals
  loses its claim. No counterpart needed for the broker's disk: the kit's ledger is the kept queue.
- Condition carried: met for a dispatcher that is a program (it can wait on a file event). For a model session it is
  the platform's: a session is woken only by what the platform delivers (S4a and S4b carry which events exist).
- Size carried: field: 3 times at 400 chains of three steps; 2 times from four workers at 5 s to twelve at 0 s; 35,000
  processes an hour is about 10 a second on one workstation [mine]. Kit [mine]: the kit decides fewer than ten starts
  a second (the record, lines 645 to 647), a rate one engine of this kind reaches on a workstation. A polling
  coordinator with a window of w tokens that wakes n times while it waits pays about n x w: at 100 K and 20 wakes,
  2 M tokens for waiting.
- Group: 5.
- Competes with, depends on: S2-27 (a waiting parent holds no slot and does not poll: the same paper from the labsched
  side); S2-34 (a lost worker's task returns to the queue); S2-19 (the ceiling of a central decision-maker); S2-20;
  the record's group 5, point 1.
- Opened: `P\aiida-2020\text.txt` lines 942 to 961 and 985 to 1001.

### S5b-16. Steps declared in an outline, the state saved between them by the engine; a function-shaped unit is atomic and loses everything; the path is decided while running
- From: `ACC-P08` P08-25 (X-088 lines 68 to 101, 284 to 291), P08-32 (lines 186 to 230), P08-33 (lines 231 to 282,
  1259 to 1391), P08-35 (lines 198 to 208, 1204 to 1211); `ACC-P12` P12-23 (X-087 lines 219 to 232, 824 to 889),
  P12-24 (lines 859 to 873), P12-25 (lines 148 to 155, 1077 to 1080, 864 to 866, 891 to 896).
- In the field: a static description in a markup language keeps "the workflow syntax simple" and comes "at the cost of
  sacrificing the flexibility needed to dynamically change the execution path taken depending on the intermediate
  results (or errors) encountered"; here the logic is written in the general language itself. 2015: a workflow's tree
  of dependence "may not be defined at the start, but depend on intermediate results (e.g., an iterative convergence
  with an unpredictable number of iterations)"; steps run one after another, the calculations of one step "are
  considered to be independent and are launched in parallel", and the next step "is delayed until all calculations
  associated to the parent have completed"; "a step can define itself as the next step", which gives loops; a workflow
  is used whole inside a step of another, three deep in the example. 2020: a function-shaped unit is recorded by one
  marker, but "its execution is atomic and blocking ... intermediate progress within the function body cannot be
  persisted ... if the process is interrupted ... all progress is lost". A work chain declares its steps as an outline
  (with while and if and else) in a specification; the engine "gets back control between steps, executing the next one
  only when all subprocesses have finished. Most importantly, between steps the engine persists the workflow state"; a
  context "is persisted between the logical steps and can be used to transfer information between them"; the declared
  inputs and outputs can be read by a program. Lower chains hold "error handling, restarting or automatic tuning of
  parameters"; higher ones wrap them and show few inputs. Faults: passing ones are retried "through an
  exponential-backoff mechanism"; "If the task fails multiple times consecutively ..., the process is automatically
  paused" for a person; in 2015 a restart workflow relaunches "any calculation that crashed using different numerical
  parameters". Law: the barrier rule; for the back-off no base, cap or count is given. Sizes: workflows "that can last
  for days"; none else. [account]
- In the kit: a worker of several requests (a chain in one hand) against a worker of one request; the outline is the
  list of a place's states; the context is the place's record. A rule the kit could follow: what a failure loses is
  one step; the state between steps is saved by the dispatcher, not by the worker; what a later step needs goes
  through the declared context; a retry after a crash is made in a changed form.
- Law carried: the loss at an interruption is at most the largest unit between two saves: all of a function-shaped
  unit, one step of a chain. A single request cannot be resumed, so in the kit the request is the step and the largest
  loss is one request's tokens. The barrier makes a step as slow as its slowest member (its time is the maximum over
  them). What becomes what: step, request; context, the record; outline, the place's list of states. The last rung,
  a pause for a person, has the hand-back gate as its nearest counterpart.
- Condition carried: met: one-request workers; v2's ledger saves state. The barrier rule taken as it stands is against
  the record's group 1, point 3, and S2-8 (no barrier between waves). Not known: how often the kit's path depends on
  intermediate results (the share of places found while working, the record's competition 3).
- Size carried: none in the field; none computable.
- Group: 8 (point 3: no hand-over inside the unit); also new: when the plan is made (S2's group).
- Competes with, depends on: S2-33 (state saved at every step boundary, in one declared context); S2-30 (the retry
  ladder); S2-41 and S2-42 (a plan made by levels; structure that changes only at declared points); S2-8; S1-25 (the
  plan grows with the work); the record's competition 3 and group 3, point 4.
- Opened: account only.

### S5b-17. One narrow interface between the parts; a new part is one adapter, and the adapter is written by hand
- From: `ACC-P08` P08-7 (X-074 lines 552 to 650, 207 to 235), P08-10 (lines 759 to 878, 885 to 888), P08-34 (X-088
  lines 232 to 244, 187 to 196), P08-43 (lines 462 to 492, 1180 to 1188), P08-47 (lines 580 to 615, 682 to 693, 1208 to
  1220); `ACC-P12` P12-17 (X-087 lines 125 to 132, 363 to 402, 725 to 788), P12-29 (lines 234 to 281, 988 to 1008);
  `ACC-P13` P13-13 (X-070 lines 106 to 177, 509 to 521), P13-14 (lines 179 to 206, 562 to 572, 599 to 613), P13-16
  (lines 247 to 259, 405 to 409, 515 to 517), P13-35 (X-063 lines 67 to 104, 116 to 118, 175 to 187).
- In the field: the genome stack: "the protocol only needed to implement a single interface to be compatible with the
  rest of the stack"; "placing the schema as the narrow waist enforces a strict separation between data storage/access
  and data processing"; a schema and a binary format "seem interchangeable, they are not in practice. A schema is a
  higher level of abstraction ... and allows for data serialization techniques to be changed"; seven layers, five in
  practice; old formats are read "with modest performance degradation", not quantified; records are made to stand
  alone (one per sample and site; a site with several alternatives is split into records of two). The workflow system:
  the remote steps "are repetitive and independent of the specific simulation tool" and sit behind one interface, with
  a plugin per scheduler and per transport chosen once per machine; a plugin per code writes inputs from stored data
  and parses outputs into typed data, which "makes the outputs interoperable among different codes and allows for
  their direct reuse as inputs"; formats by hub and spoke, "each new code has the task to provide the data in an
  established format"; the front end was cut loose from two storage back ends; plugins are found at installation,
  where before they "had to be placed in the source tree ..., tightly coupling the development cycle of the core code
  and of the plugins". The laboratory software: "a central workflow manager and six independent modules", three of
  them needed for the loop; "The modularity ... decouples interdependent tasks"; the planner sees only "stochastic
  response surfaces": it gives values between 0 and 1 and gets one number back; the device modules "provide the mapping
  between the abstract response surfaces ... to the actual scientific procedures", so that the planner "can be
  agnostic about actual scientific procedures and can thus be applied to different procedures simultaneously"; "this
  programming exercise is the only manual step to the deployment, and cannot be automated"; one session is one
  configuration file, and how far a person is involved is a setting in it. The planning tool: each component a class,
  one configuration that owns the proposer and the stop set, several of each selectable, defaults filled in. Law as
  stated: with one interface a part needs one adapter "to be compatible with the rest". Sizes: 47 plugin packages for
  over 90 codes and about 80 workflows (March 2020); four schedulers and two transports (2015); five applications of
  the laboratory software "by only editing the configuration file"; four planners; five planner values laid out to
  eight positions. [account]
- In the kit: the interfaces between the dispatcher and a worker (what a request holds and what comes back), between a
  check and the sorter, between the ledger and all else. Kinds of worker (a model and effort; one request; a held
  chain) and kinds of check are the parts behind them. A rule the kit could follow: the dispatcher and the selector
  see a place as one fixed record (state, score, cost) whatever kind of worker or check stands behind it, and a new
  kind is added by one adapter to that record.
- Law carried: adapters number the kinds of worker plus the kinds of check, not their product [mine]. The price of
  the planner's abstraction: it cannot use what the interface hides (the laboratory planner gets one number a trial).
- Condition carried: met: the kit's parts are programs around requests. The field's limit carries whole: the adapter
  for a new kind "cannot be automated" (for a model: the form of its request and the parser of its answer). One number
  back loses the reason for a failure, which S5b-28 uses.
- Size carried: field: the counts above; the cost of the old path "modest", unmeasured. Kit: none computable.
- Group: new: one narrow interface between the parts.
- Competes with, depends on: S2-40 (new: the job's description kept apart from its running), the nearest group of
  another session; S1-50 (a request carries all it needs); S2-6; S5b-11.
- Opened: account only.

---

## Part 3. An agent framework with trained small models (X-068), a robot laboratory (X-071), a laboratory's orchestration software (X-070)

### S5b-18. The worker as a function: its state is passed in and out as data
- From: `ACC-P12` P12-1 (X-068 lines 146 to 186), P12-2 (lines 188 to 228, 239 to 265, 59 to 63).
- In the field: a task that needs "cycles of actions and observations" is a decision process over strings, the tuple
  "(V, S, A, O, T, Z, R, gamma)", and the agent is a policy from an observation to an action. Reasoning and the
  fetching of memories are not actions; they are inside the policy ("allowing our parameter set theta to subsume
  optimizable procedures that are internal to the language agent"). The state holds all that makes the next step
  depend on it alone ("the file system, the versions of packages, any environment variables, the hardware, etc."); the
  observation is only "the output message of the executed code". The agent is a graph of computations, some
  deterministic (a function of their parents) and some sampled given their parents. Known forms are such graphs: the
  model alone; a look-up and then a sample; several samples into one deterministic choice, "a_t = argmax q(o_t,
  a^i_t)"; a reasoning sample and then an action sample. The agent's state is data: tau_t = [o_0, a_0, ..., o_{t-1},
  a_{t-1}], a_t ~ p_LM(.|tau_t), and the graph gives back (a_t, tau_{t+1}). "Separating the state enables batching of
  agent states and observations, as well as keeping the SCG as a true function. Memories, if desired, are considered
  part of the agent state". Limits: only the model node is trained; the shape of the graph is not optimised. Sizes:
  none stated. [account]
- In the kit: a worker is one call of a function from (prefix, the place's record) to (proposal, the new record); the
  dispatcher holds every state. A rule the kit could follow: the state a worker needs is passed in whole and what it
  changes comes back as data; many pairs of state and observation go through the same function at once.
- Law carried: equation 3 in the kit's quantities is R1. The window at step t is the length of tau_t, which grows by
  one observation and one action a step; a worker of n steps reads the sum of those windows, about n x base +
  (n squared / 2) x one step [mine]. Batching becomes one prefix with many place records (the record's group 4,
  point 1); the choosing node becomes the selector over M variants. No counterpart: the reward and its discount
  (S5b-24).
- Condition carried: met: v2's D92 (the worker holds nothing afterwards). In the field's environments "a state s
  uniquely defines an observation"; in the kit a worker sees what it is given and not the repository's state, which is
  group 9's subject.
- Size carried: none in the field. Kit [mine]: a worker of 10 steps on a 20 K base with 2 K a step reads 290 K; ten
  one-step calls on the same base read 200 K, of which the base is a cached read after the first (Q3, Q5).
- Group: 8.
- Competes with, depends on: the record's R1 and group 8, point 1; S1-50; S5b-10; S2-10 (the task against the actor).
- Opened: account only.

### S5b-19. "Unsure" has a stated worth: the hand-back is an output with a value
- From: `ACC-P12` P12-3 (X-068 lines 308 to 416, 1190 to 1383).
- In the field: an environment is a set of typed tools, a reward for each outcome, and a statement whether its
  transition is deterministic. For two environments the table reads [opened; its cells are interleaved in the plain
  copy]: correct answer 1, incorrect answer -1, unsure answer 0.1. Others give 1 or 0; one gives -1 for an invalid
  tool call. There is a declared way to end: "complete(has_successful_answer: bool) - Terminate using the last proposed
  answer, with the argument declaring if the answer addressed all parts of the question"; the multiple-choice tasks
  carry an option "Insufficient information to answer this question". Unsure and cut-off runs are left out of the vote
  (S5b-20). The tools are not fitted to the task's habits: "SeqQA questions assume 1-indexing, but the tools are
  0-indexed and thus the language agent needs to learn to convert". Sizes: five environments, 2 to 21 tools each.
  [account]
- In the kit: the record's group 7, point 1 (a worker does only what it does right and hands the rest back named). A
  rule the kit could follow: a worker's answer has three forms: a proposal; "not done", with the reason; or cut off.
  The second is counted as worth a little and a wrong proposal as a loss.
- Law carried: [mine, from the table] with worths +1, -1 and u for right, wrong and unsure, answering is worth more
  than handing back only when the chance p of being right gives 2p - 1 > u, that is p > (1 + u)/2. What becomes what:
  the reward, the way the selector and the ledger count each form. No counterpart: the policy that learned the table;
  the kit does not train its workers, so the table acts through the counting (what is voted on, what is retried) and
  not through the worker's own choice.
- Condition carried: broken: the field's agent learned the table by training (S5b-24); a hosted model is told and not
  trained. The record's open point (lines 820 to 821: whether a model can tell what it will do right) stays open. Met:
  any request's output can carry a hand-back form. Not known: how often a model's "unsure" goes with being wrong, by
  kind of place.
- Size carried: field: 0.1 against plus and minus 1. Kit: p above 0.55 for that table.
- Group: 7 (point 1); also 3.
- Competes with, depends on: the record's group 7 and its limit; S2-14 (done means the declared outputs exist and pass
  their declared checks); S5b-23; S5b-28.
- Opened: `P\ai-aviary\text.txt` lines 1219 to 1226.

### S5b-20. Many attempts and a selector: with a check that runs the gain goes on; with a vote it stops near nine in ten
- From: `ACC-P12` P12-10 (X-068 lines 296 to 303, 511 to 544, 555 to 586, 623 to 626); `ACC-P13` P13-30 (X-080 line
  584).
- In the field: "There are two common settings: oracle-verified (pass@k) and majority vote (consensus@k) ... if you
  can obtain just one correct answer among k - then it is possible to scale across multiple orders of magnitude.
  Without an oracle verifier, majority voting can be used. Majority voting is simply the consensus response, which
  requires some natural binning of responses. Although oracle verification scales to very large numbers of
  completions, majority voting plateaus more quickly than oracle verification" [opened]. Sizes [opened]: with 32 runs a
  task, "about 20 percentage points of accuracy on both environments"; the model without tools "about a 10 percentage
  point gain (although from a much lower starting accuracy)"; "The biggest gains in accuracy are from 0 to 4 samples,
  but it continues up to 32 samples"; with 945 runs of the small trained model "gains out to 100s of samples, giving a
  final accuracy of 0.89" (0.86 at 32 [account]); the large model with a vote reaches 0.89 and "plateaus at 90%
  accuracy" [account]. Voting "provides more benefit to agents. This is likely due to the fact that environment
  trajectories possess elevated level of stochasticity" [account]. Condition: each environment has fewer than 200
  questions. A second text spends speed on several unlike methods at once: "GPU-acceleration enables researchers to
  rapidly run multiple algorithms for the cost of running a single CPU run. Different variant callers exhibit biases
  ... Combining calls across algorithms can improve accuracy, albeit with a slightly higher type I error"; the two
  rules named for a later comparison are "majority rule versus consensus site calls"; nothing of it is measured there
  [account].
- In the kit: the record's group 4, points 2 and 4: M variants and a selector. A rule the kit could follow: where a
  place has a check that runs, variants are added until one passes; where it has none, variants are put into bins by
  what they do and the largest bin is taken, "unsure" and cut-off left out, and only a handful are made.
- Law carried: with a check, 1 - (1 - q)^M, the record's law. With a vote, accuracy rises to the share of places at
  which the right answer is the most frequent one and no further; the rest are the places where attempts fail alike
  (Q9). What becomes what: a run, a variant; the binning of answers, equal behaviour under tests or equal normalised
  text.
- Condition carried: "natural binning" is broken for code: two right patches differ as text, so a program has to make
  the bins (S1-49 takes the outcomes of tests). Met: variants are cheap where each is one request (group 4, point 1).
  Not known: the ceiling for a kind of place, which is one less the share of places where the most frequent answer is
  wrong.
- Size carried: field: 20 points from 32 runs, most of it by 4; 3 points more from 32 to 945; a ceiling of 0.89 to
  0.90 in both environments. Kit [mine]: were code places to behave alike, a vote beyond about four variants would add
  little and about one place in ten would stay wrong however many were made. It is a thing to measure, not known.
- Group: 4 (points 2 and 4); also 3.
- Competes with, depends on: S1-49 (many sampled attempts, filtered by tests and chosen by agreement: the gain stops
  where the selector can no longer use them); the record's competition 1 (the first to pass or the best at a
  deadline); S5b-21; S5b-22.
- Opened: `P\ai-aviary\text.txt` lines 296 to 303 and 523 to 544.

### S5b-21. Layers of unlike kinds: an ensemble's agreement as confidence, a second check of another kind, a person when the fit is poor, an outside review kept out of the loop
- From: `ACC-P13` P13-6 (X-071 lines 104 to 117, 184 to 189, 519 to 544), P13-7 (lines 112 to 117, 178 to 197, 545 to
  575, 506 to 515).
- In the field: the first layer: "we apply Monte Carlo dropout to create an ensemble of 100 networks with 50% of their
  connections randomly excluded. The final prediction is taken as the phase that seems most frequently in the ensemble
  and its associated confidence is defined as the fraction of models that predict it" [opened]. It "may not identify
  multi-phase mixtures conclusively, it is generally reliable in identifying the majority phase". The second layer is
  of another kind: "the phases identified by ML are confirmed with automated Rietveld refinement", the fit of a
  physical model, steered by a trained agent. Escalation: "When the automated refinement gives a poor fit, manual
  analysis is performed". An outside review: every result was fitted again by hand, which "served only as external
  validation of the claimed synthesis outcomes, and therefore did not contribute to A-Lab's decision making". Sizes: of
  the lab's own 40 claims the review confirmed 36; four were "originally reported by the A-Lab, but manual
  reexamination deems inconclusive"; a confirmed fit "does not necessarily imply the target was made with high
  purity". [account, but for the one place]
- In the kit: the record's group 3, point 3 (independence listed pair by pair). A rule the kit could follow: a look's
  confidence is the share of an ensemble that agrees; the second look is of another kind than the first (a program's
  check behind a model's reading, or the reverse); a poor fit sends the item up one tier; a review that measures the
  pipeline does not feed its decisions.
- Law carried: confidence = (the count of the most frequent answer)/M. Layers multiply only if independent (the
  record's K13, lines 437 to 441); here unlike kind is the means of making them so. What becomes what: the random
  exclusion, the difference made between variants on purpose (group 4, point 3); the physical fit, a check that runs.
- Condition carried: met in part: a program's check behind a model's look is of another kind. Broken: dropout makes
  the networks differ by construction; M samples of one hosted model differ by sampling alone (Q9). Not known: whether
  the share of agreement goes with being right for code.
- Size carried: field: 100 members, half dropped; 4 of 40 claims not confirmed from outside, one in ten after both
  layers and the escalation [mine]. Kit: none computable; the one in ten is that laboratory's.
- Group: 3.
- Competes with, depends on: the record's group 3, points 2, 3 and 6, and its competition 10 (a look by a model: never
  a gate, or a layer if made independent and proof-tested); S1-48 (a model judging its own kind adds no soundness);
  S2-14; S5b-33.
- Opened: `P\lab-a-lab\text.txt` lines 527 to 532.

### S5b-22. A cheaper worker makes width affordable; what selection can and cannot make up for
- From: `ACC-P12` P12-12 (X-068 lines 545 to 597, 627 to 633).
- In the field: cost per task is the working measure "in a high-throughput setting, in which agents are tasked to
  solve thousands of problems in parallel". Prices used: the large model 3 and 15 dollars a million input and output
  tokens, the small one 0.03; per run of 7 to 10 calls "$0.07 on average" against "$0.00066"; "Using an 8B model
  reduces the inference costs such that it is feasible to vote amongst 1000 rollouts per task". The small trained
  model with a vote reaches the same accuracy on one environment "for 100x less cost"; on the other it passes one run
  of the large model "for 3x less cost" but "cannot match the Sonnet agent if it also uses majority voting".
  Conditions: the small model was first fitted to the task (unfitted it solved 1 % of one environment and 30 % of the
  other, S5b-24); its price is the plain model's, taken "as a reasonable estimate". No token counts per run are given.
  [account]
- In the kit: the record's group 6, point 1 (b) (model strength), with group 4, point 1. A rule the kit could follow:
  for a kind of place the tier is the cheapest one whose selected result, several variants and a selector, reaches
  what one attempt of the next tier reaches.
- Law carried: at equal spend, the cheaper tier makes (the tiers' weight ratio) times the variants. The cheap tier
  with selection stands in for the dear tier alone where 1 - (1 - q_cheap)^M is at least q_dear (with a check), or
  where the cheap tier's ceiling under a vote is at least q_dear (without one). What becomes what: dollars, the meter's
  weight per token and model (Q3; this repository reports tokens, not money).
- Condition carried: broken: the field's cheap worker was trained on the task; the kit's cheaper tier is not, and the
  field's own unfitted figures are 1 % and 30 %. The record's premise for 1 (b), that a stronger model can do a
  weaker one's work and not the reverse, is narrowed by this field: with selection the weaker one did the stronger
  one's single-attempt work on one kind of task and not on the other. Not known: q by tier and kind of place (Q8), and
  the weights (Q3).
- Size carried: field: 106 to 1 a run [mine]; "100x" and "3x". Kit: none computable before Q3 and Q8.
- Group: 6 (point 1 b); also 4.
- Competes with, depends on: the record's group 6 (1 b is "assumed, not shown"); S2-31 (the cheap class by default,
  raised at a retry); S5b-31 (a dearer resource pays only above its price ratio); S5b-34 (strong planners, fast
  workers).
- Opened: account only.

### S5b-23. A cap on a worker's steps and time; a cut attempt is dropped, not mended
- From: `ACC-P12` P12-11 (X-068 lines 461 to 466, 529); the lead P12-54, from its source opened here
  (`B\gemini-subagents\subagents.md` lines 371, 372 and 392).
- In the field: "All agents are rolled out on the environment for a maximum of 10 steps, with the exception of
  PaperQA, which allowed up to 18 steps"; a run cut before an answer counts as failed and is left out of the vote
  [account]. A command-line agent's helpers [opened]: "Maximum number of conversation turns allowed for this agent
  before it must return. Defaults to `30`"; "Maximum execution time in minutes. Defaults to `10`"; "Recursion
  protection: To prevent infinite loops and excessive token usage", a helper does not start helpers. Law: none stated.
  Sizes: 10 and 18 steps; 30 turns and 10 minutes.
- In the kit: the record's group 3, point 4 (few tries, then discard) and group 2, point 4 (the lap). A rule the kit
  could follow: every worker has a cap in requests and in time; what is cut at the cap is counted as failed and made
  again from a fresh start.
- Law carried: none from the field beyond the rule. With R1 the cap bounds a worker's tokens by the sum of its windows
  up to the cap (S5b-18).
- Condition carried: met: a program can end a chain of requests. Not known: the cap for a kind of place; the field's
  caps are per benchmark.
- Size carried: field: the cap stands at the upper end of what a task needs (10 allowed where a task takes "7-10 LLM
  calls") [mine]. Kit: the record sizes the lap as a multiple of the measured time of a kind of place (Q13); the field
  gives no multiple.
- Group: 3 (point 4); also 2 (the lap) and 7.
- Competes with, depends on: the record's competition 4; S2-30; S1-41; S5b-38 (the platform's own stall rule).
- Opened: `B\gemini-subagents\subagents.md` lines 371, 372, 392, by search.

### S5b-24. Selection turned into training: keep the runs that passed, fit on them, repeat; seed from a stronger model when the start rejects nearly all; sample the hard tasks more
- From: `ACC-P12` P12-5 (X-068 lines 267 to 272, 468 to 497), P12-6 (lines 274 to 294), P12-7 (lines 484 to 497),
  P12-8 (lines 499 to 503), P12-9 (lines 505 to 509, 519 to 522).
- In the field: Algorithm 1 [opened; two symbols are lost in the plain copy]: from a first policy, for N rounds: roll
  out a batch of B runs; add to a buffer those whose return is above a threshold; fit the model on the whole buffer. A
  small model "initially rejects the majority of trajectories, leading to very slow learning", so training starts by
  copying "high-quality trajectories collected by rejection-sampling from a larger LLM" and changes over "Once the
  language agent can solve a reasonable fraction of training problems"; no threshold is given. Hard tasks are sampled
  more [opened]: P(task k) = w_k / sum of w_j, w_k = M x (1 - f_k), f_k "a moving average of task k's pass rate as the
  agent is trained and M is a scaling factor (set to 20)". Several workers gather runs and train without waiting for
  one another. What it does to behaviour: the trained agent's runs "are generally shorter and less diverse, suggesting
  that self-training tends to converge on a subset of possible paths". Sizes: an 8-billion-parameter model; seeded
  with 2,841 runs, then 8 rounds: "a large initial jump" and 14 points more; unfitted, 1 % on that task set; on the
  other, 30 % unfitted, copied from 430 runs, then "up to 72% on the test set"; "a gap in performance on train and test
  set tasks, indicating some degree of overfitting". No batch size and no threshold value. [account, but for the two
  places]
- In the kit: the kit's own passed work as material for a small model that may be fitted, a local one; not the hosted
  workers. A rule the kit could follow: attempts that passed are kept with their returns; a small model is fitted on
  them in rounds; kinds of place with a low pass share are sampled more.
- Law carried: the loop: buffer_i = buffer_(i-1) plus the runs with return above the threshold; policy_i = fit on
  buffer_i. The sampling law as a spread of attempts over kinds of place: in proportion to (1 - q_k). [mine] at q of
  0.3, 0.6 and 0.9 that is 7 : 4 : 1, against 4.5 : 2 : 1 from the record's M = ln(1 - P)/ln(1 - q) (9, 4, 2). No
  counterpart in the hosted part of the kit: the fit.
- Condition carried: broken for hosted workers: their weights cannot be fitted. For a local small model it needs the
  owner's word and a written hypothesis first (CLAUDE.md rules 3 and 9), returns from checks that run (Q10), and
  tasks of one kind in the hundreds (the field used 500 and 149); and by rule 9 such a model is tested on a repository
  it was not trained on, where the field itself reports a gap between training and test tasks. Not known: whether
  places of one kind come again often enough across jobs.
- Size carried: field: 1 % unfitted, then the jump, then 14 points; 30 % to 72 %; M = 20. Kit: none computable.
- Group: new: selection turned into training.
- Competes with, depends on: the record's group 4, point 9 (what is remembered across jobs) and 9 (f) (a habit against
  a planner): convergence on "a subset of possible paths" is the habit's mark. Group 4, point 7 (the allocation law)
  and the square-root law of 9 (b): with this one, three laws for one place (list d). S1-31 (a learned ranker of
  files: what this repository measured); S5b-22.
- Opened: `P\ai-aviary\text.txt` lines 283 to 294 and 486 to 497.

### S5b-25. Narrowing before the work: a funnel of filters, then a short ranked list walked from the top; precision before recall in what a worker is given
- From: `ACC-P13` P13-2 (X-071 lines 93 to 106, 439 to 491), P13-3 (lines 108 to 117, 182 to 194, 493 to 505, 435 to
  454), P13-33 (X-063 lines 26 to 42, 106 to 124, 178 to 180, 208 to 217); `ACC-P12` P12-4 (X-068 lines 326 to 350,
  1194 to 1227); the leads P12-73 and P12-93, from their source opened here (`B\cognition-swe-grep\swe-grep.txt`).
- In the field: (a) The work list by filters over a computed database: stable or within 10 meV per atom, not known
  from experiment, not in a set mined from "more than 24,000 publications": 432 candidates; stable in air: 146;
  starting materials at hand: 57. The last filter "is done manually in the current version". (b) First proposals by
  likeness: "the cosine similarity between their encoded vectors"; "up to five initial synthesis recipes" for a
  target, "moving down the list of known materials ranked to be most similar"; drawn from 33,343 procedures in 24,304
  publications. 30 of the 36 successes came from these; they "were more likely to succeed when the reference materials
  are highly similar"; yet only 30 % of all recipes gave their target. (c) A proposer as a ranked recommender: "Given
  a molecule object, it will return a sorted list of reaction templates and the probability of each template"; which
  proposer is used changes what is found (55 and 56 of 100, "not a complete overlap"). (d) A question-answering task
  cut into search, "LLM reranking and contextual summarization", an answer "given the top ranked contextual
  summaries", and a declared end; each split has "over 100X the reachable DOIs compared to contained questions". [all
  account] (e) A helper that only retrieves [opened]: "our agent trajectories were often spending >60% of their first
  turn just retrieving context"; "Whereas agentic search can commonly take 10-20 serial turns, we found that we can get
  strong results with only 4 serial turns"; the models "natively issue up to 8 parallel tool calls per turn in a
  maximum of 4 turns (3 turns of exploration and 1 turn for the answer)"; they are scored by "Weighted F1 score of
  files and line ranges vs. the ground truth, aka F-β with β=0.5", because "polluting the context of the main agent
  was more detrimental than leaving some context out, as the agent is typically only a few searches away to recover
  any remaining context"; served at "over 2,800 tokens/second" and "over 650 tokens/second", a vendor's figures for
  its own trained models on special hardware.
- In the kit: locating before writing: from the request to the places, and to what each worker is given. A rule the
  kit could follow: a program's filters first; then a short list ranked by likeness to known cases, walked from the
  top up to a set number; the locating worker makes few turns with many calls each and gives back files and line
  ranges, not prose; what a writer is given is chosen for precision.
- Law carried: turns: locating in t turns of c calls at once stands in for up to t x c turns one after another; by R1
  the window is read again t times, not t x c times. The weighting: F with beta 0.5 counts a wrong inclusion as
  dearer than a miss, on the stated ground that a miss can be recovered by a later search. The ranked walk: up to
  five, ending at the first that passes.
- Condition carried: two conditions pull apart. For what a worker reads, a miss can be recovered only by a worker
  that can search again; a one-request worker cannot, so the helper's ground is broken for the unit of the record's
  group 1 and holds for a worker that loops. For which places have to change, a miss is not safe at all (the record's
  section 9, question 1; S1-11). Likeness holds where like cases exist. Not known: the precision and recall of any
  locator on this repository beyond the ranker measured in S1-31.
- Size carried: field: 432 to 146 to 57; five proposals; 30 of 36 successes from the first stage; 4 turns of 8 calls
  against 10 to 20 turns; over 60 % of a first turn spent retrieving. Kit [mine]: the locating window is read again
  2.5 to 5 times less often at 4 turns than at 10 to 20.
- Group: 4 (the funnel; a proposer that ranks); also 9 (a) and `new: locating`.
- Competes with, depends on: S1-22, S1-23 (narrowing by a model in fixed stages), S1-28, S1-30, S1-31; S1-11 and S1-12
  (every coarser analysis is a superset; each cut trades recall): the clash of aims is in list (d). S5b-9; S5b-26.
- Opened: `B\cognition-swe-grep\swe-grep.txt` lines 39, 63, 72, 76, 82, 83, 109 and 113, by search.

### S5b-26. A loop of two stages with stated thresholds; tries at one target are not independent; one setting shared so that a target's proposals fit one batch
- From: `ACC-P13` P13-1 (X-071 lines 11 to 53, 48 to 122, 338 to 351), P13-4 (lines 440 to 454, 484 to 495), P13-11
  (lines 182 to 186).
- In the field: targets are computed; recipes are proposed from the literature by likeness and run by robots; the
  products are read by models; "When synthesis recipes fail to produce a high target yield, active learning closes the
  loop by proposing improved follow-up recipes". The thresholds [opened]: "If these literature-inspired recipes fail
  to produce >50% yield for their desired targets, the A-Lab continues to experiment using" the active-learning
  algorithm, "until the target is obtained as the majority phase or all synthesis recipes available to the A-Lab are
  exhausted". Sizes: 17 days; 57 targets, each new to the lab; 36 made, 63 %; 353 experiments; 105 of the 353 recipes
  gave their target, "only 30%"; "a rate of >2 additional materials per day". One setting per target: each recipe
  would have its own, but "to maximize the efficiency with which the A-Lab operates, we chose to use one fixed
  temperature for each target ... This allowed all such precursor sets to be batched in a single furnace", the setting
  "calculated by averaging the proposed synthesis temperatures for the top five precursor sets"; four furnaces of up
  to eight samples. A fixed short hold: "many of the samples contain prominent byproducts that likely result from
  incomplete reactions. The A-Lab used a short hold time of 4h during its syntheses, which could be extended". Longer
  or repeated treatment is outside the loop. "we do not observe a clear correlation between decomposition energy and
  whether a material was successfully synthesized". [account, but for the one place]
- In the kit: the record's group 4, point 5 (rounds for a hard place) and group 7, point 3 (where a pass ends). A rule
  the kit could follow: round one is the few nearest known cases at once; a place leaves when a variant passes a
  stated threshold; only the places that failed round one go to the dearer, slower second stage; the loop ends at a
  pass or when the proposals are used up; the variants of one place share one setting where that lets them run as one
  batch.
- Law carried: the record's 1 - (1 - q)^M, set against the field's own counts [mine]: 0.30 a recipe and up to five
  first recipes would give 0.83 were the tries independent; the first stage made 30 of 57, 0.53. Tries at one target
  pass and fail together: the dependence the record names as Q9, seen in another field. The shared setting becomes the
  variants of a place on one prefix (group 4, point 1): the batch is bought by giving each variant a setting that is
  not its own best.
- Condition carried: met: places with tests have a check with a threshold. The field's passing mark is "majority", not
  "pure", and passes carry by-products; the kit's counterpart is the share of passing places that are still wrong
  (Q8's e0). Not known: q by kind of place and how alike tries fail (Q8, Q9).
- Size carried: field: 0.30 a try; 0.53 after the first stage; 0.63 after the second; 6.2 experiments a target [mine];
  32 at once. Kit: the gap between 0.83 and 0.53 is that field's; the kit's own is not known.
- Group: 4 (point 5); also 7 (point 3).
- Competes with, depends on: the record's group 4, point 3 (independence made by other prefixes), against one shared
  prefix for a batch (list d); the record's competition 4; S2-18 (rounds that stop unproductive runs); S5b-27; S5b-30.
- Opened: `P\lab-a-lab\text.txt` lines 115 to 122.

### S5b-27. A shared store of what failed attempts showed on the way: a proposal whose intermediate state is already known is not pursued
- From: `ACC-P13` P13-8 (X-071 lines 196 to 259, 236 to 242, 517 to 556), P13-9 (lines 206 to 210, 244 to 251, 547 to
  553).
- In the field: two premises: reactions "tend to occur between two phases at a time (that is, pairwise)", and
  intermediates that leave little driving force toward the target are avoided. From each run "the algorithm
  determines which pairwise reactions occurred and records them in a database that is referred to throughout all other
  experiments"; later proposals give "priority to sets of precursors containing pairs of phases that are expected to
  form the desired target, while avoiding pairs that form unwanted impurities", ranked by "a maximal thermodynamic
  driving force to form the target". A set is first run low, "to reveal which intermediate phases lead to the
  formation of each impurity", then higher [account]. Pruning [opened]: "This database allows the products of some
  recipes to be inferred, precluding their testing; a recipe that yields an observed set of intermediates (already
  present in the lab's database) need not be pursued at higher temperatures, as the remaining reaction pathway is
  already known ... This can reduce the search space of possible synthesis recipes by up to 80% when many precursor
  sets react to form the same intermediates"; "the algorithm checks whether the low-temperature ... intermediates
  obtained from a given precursor set differ from those obtained with previous (unsuccessful) recipes. If not, then no
  further experiments are proposed for that set of precursors". Sizes: 88 distinct pairwise reactions recorded; routes
  bettered for nine targets, six of them from nothing; in one case a route leaving 77 meV per atom of driving force in
  place of 8, "an approximately 70% increase in the yield" [account].
- In the kit: a ledger of what failed attempts showed on the way, shared by all places of a job. A rule the kit could
  follow: each attempt's intermediate state (the text after its first step; its first failing check) is recorded with
  its outcome; a later attempt that arrives at an equal state is stopped; new variants are drawn to avoid the recorded
  step that led to the failure.
- Law carried: if the outcome from a state depends on the state alone, an attempt that arrives at a state already
  seen adds nothing; the tries needed are bounded by the number of distinct intermediate states, not of proposals; the
  saving is 1 - (distinct states)/(proposals). The premise is the sufficiency of the record's group 8, point 1.
- Condition carried: broken in part: from one state a model does not always go the same way, so "the remaining
  reaction pathway is already known" holds for what a program does from that state (a check) and not for a model's
  continuation (the record's group 3, point 4, counts on a second try from a fresh start). Met: equality of state is
  exact for text (a hash, S5b-13). Not known: how often different variants of a place arrive at equal intermediate
  texts.
- Size carried: field: up to 80 % of the search space; 88 recorded steps from 353 experiments. Kit: none computable.
- Group: 4 (point 5); also `new: invalidation and reuse`.
- Competes with, depends on: S5b-13 (the same broken premise); the record's group 3, point 7 (a kind of fault seen
  once is written into every later look); S1-34 (stop where a redone thing comes out the same); S2-16; S2-18.
- Opened: `P\lab-a-lab\text.txt` lines 204 to 210, 244 to 249 and 547 to 554.

### S5b-28. Failures sorted by the part they implicate; those the loop cannot mend go back to where the targets came from
- From: `ACC-P13` P13-10 (X-071 lines 261 to 336, 311 to 316, 340 to 351).
- In the field: every target not made is put in a class and each class is traced to a part of the system. Four modes:
  "slow reaction kinetics, precursor volatility, amorphization and computational inaccuracy". Two categories:
  "experimental barriers (blue, 13 targets) and computational barriers (green, three targets)". The first "could be
  overcome through minor adjustments to the lab's decision-making"; the second come from "inaccuracies in the computed
  stability of the target and therefore cannot be addressed by modifications to the experimental procedures". The lab
  serves as "an experimental oracle to validate predictions" of the database that gave the targets: "the remaining
  discrepancies between current predictions and their experimental outcomes is a crucial signal". Sizes: 17 not made;
  11 of them held by slow kinetics, each with steps below 50 meV per atom; follow-ups by hand on two raise the rate to
  67 %; without the three computation-side targets, "70% (38/54 targets)". Law: none stated. [account]
- In the kit: the record's group 7, points 6 and 7 (the way out for a failed place). A rule the kit could follow: a
  place that has used its tries is classed as worker-side (another variant, a stronger tier, more time) or
  request-side (the request, the map or the plan is wrong); the second class is not tried again and goes back to what
  made the place.
- Law carried: no formula. The split says what retries can reach: they act on worker-side failures only, and the
  share of request-side failures is a floor under what any number of retries leaves undone.
- Condition carried: met: failed places carry their check results. Not known: whether the class can be told from
  those results alone (S1-26: a check that fails says where a rule is broken, not where the change belongs).
- Size carried: field: 3 of 17 failures (18 %) beyond the executor's reach, 13 within it, one set aside. Kit: not
  known.
- Group: 7 (points 6 and 7).
- Competes with, depends on: S2-30 (blame for the right party); S1-26; the record's group 3, point 7; S5b-17 (one
  number back hides the class).
- Opened: account only.

### S5b-29. Independent stations under one manager, with queues between; a fault stays in its station
- From: `ACC-P13` P13-5 (X-071 lines 93 to 102, 114 to 117, 124 to 125, 456 to 517, 625 to 628), P13-15 (X-070 lines
  208 to 216), P13-20 (lines 261 to 281, 418 to 436, 590 to 613), P13-23 (lines 211 to 212, 249 to 251, 530 to 532).
- In the field: "three integrated stations for sample preparation, heating and characterization, with robotic arms
  transferring samples and labware between them"; "The operations of the lab are controlled through an application
  programming interface, which enables on-the-fly job submission from human researchers or decision-making agents";
  results go back to the managing server. Refilling "can be performed without stopping the workflow of the lab.
  Similarly, hardware exceptions can be handled manually in the affected station without interrupting operations in
  the rest of the lab". "The average exception rate across all stations in the A-Lab is about 3.9% over 1.5 years of
  operation". Only the control computer reaches the outside network [account]. The second system keeps data and
  instructions in "distinct databases which allows for parallelized reading and writing operations. All DBs operate on
  the first-in-first-out (FIFO) principle. Consequently, new requests are queued chronologically, and they are
  processed as soon as parameters and the robotic hardware are available" [opened]; three platforms are run from one
  master ("All communications are supervised and instantiated by ChemOS from the master platform"), the devices in
  another country; "Each ChemOS session is set up for a total of 100 autonomous experiments over a time period of
  about seven hours" [opened]; its claims of "negligible" overhead for the orchestration point to a supplement that is
  not in the text [account].
- In the kit: the record's group 5 (one dispatcher; the bulkheads of D17). A rule the kit could follow: each stage has
  its own queue and its own slots; a request waits on two things, its inputs and a free slot; a failed worker or check
  is dealt with in its stage while the others go on.
- Law carried: the release rule: start when the inputs are ready and a slot is free, the oldest first. No law is given
  for the exception rate. What becomes what: station, stage (writing, checking, landing); arm, the program that moves
  a product on.
- Condition carried: met: a dispatcher that is a program. Oldest-first is against any order by worth (S2-24; the lap
  rule of the record's group 2; S5a's C11, slow pieces first); the field states it with no measured ground. Not known:
  the kit's share of incidents per start (the record's group 8, point 4).
- Size carried: field: 3.9 % exceptions, as stated, over all stations; 100 experiments in about 7 hours, 4.2 minutes
  each [mine]. Kit: not known; 3.9 % is a robot laboratory's.
- Group: 5.
- Competes with, depends on: S2-20, S2-21 (back-pressure), S2-24 (order among ready work), S2-19; the record's group
  5, points 1 and 6.
- Opened: `P\lab-chemos\text.txt` lines 208 to 216 and 430 to 436.

### S5b-30. The next trial chosen from all results so far, against a campaign fixed beforehand; a person as the measuring station
- From: `ACC-P13` P13-17 (X-070 lines 63 to 94, 268 to 281, 364 to 373, 598 to 601), P13-18 (lines 218 to 231, 377 to
  409, 523 to 530, 584 to 588), P13-19 (lines 233 to 245), P13-21 (lines 283 to 373, 462 to 477, 301 to 307, 445 to
  451), P13-22 (lines 482 to 501).
- In the field: "in combinatorial chemistry, experimental campaigns are designed prior to starting the
  experimentation process, whereas the proposed approach has campaigns that adapt at every closed-loop iteration"; the
  planner refines a model with each measurement. Against grids: "parameters evaluated from a grid are correlated,
  which might result in the omission of important features. In addition, grid search based methods require a
  substantial number of evaluations". Sizes: 25 experiments a session; in a search over five parameters 6.809 against
  a target of 7.0 by experiment 10 and 7.001 at experiment 17; in another the target "Within only nine experiments";
  100 experiments in a case of six parameters. Strategies were compared on an emulator of the experiment, a model
  fitted to its data, "averaged over 200 independent executions": the two-stage grid "is outperformed by the random
  search strategy, which can be attributed to the high-dimensional nature of the search space"; one learned planner
  "displays a comparable performance" to random; two do "significantly better". The planner's two modes show in the
  distances between the points it picks (near: use what is known; far: explore). Results are worked up while the run
  goes on. A person can be the measuring station: "A five-star rating system is used as feedback"; with four people
  rating, "we did not observe a strong preference for certain recipes ... The outcome might reflect the subjective
  nature of the objective function". Law: none stated as a formula. [account]
- In the kit: how the variants of a hard place are chosen: all at once from a fixed list, or one after another, each
  from what the earlier ones showed. A rule the kit could follow: for a place that failed its first round, the next
  variant is chosen from all results so far.
- Law carried: none as a formula. In time: choosing one after another takes M times one write and check (Q13); a
  batch of M takes one. The record's rounds (group 4, point 5) lie between. What becomes what: an experiment, a
  variant with its check result; a grid, a fixed list of approaches. No counterpart: the continuous space of settings
  on which the field's planners fit a surface; the variants of a place are not points on such a scale, so the planners
  themselves do not carry, only the trade between batch and sequence.
- Condition carried: broken: a numeric merit over a continuous space. Met: results arrive one by one and a program can
  read them. The person as judge: the loop ran and did not settle when the judges differed, a second case for the
  record's "work whose worth is judgment has no selector" (lines 603 to 605).
- Size carried: field: targets met at trial 9 and 17 of 25; the grid below random over 200 emulated runs in six
  dimensions. Kit: none computable.
- Group: 4 (points 5 and 2); also new: when the plan is made.
- Competes with, depends on: S2-17 (a deciding process apart from the running, choosing the next test from all results
  so far, under a budget); S2-18; S2-25 (a plan fixed before the run, a greedy queue, or assignment that follows what
  the run measures); the record's group 4, point 2 (M at once); S5b-26; S5b-33 (the emulator as a way of measuring).
- Opened: account only.

---

## Part 4. Width on accelerators (X-080), a planning tool (X-063), how the systems measured themselves, and the leads whose sources were opened

### S5b-31. The best width is a property of the kind of job; a dearer resource pays only above its price ratio; the supporting resource has a plateau of its own
- From: `ACC-P13` P13-24 (X-080 Table 1, lines 127 to 565, and lines 570, 581), P13-25 (lines 574 to 579, 590, 593,
  613), P13-26 (lines 570, 582, 588, 594, 609 to 615), P13-29 (lines 581, 590, 599, 615).
- In the field: six programs, each run on processors only and on 2, 4 and 8 accelerators, on two clouds and one
  on-site system. Minutes at 2, 4 and 8 on the first cloud [account, from the table read whole]: 131.99, 88.27, 41.51
  and 145.16, 97.07, 42.19 (the two germline programs); 28.4, 21.54, 28.6 and 83.7, 134.12, 144.48 (two of the somatic
  ones); 145.14, 109.23, 57.18 (the least fitted, 180.2 on processors only). "Although the two germline workflows
  scaled linearly with the number of GPUs ..., somatic callers ran faster with 4 versus 8 GPUs" for some [opened; text
  and table differ in places as printed, and the account lists where]. "results varied between variant callers on
  which numbers of GPUs were the fastest (ranging from 2 to 8); subsequently cost savings reflect a balance between
  speed and cost of a particular machine type that is not consistent between algorithms or cloud providers"; "Adding
  additional GPUs to the somatic runs resulted in minor improvements in runtimes (if any), but substantial increases
  in costs/hour" [opened]. Law: a run costs its machine's hourly price times its time; "we calculated a cost ratio
  metric by dividing the cost of the workflow by the xSpeedup" [opened] (the figure's caption words it "the ratio
  between cost per hour and fold speed-up"). Savings in the table run from 80 % to minus 747 %. The supporting
  resource: accelerator machines are fixed "with 12 CPUs/1 GPU"; on site "adding CPUs does decrease runtimes ..., but
  that reduction of runtimes plateaued after 48 CPUs" (one program at 8 accelerators) [opened]. Two unchecked guesses
  for 4 beating 8: "(1) the algorithm is hard coded to only use up to 4 GPUs, or (2) the MPI used is overloaded by
  adding additional GPUs" [opened]. The software runs on one system only, so 8 is its ceiling; on site the germline
  programs ran 8 and 15 minutes faster than on the clouds, which the authors put down to the closer coupling of
  processors and accelerators. Conditions: the somatic data are synthetic; one recorded run per configuration on the
  clouds [account].
- In the kit: workers at once (p) for each kind of place; a tier of model as the dearer machine; check slots as the
  supporting resource. A rule the kit could follow: the width for a kind of place is read from a measured curve of
  time against width on a small sample of that kind, and ends where the time stops falling; a dearer tier is used for
  a kind of place only where it cuts the work by more than its weight ratio.
- Law carried: cost(p) = rate(p) x T(p). More of the same worker never lowers tokens per job, since its speed-up is at
  most p; only a resource of another kind does, and it pays if and only if its fold is above its price ratio. [mine,
  from the table's own figures] on the first cloud the 8-accelerator machine stands at about 23 to 1 against the
  processor machine (a fold of 52.42 with 56.21 % saved, and a fold of 3.15 with 628.55 % lost, both give 23): a
  program above 23-fold saves and one below loses. What becomes what: the accelerator machine, a stronger or faster
  tier; the price ratio, the tiers' weight ratio on the meter (Q3); the fold, the factor by which the tier cuts tokens
  or time per landed place (Q7, Q8). Host processors per accelerator become check slots per writing worker, with a
  plateau (there at 6 per accelerator, 48 over 8 [mine]).
- Condition carried: met: kinds of place differ, as the six programs do. Not known: every one of the kit's curves.
  The field's own curves rest on single runs and, for the somatic programs, on synthetic data.
- Size carried: field [mine, from the table]: from 2 to 8 accelerators, four times the width, the well-fitted
  programs gain 3.2 to 3.7 (79 to 92 % of linear); one gains 2.5; one is fastest at 4 and one is slower at 4 and at 8
  than at 2. Kit: none computable.
- Group: 1 (its limits); also 6 (point 1 b).
- Competes with, depends on: S5a's C10 (this is its table whole) and C9 (try on a reduced job before widening); S5b-1;
  S5b-22; the record's group 7, point 4 (check slots sized for 1/(1 - f)); S2-5; S7-15.
- Opened: `P\parabricks-pmc10230726\text.txt` lines 570, 579, 582 and 590.

### S5b-32. A backward search that stops at a fixed set of things that count as done: a first answer early, the full search later; its score is not a measure of quality
- From: `ACC-P13` P13-32 (X-063 lines 15 to 19, 94 to 111, 58 to 65), P13-34 (lines 63 to 68, 120 to 136, 166 to 172,
  197 to 208), P13-37 (lines 138 to 149), P13-38 (lines 161 to 170, 275 to 277), P13-39 (lines 197 to 237, 287 to
  288).
- In the field: "a Monte Carlo tree search that recursively breaks down a molecule to purchasable precursors ...
  guided by an artificial neural network policy that suggests possible precursors by utilizing a library of known
  reaction templates". A node is "a set of molecules that can or cannot be broken down further"; a leaf is chosen
  "using upper confidence bound statistics" and expanded from the ranked proposals, "until a terminal state has been
  reached, i.e., a precursor that is purchasable has been found, or the tree has reached a maximum depth"; then the
  score goes back up to the root. It ends "after a fixed number of iterations or a time-limit". Unlike its forerunner
  (S5a's B1) it has no fast filter and one proposer for both phases. The stop set is an abstraction: "a list of
  purchasable compounds, but could also be an abstract collection based on some rules"; it is held in memory, in a
  database, or as a rule. What bounds the result: "route finding capability depends on the stock"; "The other factor
  ... is the template library"; and how hard the target is [account]. One search is serial: "We have not attempted to
  parallelize the code, as the serial execution time is sufficient for our purposes ... For the prediction of multiple
  compounds at the same time, the code can of course be embarrassingly parallelized"; the dear calls are the network
  and the resolving of a template [opened]. The score "reflects the fraction of solved precursors and the number of
  reactions"; it "was designed to support the tree search and is rather indiscriminate with regard to the quality of
  the route" [account]. Sizes: "a solution in less than 10 s and ... a complete search in less than 1 min"; over 100
  targets a first solution after 7.1 s on average and the whole search after 38.7 s [opened; the table's second column
  is shifted in the plain copy]; a stop set of 17,422,831 items; 55 of 100 solved; one more supplier's items gave
  "routes for an additional 10 compounds"; a solved route scores "close to 1.0", an unsolved one "typically less than
  0.8" [account].
- In the kit: planning a job backwards, from the request down to pieces that count as done: places one request can be
  trusted to write, or that a program can make. A rule the kit could follow: the search for a plan gives its first
  whole plan as soon as it has one and goes on only while budget is left; "counts as done" is a set fixed before the
  search and asked through one question; one job's planning runs serially and the planning of many jobs or areas side
  by side; the search's own score orders nodes and is not used as a check of the plan.
- Law carried: the stop set is the terminal test; the budget is in iterations or time; the choice of leaf is by an
  upper confidence rule (no formula is in the text). The first answer comes at 7.1 of 38.7 s, 18 % of the search
  [mine]. A larger stop set raises the share solved (10 more of 100); in the kit the stop set grows with what one
  request can be trusted to write (Q8 by kind of place) and with what programs can make.
- Condition carried: met only after Q8 is measured: before that, which kinds of place count as done is a guess.
  Broken: the field's steps come from a library of known steps; the ways of cutting a coding job are not such a list
  (S1-24's rule table is the nearest thing). The field's limit on its score carries whole.
- Size carried: field: as above. Kit: none computable.
- Group: 4 (a search made small by a proposer that ranks); also 6 (what counts as done is fixed before the search).
- Competes with, depends on: S5a's B1 to B3 (the search with a filter and a look ahead, which this tool leaves out);
  S1-7 (parallelism at the outermost independent level); S1-42; S2-41 (a plan made by levels); the record's
  competition 11 (who draws the borders); S5b-25; S5b-33 (the two tools' overlap).
- Opened: `P\plan-aizynthfinder\text.txt` lines 138 to 149 and 251 to 281.

### S5b-33. How these systems measured their own gain, and what each measurement cannot show
- From: `ACC-P12` P12-13 (X-068 lines 375 to 377, 513 to 515, 634 to 644, 461 to 466); `ACC-P13` P13-12 (X-071 lines
  51 to 53, 471 to 475, 558 to 584), P13-27 (X-080 lines 126, 587 to 588, 604 to 611), P13-28 (lines 606, 615), P13-31
  (lines 119 to 123), P13-40 (X-063 lines 182 to 263, 283 to 285, 251 to 281).
- In the field: (a) Items the system cannot have seen: test questions that "have not been previously released"; "We
  used splits that were impossible to have been scraped in training data. One reason we took this precaution is that
  websites have re-hosted the LitQA2 benchmark without the canary string"; the laboratory's targets were "not present
  in the training data for the algorithms it uses", though earlier reports of nearby compositions existed and "were
  not included". (b) The baseline: a workflow "exactly matching the workflows used by" the fast version, each tool at
  its own thread setting: some on all processors, two "with single threading", one of them because "of version
  conflicts"; the folds of those two are against one thread. The thesis of part 1 adds up the fastest old tool for
  each stage (S5b-1). (c) Runs: "After initial algorithmic exploration we recorded the time of our final workflow run.
  We observed very minor variation"; on site "at least three iterations of each run ... and present the time of the
  final run". (d) Agreement of the fast program with the original is taken from earlier studies ("~ 99.5%"); the
  study itself measures time and cost. (e) Two tools side by side on 100 items: "not necessarily a representative
  part"; "an illustration of the capacity of the software rather than a go-to benchmarking set"; one tool ran on a
  local machine and the other on a public server; the quality of a route "is in our opinion ... an ill-defined
  metric"; "The only fair way to find out is to synthesize the compounds" [account]. Its counts: 55 and 62 solved; 47
  by both, 8 and 15 by one alone, 30 by neither [account]; 38.7 s against 151.0 s for a search and 7.1 s against
  14.3 s to a first solution [opened]. (f) Limits the authors name: "The comparisons are not exactly matched between
  humans and other previous reported results"; on one benchmark the agents with tools did not better the plain model.
  (g) An emulator of the experiment for comparing strategies over 200 runs (S5b-30); an outside review that does not
  feed decisions (S5b-21).
- In the kit: the comparison of the kit's versions with one another and with the plain tool (his words of 10 December
  ask for v1, v2, v3 and the final design side by side; this repository judges by seven measures). A rule the kit
  could follow: the jobs of a comparison are ones no part of the kit was tuned on; the baseline is the plain tool at
  its own best setting on the same jobs; each figure says how many runs it rests on; rightness is measured by the same
  checks on both sides.
- Law carried: fold = the baseline's time over the new time; value = cost over fold (S5b-31). Two unlike tools on the
  same items: together 70 of 100 against 55 and 62 alone; were their successes independent, 34 would be solved by
  both, and 47 were [mine]. Success goes with how hard the item is, so a comparison on few items measures the items
  for a large part.
- Condition carried: met: this repository can hold repositories out (CLAUDE.md rule 9 asks it for a model). Broken:
  run-to-run variation is not "very minor" for work done by a model, so one run carries less than in the field. Not
  known: the spread of the kit's own runs on one job.
- Size carried: field: 100 items; one to three runs per configuration; 200 emulated runs; agreement of about 99.5 %,
  quoted from elsewhere. Kit: none.
- Group: new: measuring the result.
- Competes with, depends on: S7-15 and S7-17 (S7's group of the same name); S1-20 (the impact sets and their
  measures); S2-15 (tests made from checked runs); S2-26.
- Opened: `P\plan-aizynthfinder\text.txt` lines 251 to 281.

### S5b-34. Many agents on one code base for weeks: the forms that failed, the form kept, and what joined the pieces
- From: the leads `ACC-P12` P12-48 and P12-49, from their sources opened here: `B\cursor-scaling\scaling-agents.txt`
  (144 lines; lines 56 to 122), `B\cursor-selfdriving\self-driving-codebases.txt` (266 lines; lines 60 to 166),
  `B\cursor-swarm-econ\agent-swarm-model-economics.txt` (240 lines; lines 50 to 214). Opened by search at those lines;
  the texts were not read whole. They are a vendor's account of its own system, with no repeated runs.
- In the field: [opened] equal agents with a shared file and locks: "Agents would hold locks for too long, or forget
  to release them entirely. Even when locking worked correctly, it became a bottleneck. Twenty agents would slow down
  to the effective throughput of two or three" (the second text: "the throughput of 1-3"); agents "could fail while
  holding locks". Optimistic control, where "writes would fail if the state had changed since they last read it",
  "was simpler and more robust, but there were still deeper problems": "With no hierarchy, agents became risk-averse.
  They avoided difficult tasks and made small, safe changes instead." A planner, an executor and workers in a fixed
  line were "bottlenecked by the slowest worker. It was too rigid." The form kept: planners that "continuously explore
  the codebase and create tasks" and "can spawn sub-planners"; workers that "don't coordinate with other workers",
  work "on their own copy of the repo" and write "a single handoff" to the planner that asked, which "continues to
  receive updates". An integrator role "created more bottlenecks than it solved". "When we required 100% correctness
  before every single commit, it caused major serialization ... Many agents would pile on and trample each other
  trying to fix the same issue"; with slack, "The error rate remains small and constant, perhaps rarely completely
  clean but steady". The later text: "a planner never implements, so its context never fills with low-level detail,
  and a worker never plans"; "The problem is two pictures of reality, and merge tooling can't fix a disagreement.
  Instead, we have agents record decisions in shared design docs. Code that depends on a decision carries a
  compile-checked reference back to its doc"; "a neutral third-party agent intervenes on merge conflicts"; reviewers
  given "the worker's full transcript, or only its output, or nothing but the codebase", and on other models; a guide
  folder "whose index.md is automatically injected into every agent at start", its "only constraint is a line budget".
  Sizes: "Hundreds of workers run concurrently, pushing to the same branch with minimal conflicts"; "~1,000 commits
  per hour across 10M tool calls over a period of one week"; the older swarm "accumulated more than 70,000 conflicts
  before we paused it, accelerating rather than stabilizing, while the new run logged fewer than a thousand over its
  full four hours"; 54 packages against nine. Not solved: planners are not yet woken when their tasks end; "Agents
  occasionally run for far too long. We still need periodic fresh starts".
- In the kit: the record's group 10, which rests on four preprints; this is a source of another kind: practice at
  hundreds of writers, not measured in the papers' sense. A rule the kit could follow: a worker has one task, its own
  copy and no talk with other workers, and gives one report to what asked; a decision several pieces lean on is a
  recorded text that the pieces point at through a reference a program checks; nothing that every piece passes one at
  a time stands in the line (no lock file, no integrator, no gate of full correctness before each landing).
- Law carried: no formula. As cases: a lock shared by 20 gave the throughput of 1 to 3, 5 to 15 % [mine]; a gate of
  full correctness made the work serial; decisions recorded with checked references went with conflicts under 1,000
  in four hours where the older system had passed 70,000: two systems on one task, not a controlled pair.
- Condition carried: against the kit's side in two places. The field accepts "a steady low error rate" inside the run
  and a clean-up at the end; the record's group 3 computes a needed accuracy per place from the job's size. And its
  agents own a whole new code base, where the kit works in a user's repository. Met: workers that propose on a copy;
  one hand-back. Not known: whether the checked reference needs a compiled, typed language (the source's case is one).
- Size carried: as above. Kit: none computable.
- Group: 10.
- Competes with, depends on: the record's group 10, point 1 (every remedy measured to work acts before the write): a
  recorded decision with checked references is of that kind. The record's group 1, point 3; its group 3, point 1,
  against slack (list d). S1-43, S1-45, S2-39, S7-25 (versions in place of locks); S5b-11; S5b-37. S3a carries the
  papers of this field.
- Opened: the three files at the lines named, by search.

### S5b-35. Sixteen sessions with no coordinator: a file as the lock, a sampled test run that differs by worker, a known-good reference that gives each worker a different failure
- From: the lead `ACC-P12` P12-50, from its source opened here: `B\anth-c-compiler\building-c-compiler.txt` (143
  lines; lines 40, 76 to 83, 99 to 104, 115), by search. One engineer's account of one project.
- In the field: [opened] "Claude takes a "lock" on a task by writing a text file to current_tasks/ ... If two agents
  try to claim the same task, git's synchronization forces the second agent to pick a different one"; each "works on
  the task, then pulls from upstream, merges changes from other agents, pushes its changes, and removes the lock.
  Merge conflicts are frequent"; there is no coordinating agent, each "picks up the "next most obvious" problem".
  Tests: the model "can't tell time and, left alone, will happily spend hours running tests instead of making
  progress"; a default option "runs a 1% or 10% random sample. This subsample is deterministic per-agent but random
  across VMs, so Claude still covers all files". The limit: "Unlike a test suite with hundreds of independent tests,
  compiling the Linux kernel is one giant task. Every agent would hit the same bug, fix that bug, and then overwrite
  each other's changes. Having 16 agents running didn't help because each was stuck solving the same task." The cure:
  an existing compiler "as an online known-good compiler oracle": most files are compiled by it and the rest by the
  new compiler; "If the kernel worked, then the problem wasn't in Claude's subset of the files. If it broke, then it
  could further refine by re-compiling some of these files with GCC"; this let each agent work on a failure of its
  own. Sizes: 16 agents; "nearly 2,000 Claude Code sessions across two weeks"; "2 billion input tokens and ... 140
  million output tokens, a total cost just under $20,000"; a result of 100,000 lines.
- In the kit: the record's group 1 (independence is made, not found) and group 10. A rule the kit could follow: work
  is as wide as the number of checks that fail independently; where one check covers the whole, a reference known to
  be good is used to cut the whole into parts that fail separately; each worker runs a fixed sample of the checks
  that is its own, and the samples together cover all.
- Law carried: the oracle is a search by substitution: put the known-good version in for a subset; a pass clears that
  subset; halving finds one fault among n parts in about log2 n builds [mine]. The sample: each worker runs a share f
  of the checks; with w workers a given check is run by at least one with chance 1 - (1 - f)^w [mine].
- Condition carried: met where a known-good reference exists: the base text before the job is one, and a job's
  changes can be put back place by place, which is the swap of kept variants of the record's group 4, point 6. Broken
  where the new behaviour has no reference. A lock by file served 16 here and failed at 20 equal agents in S5b-34;
  the grain differs (a task held for a whole session against a shared file touched often), and neither text measures
  that difference.
- Size carried: field [mine, from the totals]: 14 input tokens to one output token; about 1 M input and 70 K output
  tokens a session; about 20,000 input and 1,400 output tokens per line kept. For the sample: 16 workers at 10 %
  cover a given check with chance 0.81, at 1 % with 0.15. These are the only token totals for a coding job in this
  group's accounts, and they are another system's on a new code base.
- Group: 10; also 1.
- Competes with, depends on: S1-46 (a failing test rerun against each change to name the culprit); S1-19 (slices
  narrow the search for a fault); the record's competition 6; S5b-8; S5b-34.
- Opened: the file at the lines named, by search.

### S5b-36. A lead that starts helpers in batches and waits for each batch; the tokens spent as the main factor of the result
- From: the leads `ACC-P12` P12-51 and P12-53, from their sources opened here:
  `B\anth-research-system\multi-agent-research-system.txt` (113 lines; lines 37 to 90) and
  `B\codex-subagents\subagents.txt` (1,940 lines; lines 1425, 1479, 1502, 1522 to 1528), by search. Vendors' accounts.
- In the field: [opened] a research feature on read-only search tasks: "Subagents facilitate compression by operating
  in parallel with their own context windows, exploring different aspects of the question simultaneously before
  condensing the most important tokens for the lead research agent". "Multi-agent systems work mainly because they
  help spend enough tokens to solve the problem ... three factors explained 95% of the performance variance in the
  BrowseComp evaluation ... token usage by itself explains 80% of the variance". "agents typically use about 4× more
  tokens than chat interactions, and multi-agent systems use about 15× more tokens than chats". A lead on a stronger
  model with helpers on a weaker one "outperformed single-agent Claude Opus 4 by 90.2% on our internal research eval".
  The effort is set by rules in the prompt: "Simple fact-finding requires just 1 agent with 3-10 tool calls, direct
  comparisons might need 2-4 subagents with 10-15 calls each, and complex research might use more than 10 subagents".
  "the lead agent spins up 3-5 subagents in parallel rather than serially; (2) the subagents use 3+ tools in parallel.
  These changes cut research time by up to 90%". The limit: "our lead agents execute subagents synchronously, waiting
  for each set of subagents to complete before proceeding ... the lead agent can't steer subagents, subagents can't
  coordinate, and the entire system can be blocked while waiting for a single" helper. A second vendor's pages on
  helpers: such workflows "consume more tokens than comparable single-agent runs"; parallel writes bring "conflicts
  and increase coordination overhead"; a helper "inherits the parent agent's model and reasoning effort".
- In the kit: the record's R1 to R3 (width is a rate of tokens). A rule the kit could follow: the number of helpers
  for a job is set by a stated rule from the job's size, not left to the lead; what a helper gives back to the lead is
  condensed.
- Law carried: in tokens a system of helpers at about 15 against one agent's 4 is about 3.75 times the tokens for one
  question [mine]; by R2 that is 3.75 times fewer jobs a window, unless the result could not be had otherwise. A batch
  of k helpers ends with its slowest (S5b-16).
- Condition carried: the field's tasks are read-only and broad ("pursuing multiple independent directions"); for
  writing the second vendor names conflicts. The 80 % is variance explained on one search benchmark: it says tokens go
  with success there, not that more tokens on a coding place raise its pass share. Not known: the same break-down for
  coding jobs.
- Size carried: field: 4 and 15 times; 80 % and 95 %; 90.2 %; up to 90 % of the time; 3 to 5 helpers. Kit: by R3 the
  window carries about four one-request workers sustained (the record, lines 316 to 319); a price of 3.75 times the
  tokens for width runs the other way from the record's one-request worker, whose aim is fewer tokens a job.
- Group: 1 (width for independent reading); also 6 (what a job costs in tokens).
- Competes with, depends on: the record's R1 to R3 and its group 6, point 2 (a target per job); S5b-3 (a hand-over
  through a window); S5b-16 (the barrier); S2-8; S2-9 (a model step as an ordinary task of the graph).
- Opened: the two files at the lines named, by search.

### S5b-37. Actions carry decisions nobody stated; two workers given the same task text still decide differently
- From: the lead `ACC-P12` P12-52, from its source opened here: `B\cognition-dont-build\dont-build-multi-agents.txt`
  (121 lines; lines 32 to 37 and 62 to 67), by search. A vendor's essay with no measurement.
- In the field: [opened] "Principle 1: Share context, and share full agent traces, not just individual messages";
  "The actions subagent 1 took and the actions subagent 2 took were based on conflicting assumptions not prescribed
  upfront"; among its principles, "Actions carry implicit decisions". (The lead adds that copying the original task to
  each helper does not mend it, and that the alternative offered is one agent in a line with a second model
  compressing its history; those lines were not opened.) Law: none. Sizes: none.
- In the kit: the record's group 8, point 1: the slow things that hold across many places ("a naming, a convention, an
  approach once taken"), v2's failure mode A2. A rule the kit could follow: a decision that more than one place leans
  on is taken once, before those places are written, and stands as text in their shared prefix.
- Law carried: none. The essay's own remedy, every worker seeing every other's whole trace, is the reverse of the
  record's one-request worker; in the kit's quantities k workers each reading k traces is k squared reads (R1) [mine].
- Condition carried: the essay's case is parts of one whole written at the same time; it does not speak of places
  whose reaches do not meet (group 1). Not known: how many of a job's decisions are of the shared kind.
- Size carried: none.
- Group: 8 (what the record has to hold at the borders); also 10.
- Competes with, depends on: the record's group 10, point 2 (talk between running workers does not carry): whole
  traces are more than talk and are not what those papers measured. S5b-34's recorded decisions with checked
  references, a third way beside traces and messages. S5b-4; the margins as fixed text of the record's group 1.
- Opened: the file at lines 32 to 37 and 62 to 67, by search.

### S5b-38. The platform's own fan-out: results kept outside the window, a held start so that helpers read one cached prefix, a restart that keeps what was changed; a shared task list claimed by file lock
- From: the leads `ACC-P12` P12-45, P12-47 and P12-94, from their sources opened here: `B\cc-docs\workflows.md` (515
  lines; lines 25, 340, 354, 365 to 368, 427 to 433), `B\cc-docs\agent-teams.md` (525 lines; lines 60, 208 to 217),
  `B\cc-docs\prompt-caching.md` (384 lines; lines 17, 29, 101, 114), by search. No account of this round reads these
  three pages (searched by file name); S4b carries `sub-agents.md` and `costs.md`. The vendor's documentation: read,
  not exercised.
- In the field: [opened] workflows: "The workflow runtime executes the script in an isolated environment, separate
  from your conversation. Intermediate results stay in script variables instead of landing in Claude's context."
  "When a fan-out starts several matching agents at once, Claude Code holds all but the first until the first agent's
  response begins, then releases the held agents together so their first requests read the shared prefix instead of
  each processing it uncached. Claude Code caps the hold at [a setting] milliseconds, `5000` by default." Limits: "Up
  to 16 concurrent agents by default, fewer when Claude Code has fewer CPUs available ... set ... to a value from 1 to
  256"; "Up to 4,096 items in a single `parallel()` or `pipeline()` call"; "1,000 agents total per run". A stalled
  agent "starts over from the same prompt"; "The new attempt starts without the stalled attempt's transcript. Files
  the stalled attempt already changed stay changed, and the tokens it spent stay in the run's total"; a message reads
  "agent stalled on all 6 attempts". Agent teams: "Tasks have three states: pending, in progress, and completed. A
  task can also depend on other tasks and shows as blocked"; "after finishing a task, a teammate picks up the next
  unassigned, unblocked task on its own"; "Task claiming uses file locking to prevent race conditions"; teammates are
  not started in non-interactive sessions. The cache: "The API caches by matching the start of each request, called
  the prefix ... The match is exact, so a change anywhere in the prefix recomputes everything after it. There is no
  per-file or per-segment caching"; "A change to the system prompt invalidates everything"; tool definitions "sit in
  the system prompt layer"; on one model, before one version, a change of effort also invalidated the cache. Not among
  the lines opened, and so left as the lead has them: replay "by prompt text and start order"; "5-6 tasks per
  teammate"; "about 7 times the tokens"; what makes two helpers "matching".
- In the kit: Q1, Q4 and Q5 of the record's table. A rule the kit could follow: the helpers of one fan-out are made
  to match so that the platform's hold applies, and a script outside the conversation keeps the intermediate results.
- Law carried: the hold is the platform's own statement that a request reads a prefix another request wrote once the
  first's response has begun. That is the record's Q5 ("assumed yes"; "the switch hangs on it"), here stated by the
  documentation for workflow agents and still not exercised. The hold's price: up to 5 s on the start of all but the
  first. Width: 16 by default, 1 to 256 by a setting (the record's Q1 has these). A stalled restart pays its tokens
  twice and leaves its file changes in place: where helpers write files themselves, a restart is not a clean second
  try.
- Condition carried: the exact match (line 17) is the record's group 6 condition. Not known: whether the hold applies
  to helpers started otherwise than by a workflow script; how the tokens of a held start weigh (Q3); what "matching"
  requires.
- Size carried: 5,000 ms; 16 (1 to 256); 4,096 items a call; 1,000 agents a run; 6 attempts.
- Group: 6 (point 1 a: text already paid for); also 2 (starts prepared).
- Competes with, depends on: the record's section 6, item 2 (v2's test step 1), which this sharpens: the mechanism is
  documented for one way of starting helpers. S5b-5; S5b-23; S5b-34 and S5b-35 (a file as the lock: it failed at 20
  equal agents and served at 16 with whole tasks); S4a's and S4b's blocks on the platform.
- Opened: the three files at the lines named, by search.

---

## Part 5. The five lists

### (a) Entries not carried, grouped, each group with its reason

64 entries. The lead files' lists of "Others" and "Not found" are not entries of the account and nothing is taken
from them.

1. **Computations of the field whose law has no quantity to stand on in the kit (3).** P08-14 (a realignment is
   accepted only above a log-odds threshold of 5.0 against the reference: the law is a ratio of likelihoods built from
   base qualities, and the kit has no graded likelihood for a variant; only the shape "the winner has to beat no
   change by a margin" is left, and a shape is not carried). P08-15 (among duplicates the best-scored is kept; the
   score is a sum of base qualities). P08-21 (likelihoods kept as logarithms and sorted before they are summed: the
   numerical care of a long product).
2. **How the system's own code and project are kept; no mechanism of organising work at width (6).** P08-48 (data
   migrated across versions, each migration tested), P08-49 (review and a test suite on every commit), P08-50 (design
   proposals argued in a kept record), P13-36 (two user interfaces, a batch command line and a notebook), P13-41 (the
   code measured by statement counts, branching complexity and Halstead effort: the text joins none of these to
   faults or to time), P13-42 (tests on every commit; the release rhythm). Their figures are in list (b).
3. **Leads whose source is not on disk (28).** Not opened, and so by the brief not carried; nothing was fetched.
   From the lead file P1: P12-31, P12-37, P12-38, P12-39, P12-40, P12-44. From P2: P12-58, P12-59. From P3: P12-61
   (the folder `kit-arch-2026-12-01\A\nextflow-docs` holds three design records, not the page on arrays), P12-71.
   From S1: P12-74, P12-75, P12-78, P12-79 (only model cards are on disk), P12-80 (no primary source exists; the lead
   itself says so), P12-82, P12-83. From S2: P12-84, P12-85, P12-86, P12-87, P12-88, P12-89, P12-90, P12-91 (one
   sentence on effort and the cache was met in another page and is in S5b-38), P12-92, P12-95, P12-96.
4. **Leads whose source is on disk and is read whole in another account of this round (26).** The reading is carried
   by that account's session; the lead is a summary of an abstract or a page and holds nothing the reading lacks.
   Session S3a (`ACC-O3-agents`, `ACC-P46-agents`, `ACC-P48-agents`, the old `FIELD-KIT-agents.md`): P12-32, P12-33,
   P12-34, P12-35, P12-36, P12-41, P12-42, P12-43, P12-56, P12-57, P12-81, P12-97 (of its five sources the one on disk
   is the second of these). Session S4b (`ACC-O7c-agents`): P12-46. Session S2, done, in its blocks on clustering
   (S2-4), the second copy of a slow task (S2-11), the placeholder (S2-12), state set up once (S2-10), the nested
   scheduler (S2-19), the pool's size (S2-22), reuse by a key made from content (S2-28), work placed where its inputs
   are (S2-29) and the lost worker's task (S2-34): P12-60, P12-62, P12-63, P12-64, P12-65, P12-66, P12-67, P12-68,
   P12-69, P12-70, P12-72. Session S1, done, in S1-23, S1-28 and S1-49: P12-76, P12-77.
5. **A lead whose source is on disk, is read by no account, and was not read here (1).** P12-55: the file
   `kit-arch-2026-12-01\B\agent-orchestrator\architecture.md` has 1,451 lines; a search opened eight of them and did
   not meet the lead's statements (failed checks and review comments sent back to the worker that owns the branch).

### (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| one genome through the standard pipeline on one node | about 120 h; the four middle stages over 110 h | X-074 lines 156 to 158, 373 to 375 |
| one genome's data at 60-fold coverage | about 1.4 billion reads, about 600 GB raw, 225 GB compressed | X-074 lines 331 to 337 |
| the same sample in three stores | 234 GB, 112 GB, 185 GB; a smaller one 14.5, 3.6, 11.4 GB | X-074 lines 1867 to 1881 |
| machine prices in the thesis | 6.20 dollars an hour (32 processors, 244 GB); 0.70 (8 processors, 61 GB) | X-074 lines 1805 to 1810 [opened] |
| the workflow engine's rate on one workstation | "roughly 35 000 processes per hour" | X-088 lines 992 to 998 [opened] |
| a runner taken as lost | after two heartbeats missed in a row; the interval is not given | X-088 lines 787 to 788 |
| a stored table of all paths | 226 million rows, 200 GB, at one million nodes | X-088 lines 839 to 841 [opened] |
| a document per entry against a row per fact | 25 times smaller; 1.5 times smaller than the raw files; one query 75 times faster in all, 6.5 in the database | X-088 lines 873 to 886 [opened] |
| the database of that benchmark | 7,318,371 nodes | X-088 lines 853 to 855 |
| the project's own upkeep | 42 migrations per back end; over 1,000 tests on each commit; 47 plugin packages, over 90 codes, about 80 workflows | X-088 lines 653 to 654, 627 to 628, 685 to 687 |
| prices used for two models | 3 and 15 dollars a million input and output tokens; 0.03; a run 0.07 against 0.00066; a person 4 to 12 dollars a question | X-068 lines 588 to 590, 628 to 631 |
| step caps of the agent framework | 10 steps; 18 in one environment | X-068 lines 465 to 466 |
| the worth of outcomes in two environments | right 1, wrong -1, unsure 0.1 | X-068 lines 1219 to 1223 [opened] |
| sizes of its task sets | 7,473 and 1,319; 112,779 with 7,405 for evaluation; 248 (49 held out); 500 and 150; 40 | X-068 lines 315 to 416 |
| the robot laboratory's run | 17 days; 57 targets; 36 made; 353 experiments; 105 recipes gave their target | X-071 lines 15 to 16, 121 to 123, 340, 153 to 154 |
| its exception rate | "about 3.9% over 1.5 years of operation" | X-071 lines 515 to 516 |
| its capacity | four furnaces of up to eight samples; a 4 h hold; an 8-minute scan | X-071 lines 486 to 488, 185, 509 |
| its reading ensemble | 100 networks, half of the connections dropped | X-071 lines 527 to 532 [opened] |
| its knowledge base and store | 33,343 procedures from 24,304 publications; 88 pairwise reactions recorded | X-071 lines 496 to 497, 206 to 208 |
| the laboratory software's sessions | 100 experiments in about seven hours; 25 a session in two cases; 200 emulated runs for a comparison | X-070 lines 433 to 435, 293 to 294, 493 |
| accelerator machines, hourly, as printed | 32.8 dollars for one 8-accelerator type; 12.24 (4) to 24.5 (8) for another; on the second cloud 7.4 (2) to 29.4 (8); processor machines 1.36 and 1.75 | X-080 line 579 [opened] |
| host processors per accelerator | 12, fixed on the clouds; the gain ends after 48 at 8 accelerators (one program) | X-080 line 582 [opened] |
| the ceiling of that software | one system, 8 accelerators | X-080 line 615 |
| agreement of the fast programs with the originals | about 99.5 %, from earlier studies | X-080 line 121 |
| the planning tool | a stop set of 17,422,831 items; 7.1 s to a first solution, 38.7 s for a search; 55 of 100 solved | X-063 lines 166 to 172, 263 to 264 |
| its code, against the other tool's | 1,095 core statements (2,336); complexity 2.2 (3.4); Halstead effort 22.0 (116.8); over 85 % covered by tests | X-063 lines 256 to 259 [opened], 151 |
| the platform's workflow fan-out (documentation, not exercised) | a hold of 5,000 ms; 16 agents at once (1 to 256); 4,096 items a call; 1,000 agents a run; 6 attempts on a stall | `B\cc-docs\workflows.md` lines 354, 365 to 368, 433 [opened] |
| the platform's cache | the match is exact; "There is no per-file or per-segment caching" | `B\cc-docs\prompt-caching.md` line 17 [opened] |
| another vendor's helper defaults | 30 turns; 10 minutes | `B\gemini-subagents\subagents.md` lines 371 to 372 [opened] |
| tokens of a helper system, a vendor's figure | about 4 times a chat for one agent, about 15 times for a system of helpers | `B\anth-research-system\multi-agent-research-system.txt` line 47 [opened] |
| one coding project by 16 sessions | nearly 2,000 sessions; 2 billion input and 140 million output tokens; 100,000 lines | `B\anth-c-compiler\building-c-compiler.txt` lines 40, 115 [opened] |
| a swarm on one code base | about 1,000 commits an hour at the peak; 10 million tool calls in a week; over 70,000 conflicts in one system, under 1,000 in four hours in its successor | `B\cursor-selfdriving\self-driving-codebases.txt` line 158; `B\cursor-swarm-econ\agent-swarm-model-economics.txt` line 182 [opened] |
| a retrieval helper | at most 4 turns of up to 8 calls; served at over 2,800 and over 650 tokens a second | `B\cognition-swe-grep\swe-grep.txt` lines 76, 82 [opened] |

### (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

| # | its lines | what it says | what these accounts add | block |
|---|---|---|---|---|
| 1 | 277 to 281 | a job with too few pieces balances badly; a two-minute job spent 75 % of its time being scheduled | a second measured case: the shortest stage takes 0m43 at 32 nodes and 1m20 at 128; the whole reaches 76 % of linear from 32 to 128 | S5b-1 |
| 2 | 1161 to 1167 | a shared header spread over every record "at negligible cost", reversed four years on | the condition of "negligible" is named in the 2015 thesis: the store's encoding of repeats; the failure in memory is foreseen there | S5b-5 |
| 3 | 1168 to 1169 | rules of order nobody writes down caused errors found only by rebuilding | its size (5,000 of 180 billion bases), a second stage with corner cases, and two wordings of the cause | S5b-4 |
| 4 | 207, 1315 to 1316 | whether a request reads a prefix another wrote: "assumed yes", read and not exercised | the platform's page states the mechanism for workflow agents: all but the first are held until the first's response begins, at most 5,000 ms. Still not exercised | S5b-38 |
| 5 | 203 | 16 workflow agents by default, settable 1 to 256 | the same at the page's line 365; fewer on fewer processors; 4,096 items a call; 1,000 agents a run | S5b-38 |
| 6 | 725 to 729, 760 | a stronger model can do a weaker one's work and not the reverse ("assumed, not shown") | narrowed: with selection a weaker, trained model did the stronger one's single-attempt work on one kind of task at about a hundredth of the price and could not on another; and a dearer resource pays only above its price ratio | S5b-22, S5b-31 |
| 7 | 563 to 570 | M from the pass share (9, 4, 2); independence is the real requirement and is not known | a measured case in another field: 0.30 a try and up to five tries gave 0.53, not 0.83; two unlike tools both solved 47 items where independence gives 34 | S5b-26, S5b-33 |
| 8 | 571 to 573 | with no check there is only agreement among variants | its sizes: about 20 points, most by four samples, a ceiling of 0.89 to 0.90 out to 945 samples; it needs bins | S5b-20 |
| 9 | 580 to 582, 546 to 549 | two allocation laws (least weighted failure; the square root of frequency) | a third for the same place: attempts in proportion to one less the pass share | S5b-24 |
| 10 | 790 to 791, 820 to 821 | a worker hands back what it does not do right; whether a model can tell is not known | a stated worth for "unsure" (0.1 against plus and minus 1) puts the line at a 0.55 chance of being right; there it was learned by training | S5b-19 |
| 11 | 853 to 859, 868 to 869 | the record has to be sufficient; its facts come from programs | sufficiency by the order of writing (the record first, the run made from it), with the field's own limit; makers kept apart from orchestrators, with cardinalities a program can check | S5b-10, S5b-11 |
| 12 | 741 to 742, 1222 to 1223 | a place equal to one already done is copied | the key takes in the inputs' keys; and the premise ("we already know what the outputs are going to be") fails for a model, so reuse stands for passed results only | S5b-13, S5b-27 |
| 13 | 1230 to 1233 | "waiting is by event" | under polling one internal step moves per interval; three times on 400 chains of three; the same system polled in 2015 | S5b-15 |
| 14 | 645 to 649 | the kit needs well under ten decisions a second | one event-driven engine on a workstation ends about ten processes a second | S5b-15 |
| 15 | 992 to 1003 | every remedy measured to work acts before the write; the sources are preprints with two to eight writers | accounts from practice at 16 and at hundreds of writers, unmeasured in the papers' sense: a lock shared by 20 gave the throughput of 1 to 3; a gate of full correctness made the work serial; decisions recorded with checked references; a known-good reference to spread failures. One of them accepts a steady low error rate inside the run, against lines 464 to 465 | S5b-34, S5b-35 |
| 16 | 230 to 238, 316 to 319 | width is a rate of tokens | a vendor's own figures: a system of helpers at about 15 times a chat's tokens against 4 for one agent; tokens explain 80 % of the variance on one search benchmark | S5b-36 |
| 17 | 603 to 605 | work whose worth is judgment has no selector | a second case: a loop with four people rating did not settle | S5b-30 |
| 18 | 1181 to 1183 | several programs ran fastest on 4 of 8 accelerators; try on a reduced dataset first | the table whole: the best width runs from 2 to 8 by program; one program is slower at 4 and 8 than at 2 | S5b-31 |
| 19 | 542 to 545 | proposers of unlike kinds have unlike strengths | two unlike tools together solve 70 of 100 against 55 and 62 alone | S5b-33 |
| 20 | 889 to 890 | "read only what the computation needs" | its sizes: leaving out 60 % of the bytes gave 1.7, filtering half the items gave 1.3 | S5b-9 |

### (d) New places where two mechanisms compete

Each: the place; the mechanisms with where each holds; what would settle it. Nothing is decided here.

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | what a worker is given | everything that may matter: an over-report is safe and a miss is not (S1-11; the record's section 9, question 1) | chosen for precision: a wrong inclusion costs more than a miss (S5b-25) | whether the worker can search again (a worker that loops) or cannot (one request); reads of what was not given, by kind of worker (the record's measurement 14) |
| 2 | the variants of one place | one shared prefix or setting, so that they run as one batch (S5b-26; the record's group 4, point 1) | different prefixes, so that they fail differently (the record's group 4, point 3) | how alike variants fail with and without a shared prefix (Q9), and what a second prefix weighs (Q3) |
| 3 | how attempts are spread over kinds of place | in proportion to one less the pass share (S5b-24) | by ln(1 - P)/ln(1 - q) (the record), or by the square root of frequency (9 b) | the pass share by kind, and which loss is counted: a place left failed, or tokens |
| 4 | accuracy inside the run | a needed accuracy per place before it lands (the record's group 3; S5b-21) | a steady low error rate with a clean-up at the end (S5b-34) | whether a fault landed in one place makes other workers fail or pile onto it, and whose tree the run works in |
| 5 | the claim on a task | a lock by file (S5b-35: it served 16 with whole tasks; S5b-38: the platform's task list) | no shared claim: tasks handed out from above (S5b-34: locks failed at 20), or a dispatcher that is a program (the record's group 5) | how long a claim is held against how often the shared file is touched; with a program handing out, the question does not arise |
| 6 | reachability | stored for every pair (S5b-14, the 2015 form) | computed at the question (the 2020 form; S1-13) | rows per node on the repository's own map; questions asked per edge changed |
| 7 | after a failure with the same inputs | no second run: the key or the intermediate state is already known (S5b-13, S5b-27) | a second try from a fresh start (the record's group 3, point 4) | how often a second try on equal inputs passes where the first failed (Q8 counted by tries) |
| 8 | how the variants of a hard place are chosen | one after another, each from all results so far (S5b-30; S2-17) | M at once (the record's group 4, point 2), or rounds between the two (S5b-26 took a batch first and a sequence after) | the time of one write and check (Q13) against what a later variant gains from an earlier failure |
| 9 | waiting on a batch | the next step when all of this step have finished (S5b-16, S5b-36) | the next task as each one finishes (S2-8; the record's group 1, point 3) | the spread of times within a batch (the record's measurement 12) |
| 10 | a decision several pieces lean on | every worker sees every other's whole trace (S5b-37) | a recorded decision that pieces point at through a checked reference (S5b-34), or the neighbour's side as fixed text written first (the record's group 1) | tokens per worker for each; whether a program can check such a reference in the repository's language |
| 11 | the tier for a kind of place | the cheaper tier with several variants and a selector (S5b-22) | the dearer tier once, where its fold is above its price ratio (S5b-31) | the pass share by tier and kind (Q8), the weights (Q3), and whether the place has a check that runs |
| 12 | how landed changes are checked together | a sweep that groups changes whose reaches overlap (S5b-8) | the record's competition 6: batches, pairs, or any order | the share of faults that belong to two places; the cost of the ordering pass |
| 13 | order among ready work | the oldest first (S5b-29) | by worth, by lap, or the slow ones first (S2-24; the record's group 2; S5a's C11) | the spread of times by kind of place |

### (e) What would have to be measured, cheapest first

By a program on what is already on disk, with no model and no tokens:
1. Rows of all-pairs reachability per node on the repository's own map, and the length of its chains (S5b-14).
2. The largest set of places whose reaches meet, on past jobs (S5b-7; the record's measurement 15).
3. The shares of the kinds of content (bodies, signatures, comments, tests) in the repository's text, in tokens
   (S5b-9).
4. How often equal request keys come again, within and across past jobs (S5b-13).
5. From past transcripts: hand-overs of a product through a window, per job and by kind (S5b-3); wakes of waiting
   sessions times their windows (S5b-15).

Small runs, each needing the owner's word:
6. The four weights of the meter (Q3), the record's first measurement; it sizes S5b-5, S5b-22 and S5b-31.
7. Whether the helpers of one workflow fan-out read the first helper's prefix: the cached-read count of the later
   helpers' first requests, with the hold on and off (S5b-38; Q5; v2's test step 1).
8. The time to hand out one request and to read one prefix (S5b-1; Q13).

On real places:
9. The pass share by kind of place and tier, and by number of tries, with the estimate of S5b-6 (Q8); it sizes
   S5b-22, S5b-26 and S5b-32.
10. How alike tries at one place fail: M variants, the table of joint outcomes, once on a shared prefix and once on
    different ones (Q9; S5b-20, S5b-26; competition 2).
11. The ceiling of a vote: the share of places whose most frequent variant, binned by behaviour, is wrong (S5b-20).
12. Whether a worker's "unsure" goes with being wrong (S5b-19).
13. Time against width for each kind of place, on a small sample; check slots per writer where the gain ends
    (S5b-31).
14. The share of failed places whose cause lies in the request, the map or the plan (S5b-28).
15. Faults found later per landed place, among places whose checks passed (S5b-4, S5b-21).
16. The spread between runs of the kit on one job (S5b-33).

### What this file does not hold

- The sources of the twelve leads that are carried were opened by search at the lines named and were not read whole.
- 28 leads have no source on disk and one source on disk was not read (list a, groups 3 and 5).
- What the texts put into supplements that are not on disk: the laboratory software's S1 File (its overhead figures
  and the detail of every case), the robot laboratory's supplementary notes (its control software and its
  active-learning detail), the accelerator study's Table S1 (the figures its text quotes for the newer machines).
- The old account's entries for these systems (C4 and C10 of `FIELD-PUBLISHED-SYSTEMS.md`) are S5a's and were met
  here only by search.
- No laboratory procedure was read for or written; the platform's safety check stopped nothing in this session.
