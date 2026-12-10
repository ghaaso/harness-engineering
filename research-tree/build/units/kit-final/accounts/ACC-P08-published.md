# Account P08: published, engineered systems (step 2 of the kit's final-design round, 10 December 2026)

Reader P08. Field: published, engineered systems; its existing account is
`research-tree/build/units/kit-redo/FIELD-PUBLISHED-SYSTEMS.md`. Each text in its own terms only: no judgment, no
design, nothing carried over. Places are line ranges of the plain copy `text.txt` in the text's folder under
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\`. A figure is the text's own
claim about its own system, under its own conditions; none was checked here.

| id | key | lines in the plain copy | lines read | entries written |
|---|---|---|---|---|
| X-074 | adam-avocado-2015 | 2263 (`adam-avocado-2015/text.txt`) | 1 to 2263 (bibliography 2018 to 2263 read as a list only) | 24 (P08-1 to P08-24) |
| X-088 | aiida-2020 | 1397 (`aiida-2020/text.txt`) | 1 to 1397 (bibliography 1076 to 1168 read as a list only) | 26 (P08-25 to P08-50) |

---

# X-074. Nothaft 2015, "Scalable Genome Resequencing with ADAM and avocado", UC Berkeley EECS-2015-65 (master's thesis)

What is already in the field account: entry C4 (`adam-2013`, `nothaft-sigmod-2015`) holds the chained stages, the
denormalised header, the row groups, the narrow waist, projection and pushdown, single-thread structures merged in a
reduce, the reference carried in the read, random spreading of stragglers, the region joins, the "stack smashing" law,
and the 2013 and 2015 sizes. The entries below that carry a C4 name add only what C4 lacks or has differently. This
thesis adds: the variant caller avocado (indexed de Bruijn graph, a finite state machine over the graph, a window over
site observations, a log-space genotype model), the algorithms of the three pre-processing stages written out, the
per-stage table on one node and on 32, 64 and 128 nodes, and several conditions.

Note on the plain copy: Table 4.1 (lines 1781 to 1803) is extracted with its row labels separated from its rows. The
labels are `[15]` (GATK), `[33]` (SAMtools), `[57]` (Sambamba), `[58]` (Picard) and four `ADAM` rows. Which of the
first rows belongs to which legacy tool cannot be read off the plain copy (the PDF page gives the same text). The
figures are copied as they stand; where a row is named below, the basis is given.

## P08-1. Where the pipeline's time goes: pre-processing as the bottleneck once alignment and calling are made faster (X-074 adam-avocado-2015; C4 item 1)
- What it is: a resequencing pipeline runs four steps (alignment, pre-processing, variant calling, filtration). When
  others make alignment and calling 5 to 10 times faster, the four pre-processing stages become "the performance
  bottleneck".
- Law: none stated.
- Sizes: best-practice pipeline "approximately 120 hours to process a single, high-quality human genome using a
  single, beefy node" (lines 156 to 158); benchmark suites measure "between 90 and 130 hours to run end-to-end" (lines
  370 to 371); "5-10x improvements in alignment and variant calling performance" by others (lines 371 to 372); "the
  GATK's four pre-processing stages take over 110 hours to run on a clinical quality human genome" on an EC2
  cr1.8xlarge machine (lines 373 to 375). Sequencing cost fell "by more than 10,000x" since 2003 (lines 133 to 134).
  A 60x genome: about 1.4 billion reads, about 600 GB raw, 225 GB compressed; reads of 50 to 250 bases (lines 331 to
  337). Projects coming "will generate three to four orders of magnitude more data" than the 1,000 Genomes Project
  (lines 151 to 154).
- Conditions: the figure of 110 hours is "our experimental results" on one EC2 machine type (lines 373 to 375). C4's
  2013 figures (62 hours, 35 hours) differ; this text gives 110 hours for the four stages.
- Cannot do: none stated.
- Depends on: none.
- Place: chapter 1.1 and 1.3, lines 133 to 164 and 368 to 375.

## P08-2. Each step of the pipeline has its own kind of parallelism (X-074 adam-avocado-2015)
- What it is: the four steps differ in what they can be cut along. Alignment "is parallel per sequenced read";
  pre-processing removes "systemic errors in the reads"; variant calling "is typically parallel per position or region
  in the genome"; filtration "may be parallel per position, may involve complex traversals of the genomic coordinate
  space, or may require us to fit a statistical model to all or part of the dataset".
- Law: none stated.
- Sizes: none stated.
- Conditions: alignment's exact search "is too expensive", so it relies on indexing (lines 341 to 344).
- Cannot do: none stated.
- Depends on: none.
- Place: section 1.3, lines 339 to 366.

## P08-3. A workflow manager over a single-node toolkit duplicates work and spills to disk (X-074 adam-avocado-2015; C4 item 2)
- What it is: the toolkit uses map-reduce "as a programming abstraction (i.e., as an interface for writing walkers),
  it does not use map-reduce as an execution strategy"; clusters run it under "workflow management systems for
  sharding and persisting intermediate data, and managing failures and retries". This "is not only an inefficient
  duplication of work, but it is also a source of inefficiency during execution: the performance of iterative stages
  ... is bottlenecked by I/O performance". Its walker "is provided with a single view over the data (a sorted iterator
  over a specified region), and is allowed limited reduce functionality". Manual partitioning "can lead to imbalance in
  work distribution and makes it difficult to run algorithms that require aggregating data across all partitions, and
  lacks the fault tolerance" of Hadoop or Spark.
- Law: none stated.
- Sizes: none stated.
- Conditions: what C4 lacks: the "duplication of work" wording (line 282) and the three costs of manual partitioning
  (lines 506 to 512).
- Cannot do: none stated.
- Depends on: none.
- Place: section 1.2 and 2.1, lines 269 to 289 and 506 to 512.

## P08-4. Reordering stages to cut shuffles is bounded by stages that do not commute (X-074 adam-avocado-2015; C4 item 2)
- What it is: Diao et al. "adapt strategies from the query optimization literature to reorder computation to minimize
  data shuffling"; "several preprocessing stages cannot be transposed. For instance, reversing the order of indel
  realignment and base quality score recalibration ... will change the inferred quality score distribution". The
  author's view: the shuffle traffic "is an artifact caused by an abstraction inversion" that "requires that all
  genomic data is processed in sorted order, which necessitates frequent shuffles", and "these penalties can be
  eliminated by restructuring the pre-processing algorithms".
- Law: none stated.
- Sizes: none stated.
- Conditions: changing between the two common sort orders (by reference position, by read name) "entails a full
  shuffle and resort of the dataset"; "a sort is required after alignment to establish a sort order" (lines 523 to
  527).
- Cannot do: none stated.
- Depends on: P08-6.
- Place: section 1.2 and 2.1, lines 291 to 305 and 523 to 527.

## P08-5. The stages are chained in memory (X-074 adam-avocado-2015; C4 item 3, first bullet)
- What it is: as C4. Added here: avocado runs the ADAM pre-processing stages and variant calling end to end "without
  needing to spill to disk" (lines 1169 to 1171); "In practice, we also use in-memory caching to amortize write time
  across several stages" (lines 1818 to 1820).
- Law: none stated.
- Sizes: "eliminating three long writes to disk and an additional three long reads from disk" (lines 381 to 382).
- Conditions: as C4.
- Cannot do: none stated beyond C4.
- Depends on: none.
- Place: lines 377 to 382, 1167 to 1171, 1818 to 1820.

## P08-6. Layout rules that tools rely on ("stack smashing") cost correctness (X-074 adam-avocado-2015; C4 item 4)
- What it is: tools "assume invariants about the sorted order of records on disk. This 'stack smashing' (specifically,
  the layout of data is used to 'accelerate' a processing stage) can lead to bugs when data does not cleanly map to the
  assumed sort order. Additionally, since these sort order invariants are rarely explicit and vary from tool to tool,
  pipelines assembled from disparate tools can be brittle"; "it is not clear that these invariants actually improve
  performance". The order "modifies the layout of data on disk (level 3, Materialized Data) and constrains how
  applications traverse datasets (level 5, Evidence Access)"; "These views of evidence should be implemented at the
  evidence access layer instead of in the layout of data on disk".
- Law: none stated beyond the quoted rule.
- Sizes: BQSR concordance: "only 5000 of the 180B bases (< 0.0001%) in the high-coverage NA12878 genome dataset
  differ" (lines 931 to 938).
- Conditions: differently from C4: this text attributes the 5,000 differing bases to "an error in the GATK, where
  paired-end reads are mishandled if the two reads in the pair overlap" (lines 938 to 940), where C4 (from the 2015
  paper) has "caused by a sort order invariant". Footnote 1 of chapter 2: "The current best-practice implementations of
  the BQSR and Duplicate Marking algorithms both fail when processing certain corner-case alignments. These errors are
  caused because of the requirement to traverse reads in sorted order" (lines 652 to 654). Duplicate marking: "fully
  concordant with the Picard/GATK duplicate removal engine, except" chimeric read pairs, which Picard "mishandles"
  because its traversal "is restricted to processing linearly sorted alignments" (lines 901 to 907).
- Cannot do: none stated.
- Depends on: P08-7.
- Place: lines 195 to 202, 514 to 527, 613 to 620, 652 to 654, 901 to 907, 931 to 940.

## P08-7. A schema as the single interface ("narrow waist") (X-074 adam-avocado-2015; C4 item 3, fourth bullet)
- What it is: as C4. Added here: the reason given is that "the protocol only needed to implement a single interface to
  be compatible with the rest of the stack" (OSI/IP analogy, lines 564 to 570); the waist "enforces a strict separation
  between data storage/access and data processing" (lines 575 to 576); the application's view "is independent of
  whether the data is local or distributed across a cluster or cloud" (lines 601 to 604); "legacy" formats are
  "processed identically to data stored in Parquet with modest performance degradation" (lines 664 to 666).
  Schema versus binary format as the waist: "While these two seem interchangeable, they are not in practice. A schema
  is a higher level of abstraction ... and allows for data serialization techniques to be changed as long as the same
  schema is still provided" (lines 632 to 636). A stack should "abstract layers from methodologies/implementations. If
  not, future technology trends may obsolete a layer" (lines 626 to 630).
- Law: "placing the schema as the narrow waist enforces a strict separation between data storage/access and data
  processing" (lines 575 to 576).
- Sizes: seven layers (lines 578 to 599); in practice merged to five: layers one and two ("the system does not have
  practical visibility below layer two"), and five and six ("some of the enriched presentation objects are used to
  implement functionality in the evidence access layer ... when a key is needed, such as when repartitioning the
  dataset, or when reducing or grouping values") (lines 643 to 650).
- Conditions: the "modest performance degradation" for legacy formats is not quantified (line 666).
- Cannot do: none stated.
- Depends on: none.
- Place: section 2.2, lines 552 to 650; Figure 1.1, lines 207 to 235.

## P08-8. No global information in the file: metadata denormalised into every record (X-074 adam-avocado-2015; C4 item 3, second bullet)
- What it is: as C4. Added here: "the schemas are fully denormalized, which reduces the cost of metadata access and
  simplifies metadata distribution"; the store's run-length and dictionary encoding "allows for a single object to be
  allocated for highly repetitive elements on read". The program information "is expected to be uniform across all
  records, thus it compresses extremely well"; the record-group information "is not guaranteed to be uniform ... but
  there are a limited number of record groups per sequencing dataset". A centralised header "must be replicated to all
  machines" (lines 534 to 535).
- Law: "a denormalized schema to achieve O(1) parallel access to metadata" (line 192).
- Sizes: the metadata "consumes less than 5% of space on disk" (lines 754 to 755).
- Conditions: it fails in memory when the deserialiser is poor: "a poor deserializer implementation may replicate a
  string per field per record, which greatly increases the amount of memory allocated and the garbage collection (GC)
  load" (lines 755 to 757).
- Cannot do: none stated.
- Depends on: P08-21 (the encodings of the store).
- Place: section 2.3, lines 668 to 676 and 744 to 757; lines 534 to 535.

## P08-9. Every field nullable, so any projection is allowed (X-074 adam-avocado-2015)
- What it is: "Another key design choice was to require that all fields in the schema are nullable; by enforcing this
  requirement, we enable arbitrary user specified projections. Arbitrary projections can be used to accelerate common
  sequence quality control algorithms such as Flagstat".
- Law: none stated.
- Sizes: Flagstat "touches fewer than 10 fields, which account for less than 10% of space on disk" (lines 408 to 410).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P08-22.
- Place: section 2.3, lines 673 to 676; lines 408 to 410.

## P08-10. One record per sample and site; multi-allelic sites split into bi-allelic records (X-074 adam-avocado-2015)
- What it is: the variant and genotype schemas move "away from VCF's variant oriented representation to a matrix
  representation": "the variant record is embedded within the genotype. Thus, a record represents the genotype assigned
  to a sample, as opposed to a VCF row, where all individuals are collected together". The representation is bi-allelic:
  "By limiting ourselves to a biallelic representation, we are able to clarify the meaning of many of the variant
  calling annotations"; a multi-allelic site is split "into two or more biallelic records", linked "via the OtherAlt
  enumeration".
- Law: none stated.
- Sizes: "approximately 25% reduction in file size over compressed BAM for read data, and a 66% reduction over GZIPped
  VCF for variant data" (lines 876 to 878).
- Conditions: the sufficient statistics for each allele "should then be computed under a reference model similar to
  the model used in genome VCFs" (lines 870 to 871).
- Cannot do: none stated.
- Depends on: P08-7.
- Place: section 2.3, lines 759 to 878; footnote 2, lines 885 to 888.

## P08-11. Shared structures are not modified in parallel: the recalibration table as an aggregate (X-074 adam-avocado-2015; C4 item 3, sixth bullet)
- What it is: as C4. Added here, the algorithm: each read is mapped to a list of (covariate, observation) pairs, where
  `Observation(1, 1)` is one base seen that was an error and `Observation(1, 0)` one base without; known variant sites
  are broadcast; `table <- observations.aggregate(CovariateTable(), mergeCovariates)` (Algorithms 1 and 2). Then the
  read set is traversed again and each base's quality is rebuilt from the table. The system "places no limitation on
  the number or type of covariates"; two are provided (cycle, the two-mer ending at the base). Elsewhere: "we only touch
  data structures from a single thread, and then merge structures in a reduce phase"; it "improves the performance of
  covariate calculation during BQSR and the target generation phase of local realignment" (lines 395 to 400).
- Law: equation (2.1), "a Bayesian model of the mismatch probability with Binomial likelihood and a Beta(1, 1) prior":
  `E(Perr|cov) = (#errors(cov) + 1) / (#observations(cov) + 2)` (lines 996 to 1001).
- Sizes: none stated.
- Conditions: shared-memory genomics applications "tend to be impacted significantly by false sharing of data
  structures" (lines 395 to 396).
- Cannot do: none stated.
- Depends on: none.
- Place: section 2.4, "BQSR Implementation", lines 944 to 1005; lines 395 to 400.

## P08-12. Realignment targets found by a fold over partitions and a merge of sorted hull sets, not by a sorted traversal (X-074 adam-avocado-2015; C4 item 3, last bullet)
- What it is: "In the GATK, this identification is done by traversing sorted read alignments. In our implementation, we
  fold over partitions where we generate targets, and then we merge the tree of targets. This process allows us to
  eliminate the data shuffle needed to achieve the sorted ordering." Each read with INDEL evidence emits its region;
  `generateTarget` puts each into a red-black tree holding one region; regions are sorted, then folded with
  `mergeTargetSets`, a tail-recursive merge: if the last of the first set and the head of the second do not overlap,
  concatenate; else merge those two and recurse (Algorithms 3 and 4). The result "is used as an index for mapping reads
  directly to realignment targets".
- Law: a maximal convex hull is "the largest region r^" with r^ the union of the regions of a subset R^ of R, each of
  which intersects r^ (equations 2.2 to 2.4, lines 1028 to 1035; the symbols are partly lost in the plain copy).
  Convexity "is trivial to check": regions on different contigs "are known not to overlap"; on one contig, overlap on
  "that contig's 1-D coordinate plane" (lines 1037 to 1041).
- Sizes: none stated.
- Conditions: "The performance of the fold depends on the efficiency of the merge function" (lines 1055 to 1056);
  Algorithm 4 requires both sets sorted (line 1080).
- Cannot do: none stated.
- Depends on: none.
- Place: section 2.4, lines 909 to 916 and 1007 to 1096.

## P08-13. Reads with no target go to a randomly assigned "null" target and are not realigned (X-074 adam-avocado-2015; C4 item 3, "spread at random")
- What it is: "We then group together all reads that map to a given realignment target; reads that don't map to a
  target are randomly assigned to a 'null' target. We do not attempt realignment for reads mapped to null targets."
  Elsewhere: stragglers "occur due to a large amount of reads that either do not associate to a realignment target, or
  that are unaligned"; "manually randomizing the partitioning for these reads ... resolves load imbalance and mitigates
  stragglers" (lines 402 to 406); "we have made optimizations to both the Mark Duplicates and INDEL Realignment code to
  eliminate stragglers by randomly rebalancing reads" (lines 1821 to 1824).
- Law: none stated.
- Sizes: none stated.
- Conditions: "for large clusters, straggler elimination is an issue" (line 1821). Not solved: "the region join that is
  used to create regions for reassembly suffers from stragglers due to uneven coverage across the genome"; the author
  wants to "explore general techniques for straggler mitigation" (lines 1977 to 1981).
- Cannot do: the random spreading is applied to two named stages; the region join's stragglers remain (lines 1979 to
  1981).
