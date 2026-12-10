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