- Depends on: P08-12.
- Place: lines 402 to 406, 1062 to 1067, 1821 to 1824, 1976 to 1981.

## P08-14. Realignment accepted only above a log-odds threshold against the reference (X-074 adam-avocado-2015)
- What it is: candidate consensus sequences come from known INDELs, from INDELs in the reads' alignments, or from an
  exact Smith-Waterman alignment of the reads in the region. Each consensus is inserted into the reference to make a
  haplotype; for each read the quality-weighted Hamming distance is computed at every offset of the consensus and at
  its original position on the reference, the minimum kept, and these summed over reads. "We pick the consensus
  sequence that minimizes the qc value. If the chosen consensus has a log-odds ratio (LOD) that is greater than 5.0 with
  respect to the reference, we realign the reads."
- Law: equation (2.5) to (2.8): `q_i,j = sum_k Q_k I[r_i(k) != c(j+k)]` over offsets `j in {0, ..., l_c - l_ri}`;
  `q_i,R` the same at `j = pos(r_i|R)`; `q_i = min(q_i,R, min_j q_i,j)`; `q_c = sum over r_i in r of q_i` (lines 1119
  to 1138; the plain copy loses some symbols).
- Sizes: LOD threshold 5.0; "Realigned reads have their mapping quality score increased by 10 in the Phred scale"
  (lines 1141 to 1145).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P08-12.
- Place: section 2.4, "Candidate Generation and Realignment", lines 1062 to 1145.

## P08-15. Duplicate marking by grouping on name and position, keeping the best-scored (X-074 adam-avocado-2015)
- What it is: reads are bucketed "on the basis of read name and record group"; per bucket the 5' mapping positions of
  the primary alignments are found; "We mark as duplicates all read pairs that have the same pair alignment locations,
  and all unpaired reads that map to the same sites. Only the highest scoring read/read pair is kept".
- Law: "the score is the sum of all quality scores in the read that are greater than 15" (lines 1156 to 1157).
- Sizes: threshold 15 (line 1157).
- Conditions: "Reads with identical position and orientation are assumed to be duplicates" (lines 897 to 898).
- Cannot do: none stated.
- Depends on: none.
- Place: lines 894 to 907 and 1147 to 1157.

## P08-16. A localised search space allows a costlier exact method (X-074 adam-avocado-2015)
- What it is: local realignment and reassembly "are algorithmically different from global alignment because they make
  use of local context when picking the sequence to align to, and the alignment search space is much smaller, which
  enables the use of more expensive alignment methods". Two ways to make candidates: realignment only (INDELs taken
  from the aligned reads) and reassembly (reads assembled into haplotypes). De novo assembly avoids reference bias but
  "is currently too computationally expensive for widespread use in genotyping".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: section 1.4, lines 428 to 477.

## P08-17. The cost of local reassembly is set by realigning every read to every haplotype (X-074 adam-avocado-2015)
- What it is: a local reassembler builds a de Bruijn graph from the reads of a region, enumerates all paths
  (haplotypes), realigns each read to each haplotype (typically a pair HMM), chooses the most likely haplotype pair,
  then genotypes. "The asymptotic time cost bound of local reassembly comes from stage three". The number of haplotypes
  h "is an important contributor": it sets the storage and time of scoring and the time of enumeration. Tools limit h
  (a cap on haplotypes evaluated; filtering likely errors; restricting to INDELs; trimming paths); errors in the first or
  last k bases of a read "will manifest as spurs and will not contribute paths".
- Law: graph creation "approximately O(r l_r)"; graph elaboration "O(h max(l_h))"; realignment "O(h r l_r max(l_h))",
  each read to haplotype "O(l_r l_h)" (lines 1237 to 1246; the text writes "min(l_h)" once and "max(l_h)" elsewhere,
  lines 1244 and 1273 to 1274); storage of the best realignment per read per haplotype bounded "at O(hr)" (lines 1277
  to 1278); de Bruijn storage "O(k(l_ref + l_variants + l_errors))", approximated "O(k l_ref)" (lines 1294 to 1297);
  enumeration best case "Omega(h min l_h)" for an acyclic graph (lines 1300 to 1301). Haplotype count, equation (3.1):
  `h ~ f_v l_ref + l_ref c epsilon`, f_v the variant frequency, epsilon the base error rate, c the coverage (lines 1310
  to 1314).
- Sizes: none stated.
- Conditions: (3.1) "is naive, as the coverage depth and rate of variation varies across sequenced datasets"; epsilon
  counts all errors but unique errors are "correlated with sequence context"; "We provide (3.1) solely as a motivating
  approximation" (lines 1316 to 1326). Constant read length assumed (footnote 2, lines 1290 to 1291).
- Cannot do: the storage complexity of the graph is not changed by the approach (lines 1247 to 1248).
- Depends on: none.
- Place: section 3.2, lines 1206 to 1326.

## P08-18. The indexed de Bruijn graph: each k-mer annotated with its position, so edits between paths are read off path lengths (X-074 adam-avocado-2015)
- What it is: "when we create the graph, we annotate each k-mer with the index position of that k-mer in the sequence
  it was observed in." Between two shared k-mers s1 and s2 of two sequences, identical paths are confirmed by a walk;
  diverging independent paths give a canonical substitution, a canonical INDEL, or a non-canonical edit. "Conceptually,
  a non-canonical edit occurs when two edits occur within k positions of each other"; then a local alignment is run,
  but "we only need to locally realign L_i against L_j, which reduces the size of the realignment problem".
- Law: `distance_i(s1, s2) = |index_i(s1) - index_i(s2)|` (lines 1341 to 1342). Guarantees for two sequences sharing
  two ordered k-mers: (1) the maximum edit distance d of the subsequences between them can be found at cost O(nd);
  (2) for many pairs the cost is O(n) with "canonical representations"; (3) "O(n^2) complexity is restricted to
  aligning the subsequences ... that exist before s1 or after s2", with n = max of the two distances (lines 1353 to
  1362, footnote 3 line 1394). Substitution if m_i = m_j = k; INDEL if m_i = k - 1 and m_j > k (lines 1390 to 1392,
  1430 to 1436). Lemma 1: distance = l_p + 1, l_p the path length in k-mers (lines 1439 to 1446). Non-canonical edit:
  limiting INDEL edits to d = |l_Li - l_Lj| with an alignment that bounds INDELs (Ukkonen) gives "O(n(d + 1)) cost"
  (lines 1502 to 1508). The text also writes "Theta(n) local sequence alignment with canonical edit representations for
  most edits" (lines 1254 to 1255).
- Sizes: worked examples with k = 3 (CCACTGT/CCAATGT; CACTGT/CACCATGT) (lines 1418 to 1420, 1479 to 1481).
- Conditions: "Let us require that all sequences S1, ..., Sn are not repetitive, which implies that the resulting de
  Bruijn graph is acyclic" (lines 1348 to 1349); the proofs assume independent paths (Definition 2, lines 1376 to
  1388).
- Cannot do: the canonical cases do not cover two edits within k positions (line 1502).
- Depends on: P08-17.
- Place: section 3.2, "Formulation", lines 1250 to 1257 and 1328 to 1508.

## P08-19. A pooled graph walked once by a finite state machine with a stack, emitting statistics as it walks (X-074 adam-avocado-2015)
- What it is: a "pooled" model finds alternate alleles "without performing a search for all haplotypes": the reference
  substring R keeps its indices; the reads' k-mers form a pooled P without indices. Divergences are spurs (one end
  unanchored) or bubbles (both ends on R). Spurs are disregarded. A tail-recursive FSM walks from the first k-mer of R
  with states R (on reference), A (diverged, not yet rejoined), C (closed allele, start, end and sequence known);
  transitions R->R, R->A, A->A, A->C, C->R. At a branch it picks one successor and pushes the others' context on a
  stack; on an empty successor set it pops; it stops when both are empty. "To improve computational efficiency, we
  should emit statistics for genotyping while traversing the graph. By doing this, we can eliminate the need for
  realignment in haplotype reassembly."
- Law: traversal "O(n) runtime cost where n = |V(G)|", against haplotype elaboration's "Omega(h min l_h)" (lines 1545
  to 1549). Reference path length from Lemma 1; non-reference length l_L'; the edited sequence is L' with its first
  k - 1 bases trimmed (lines 1602 to 1607).
- Sizes: example with k = 4 (lines 1627 to 1630).
- Conditions: "with a few exceptions" k-mers are not walked twice; overlapping variants force a retrace (the shared
  4-mer AGTC walked twice) (lines 1625 to 1630). The approach "makes no assumptions about path count through the
  assembly graph", which "enables the reassembly of pooled/somatic and polyploid samples" (lines 1199 to 1203).
- Cannot do: spurs: "given a spur, we cannot put a constraint on what sort of edit it may be from the reference ...
  We concede that this may not be the best approach" (lines 1539 to 1543).
- Depends on: P08-18.
- Place: section 3.2, "Specialization for Local Reassembly", lines 1510 to 1630; Figure 3.4.

## P08-20. A sweeping window groups observations into the smallest region that contains them, instead of a self-join (X-074 adam-avocado-2015)
- What it is: site independence "can be a source of error in the presence of INDELs and other complex events";
  "grouping together alleles by start position is not sufficient for correctness". A coordinate-space self-join "would
  be sufficient for correctness" but "would not be performant due to the number of observations being scored in a large
  dataset". Algorithm 5: repartition and sort within partitions by contig, then sweep each partition with an open window;
  observations from the same read in one window have their statistics combined, "weighted by the number of bases from
  the read contributing to each respective observation". "This is different from a self-join or a groupBy."
- Law: none stated beyond Algorithm 5 (lines 1666 to 1695).
- Sizes: none stated.
- Conditions: the window requires a sort: "There is an unnecessary shuffle between the reassembly and genotyping phase
  caused by a sort invariant in the windowing function" (lines 1982 to 1984).
- Cannot do: "we cannot guarantee that we have observed the same alleles across all samples, nor can we guarantee that
  all alleles are at a single site on the reference genome" (lines 1646 to 1648).
- Depends on: P08-19.
- Place: section 3.3, "Windowing Algorithm", lines 1640 to 1695; lines 1982 to 1984.

## P08-21. Genotype likelihoods kept in log space, summed stably, sorted before the sum (X-074 adam-avocado-2015)
- What it is: the bi-allelic model of samtools mpileup, "with a translation to log space", "to avoid the underflow
  issues"; the major allele frequency is the prior, estimated by expectation-maximisation; "to improve numerical
  stability we sort the array before performing the recursive sum".
- Law: equation (3.2), the log likelihood of genotype state g at a site with copy number m, k reads, the first j
  supporting the reference, epsilon_i the error probability of observation i:
  `l(g) = -k log m + sum_{i=1..j} log(eps_i (m - g) + (1 - eps_i) g) + sum_{i=j+1..k} log(eps_i g + (1 - eps_i)(m - g))`
  (lines 1705 to 1708, Table 3.1 lines 1718 to 1726; signs partly lost in the plain copy). Equations (3.3) to (3.6), the
  EM update for n samples (lines 1728 to 1732). Equation (3.7), from Durbin et al.: `s(l1, l2) = l1 + log(1 + e^(l2 -
  l1))`; (3.8) composes it recursively over an array (lines 1734 to 1742).
- Sizes: none stated.
- Conditions: the model is bi-allelic; a "haplotype-aware genotyping model" is named as future work (lines 1986 to
  1990).
- Cannot do: somatic calling has no statistical model yet (lines 1989 to 1990).
- Depends on: P08-20.
- Place: section 3.3, lines 1632 to 1742.

## P08-22. Read only what the computation needs: projection and predicate pushdown (X-074 adam-avocado-2015; C4 item 3, fifth bullet)
- What it is: as C4. Added here, the full grid of Table 4.4: projections in columns (0 full schema; 1 sequence and all
  flags, "40% of data on disk"; 2 flags only, "10% of data on disk"); predicates in rows (0 null; 1 uniquely mapped,
  "99.06% of reads"; 2 first of pair, "50% of reads"; 3 unmapped, "0.94% of reads"). Pushdown's overhead: "we must first
  deserialize a column, process the filter, and then read all records who passed the pushdown filter. If we did not
  perform this step, we could do a straight scan".
- Law: none stated.
- Sizes: Table 4.4 speedups (lines 1939 to 1945): predicate 0: projection 0 "--", 1: 1.7, 2: 1.9; predicate 1: 1.0,
  1.7, 1.7; predicate 2: 1.3, 2.2, 2.6; predicate 3: 1.8, 3.3, 4.4. "1.7x speedup by moving to a projection that
  eliminates the deserialization of our most complex field (the quality scores that consume 60% of space on disk)",
  "only ... 1.3x" for a predicate that filters 50% of records (lines 1950 to 1953).
- Conditions: the gap "can be partially attributed to overhead from predicate pushdown" (lines 1953 to 1956).
- Cannot do: none stated.
- Depends on: P08-9.
- Place: section 4.2, "Projection and Predicate Performance", lines 1919 to 1956.

## P08-23. Storage cut evenly into row groups; compression bounded by high-entropy fields (X-074 adam-avocado-2015; C4 item 3, third bullet)
- What it is: as C4 for the row groups. Added here: the store uses "run length encoding to compress highly repeated
  metadata values, and dictionary encoding to compress fields that can take a limited range of values"; sequence data
  can be held in "three bits per base" against "a byte per base" in memory (disambiguation codes prevent two bits). A
  file splitter over the legacy format "must pick splits, which adds non-trivial overhead", and "once ... a split
  [is picked], there is no guarantee that the split is well placed. It is only guaranteed that the split position will
  not cause a functional error" (lines 1913 to 1917). The reference-based format stores "only ... the read bases that
  do not appear in the reference genome".
- Law: none stated.
- Sizes: Table 4.3 (lines 1867 to 1881): NA12878 BAM 234 GB, CRAM 112 GB (2.08), Parquet 185 GB (1.26); HG00096 BAM
  14.5 GB, CRAM 3.6 GB (4.83), Parquet 11.4 GB (1.27). "approximately a 1.25x improvement in storage" (line 1860);
  chapter 4 summary "25-50% compression over current file formats" (line 1753). Sequence and quality fields "account
  for approximately 30% and 60% of the space spent on disk" (lines 1883 to 1884). "a genomic variant is only expected
  at one in every 1,000 bases, and a read error at one in every 50 bases" (lines 1864 to 1865). Row groups: 116
  partitions, mean 105 MB, standard deviation 7.4 MB, one outside 105 to 110 MB (lines 1909 to 1911). CRAM "30%
  reduction in size over the original BAM", "high (>50%) compression" (lines 309 to 311).
- Conditions: "Quality scores are difficult to compress because they have high entropy" (lines 1884 to 1885). CRAM
  "imposes restrictions on the ordering and structure of the data, and does not provide support for predicates or
  projection" (lines 311 to 313).
- Cannot do: the store's write performance is low (P08-24).
- Depends on: none.
- Place: section 4.2, lines 1833 to 1917; lines 307 to 313.

## P08-24. Speed and cost across machine counts, and where scaling stops (X-074 adam-avocado-2015; C4 item 5)
- What it is: cost of a run = "the number of instances used by the total wall time for the run and by the cost of
  running a single instance of that type for an hour". On one node ADAM "is at best three times faster than current
  pipelines ... at worst, we are approximately at parity"; on a cluster "speedup that is close to linear". Limits:
  "Although columnar stores have very high read performance, their write performance is low. Our tests exaggerate this
  penalty" (a calling pipeline's output is "approximately two orders of magnitude smaller"); "for large clusters,
  straggler elimination is an issue"; "the performance of flagstat degrades going from 256 to 1,024 cores. By
  increasing the number of machines we use to execute this query, we increase scheduling overhead".
- Law: cost = instances x wall time x hourly price (lines 1760 to 1763).
- Sizes: Table 4.1 (lines 1781 to 1803), columns BQSR, IR (indel realignment), DM (duplicate marking), Sort, FS
  (flagstat), Total. Legacy rows, one node: BQSR 1283m and IR 658m (the GATK row, by its columns); one row DM 509m,
  Sort 203m, FS 54m41, Total 2075m1; one row DM 44m50, Sort 83m, FS 6m11; one row DM 160m, Sort 562m (tool labels not
  separable in the plain copy). The Total 2075m1 equals 1283m + 658m + 44m50 + 83m + 6m11, the fastest legacy figure
  per stage (sum computed here from the table's own figures). ADAM, one node: 1602m, 366m, 143m, 108m, 2m17, total
  2221m17; ratio to the legacy figures 1/1.25, 1.7, 1/3.8, 1/1.3, 2.7, total 1/1.07. ADAM on 32 nodes: 74m, 64m,
  34m56, 39m23, 0m43, total 223m2; ratios 17, 10, 1.2, 2.1, 8.6, total 9.3. 64 nodes: 41m52, 35m39, 21m35, 18m56,
  0m49, total 118m51; ratios 30, 18, 2.0, 4.3, 7.5, total 17. 128 nodes: 25m59, 20m27, 15m27, 10m31, 1m20, total
  73m44; ratios 49, 32, 2.9, 7.9, 4.3, total 28. Flagstat's own time rises from 0m43 (32 nodes) to 1m20 (128 nodes).
  Table 4.2: i2.8xlarge $6.20, 32 processors, 244 GB, 8 SSD; r3.2xlarge $0.70, 8 processors, 61 GB, 1 SSD (marked as
  the cluster type) (lines 1805 to 1810). Text: "linear speedup out through 1024 cores; this represents 128 m2.4xlarge
  nodes" (lines 1812 to 1813; the table names r3.2xlarge). Output "O(100 MB)" against input "O(10 GB) to O(100GB)"
  (lines 1842 to 1845). Headline: "28x increase in throughput ... while reducing analysis cost by 66%" (lines 168 to
  169); "28x performance improvements ... along with linear strong scaling and a 63% cost improvement" (lines 2013 to
  2015); ">28x performance improvement over current tools, and scalability beyond 128 machines" (lines 412 to 413);
  pre-processing stages "between 1-5x faster than the equivalent GATK preprocessing stages, and achieve linear scaling
  out to 128 nodes" (lines 549 to 550); APIs parallelised "across more than 1,000 processors" (lines 73 to 74).
- Conditions: instance types change with node count, so the linear speedup "is not clear from Table 4.1" (lines 1773
  to 1775); the hs1.8xlarge "is chosen to represent a workstation" (lines 1768 to 1769); "disk capacity does not impact
  performance, but ... aggregate disk bandwidth does" (lines 1766 to 1768). Two cost-reduction figures appear (66 % at
  line 169, 63 % at line 2015).
- Cannot do: write performance is "not looked at extensively" (lines 1840 to 1842). avocado's evaluation on the 1,000
  Genomes data is "in the process" (line 1973); no accuracy figures for avocado are given in the text.
- Depends on: P08-5, P08-13, P08-22, P08-23.
- Place: chapter 4, lines 1745 to 1829; lines 168 to 169, 412 to 413, 549 to 550, 2013 to 2015.

Read but not written as mechanisms (they hold no mechanism of how work is organised, beyond what is above): the front
matter and contents (lines 1 to 124), the related-systems survey of SciDB and GQL ("up to 10x for certain algorithms",
"SQL is not an attractive language" for domains with heavy user-defined functions, lines 315 to 323), the comparison
with Bafna et al. (lines 622 to 641, partly in P08-7), the schema listings (lines 682 to 858), the proofs' worked
figures, the future work on somatic calling and re-calling TCGA (lines 1993 to 2000), and the bibliography (lines 2018
to 2263, 66 entries).

---

# X-088. Huber and others, "AiiDA 1.0, a scalable computational infrastructure for automated reproducible workflows and data provenance", arXiv 2003.12476v1, March 2020

What is already in the field account: no entry for AiiDA (searched for "aiida" and "provenance"; the only provenance
matches are in C12, FireWorks). Everything below is new to the account.

Note on the plain copy: the paper is set in two columns and the plain copy interleaves them line by line through most
of the main text (lines 47 to 1001). A line range below therefore holds the quoted passage together with lines of the
other column. Figures 6 to 8 are partly lost to extraction; the figures quoted are the ones the text states in words.

## P08-25. Static workflow description against workflow logic in a general language (X-088 aiida-2020)
- What it is: "One popular design choice is to use markup languages to describe static workflow logic. While this
  allows to keep the workflow syntax simple, it tends to come at the cost of sacrificing the flexibility needed to
  dynamically change the execution path taken depending on the intermediate results (or errors) encountered."
  AiiDA writes workflows directly in Python: "Since there is no translation between what the user implements and what
  the engine executes, the user can leverage the power of the full Python and AiiDA APIs"; it "directly facilitates
  debugging using standard Python tools".
- Law: none stated.
- Sizes: the field's systems target different task sizes: Parsl "many (> 10 000) short (< 100 seconds) concurrent
  tasks", Atomate and GC3Pie "fewer but computationally more demanding tasks, with Signac somewhere in between" (lines
  89 to 94). "Hundreds of computational workflow management systems have been devised" (lines 68 to 70).
- Conditions: the flexibility "is crucial in the field of computational materials science" (lines 76 to 80). The
  other Python systems "store the data produced, but none with a focus on explicitly recording their provenance in
  detail" (lines 94 to 101).
- Cannot do: none stated.
- Depends on: none.
- Place: Introduction, lines 68 to 101 (left column); "The engine", lines 284 to 291 (left column).

## P08-26. Provenance recorded a priori, by the engine, as the work runs (X-088 aiida-2020)
- What it is: "a posteriori reconstruction of provenance has become an intractable task. Instead, to guarantee
  reproducibility, a priori provenance should be effortlessly enforced through mechanisms that automatically track data
  as it is being created"; it should "preserve the explicit connection to the process that generated it, as well as
  the inputs of the latter and (recursively) their respective provenance". "Any calculation or workflow that is run by
  the engine will be automatically recorded in the provenance graph"; "during execution AiiDA automatically stores all
  data and actions in the provenance graph".
- Law: none stated.
- Sizes: graphs "containing millions of nodes or more are easily generated" (lines 447 to 450).
- Conditions: automated provenance "is not the sole requirement": the data model must be generic, the infrastructure
  must interface with existing software, workflows must be automated, data shareable (FAIR) (lines 52 to 67).
- Cannot do: see P08-40 (reproducibility needs the code as well).
- Depends on: P08-37.
- Place: Introduction, lines 47 to 67 (both columns); Architecture, lines 96 to 101; The engine, lines 179 to 183.

## P08-27. Runners in separate system processes under a daemon that relaunches them; workers added on demand (X-088 aiida-2020)
- What it is: "The engine consists of runners that are executed in parallel as different operating system processes,
  supervised by a daemon that monitors and relaunches them if they were to die. Each runner can process tasks
  independently and concurrently, distributing the workload". The local runner runs the process "in the current Python
  interpreter and blocks it until all processes have finished. However, this approach does not scale well for large
  numbers of processes"; daemon runners "operate exactly like local runners, except that they are spawned in a
  separate system process". "Each daemon runner is fully independent from the others and special care has been
  devoted ... to allow to run multiple runners in parallel without concurrency issues when accessing the database."
  One main daemonised process (the circus library) spawns and controls them; the command line can "increase or reduce
  the number of active runners". "The engine can be scaled on demand to an arbitrary number of workers that operate
  independently" (lines 723 to 727).
- Law: none stated.
- Sizes: see P08-29.
- Conditions: none stated beyond the above.
- Cannot do: the local runner "does not scale well for large numbers of processes" (lines 735 to 739).
- Depends on: P08-28.
- Place: The engine, lines 159 to 173 (left column); Methods, "Process runners and the AiiDA daemon", lines 713 to
  762.

## P08-28. A persisted task queue: one runner per task at a time, kept until acknowledged, heartbeat and redistribution (X-088 aiida-2020)
- What it is: "Each daemon runner subscribes to a special task queue on the message broker to which newly submitted
  processes are added as tasks. The contents of the task queue are persisted to disk by the broker, so that even after
  an interruption ... uncompleted tasks can be reloaded and resent to the runners." "The implementation of RabbitMQ and
  the configuration of the task queue guarantee that each task is only sent to exactly one runner at a time and will
  eventually be executed. A task is kept in the queue until it is explicitly acknowledged as completed by the runner
  that received it. The broker monitors subscribed runners by sending a periodic 'heartbeat' call. If the runner fails
  to respond within a certain interval twice consecutively, the runner is considered unreachable and tasks assigned to
  it are redistributed." "To prevent runners from missing the heartbeat call while the main thread is under heavy load,
  all communication with the broker is performed on a separate thread. In order to avoid race conditions in database
  updates, the communication thread has no access to the database but only schedules callbacks on the event loop of
  the main thread".
- Law: a runner is declared unreachable after two consecutive missed heartbeats (lines 787 to 788, 730 to 731).
- Sizes: two consecutive misses; the interval is not given.
- Conditions: "The combination of queue persistence, together with the automatic checkpointing of AiiDA processes
  performed by the engine, ensures that interrupted processes can continue from the last checkpoint, reducing the loss
  of computational time to the minimum" (lines 775 to 779).
- Cannot do: none stated.
- Depends on: P08-30 (checkpoints).
- Place: Methods, "Process communication via the RabbitMQ message broker", lines 764 to 788 and 730 to 738 (left
  column then right column); The engine, lines 164 to 173.

## P08-29. Event-based engine instead of polling (X-088 aiida-2020)
- What it is: "When a runner receives a task to run a process, it subscribes to a dedicated channel for that specific
  process. In such a way, interaction with live processes (e.g., to pause, restart or kill them) is possible by sending
  remote procedure calls (RPCs) over the appropriate channel. Conversely, processes can also emit state changes through
  their runner's communicator. These are broadcast to subscribed listeners (e.g., a parent workflow waiting for all of
  its subworkflows to finish)". "This event-based model makes the AiiDA engine able to reply almost instantaneously to
  events, without the need to periodically poll and check the process states, which would be much more CPU-intensive
  and less reactive." "The key change to achieve this goal has been the redesign of the engine from a polling-based to
  an event-based paradigm" (lines 721 to 723). Under polling, "even though the workflow only runs two subprocesses, the
  internal logic consists of multiple steps, where only one is processed per polling interval"; the old engine's work
  chains complete "at roughly the same time, in a few discontinuous jumps".
- Law: none stated.
- Sizes: benchmark: a work chain of three processes (the work chain, a calculation job running a Bash script that adds
  two integers, a calculation function); 400 work chains submitted to the daemon; Intel Xeon E5-2623 v3, 64 GB (lines
  898 to 915). Old engine: four independent tasks (submitting, checking queued jobs, retrieving files, processing work
  chain steps), default polling time 5 s. New engine constrained: four workers and a 5 s minimal interval between
  connections; new engine optimised: twelve workers, no connection delay (lines 942 to 951, 985 to 989, 993 to 994).
  Results: the old engine's submission "is slightly faster"; the optimised new engine completes all processes "three
  times faster than the old one"; the optimised one completes "in half the time required by the constrained one";
  "roughly 35 000 processes per hour" on "a modest work station" (lines 953 to 961, 992 to 998). Abstract and
  conclusion: "tens of thousands processes/hour" (lines 39 to 40, 718 to 719).
- Conditions: on the local host "an interval of zero is optimal" (lines 950 to 951). "the efficiency improvements of
  the new engine are even larger in real high-throughput situations, since the daemon is never idle between polling
  intervals" (lines 982 to 989). The rate "can be easily increased by running more daemon runners on a more powerful
  machine" (lines 998 to 1001; stated, not measured). The old submission is faster "because the procedure was
  significantly simpler with no communication with remote daemon workers" (lines 954 to 956).
- Cannot do: none stated.
- Depends on: P08-27, P08-28.
- Place: Methods, lines 740 to 753; "Event versus polling-based engine", lines 898 to 1001 (both columns); Figure 8,
  lines 942 to 983.

## P08-30. A runner runs many processes in one thread by coroutines and checkpoints each process (X-088 aiida-2020)
- What it is: "Each runner has an internal event loop, which allows it to run multiple AiiDA processes concurrently in
  a single thread using coroutines (i.e., functions that can yield control during execution when they need to wait for
  some long-running action to happen ...). Additionally, each runner has access to a persister, which implements the
  logic to serialise and store the state of a process as a checkpoint (... serialising the process instance to YAML
  format and storing it in the database as an attribute of the corresponding node). This mechanism allows interrupted
  processes to be restarted, eliminating the need to re-execute code that was already run even if the runner is
  completely stopped."
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P08-33 (steps are the checkpoint grain of a work chain).
- Place: Methods, lines 715 to 733 (right column then left).

## P08-31. Calculations create data; workflows only orchestrate and return existing data (X-088 aiida-2020)
- What it is: a process is "any entity that handles input data to produce output data, and that is run by the
  engine". "calculations are defined as processes that create new data as output, given certain data as input";
  "workflows in AiiDA are solely tasked with the orchestration of subprocesses, calling calculations and/or other
  workflows in a certain logical sequence. Consequently, workflows are not allowed to generate new data, but can only
  return existing data". "This distinction is critical in the design of the provenance model": it separates "exactly
  how data was generated (the data provenance) from the logical provenance that captures the why of the data creation,
  i.e., which workflows drove the execution".
- Law: none stated beyond the rule quoted.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: a workflow cannot create data (lines 164 to 167).
- Depends on: none.
- Place: The engine, "Processes in AiiDA", lines 152 to 179 (right column).

## P08-32. Process functions: any function recorded by one decorator, but atomic and blocking (X-088 aiida-2020)
- What it is: adding `@calcfunction` or `@workfunction` to a Python function signals "that any time the function is
  called, its execution should be recorded in the provenance graph, linking up the inputs passed and the outputs it
  produced"; a work function calling another process function is recorded as a caller-called link. Limits: "process
  functions are executed on the local machine and since it is not possible to interrupt the execution of a Python
  function and resume it later, the local machine cannot be shut down, rebooted or disconnected from the network until
  the process is finished"; the interface "restricts what code can be executed, as it has to be written in Python";
  "its execution is atomic and blocking. Therefore, if workfunctions are used to implement complex workflows calling
  many long-running calculation jobs, intermediate progress within the function body cannot be persisted ... if the
  process is interrupted ... all progress is lost".
- Law: none stated.
- Sizes: workflows "that can last for days (e.g., in the case of molecular-dynamics simulations)" (lines 212 to 213).
- Conditions: the function must accept and return AiiDA datatypes (lines 209 to 211).
- Cannot do: interruption and resumption; non-Python code without subprocesses (lines 214 to 225).
- Depends on: P08-37.
- Place: "Process functions", lines 186 to 230 (left column); "Interruptible workflows", lines 222 to 230 (right
  column).

## P08-33. Work chains: steps in a declared outline, the engine takes control back and persists state between steps (X-088 aiida-2020)
- What it is: "Work chains allow users to specify units of work (like the processing of data or the submission of
  subprocesses) as steps. The logical outline of the steps (i.e., their sequence, possibly including while and if/else
  logic) is defined in the process specification. By design, the execution of the workflow is managed by the AiiDA
  engine that gets back control between steps, executing the next one only when all subprocesses have finished. Most
  importantly, between steps the engine persists the workflow state to the database. Therefore, if the engine is
  stopped no progress is lost and, upon restarting, the engine will continue the workflow execution from the last
  persisted step (or the engine will keep waiting for running subprocesses, if any)." Inputs and outputs "(including
  information like their type or whether they are required or optional) can be declared in the process
  specification"; "Work chains are thus self-documenting"; "the specification is machine-readable and can be
  automatically rendered in multiple formats". Composition: "lower-level work chains implemented to solve specific
  tasks that are often code-dependent, like error handling, restarting or automatic tuning of parameters. Higher-level
  work chains can then wrap around these, directly exposing all inputs of the lower-level workflows or only a few, with
  the others being determined by the workflow logic", so as to deliver "fully automated turn-key solutions that require
  only minimal inputs". A context (`ctx`) "is persisted between the logical steps and can be used to transfer
  information between them" (SI, lines 1276 to 1280).
- Law: none stated beyond the rule quoted.
- Sizes: the SI example: a Fibonacci work chain with N = 5 gives f5 = 5, with each addition a recorded calculation
  function (lines 1265 to 1391).
- Conditions: the next step runs "only when all subprocesses have finished" (line 239).
- Cannot do: none stated.
- Depends on: P08-30, P08-32.
- Place: "Interruptible workflows: work chains", lines 231 to 282 (right column then left); SI C, lines 1259 to 1391.

## P08-34. Calculation jobs: external codes run through schedulers, with input writing and output parsing as plugins (X-088 aiida-2020)
- What it is: the CalcJob class manages "the execution of external codes, commonly run via a job scheduler and
  optionally on a remote machine". Plugins "define how the required raw input files are constructed from the AiiDA
  datatypes". "Once submitted, the engine takes over and performs all the necessary steps to run the calculation to
  completion. These include uploading the raw input files, submitting the job to the scheduler, querying the job state
  and waiting for it to finish, and finally retrieving the files to be stored locally." The retrieved files can be
  parsed by a parser plugin into AiiDA datatypes: "The explicit parsing into AiiDA datatypes makes the outputs
  interoperable among different codes and allows for their direct reuse as inputs of new calculations."
- Law: none stated.
- Sizes: none stated.
- Conditions: AiiDA "comes with built-in support for most well-known and used job schedulers" and reaches resources
  "either locally or over SSH" (lines 122 to 125).
- Cannot do: none stated.
- Depends on: P08-47 (plugins).
- Place: "Running on external computers: calculation jobs", lines 232 to 244 (left column) and 187 to 196 (right
  column).

## P08-35. Transient failures retried with exponential back-off; repeated failure pauses the process for a person (X-088 aiida-2020)
- What it is: "we implemented optimised algorithms to automatically reschedule failed tasks through an
  exponential-backoff mechanism, recovering from common transient errors such as connection issues. If the task fails
  multiple times consecutively (for example because the remote machine went offline), the process is automatically
  paused. The process can be resumed effortlessly by the user when the issue is resolved, and the AiiDA engine ensures
  that no data loss occurs as the calculation resumes from where it was paused." SI: "if repeated consecutive failures
  occur, the calculations are paused such that the problem can be investigated by the user".
- Law: exponential back-off (no base or cap stated).
- Sizes: none stated (the number of consecutive failures before a pause is not given).
- Conditions: applies to "common transient errors" (lines 201 to 202).
- Cannot do: none stated.
- Depends on: P08-30.
- Place: lines 198 to 208 (right column); SI A, lines 1204 to 1211.

## P08-36. Connection pooling, a minimum interval between new connections, and a cached view of the scheduler queue (X-088 aiida-2020)
- What it is: "to avoid overloading remote machines with connections, rendering them potentially unresponsive also to
  other users, AiiDA implements a connection pooling algorithm. Connections to the same computer are grouped and new
  requests are funnelled within existing open connections, if available. If no connection is open and a new one needs
  to be created, AiiDA guarantees that a configurable minimal time interval between them is respected. For similar
  reasons, AiiDA caches the list of jobs in the scheduler queue and respects a minimum (configurable) timeout when
  refreshing their state."
- Law: none stated.
- Sizes: the benchmark used a 5 s minimal interval to imitate the old engine's polling; "an interval of zero is
  optimal" for the local host (lines 947 to 951).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: lines 210 to 220 (right column); lines 947 to 951.

## P08-37. The provenance graph: typed nodes, typed and labelled links, validation and cardinality rules (X-088 aiida-2020)
- What it is: processes and data are vertices ("nodes"); edges ("links") connect them; output data used as input
  makes "extensive graphs". Node types form a hierarchy (Node; ProcessNode and Data; CalculationNode and WorkflowNode;
  CalcJobNode, CalcFunctionNode, WorkChainNode, WorkFunctionNode), mirrored in Python classes, so that a query can
  target a type "or a set thereof". Link types: INPUT_CALC, INPUT_WORK, CREATE (calculation output), RETURN (workflow
  output), CALL_CALC, CALL_WORK. "Due to their semantic meaning, link types impose precise validation rules. First, a
  link type requires specific node types at its two endpoints. In addition, cardinality rules are defined": "a data
  node can be created by at most one calculation, while it can be returned by multiple workflows; a process can be
  called by at most one workflow, while a workflow can call an arbitrary number of subprocesses". "the link labels of
  input nodes to a given process must be unique, to guarantee that each input can be uniquely identified. The same
  applies to the output nodes of a process." Common node properties: creating user, creation and modification times,
  optional computer, label, description.
- Law: the cardinalities, Figure 4: 0..1 and 0..* at each link end, a dagger where labels must be unique (lines 365 to
  380).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P08-31.
- Place: "The provenance model", lines 293 to 403 (both columns); Figures 2 to 4.

## P08-38. Two layers of provenance: a data DAG by causality and a logical graph that may cycle (X-088 aiida-2020)
- What it is: "The subgraph composed exclusively of data and calculation nodes together with the links that connect
  them forms a Directed Acyclic Graph (DAG). The acyclicity is a direct result of calculations only having outgoing
  links to data they created: output nodes are always generated as a result of execution and therefore, because of the
  causality principle, cannot also simultaneously be part of the inputs of the process itself or of any parent process
  in the graph." This is the data provenance, "an exact record of the origin of the data". The logical provenance
  (data and workflow nodes, with CALL_WORK links) "is not acyclic": "return links are not bound by the causality
  principle"; "a workflow selecting one of its inputs based on some criteria will have a return link to that input,
  which introduces a cycle". The two layers "share data nodes and are interconnected by CALL_CALC links"; the separation
  allows "to select the granularity for the inspection of the provenance graph". Because the data layer is a DAG, the
  query language defines an ancestor as any node reached following its links backward, and descendants forward.
- Law: acyclicity follows from "the causality principle" (lines 410 to 415).
- Sizes: none stated.
- Conditions: the DAG property holds for the data-and-calculation subgraph only (lines 407 to 417, 432 to 437).
- Cannot do: none stated.
- Depends on: P08-31, P08-37.
- Place: "Logical and data provenance", lines 405 to 437 (left column) and 382 to 391 (right column); Figure 2.

## P08-39. Node content immutable once stored; mutable tags kept apart; large content outside the database (X-088 aiida-2020)
- What it is: two stores: "a filesystem repository and a relational database (where any JSON-serialisable key-value
  pair can be saved". Properties in the database ("attributes") "are fully and efficiently queryable"; properties "that
  do not require querying and/or are very large in size, such as large arrays or raw files, are better stored in the
  repository so as not to overburden the database. Attributes and the files in the repository are immutable once the
  node is stored, since together they define the 'content' of the node and allowing them to be changed would
  invalidate the provenance of descendants." "Extras" are mutable key-value pairs that "can be added and/or modified at
  any time", typically "to tag nodes with custom properties that can, for example, be used for more selective
  querying".
- Law: "allowing them to be changed would invalidate the provenance of descendants" (lines 409 to 410).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P08-37.
- Place: "Node properties", lines 393 to 416 (right column).

## P08-40. Reproducibility needs every input and the code; code stored or referenced by version (X-088 aiida-2020)
- What it is: "By automatically recording all data transformations through a process together with all the inputs it
  consumed, the produced graph is in principle fully reproducible. This of course depends on all relevant inputs being
  stored as well as the code that was ran by the process. The actual source code of process functions is stored by
  AiiDA in the repository; for all other processes the code is referenced indirectly by storing both the version of
  AiiDA and of the relevant plugin in the attributes of the process node."
- Law: none stated.
- Sizes: none stated.
- Conditions: "in principle" (line 421); full only for process functions, whose source is stored.
- Cannot do: for calculation jobs and work chains the code itself is not stored, only versions (lines 425 to 428).
- Depends on: P08-26.
- Place: "Reproducibility and efficiency", lines 418 to 428 (right column).

## P08-41. Caching: a calculation with the same hash of inputs is not run again; its outputs are cloned and linked (X-088 aiida-2020)
- What it is: "If the engine is asked to launch a calculation, it can first check in the database if a calculation
  with the exact same inputs has already been performed. In that case, the engine can simply reuse the outputs".
  "AiiDA uses the concept of hashing, where the whole content of a node is mapped onto a single short hexadecimal
  string": BLAKE2b, "a relatively low computational cost combined with an overwhelmingly unlikely probability of hash
  collisions", so "any two nodes with the same hash can be assumed to be identical". The hash covers "the immutable
  node attributes and the file repository contents. In addition, for a calculation node the hashes of all its inputs
  are also included, such that looking for calculations with identical inputs can be done merely by looking at the hash
  of the calculation itself." "As soon as a node is stored and it becomes immutable, its hash is computed and stored as
  a node property, making it queryable." On a hit the engine "clones the output nodes of the existing calculation and
  links them to the new calculation"; this "results in the same provenance graph as if the calculation had actually
  been run", with extras naming the cache source. Users "can activate it for all calculation types or only for specific
  ones". Use: "If any calculation fails, the workflow that launched it fails as well. If the error can be resolved
  (e.g., because it was due to a bug in the workflow), the workflow can be fixed and simply rerun from scratch: thanks
  to the caching mechanism, it will effectively continue from where it previously failed without repeating successful
  calculations."
- Law: equality of the hash of (immutable attributes, repository content, hashes of all inputs) stands for equality of
  the calculation (lines 1017 to 1031).
- Sizes: none stated.
- Conditions: requires immutability once stored (P08-39); "since the inputs are identical, we already know what the
  outputs are going to be" (lines 435 to 437); the extra properties make cached calculations identifiable "(mostly for
  debugging purposes)" (lines 1042 to 1045, 990).
- Cannot do: none stated.
- Depends on: P08-39, P08-37.
- Place: "Reproducibility and efficiency", lines 429 to 442; Methods, "Caching", lines 1003 to 1045 (left column) and
  992 to 1000 (right column).

## P08-42. A query builder: queries as subgraph patterns in Python, translated to SQL, independent of the backend (X-088 aiida-2020)
- What it is: direct SQL on the provenance graph means "queries that are long and cumbersome even for database
  experts", and "the exact query structure depends on the specific implementation choices of AiiDA, that could change
  between versions"; ORM queries "still depend on the specific database schema and have essentially the same complexity
  level as the native ones". The query builder lets users "express any query on the provenance graph using a familiar
  Python syntax that is automatically translated into an optimised SQL query"; "Essentially, this is the problem of
  subgraph isomorphism, which, given two graphs G and H, consists of finding all the subgraphs within G that are
  isomorphic to H. Here G is the entire AiiDA provenance graph and H is the subgraph represented by the query". Filters
  on node types, link directions, link types and labels, node properties; projections return a subset of properties;
  results come back as Python objects. Ancestor and descendant queries at any distance (P08-45).
- Law: none stated beyond the subgraph-isomorphism definition (lines 488 to 494).
- Sizes: Figure 5 example: one query, four matching subgraphs (lines 455 to 456); SI example returns pairs (threshold,
  energy) (lines 1243 to 1249).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P08-37, P08-43.
- Place: "Database abstraction and querying language", lines 444 to 494 (left column) and 438 to 460 (right column);
  Figure 5, lines 500 to 531; SI B, lines 1228 to 1299.

## P08-43. A backend-independent front end over two ORM implementations (X-088 aiida-2020)
- What it is: the two ORM backends exist "mostly" for historical reasons: the API "was tightly coupled" to Django; the
  query builder used SQLAlchemy, which then supported JSONB. "extensive work was performed to decouple the backend ORM
  from Django-specific constructs, and to create a new layer of backend-independent AiiDA frontend classes"; all
  functionalities "were critically revised and updated so as not to rely anymore on backend-specific logic but to use
  general backend-independent interfaces instead. As a consequence, in the current version of AiiDA the user interface
  does not depend anymore on the chosen backend. Additionally, implementing new ORM backends is now greatly streamlined
  and simplified." SI: "This new ORM interface provides a stable API for the user, independent of the backend
  implementation".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: lines 462 to 492 (right column); SI A, lines 1180 to 1188.

## P08-44. Attributes in a native JSON column instead of an entity-attribute-value table (X-088 aiida-2020)
- What it is: node attributes have a schema that "depends on the node type and cannot be statically defined, which is
  in direct conflict with the modus operandi of relational databases". The earlier "extended entity-attribute-value
  (EAV) table" worked but "comes with an increased storage cost and significant overhead in the (de-)serialisation of
  data, reducing the querying efficiency". JSONB reduces storage "in two ways: (a) the data itself is stored more
  compactly as it is reduced from an entire table to a single column and (b) database indexes can be removed while
  still providing a superior query efficiency"; speed comes from "(a) less transferred data from the database to AiiDA,
  and (b) a reduced cost of deserialising the raw query result into Python objects".
- Law: none stated.
- Sizes: storage of 10,000 crystal structures (PostgreSQL 9.6.8): "a decrease in storage space of almost two orders of
  magnitude" (lines 836 to 838); Figure 6(a) caption: JSONB "reduces the required space by a factor of 1.5 compared to
  the raw file size and a factor of 25 compared to the EAV-based schema" (lines 873 to 878; the plain copy shows 18373,
  718 and 435 among the bar labels, lines 858 to 867, unit MB). Queries on a database of 7,318,371 nodes, a subset of
  300,000 crystal structures, PostgreSQL 10.10, Intel i7-5960X, 64 GB, cold caches (lines 853 to 855, 791 to 793, 880).
  Table I (rows, MB): cell EAV 255,671 rows 71 MB, JSONB 19,667 rows 8 MB; kinds EAV 537,303 rows 150 MB, JSONB 19,667
  rows 11 MB; sites EAV 15,352,241 rows 4412 MB, JSONB 19,667 rows 201 MB (lines 791 to 801). Sites query: total time
  "75 times smaller", SQL time "roughly 6.5 times smaller" with JSONB (lines 810 to 814, 883 to 886); the plain copy
  shows 1637.76 and 32.21 (s) among the bar labels (lines 858 to 866; their assignment to bars is not legible there).
- Conditions: "The increased final speedup at the Python level is due to the fact that in the EAV based schema there is
  the overhead of serialising the attributes at the Python level" (lines 815 to 818). Cold database (line 880).
- Cannot do: none stated.
- Depends on: P08-39.
- Place: Performance, "EAV replaced by JSONB", lines 772 to 886 (both columns); Table I; Figure 6.

## P08-45. Ancestors and descendants by a closure computed on the fly, not a stored table of all paths (X-088 aiida-2020)
- What it is: early versions "computed and stored the transitive closure (TC) of the graph (i.e., the list of all
  available paths between any pair of nodes) in a separate database table", giving ancestor and descendant queries
  "with time complexity O(1) independent of the graph topology and the number of hops". But "the typical size of the TC
  table is significant even for moderately sized provenance graphs, and quickly has an adverse effect on the general
  performance of the database"; "the time needed to store a new link also increases, as the TC is updated with
  automatic triggers at each update of the links table. This becomes more expensive as the table grows because table
  indexes need to be updated as well." AiiDA 1.0 computes it "lazily, or on-the-fly (OTF)", "via SQL common table
  expressions to recursively traverse the DAG": it "greatly reduces the time required to store new links and does not
  require any disk space for storing the TC, albeit at the cost of slightly slower queries".
- Law: stored closure: O(1) per query, the cost moved to storage and to every link insert; on the fly: a recursive
  traversal per query (lines 831 to 851, 888 to 891).
- Sizes: "a subset of just one million nodes from the database generated in Ref. [12] has 226 million rows in the TC
  table, corresponding to 200GB on disk" (lines 839 to 841). Benchmark: N binary trees of depth and breadth 2 or 4;
  query for all descendants of 50 top-level nodes; "the number of trees does not affect the query efficiency"; TC-TAB
  query time increases with depth and breadth; for TC-OTF "the topology of the graph has little impact"; "the TC-TAB is
  faster than the TC-OTF, albeit by just a factor of two" (lines 903 to 919, 888 to 891). Figure 7(c) axis: up to
  10,000 trees, CPU time in ms (lines 922 to 940).
- Conditions: the on-the-fly cost is small "since the typical graph topology is relatively shallow and often composed
  of (almost) disjoint components": "the vast majority of nodes only have a handful of ancestors and descendants and
  these can be reached in a relatively small number of hops" (lines 891 to 901; Figure 7(a) and (b), one million
  nodes). "Note that this holds for these particular topologies, which match that of typical AiiDA provenance graphs,
  but is not necessarily the case for more complex graph topologies" (lines 917 to 919, 888 to 889). "Very often ... one
  is only interested in the neighbours directly adjacent to a certain node" (lines 822 to 824).
- Cannot do: the on-the-fly closure is not shown for deep or dense topologies (lines 888 to 889).
- Depends on: P08-38.
- Place: Performance, "On-the-fly transitive closure", lines 821 to 919 (both columns); Figure 7, lines 922 to 940.

## P08-46. A stateless web interface over the same query layer (X-088 aiida-2020)
- What it is: for users "without full access to the machine", a REST API, "a stateless protocol". Endpoints give
  nodes, their properties and their incoming and outgoing links. "Nodes are identified by their UUID ... to ensure that
  resources are uniquely identifiable even if data is shared and then made available by a different server." A request
  "is translated into a database query using AiiDA's query builder"; results "are paginated to facilitate downloads of
  large amounts of data without overloading the server". Node-type-specific endpoints give raw inputs and outputs or
  other formats.
- Law: none stated.
- Sizes: none stated.
- Conditions: the query builder "is the preferred approach when one has direct access to the machine" (lines 536 to
  538).
- Cannot do: none stated.
- Depends on: P08-42.
- Place: "The REST API", lines 533 to 578 (both columns).

## P08-47. Plugins found by entry points and listed in a registry (X-088 aiida-2020)
- What it is: the provenance graph and ontology are "intentionally domain agnostic"; extensions (data types, code
  interfaces with input generators and parsers, workflows, schedulers, transports and more) "are registered upon
  installation through entry points ... which allows them to be developed and installed completely independently of the
  AiiDA code base". "Plugin packages are encouraged to namespace their entry points by prefixing them with the package
  name to avoid overlap". Earlier, plugin code "had to be placed in the source tree of AiiDA itself, tightly coupling
  the development cycle of the core code and of the plugins" (SI, lines 1211 to 1216). A registry lists known packages,
  each pointing to a JSON file kept by its developers; "the registry website is automatically built through continuous
  deployment".
- Law: none stated.
- Sizes: "ten groups are currently defined" (line 611); March 2020: "47 plugin packages, covering over 90 different
  simulation codes and providing around 80 workflows" (lines 685 to 687).
- Conditions: publication on the package index "is not required"; local or private packages register the same way
  (lines 572 to 576).
- Cannot do: none stated.
- Depends on: none.
- Place: "The plugin system", lines 580 to 615 (both columns); lines 682 to 693; SI A, lines 1208 to 1220.

## P08-48. Data kept readable across versions by automatic migrations, each tested (X-088 aiida-2020)
- What it is: performance "often requires changes to existing data layouts", while data "should be accessible also
  years after it has been produced". "AiiDA can automatically migrate data across code versions without the need of
  human intervention"; "to guarantee that all migrations are correct and thus avoid the potentially irreversible
  corruption of user data, the integrity of each migration is verified by automated individual unit tests". Exported
  archive files are "not concerned with the database schema but merely with the data itself", so "the database
  migrations cannot be reused, but instead separate migrations in Python had to be developed". Python 2 support was
  kept after its end of life as "a grace period".
- Law: none stated.
- Sizes: "42 migrations per backend implemented in v1.0" (lines 653 to 654); Python 2 supported "for another 6 months"
  after January 2020 (lines 624 to 626).
- Conditions: "While the development and maintenance effort for these migrations is significant, they are essential"
  (lines 662 to 664).
- Cannot do: none stated.
- Depends on: none.
- Place: "Data longevity", lines 637 to 670 (left column) and 616 to 628 (right column).

## P08-49. Every change through review and an automatic test suite (X-088 aiida-2020)
- What it is: all contributions "go through its pull request system", which "facilitate[s] the review and improvement
  of the suggested changes before they are accepted"; "each code commit triggers the running of a suite of over 1000
  unit and integration tests that verify that the changes do not break existing functionality".
- Law: none stated.
- Sizes: "over 1000 unit and integration tests" per commit (lines 627 to 628).
- Conditions: "crucially important to guarantee the longevity of the project as the codebase and number of contributors
  keep growing" (lines 629 to 631).
- Cannot do: none stated.
- Depends on: none.
- Place: "Code quality, testing and continuous integration", lines 617 to 635 (left column).

## P08-50. Design changes proposed and argued in a kept record (X-088 aiida-2020)
- What it is: modelled on Python Enhancement Proposals: "a repository to host new AiiDA Enhancement Proposals (AEPs)
  ... and a standardised protocol to provide new suggestions. Discussions on each suggested AEP ... remain available
  also after approval, allowing to go back and review the reasoning that justified specific design decisions." They
  "extend the discussions on the future roadmap of the code to all interested users, beyond the pool of core
  developers".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: lines 695 to 708 (left column).

Read but not written as mechanisms: the title page and affiliations (lines 1 to 31); the architecture figure (lines 130
to 147, described in P08-27 and P08-42); the interoperability list of libraries and databases (lines 630 to 649); the
outreach (14 tutorials, schools and workshops in 2017 to 2019; tutorial texts with preconfigured virtual machines;
documentation and a mailing list; lines 651 to 680); the conclusions (lines 672 to 711, a summary of the above); code
and data availability, acknowledgements, author contributions and competing interests (lines 1002 to 1074); the
bibliography (lines 1076 to 1168, 31 entries); SI A (lines 1169 to 1227) is written into the entries above where it adds
to them.
