# CARRY-S5a: published, engineered systems (papers), first part, carried into the kit's terms

Session S5a of step 3 of the kit's final-design round (Fable), 10 December 2026, on the brief
`research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. His words (`KIT-FINAL-DESIGN-STATE.md` lines 7 to 21;
`KIT-REDO-STATE.md`, "His words for this round") outrank this file.

**Standing. Nothing here was run, built, simulated, fetched or tried. Nothing is designed, chosen, ranked or judged.**
Every size given for the kit is arithmetic on a field's law with the numbers named in the line, and is marked
[mine]. Where a line says "for illustration" the numbers show a law's shape and are not estimates of the kit.

**Accounts carried** (375 entries). The old account `FIELD-PUBLISHED-SYSTEMS.md` by the rows of `STEP1-MAP.jsonl`:
A4-001 to A4-091, A5-001 to A5-096, A6-001 to A6-101 (288 rows; 37 of them are notes of what had not been read).
The new accounts: `ACC-P05-published.md` (P05-1 to P05-21) and `ACC-P06-published.md` (P06-1 to P06-20), the two
halves of one text; `ACC-P07-published.md` (P07-1 to P07-15; partial: its second text has no entry);
`ACC-P11-published.md` (P11-1 to P11-19; partial: its second text has no entry); `ACC-O4-published.md` (O4-1 to
O4-12; partial: one text stopped by the platform's safety check, one not written): 87 entries. Nothing beyond what
those three partial accounts hold was opened. The accounts P08, P12 and P13 are session S5b's.

**Marks.** [opened] I opened the plain copy at the lines named, in this session. [account] taken from the account
entry; the place was not opened by me. [mine] my own arithmetic or inference, which no text states. Places are line
numbers of the copy the account numbers by (`squeezed.txt`, `text-from-xml.txt` or `text.txt`) in the text's folder
under `research-runs\kit-redo-2026-12-07\published-systems\`.

**The kit's quantities** are those of `TRANSFER.md` section 2 (Q1 to Q14, R1 to R3); "the record" is `TRANSFER.md`.
Symbols for the kit: p workers at once; N the places of a job; s the share of elapsed time in steps every piece
passes one at a time (Q12, not measured); P the tokens of a prefix; r and w the weight on the plan's meter of a
token read from the cache and of one written to it, against a fresh input token (Q3, not measured); n the places one
prefix serves before it lapses (Q4); q the share of first attempts that pass (Q8, not measured).

**Groups.** The ten of the record's section 3, and groups first named by earlier sessions: `new: locating` and
`new: invalidation and reuse` (S1), new: when the plan is made (S2), new: measuring the result (S7), new: one narrow
interface between the parts (S5b), new: selection turned into training (S5b), new: the platform's forms of a worker
and new: enforcement outside the model (S4b). No group is first named here.

Contents: part 1 the genome systems at width, S5a-1 to S5a-15 · part 2 workflow engines, volunteer computing and
short runs, S5a-16 to S5a-27 · part 3 the research systems of the old account and the planners, S5a-28 to S5a-36 ·
part 4 three agent systems read in this round, S5a-37 to S5a-54 · part 5 the five lists (a) to (e).

---

## Part 1. The genome systems at width

### S5a-1. Independence is made before the work: equal pieces with fixed borders, every later step run per piece
- From: `FIELD-PUBLISHED-SYSTEMS.md` C1: A4-031, A4-032, A4-033, A4-034, A4-039, A4-041, A4-044; C2: A4-045;
  "in common": A4-063; C9: A6-010; C4 added: A6-028, A6-048 (churchill-2015 lines 25 to 31, 48 to 55, 66 to 72;
  gatk-spark-2018 lines 54 to 59; nothaft-thesis-2017 lines 460 to 474).
- In the field: five steps on one genome; only the first is independent by nature: the reads "can in theory be
  mapped ... independently of one another", and "The remaining steps ... are not embarrassingly parallel by nature
  and, as such, required the development of novel approaches" (line 66) [opened]. Three cuts of the same job:
  by natural unit (24 chromosomes: "utilization of more than 24 CPU cores cannot improve performance", the largest
  "approximately 5 times larger" than the smallest, line 66); by intervals with three merges into one file ("These
  three lengthy single-threaded processes counteract the savings ... average CPU utilization is less than 30%",
  line 53); by equal regions "with fixed boundaries" in which "Nearly all inter-process dependencies in the workflow
  have been removed, including elimination of two major merge points" (lines 67, 48) [opened]. **Law:** scaling is
  "only limited by the need for a few synchronization points and the inherently serial steps (for example,
  deduplication cannot start until all FASTQ file pairs have been aligned)" (line 52); measured, it "closely matches
  that predicted by Amdahl's law ... a speedup in excess of 13-fold between 8 and 192 cores", while the other two
  "showed modest improvements between 8 and 24 cores (2-fold), reaching a maximal 3-fold plateau at 48" (line 28)
  [opened]. Sizes: processor use 92 % against 46 % and 30 % on one 48-core server; twice and four times as fast, ten
  times a serial run with built-in multithreading (line 25); 3 hours on 192 cores, under 1 hour 50 minutes on 768
  (line 28) [opened]; 1,088 samples in under 7 days on 400 machines, 9 minutes a genome (A4-041) [account]. The second system casts
  the same job as one map task per chunk, a sort and grouping by region done by the framework between the phases,
  and one reduce task per region (A4-045; halvade-2015 lines 41 to 46) [opened].
  Conditions: the pieces can be processed independently ("this split-and-merge pattern only works when the data
  chunks can be processed independently of one another", gatk-spark-2018 lines 57 to 58) [opened]; the content has
  a coordinate along which what is near is known ("lack data dependencies ... or have well defined spatial
  communication patterns", A6-028) [account]; memory for as many pieces as slots ("there may not be enough memory
  available to process as many segments as cores", line 69) [opened]. Cannot: the items set aside at the borders are
  not analysed further; the comparison pipeline's authors had stated that parallelising the cross-unit step "was not
  possible" in their design (line 49) [opened].
- In the kit: the cut of a job into places before any worker starts (the record's group 1, points 1 to 3). As a
  rule: the cut is by a fixed rule into pieces of about equal work whose borders do not move; every step after the
  cut (write, check, look) runs per piece; each step that all pieces pass one at a time is listed, and removed where
  one of the field's devices exists for it (S5a-2, S5a-3, S5a-8).
- Law carried: speed against one line of the same work = 1/(s + (1 - s)/p), as the record has it. p: one-request
  workers at once (R3). s: the spanning piece, the whole check and the hand-back over the whole. No counterpart: the
  genome's coordinate, which fixes what is near.
- Condition carried: met by choice: a piece's inputs can all be fixed before it starts. Broken: code has no
  coordinate that bounds what a place needs (the problem's; S1's field). Not known: s for any job (Q12).
- Size carried: from the paper's two ratios, by the formula [mine]: 13-fold from 8 to 192 workers gives s of about
  0.5 % of the one-worker time; a 3-fold ceiling over the 8-worker run gives s of about 6 % (check: it predicts 1.8
  from 8 to 24, the paper says 2). The three devices cut the serial share about twelve-fold. In the kit the same two
  values give 3.9 against 3.4 at p = 4 and 40 against 13 at p = 50 [mine, for illustration]: at the width a window
  sustains (R3) the price of s is small, and it is large only in a burst.
- Group: 1.
- Competes with, depends on: the record's row 11 (who draws the borders); depends on S5a-2 and S5a-3 for what the
  cut cannot make independent, and on S5a-5 for the number of pieces.
- Opened: churchill-2015 `text-from-xml.txt` lines 25, 28, 30, 48, 49, 52, 53, 66, 67, 69; gatk-spark-2018
  `text.txt` lines 54 to 59; halvade-2015 lines 41 to 46. A4-041, A6-028 and A6-048 not opened.

### S5a-2. What crosses a border: a piece of its own, a copy in both pieces, or a read-only margin
- From: C1: A4-035, A4-036; C2: A4-047; "in common": A4-066; C4: A5-014; C11: A6-025; C4 added: A6-034, A6-035
  (churchill-2015 lines 49, 72, 89; halvade-2015 lines 42, 46; nothaft-sigmod-2015 lines 454 to 469, 481 to 518;
  adshcspark-2019 lines 145, 233 to 245; nothaft-thesis-2017 lines 1792 to 1866, 2427 to 2490).
- In the field: three devices for the same trouble. (i) **A piece of its own:** "The addition of an artificial
  chromosome strictly for reads spanning subregions (including interchromosomal reads) allows for parallelized
  deduplication without the need for a costly merge step" (churchill line 49) [opened]. (ii) **A copy in both:**
  "For individual or paired-end reads that span the boundary of adjacent chromosomal regions, two intermediate
  key, value pairs are created, one for each chromosomal region. This redundancy ensures that all required data
  ... is available for each reduce task"; a finding then called twice gets a unique name "or, optionally, retains
  only the variant with the highest ... quality score. Such overlapping variants are rarely observed" (halvade
  lines 42, 46) [opened]; the cluster engine's second join likewise "replicate[s] keys that cross partition
  boundaries into both partitions" (A5-014) [account]. (iii) **A margin:** "at both ends of each region, we include
  a 3 kilobase overlap of the adjacent region. This overlap acts as a 'buffer zone'" (churchill line 72); a finding
  made twice is assigned "based solely on the location of the variant call and its position relative to the fixed
  subregion boundaries" (line 89) [opened]. **Law of the margin's width:** none stated; measured in one system:
  agreement with the one-machine run 99.97 % to 99.99 % with no margin, highest at a margin of 512 KB on blocks of
  128 MB and unchanged at 1,024 KB (A6-025) [account; the table's "512 KB" row found at line 272, the figures not
  opened]. Making the coupled sets disjoint: targets are merged until "no two targets overlap", so that each item
  belongs to "either one or zero" targets and is treated once (A5-014); the merged set is built in parallel by a
  merge that compares only the last region of one sorted set with the first of the next (A6-035) [account].
  Conditions: independence "as long as the regions are far enough apart" (nothaft-sigmod-2015 lines 465 to 469)
  [opened]. Result: (i) with (iii) gives a result identical at any width; (ii) gives 99 % agreement (S5a-4).
- In the kit: an item that belongs to two places (a changed signature, a shared name). (i) is the record's spanning
  piece, done first with both sides together; (iii) is the neighbour's side given as fixed, read-only text; (ii) is
  the same item written by two workers and reconciled afterwards. As a rule the kit could follow for forming the
  spanning piece: the reaches of spanning items are merged until no two overlap, so that every place belongs to one
  coupled set or none.
- Law carried: for (iii), a finding in a margin belongs to the piece that owns its position, by position alone: in
  the kit a change proposed to text inside a margin is dropped by a program and the owner's stands. For (ii) no law:
  the field keeps both or the better-scored; among model sessions the reconciling step is where the measured
  failures sit (the record's group 10: 16 % against 62 %).
- Condition carried: (i) needs a program that finds every spanning item: not known (the structure-of-code field).
  (iii) needs the neighbour's side fixed before the piece starts: a choice. (ii) breaks the record's "never two
  writers on one text".
- Size carried: margin over piece in the field: 3 kb on a 3 Mb example region (0.1 %) and 512 KB on 128 MB (0.4 %)
  [mine]; there the margin is nearly free. In the kit a margin is paid in tokens by every request that carries it;
  its one measured size is the record's 130 tokens for one constructed setting. To be measured: reads across a
  border per place (the record's measurement 14).
- Group: 1; also 10.
- Competes with, depends on: (i) against (ii) is the record's row 6 in another form; depends on S1's blocks for
  what a program can find.
- Opened: churchill-2015 lines 49, 72, 89; halvade-2015 lines 42, 46; nothaft-sigmod-2015 lines 465 to 469. The
  dissertation's join and merge (A6-034, A6-035) and adshcspark's figures not opened.

### S5a-3. A figure that needs the whole is gathered in parts, merged as a small table, and applied in parts
- From: C1: A4-037; C4: A5-011; C8: A6-005; C4 added: A6-037 (churchill-2015 lines 50, 87; nothaft-sigmod-2015
  lines 420 to 428; gatk-2010 lines 131 to 137; nothaft-thesis-2017 lines 2297 to 2410).
- In the field: a correction that "requires examination of covariates across the entire sample" is made by
  "generating covariate tables for each subregion and merging them into a single recalibration table for the entire
  sample. Recalibration is then applied in parallel to each subregion, producing identical results to recalibration
  applied to a single merged" file; each parallel instance then "has input data from the entire genome rather than
  just its region" (churchill lines 50, 87) [opened]. The general form: "Instead of having data structures that are
  modified in parallel, we restructure our algorithms so that we only touch data structures from a single thread,
  and then merge structures in a reduce phase" (nothaft-sigmod-2015 lines 422 to 425) [opened]; a walker that can
  "merge together two reduce results" lets the engine run instances side by side and "ensure correct serial
  reassembly of the results from multiple threads in reference-based order" (gatk-2010 line 136) [opened]. Sizes:
  on 12 processors "only slightly more than one-twelfth the time of the single processing version" (gatk-2010 line
  159) [opened]; fixing the key at two covariates doubled the speed of making it, and inverting the table once per
  key made each lookup a hash lookup (A6-037) [account]. Condition: the figure is a sum over the parts: the merge is
  table plus table (A5-011). What the merged table costs when it is large: "The broadcast introduces a serial step
  that runs for several minutes, as the multiple gigabyte mask table is broadcast to all of the nodes"
  (nothaft-thesis-2017 lines 3083 to 3086) [opened].
- In the kit: a fact every place needs but which is only known from all places together: the names in use, the
  faults seen so far in the job (the record's group 3, point 7), the reads registered across borders. As a rule: a
  program takes a small record per place, merges the records by key, and the merged table is given to every later
  request; nothing but the small tables is merged.
- Law carried: the merge has to give the same table in any order and grouping (a count, a set, a maximum). Holds
  for what a program can count. No counterpart: a figure made by a model reading several workers' outputs is not such
  a sum; the field of agent systems measures it at 57.9 % right (S5a-29).
- Condition carried: met for counts and sets. The cost of sending the merged table to all: in the kit it enters
  every prefix, and a changed table ends the cached part of each prefix it sits in unless it is appended after the
  shared part (Q4; S5a-13).
- Size carried: none computed. The field's serial step of "several minutes" is its own.
- Group: 1; also 8.
- Competes with, depends on: depends on S5a-13 for where the table is put; the record's group 6, point 1 (a).
- Opened: churchill-2015 lines 50, 87; nothaft-sigmod-2015 lines 420 to 428; gatk-2010 lines 136, 159;
  nothaft-thesis-2017 lines 3082 to 3086. A6-037 not opened.

### S5a-4. The same result at any width, set as a requirement and measured
- From: C1: A4-038, A4-040; C2: A4-052, A4-053; C4 added: A6-038 (churchill-2015 lines 31, 46, 70; halvade-2015
  lines 104 to 106; nothaft-thesis-2017 lines 3007 to 3066).
- In the field: "A parallel program is deterministic if, for a given input, every execution of the program produces
  identical externally visible output"; here "regardless of the scale of parallelization the final result is
  identical"; "non-determinism can be introduced at virtually every step ... if configuration parameters are not
  carefully selected" (the tool's own multithreading; its default sampling-down of the data) (line 46) [opened].
  Why it is required: "If determinism is not maintained, then different results could occur based on the available
  resources at the time of analysis" (line 70) [opened]. The weaker form, measured: "the variants found ... match
  99% with variants in the validation set created by a sequential run ... almost all the 1% different variants have
  a very low variant score", because "Certain tools ... produce slightly different results when they operate on only
  part of the data" (halvade line 106) [opened]. Sizes: sensitivity 99.7 % and accuracy 99.9988 %; the pipeline with
  the merges had the lowest false-discovery rate (0.39 %) "but failed to identify approximately 20,000 validated
  variants" (churchill line 31) [opened]. The rebuilt caller against the standard one, by the dissertation's table:
  recall 99.6 % against 99.9 % on substitutions and 96.1 % against 99.2 % on insertions and deletions (A6-038)
  [account; the account says the table's rows run together]. Cannot: changing the second phase's tools "will require
  modification to the source code" (A4-053) [account].
- In the kit: the record's group 1, point 5 ("the checks pass alike at any width") and its limit ("an identical
  result at any width cannot be had"). The field gives the requirement two measurable forms: exact, by using no
  source of chance inside a piece; and a share of agreement with the one-worker run, with a statement of where the
  differences lie.
- Law carried: a piece's result may not depend on which other pieces ran, in what order, or on the resources free
  at the time. In the kit: the outcome of a place's checks is compared between a run at width 1 and a run at width p.
- Condition carried: broken by the platform: a model's output differs from run to run; one text of this group ran
  every configuration three times because of "the inherent noise in LLM inference, even at 0 temperature" (S5a-52).
  So the comparison needs repeats at each width, to tell the width's effect from the spread between runs.
- Size carried: the field's 99 % with the differences in the low-score tail. For the kit: to be measured, as the
  share of places whose check outcome changes with width beyond what it changes between two runs at one width.
- Group: 1; also new: measuring the result.
- Competes with, depends on: depends on S5a-52 (repeated runs).
- Opened: churchill-2015 lines 31, 46, 70; halvade-2015 line 106. A6-038 and A4-053 not opened.

### S5a-5. More pieces than workers; the size of a piece has an optimum; a small job balances badly and can get slower with width
- From: C1: A4-042; C2: A4-046, A4-048, A4-050, A4-051; "in common": A4-064; C4: A5-008, A5-017, A5-019; C8: A6-003
  (churchill-2015 lines 72, 75; halvade-2015 lines 41, 45, 70, 88, 89, 100; adam-2013 lines 337 to 341, 595 to 607,
  786 to 810; nothaft-sigmod-2015 lines 597 to 604, 659 to 663, 723 to 725; gatk-2010 lines 128 to 130).
- In the field: **pieces outnumber workers:** regions at "twice the number of cores available ... leads to improved
  load balancing" (churchill line 72); "the number of map tasks ≫ the number of mappers" and "the number of reduce
  tasks ≫ the number of reducers" (halvade lines 41, 45): 1,552 chunks and 1,261 regions for 59 tasks at once (lines
  88, 89) [opened]. **Law of piece size:** "Very few, large chunks will lead to a high per-task runtime but an
  unevenly balanced workload, whereas many little files will result in a large task scheduling and tool
  initialization overhead. After extensive testing ... ∼60 MB leads to the lowest runtime" (line 70) [opened].
  **A small job:** with "only 225 map tasks and 469 reduce tasks ... A high parallel efficiency of ∼90% is obtained
  when using 8 worker nodes; the efficiency drops to ∼70% when using 16" (line 100) [opened]. **Width that slows:**
  a count that "executes in two minutes on a single node": "When running on the 128 machine cluster, approximately
  75% of the runtime was spent scheduling and broadcasting the task" (nothaft-sigmod-2015 lines 598 to 604)
  [opened]. **The number of tasks is tuned to the shared resource:** on 32 machines 500-way parallelism took 47 min
  10 s and 48-way 32 min 38 s, since "32 CPUs contend for access to the two disks" (adam-2013 lines 795 to 806)
  [opened]. **The cut is made when the data are written, not guessed when they are read:** the store "writes data to
  disk in regularly sized row groups" that can be "split into independent groups" (adam-2013 lines 337 to 341),
  read "without consulting metadata or checking for a file split" (nothaft-sigmod-2015 lines 723 to 725); the older
  form "must guess the proper partitioning", and with 1 GB a node an imbalance of one split (128 MB) "can lead to
  40% differences in loading between nodes" (adam-2013 lines 598 to 607) [opened]; 116 partitions of mean 105 MB,
  standard deviation 7.4 MB (A5-008) [account]. Shard sizes "are calculated by the ... engine and are based on the
  underlying storage characteristics ... and the demands on the system" (gatk-2010 line 129) [opened]. Sizes of the
  runs: 18.11-fold from 3 to 59 tasks at once, "a parallel efficiency of 92.1%", 48 hours to 2 hours 39 minutes
  (halvade line 89) [opened]; 88.5 % on a cloud cluster (A4-050) [account]. A task is run where its input already
  lies, "to minimize remote file access" (line 41) [opened].
- In the kit: the number of places of a round against the slots, and what one more piece costs. The field's "task
  scheduling and tool initialization overhead" per piece is, in the kit, the start of a request and the read of its
  prefix; its "runs where its input lies" is a place sent to a worker whose prefix is already in the cache.
- Law carried: time of a round is about the largest over workers of (the sum of its pieces) plus pieces times the
  fixed cost per piece; the first term falls and the second rises with the number of pieces [mine, from line 70]. In
  tokens the fixed cost per piece is P times r (Q3). No counterpart: equal pieces; places differ in work (S5a-10).
- Condition carried: met: pieces pulled one at a time by free workers. Not known: the spread of work per place
  (the record's measurement 12) and the fixed cost of a start in seconds (Q13) and in tokens (Q3).
- Size carried: pieces per worker in the field's own runs [mine, from its counts]: 2 as the stated rule (C1); 21 and
  26 at 92 % efficiency; 7 and 15 at about 90 %; 3.5 and 7 at about 70 %. At the kit's p = 4 [for illustration]: 28
  to 60 places kept the field near 90 %, and a job of about 14 to 28 places is where it fell to 70 %. The record's
  limit ("a job of a handful of places has nothing to balance") gets a number from these runs: below about 7 pieces
  per worker.
- Group: 1.
- Competes with, depends on: the record's row 7 (one place or a collection per request); S5a-7; S5a-10.
- Opened: churchill-2015 line 72; halvade-2015 lines 41, 45, 70, 88, 89, 100; adam-2013 lines 337 to 341, 595 to
  607, 795 to 806; nothaft-sigmod-2015 lines 597 to 604, 723 to 725; gatk-2010 line 129. A5-008's figures and
  A4-050's 88.5 % not opened.

### S5a-6. Many small single instances in place of one large multithreaded one
- From: C2: A4-049; "in common": A4-065 (halvade-2015 lines 67 to 69, 89, 92, 105; churchill-2015 line 75).
- In the field: the tools' own multithreading scales badly: on 16 cores "the maximum speedup gained by any of the
  ... modules, using 16 threads, is 10, with one module exhibiting no speedup at all. Most modules show good scaling
  behavior up to 4 or 8 threads"; "It is thus more beneficial to start multiple instances ... each instance using
  only a limited number of threads"; the count of instances "might be limited due to memory constraints" (halvade
  line 67) [opened]. Sizes: four instances of 6 cores on a 24-core node (line 89); 48 hours against 120 hours on one
  node, "a factor 2.5" (line 92) [opened]. The other system splits its input into many files "aligned using multiple
  single-threaded parallel instances", and 1,000,000 reads a file in place of 4,000,000 "results in increased
  alignment speed due to better load balancing" (churchill line 75) [opened].
- In the kit: one session that does several things in one window against several workers of one request each (the
  record's R1 and its remark on C2).
- Law carried: the field's reason is that one instance's gain per added thread falls. The kit's counterpart is
  stronger in tokens: a session's window grows with every request it makes, so each added step costs more than the
  one before (Q6: 13 to 39 tokens spent per token taken in). What bounds the count of instances: memory there, the
  meter's rate here (R3).
- Condition carried: met where the work of an instance needs nothing another instance holds in its window. Broken
  for a chain of true dependence.
- Size carried: the field's 2.5. For the kit the ratio is Q6's, measured on reading sessions only; for workers that
  write code it is the record's measurement 7.
- Group: 1; also new: the platform's forms of a worker.
- Competes with, depends on: the record's group 7, point 3 (when a pass ends); S5a-21 (a worker that carries on).
- Opened: halvade-2015 lines 67, 89, 92, 105; churchill-2015 line 75.

### S5a-7. The one shared list is read rarely and in bulk; the take is one atomic rename
- From: C3: A4-054, A4-056, A4-057, A4-058, A4-062; C3 added: A5-072; C3 added (code): A6-086, A6-087, A6-088,
  A6-093 (virtualflow-2020 lines 36, 57, 59, 124, 130; archive `VFVS`: `all.ctrl`, `prepare-todolists.sh`).
- In the field: "there is no direct communication between the processes running in parallel, which is key to
  perfect scaling behaviour without bounds"; linear on 18,000 mixed cores, up to 30,000, and "up to 160,000 CPUs"
  (line 36) [opened]; an earlier program was near-linear "only up to 256 cores" (line 130) [opened]. The one shared
  thing is the list of work: "most cluster file systems are too slow to work off a single simple task list ... it
  may take up to several seconds until one job sees the changes made to a file by another job. These latency
  problems also mean that file locking mechanisms do not prevent these clashes"; a master process or direct
  communication "in most cases ... results in sub-linear scaling behaviour, which normally worsens as more and more
  parallel running processes become involved". **The mechanism:** "minimize the number of instances that the
  parallel processes need to access the task list": "only a single access per batch system job"; a balancer hands
  out "collections of ligands as elementary components (rather than individual ligands)" and "takes into account
  the length of each collection" (line 59) [opened]. **Law, as worked there:** 10 jobs of 100 nodes of 24 cores for
  a week at 30 seconds an item: "the central task list needs to be accessed only 10 times per week to feed a total
  of 24,000 parallel running queues" (line 59) [opened]; 483,840,000 items, 48,384,000 times fewer accesses
  (A4-056) [account; the arithmetic checks: 24,000 x 604,800 s / 30 s]. Four levels (instance, job, job step,
  queue), "required to allow [it] to run on any type of cluster" (lines 57, 124) [opened]. In the code [account;
  the defaults named here were confirmed by search in the archive, see "Opened"]: the take is a rename of the list, which succeeds for one job
  only; arrivals wait a random 3 to 10 s; a loser sleeps 10 to 30 s and tries up to 1,000 times; a holder silent
  for 300 s is taken as dead; the list is split in pieces of 10,000 collections; queues are refilled in turn by the
  count of items, not of collections (A6-086 to A6-088). What it cannot do: a holder alive but stalled over 300 s
  loses the list and may later write its copy back; no central record says who took what (A6-093) [account].
  Depends on: every item independent of every other (A4-062).
- In the kit: the hand-out of places. The record's group 5, point 1 holds that a program decides far more starts a
  second than the kit needs, so the list's own latency does not bind. What has the list's property in the kit is the
  cache: a prefix written by one request can be read by another only once the first has been taken in (session
  S5b's S5b-38 quotes the platform's page: the helpers of one fan-out are held until the first one's response has
  begun, for at most 5,000 ms). As rules: a request carries a collection of independent places of one area, sized
  by expected work and not by count; starts on a new prefix are spread so that one request writes it and the rest
  read it.
- Law carried: accesses to the shared thing per item = 1/(items per collection). In the kit: prefix writes per
  place = 1/n, and a place's cost in tokens = P w / n + P r + its own text and output [mine].
- Condition carried: independence of the places of a collection: a choice after the cut. Whether the places of one
  request fail together: not known (the record's row 7). Q5 for one way of starting helpers is stated by the
  platform's page (S5b-38), not exercised.
- Size carried: the field's 48,384,000 belongs to items of 30 seconds in jobs of a week. In the kit n is bounded by
  the lapse (Q4: 5 minutes without a hit) and by the round's places per area; no figure before Q3.
- Group: 1; also 6 (1 (a)) and new: the platform's forms of a worker.
- Competes with, depends on: the record's row 7; S5a-16 (workers that pull single jobs from one store).
- Opened: virtualflow-2020 `text-from-xml.txt` lines 36, 57, 59, 124, 130; by search in the archive `VFVS`: `all.ctrl` lines 97
  (`central_todo_list_splitting_size=10000`), 134 and 136 (`dispersion_time_min=3`, `dispersion_time_max=10`), and
  lines 331 to 362 of `prepare-todolists.sh` (the 300 s; the sleep of 10 to 30 s). The 1,000 tries and the rest of
  the code entries rest on the account.

### S5a-8. The second shared thing is input and output: work locally, write in batches, do not pass through one file between stages
- From: C1: A4-043; C4: A5-001, A5-002, A5-020, A5-021, A5-025; C3 added: A5-069; C9: A6-011; C3 added (code):
  A6-092 (churchill-2015 line 55; adam-2013 lines 194 to 205, 557 to 563, 759 to 765; virtualflow-2020 line 61;
  gatk-spark-2018 lines 176 to 177; nothaft-thesis-2017 lines 1174 to 1180).
- In the field: "The limit of the I/O capacities of a cluster can be easily reached if many small processes that
  individually handle their I/O and use the shared file system are running in parallel ... and can easily lead to
  crashing the cluster file system"; the remedy: "most I/O operations on the local temporary file systems of the
  computing nodes", and "The final output files are then stored in batches at large time intervals" (virtualflow
  line 61) [opened]; output grouped per collection gives "Less I/O on the shared cluster file system" and no
  clashes between queues (A6-092) [account]. Between stages: each stage "read[s] in a SAM/BAM file, perform[s] a
  bit of processing, and write[s] the data to disk as a new SAM/BAM file", so "performance is limited by disk
  bandwidth"; chained in memory, "eliminating three long writes to disk and an additional three long reads from
  disk. The stages themselves cannot be performed in parallel, but the operations inside each stage are data
  parallel" (adam-2013 lines 194 to 205) [opened]. Size: of a 33-minute sort on 32 machines the sort took 1 min
  37 s, the mapping 1 min 48 s, "and the remainder of the time, 29 min 25 secs, was spent writing the results"
  (lines 759 to 764) [opened]: 89 % [mine]. **The trade stated:** keeping each stage's output means "we can later
  redo all pipeline processing after a certain stage without needing to rerun the earlier stages ... This tradeoff
  makes sense if the cost of keeping data on disk and reloading it later is lower than the cost of recomputing"
  (lines 557 to 563) [opened]. A wrapped tool pays the pass through files again: "pipelining across the steps
  requires the content of intermediate RDDs to be written out to files and then be read back in" (gatk-spark-2018
  lines 176 to 177) [opened]. One writer: "all output must be serialized ... Serialized I/O creates contention at
  both ends of the tool" (nothaft-thesis-2017 lines 1146, 1180) [opened]; the first system's shared file system is
  "a possible performance bottleneck" (churchill line 55) [opened]; the older image program was "bound by
  contention when trying to write all output to a single file" (A5-020) [account].
- In the kit: three things have this shape. (a) Reading: a stage that reads everything, does one step and writes a
  file for the next stage is a session that starts fresh on the record at each step. (b) Landing: every result
  passing one at a time through one writer. (c) The check's machine (Q11).
- Law carried: k stages through the shared store cost k reads and k writes; chained they cost one read, one write
  and k steps. In tokens for k steps on one place [mine]: fresh each time, k P; chained on one cached prefix,
  P w + (k - 1) P r plus what each step appends. No counterpart: the field's stages are fixed in number; a place's
  steps depend on whether its checks pass.
- Condition carried: chaining needs the next request to begin with exactly the earlier text (Q4) within 5 minutes.
  The trade of lines 557 to 563 has a counterpart: a record after every step lets any worker redo or continue from
  that step (the record's group 8); chaining gives that up for the stretch chained.
- Size carried: the field's: three of four reads and writes removed; 89 % of one stage's time in the write. For the
  kit: by Q3; not computable yet.
- Group: 1; also 6 (the whole line is one design) and 8.
- Competes with, depends on: a new competing place, list (d) row 1: a record after every step against steps chained
  on one prefix.
- Opened: virtualflow-2020 line 61; adam-2013 lines 194 to 205, 557 to 563, 759 to 765; gatk-spark-2018 lines 176
  to 181; nothaft-thesis-2017 lines 1137 to 1180; churchill-2015 line 55. A5-020 and A6-092 not opened.

### S5a-9. What stays central grows with the job; adding machines against a larger machine; width that does not pay
- From: C4: A5-016, A5-018; C9: A6-012, A6-013; C10: A6-014, A6-015, A6-017, A6-018; C4 added: A6-039, A6-041
  (adam-2013 lines 750 to 790; nothaft-sigmod-2015 lines 530 to 542, 565 to 574; gatk-spark-2018 lines 176 to 181,
  289 to 315, 455 to 458; parabricks-bmc-2023 lines 148 to 153, 333 to 356, 473 to 480, 527 to 532;
  nothaft-thesis-2017 lines 3069 to 3105, 3163 to 3379).
- In the field: **what is not spread stays on one machine and grows:** the programs not ported "are necessarily
  executed on the Spark Master ... As the processing time is linear in the number of samples, this justifies
  allocating a larger VM" (gatk-spark-2018 lines 293 to 298); the joint step "must process the entire batch of
  samples, with no parallelism available. However, as it turns out its processing time is negligible compared to
  that of pre-processing" (lines 178 to 181) [opened]. **Out against up:** "2 nodes with 8 cores each process at
  229 minutes", a 4 x 8 cluster 168 minutes (lines 455, 458) [opened], one node of 16 cores 165 minutes (A6-013)
  [account]. **Width that is not monotone:** some callers "ran faster with 4 versus 8 GPUs" (parabricks lines 149
  to 151); poorly fitted ones "cost much more to run with GPUs rather than CPUs because the difference in runtimes
  was not sufficient to offset the extra GPU cost" (under $9 against as much as $30; under $14.5 against as much as
  $75; lines 337 to 343); where a caller "did not scale with additional GPUs, the greatest increase in acceleration
  (and thus cost savings) was observed with 2" (lines 353 to 355); the authors' two guesses, untested: a coded
  limit of 4, or the message layer "overloaded by adding additional GPUs" (lines 477 to 479) [opened]. **Their
  rule:** "benchmarking algorithms with a reduced dataset is important before scaling up to an entire study" (lines
  528 to 530) [opened]. **A shared table sent to all is a serial step:** all stages "scale linearly" except one,
  where "The broadcast introduces a serial step that runs for several minutes" (nothaft-thesis-2017 lines 3082 to
  3086); the input "maxes out at a paralellism of 935 tasks" (line 3076) [opened]. **A joint step over all pieces
  outgrows its form:** one pass wrote "a total shuffle of 17TB" that failed on read; re-cut, it fell to
  "approximately 500GB" and ran (lines 3341, 3348) [opened]; the shared data grew by about fifty thousand items per
  added sample (A6-041) [account]. Sizes of the rebuilt stages: within 7 % of the best single-machine tool on one
  machine; "superlinear speedup when increasing the cluster size by 8-16×, and near linear" to 128 machines; dearer
  than the best single-machine tool for two stages, 63 % cheaper over the whole (nothaft-sigmod-2015 lines 530 to
  534, 569 to 574) [opened]; a sort from 17 h 44 min on one machine to 33 min on 32 and 21 min on 100 (adam-2013
  lines 752 to 754) [opened]. A6-014's test of fit: a method is well fitted to width if it saves both time and cost.
- In the kit: what stays in one hand while places multiply: the whole check, the landing, the shared record that
  every prefix carries, and the final report by one model. For the last this group holds a measurement on model
  sessions: reports for 3 items were all made, for 20 items 24.5 % were missing (S5a-40).
- Law carried: time = (the spread part)/p + the central part, and the central part is a function of N, not a
  constant: s rises with the job where a central step reads all pieces. In the kit: s(N) [mine].
- Condition carried: not known which of the kit's central steps grow with N; each is timed in the record's
  measurement 15.
- Size carried: at equal cores, two machines took 39 % longer than one (229 against 165 minutes) [mine]. The
  counterpart in the kit is what a split costs when each half reads the shared part again; its size is P r per extra
  worker (Q3). The field's own rule carries as it stands: time and tokens at widths 1, 2, 4 and 8 on a reduced job
  before a whole one.
- Group: 1; also 5 and new: measuring the result.
- Competes with, depends on: S5a-3 (the merged table); S5a-40; the record's group 5, point 3 (the bottleneck).
- Opened: gatk-spark-2018 lines 176 to 181, 289 to 300, 455, 458; parabricks-bmc-2023 lines 148 to 153, 333 to 356,
  430 to 440, 473 to 480, 527 to 532; nothaft-thesis-2017 lines 3069 to 3105, 3341, 3348; nothaft-sigmod-2015 lines
  530 to 542, 565 to 574; adam-2013 lines 750 to 810. The 165 minutes and A6-041's other figures not opened.

### S5a-10. Slow pieces are predicted by a cheap count, cut finer and run first
- From: C4: A5-013; C11: A6-021, A6-022, A6-023, A6-024, A6-026, A6-027; C4 added: A6-029, A6-042 (adshcspark-2019
  lines 87, 104, 108 to 141, 156 to 245, 290 to 395; nothaft-sigmod-2015 lines 430 to 437; nothaft-thesis-2017
  lines 1118 to 1135, 3484 to 3515).
- In the field: equal-sized pieces do not take equal time: one step "takes up to 70% of the total time" (line 87),
  and cutting "by the same size ... does not solve the problem of computation skew" (line 104) [opened]. **Law:**
  the engine starts "the next task in the task queue ... when there is an idle core", so "if the number of data
  blocks is reasonable and there is no obvious long tail task, the whole program is generally load balanced" (line
  110) [opened]. The exact cost of a block is O(N x M x R x H) and estimating it "will increase the time by at least
  20%"; instead one scan counts features of the input (line 111) [opened]: a block is flagged in any of four tails,
  set at 5 %, 7 %, 5 % and 7 % (line 194) [opened]. Sizes: "the top 5% of the data blocks are up to 16.9% of the
  total running time" (line 190); recall of those "high even reaching 100%", precision "approximately 33%", and
  "segmenting some non-target data blocks does not affect the final running time much ... we give priority to a
  high recall rate" (line 194) [opened]; about 15 % of blocks flagged (84 of 543; 303 of 2,002) (A6-024) [account].
  **When order alone suffices:** on one node "each thread needs to execute more tasks, so long tail tasks could be
  avoided by prioritizing time-consuming blocks even without fine-grained segmentation. Furthermore, excessive
  blocks will lead to extra scheduling overhead"; on six nodes cutting each flagged block in six and running them
  first was shortest; "Too few segments could not avoid long tail tasks and excessive segments will cause extra
  overhead" (line 361) [opened]; 18.4 minutes against 33.9 with no preparation and 27.3 sorted only (A6-026)
  [account]. Other forms of the same trouble: items that belong to no target pile on one worker and are spread by
  "manually randomizing the partitioning" (nothaft-sigmod-2015 lines 430 to 437) [opened]; "we cannot achieve
  optimal load balance with a partitioner that naïvely partitions the genome into uniformly sized ranges"
  (nothaft-thesis-2017 lines 1124 to 1126), and "many issues with work imbalance are due to pathological regions
  ... several orders of magnitude increased coverage" (lines 3513 to 3515) [opened]; these forced a six-month
  rewrite (A6-042) [account]. On one node the rebuilt caller took 83.8 minutes against 326.5 for the multithreaded
  original (A6-027) [account].
- In the kit: places differ in the time they take, and the longest ends the round. As a rule: a count taken from
  the map by a program (no model) flags the places likely to be slow; flagged places start first, and are cut finer
  where the width is large against the number of places; a wrong flag costs little.
- Law carried: a round's time is about the larger of (the longest single place) and (all work)/p. If the slowest
  place is k times the mean, the tail rules when p > N/k [mine]. Check on the field's figures: the slowest 5 % at
  16.9 % of the time gives k of about 3.4; for 543 blocks the tail rules above about 160 workers: at 32 threads
  order sufficed, at 192 cutting was needed [mine].
- Condition carried: needs a cheap signal that ranks places by cost: not known for code (candidates are counts the
  map already has). The thresholds were set on one data set and checked on three of the same kind (A6-023).
- Size carried: by the law, at p = 4 the tail rules only when N < 4k: with k near 3.4, below about 14 places [mine,
  for illustration]; above that, order alone. k for kinds of place is the record's measurement 12.
- Group: 1; also 2.
- Competes with, depends on: a new competing place, list (d) row 2: predicting the slow place before the round
  against the record's group 2 reserve that fires on it during the round.
- Opened: adshcspark-2019 `text.txt` lines 87, 104, 110, 111, 190, 194, 360, 361; nothaft-sigmod-2015 lines 430 to
  437; nothaft-thesis-2017 lines 1118 to 1135, 3484 to 3515. The counts of flagged blocks and the run times rest on
  the account.

### S5a-11. A few fixed ways of reaching the data, made once; the worker supplies only a map and a reduce
- From: C4: A5-004, A5-005; C8: A6-001, A6-002, A6-004, A6-006, A6-007, A6-008, A6-009; C4 added: A6-036 (gatk-2010
  lines 115 to 137, 155 to 163; nothaft-sigmod-2015 lines 132 to 151; nothaft-thesis-2017 lines 2052 to 2232).
- In the field: the framework "makes a contract with the developer, in which analysis tools are constructed so that
  the underlying framework can easily parallelize and distribute processing" (gatk-2010 line 116). It is split into
  traversals, "which provide the division and preparation of data", and walkers, "which provide the map and reduce
  methods". **Law:** "Since many analysis methods ... have similar access patterns, the GATK can provide a small but
  nearly comprehensive set of traversal types ... The small number of these traversal types, shared among many
  tools, enables the core ... team to optimize each traversal for correctness, stability, CPU performance, and
  memory footprint and in many cases allows them to automatically parallelize calculations" (line 117) [opened].
  A piece handed out carries everything for its stretch: shards "contain all the information for the associated
  subregion", and the sharding "is agnostic to the underlying file system or overarching execution manager" (line
  129) [opened]. Sizes: a genotyper "in 57 lines"; 863 minutes on one processor; with 12 "only slightly more than
  one-twelfth the time" (lines 155, 159) [opened]. Where it stops: patterns over several places at once "are not
  implemented", possible only "with a concomitant increase in memory requirements" (line 127) [opened]; calls that
  gather over many places sit at the reduce (line 116). Depends on: input sorted and indexed; work independent per
  place or mergeable two at a time in order (A6-008). **The later critique:** it "uses map-reduce as a programming
  abstraction, it does not use map-reduce as an execution strategy ... organizations use workflow management
  systems for sharding and persisting intermediate data, and managing failures and retries. This ad hoc approach is
  a source of inefficiency"; and running unmodified older tools under a cluster framework "does achieve speedups,
  but does not attack overhead. High overhead occurs due to duplicated loading of indices and poor broadcast
  performance" (nothaft-sigmod-2015 lines 135 to 151) [opened]. Unmodified tools run per block through a pipe are
  "general but not universal": no tool that needs a pass over everything (A6-036) [account].
- In the kit: how a worker reaches the code. As a rule: the ways are few and made once by programs: by place (one
  symbol with its text, its margins and its checks, as a shard carries everything for its stretch) and by join (a
  signature with all its users); the worker supplies the change, and where results combine, the rule that merges
  two.
- Law carried: correctness and cost of reaching the data are engineered once and shared, in place of once per
  tool. In the kit: once per pattern, in place of once per worker's own search. The critique carries whole: stock
  sessions run side by side are the "unmodified legacy tools": faster, with the overhead (each loading the same
  text again) not attacked.
- Condition carried: "nearly comprehensive": a change over several places at once is outside the patterns, as in
  the field, and goes to the spanning piece (S5a-2). Whether two patterns cover most places of real jobs: not known
  (the record's measurement 14 counts the reads of what was not given).
- Size carried: none for the kit. The field's 57 lines for a tool is the size of what is left to the worker.
- Group: 1; also `new: locating` and new: one narrow interface between the parts.
- Competes with, depends on: the record's group 9 (a) (an opening rule); S5a-47 (retrieval left to the agent's own
  order).
- Opened: gatk-2010 `text.txt` lines 116, 117, 127, 129, 130, 136, 155, 159; nothaft-sigmod-2015 lines 132 to 151.
  A6-036 not opened.

### S5a-12. One explicit schema as the single interface between layers
- From: C4: A5-009; C4 added: A6-031, A6-033, A6-044 (adam-2013 lines 210 to 243, 289 to 291; nothaft-thesis-2017
  lines 1298 to 1420, 1512 to 1603, 1705 to 1736, 3689 to 3907).
- In the field: [all account; none of these places was opened here] seven layers with a schema as the "narrow
  waist": everything above it is independent of everything below; the authors call the explicit schema "the
  greatest contribution". As it held up over four years: layers were merged in practice; an interface set too low
  lets each layer's implementation "leak through", set too high it leaves programmers unable to "meaningfully
  reason about the performance and semantics of the code"; convenience classes that cached costly values lazily
  were withdrawn because it was "very difficult to reason about when a state had been calculated"; a converter
  made of one small function per field with no shared state, so that "any two functions that independently pass
  their directed tests can be called in a chain correctly"; tying the implementation to one serialisation library
  "burned us in the long run"; an interface that made users name an indexed file "precluded us from optimizing the
  query execution".
- In the kit: the form in which the kit's parts hand work to each other (the record of a place, a proposal, a
  check's result). As a rule: one written form between parts; a part is tested alone against it.
- Law carried: none in numbers. The condition for composing parts tested alone: no shared state between them.
- Condition carried: met by choice.
- Size carried: none.
- Group: new: one narrow interface between the parts. It is the group session S5b named; S5b-17 holds the same
  statement from four other systems.
- Competes with, depends on: S5b-17.
- Opened: account only (an old-account entry: its places need opening before a choice leans on it).

### S5a-13. A shared fact copied into every record: free where repeats are stored once, ruinous where every copy is paid
- From: C4: A5-003, A5-007, A5-012, A5-023; C4 added: A6-032 (adam-2013 lines 105 to 110, 329 to 338;
  nothaft-sigmod-2015 lines 409 to 418, 751 to 757; nothaft-thesis-2017 lines 1755 to 1790).
- In the field: a file with one central header "is difficult to use in multiprocessing environments"; an existing
  adaptation's "scalability is limited to ... less than eight machines" (adam-2013 lines 106 to 110) [opened]. The
  2013 choice: "We remove the file header ... and instead distribute these values across all of the records ...
  This dissemination eliminates global information and makes the file much simpler to distribute across machines";
  because the store notes repeats once, it "has a negligible cost in terms of file size on disk" (lines 329 to 338)
  [opened]. In 2015: it "has the side effect of making data consume significantly more space in memory than on
  disk" (nothaft-sigmod-2015 lines 754 to 756) [opened]. In 2017: "Although the information consumes less than 5%
  of space on disk, a poor deserializer implementation may replicate a string per field per record ... a dataset
  that was 200GB on disk would balloon into more than 5TB in memory", with "the memory explosion after the first
  shuffle"; this "led to a major refactor" to "track metadata alongside" the data (nothaft-thesis-2017 lines 1766
  to 1787) [opened]. **The reverse device, in the same system:** older algorithms "require the reference genome to
  be present on all nodes"; the needed part is embedded in each record, which "allows us to avoid broadcasting the
  reference, and provides O(1) lookup" (nothaft-sigmod-2015 lines 409 to 418) [opened].
- In the kit: where a fact needed by many places sits: in each place's own text, or once in the prefix they share
  (the record's remark on C4). The store that keeps a repeat once is the cache; the memory in which every copy is
  paid is fresh input, and one window, where copies add.
- Law carried: [mine] a fact of f tokens needed by n places costs n f fresh tokens when copied into each place's
  text, and f w + n f r when it sits once in a shared prefix. The reverse device has its own side of the same law: a
  large shared text of F tokens of which a place needs a part f_i costs the sum of the f_i when the parts are put
  in the places' texts, and F w + n F r in the prefix. Small and needed by all: the prefix. Large and needed in
  parts: the part, in the place's text.
- Condition carried: the prefix side needs Q5 and holds only while the prefix is hit within its lapse (Q4); the
  place where the two sides cross depends on r (Q3), not measured.
- Size carried: the field's 25-fold (5 TB over 200 GB) [mine] is its own. In the kit the ratio between a copy paid
  fresh and a copy read from the cache is 1/r.
- Group: 6; also 9 (a).
- Competes with, depends on: S5a-3 (the merged table is such a fact, and it changes); S5a-14.
- Opened: adam-2013 lines 105 to 110, 329 to 341; nothaft-sigmod-2015 lines 409 to 418, 751 to 757;
  nothaft-thesis-2017 lines 1755 to 1790.

### S5a-14. Read only what the computation needs
- From: C4: A5-010, A5-022; C4 added: A6-040 (adam-2013 lines 294 to 322, 609 to 665; nothaft-sigmod-2015 lines 683
  to 716; nothaft-thesis-2017 lines 3111 to 3160).
- In the field: [all account; these lines were not opened here] two devices: projection (read some fields only) and
  predicate pushdown (read the fields the filter needs, then the whole record only if it passes). Sizes: 8 times
  faster with the smallest projection and 2 with a modest one; 1.7 by leaving out the one field that holds 60 % of
  the bytes; 1.3 by a filter that passes half; up to 4.4 combined; pushdown against filtering afterwards 1.0 when
  nothing is filtered and about 1.6 when 87.5 % is. Where it does not pay: when very little is wanted "accessing
  the data as a flat file with a predicate is likely not the most efficient access pattern": an index is. Storage
  20 % to 25 % smaller than the standard compressed form.
- In the kit: what of a node enters a prefix: its signature without its body (projection), and its body only if a
  test on the signature passes (pushdown): the record's opening rule of group 9 (a) in two steps.
- Law carried: the saving is the share of bytes not read; the gain of pushdown grows with the share filtered out,
  from nothing at none. When nearly all is filtered out, finding by an index replaces reading with a filter: in the
  kit, locating by the map in place of summaries read in a prefix.
- Condition carried: needs fields that can be read apart: a program can split a symbol's signature from its body.
- Size carried: none for the kit; the field's are its own and not opened.
- Group: 9 (a); also `new: locating`.
- Competes with, depends on: S5a-13; S5a-48 (a summary per text made by a request).
- Opened: account only (old-account entries: to be opened before a choice leans on them).

### S5a-15. Rules of order that tools rely on and nobody writes down
- From: C4: A5-006, A5-015, A5-024; C4 added: A6-030, A6-046 (nothaft-sigmod-2015 lines 71 to 80, 153 to 161, 341
  to 348, 381 to 395; adam-2013 lines 840 to 844; nothaft-thesis-2017 lines 1064 to 1118, 2250 to 2290, 3406 to
  3462).
- In the field: "there is a common tendency to engage in 'stack smashing' ... processing pipelines impose
  invariants on the layout of data on disk to improve performance, such as requiring data to be stored in a
  coordinate-sorted order. These invariants are rarely made explicit, which can lead to functional errors when
  composing multiple tools into a pipeline and necessitate slow sorting stages" (nothaft-sigmod-2015 lines 71 to
  80) [opened]. Found by rebuilding without the rule and comparing: "only 5000 of the 180B bases (< 0.0001%) ...
  differ ... this is an error in the GATK caused by a sort order invariant. Specifically, paired-end reads are
  mishandled if the two reads in the pair overlap" (lines 388 to 395) [opened]. (Session S5b's hand-back says it
  did not find the words "caused by a sort order invariant" at the place it opened in `text.txt`; in
  `squeezed.txt` they stand at lines 392 to 393.) The order of stages is itself such a rule: "reversing the order of
  realignment and base quality score recalibration ... will change the inferred quality score distribution" (lines
  158 to 161) [opened]. In 2013 two of the four rebuilt stages were not yet validated for correctness (A5-024);
  planned, not built: sorted and unsorted data as separate types, so that a fast path is offered only where the
  order is known (A6-046) [account].
- In the kit: a convention the code relies on that no file states (an order of calls, a set-up that must come
  first, a naming) is carried today by the long session's window; the cut into places removes that carrier. As a
  rule: such a rule is written into the shared text before the cut, or has a check; and a fault of this kind is
  found only by a second making of the same place by another route, compared with the first.
- Law carried: none in numbers. The direction is the record's group 8 law: what holds across many places is what a
  coarse record loses.
- Condition carried: the rules cannot be listed by a program from the code: the problem's. Types that carry "this
  is ordered" have a counterpart only where the code's own types state it.
- Size carried: the field's: 5,000 in 180 billion, about 3 in 100 million [mine]: silent in every run, in a tool in
  wide use. It says what share such a fault can have and still be real.
- Group: 8; also 3.
- Competes with, depends on: S5a-36 (agreement between unlike makers); the record's group 3, point 3.
- Opened: nothaft-sigmod-2015 `squeezed.txt` lines 71 to 80, 153 to 161, 381 to 395. A5-024, A6-030's other cases
  and A6-046 not opened.

---

## Part 2. Workflow engines, volunteer computing and short runs

### S5a-16. One store, workers that pull, an atomic take; the store's ceiling in decisions a second
- From: C12: A6-050, A6-051, A6-052, A6-056, A6-058, A6-059, A6-060, A6-062; C12 added (code): A6-063, A6-064,
  A6-065, A6-069, A6-071, A6-072 (fireworks-2015 lines 50 to 77, 106 to 240, 390 to 442, 603 to 715, 1028 to 1056;
  archive `fireworks`: `rocket_launcher.py`, `launchpad.py`, `firework.py`, `multi_launcher.py`, `fw_config.py`).
- In the field: very many medium jobs added over years; one database holds every workflow as a document, and
  workers ask it for jobs: pull, make a folder, run, write back the state of the job and its dependants; the graph
  document "contains no control logic" (A6-050 to A6-052) [account]. In the code [account]: a worker holds no state
  between jobs; the take is one find-and-update that sets a READY job to RESERVED, so two workers cannot take one
  job; a job that cannot be decoded is marked failed and the search goes on, so one bad job does not stop the
  queue; a job's state is the rank of its best attempt; every refresh of a workflow takes one lock on its document,
  waited for with pauses of ctr/10 s (A6-063 to A6-065, A6-069). Defaults, opened by search in `fw_config.py`:
  `RAPIDFIRE_SLEEP_SECS = 60` (line 63), `WFLOCK_EXPIRATION_SECS = 60 * 5` (line 60), `WFLOCK_EXPIRATION_KILL =
  False` (line 61). **The ceiling, measured with empty jobs:** "the throughput saturates between 5-6.5 workflows per
  second (300-400 per minute), with job packing improving performance by roughly 20%" (lines 685 to 687) [opened].
  **The rule of thumb:** "utilization will be high when the level of concurrency is kept at or below the number of
  seconds per task. For example, for 100-second tasks, utilization should be high for 100 or fewer concurrent
  tasks"; "over 99% for a 100 second task if the number of tasks per workflow is less than 1000 and the concurrency
  is kept low"; "likely not appropriate for ... small tasks (e.g. 1-second tasks)" (lines 692 to 712) [opened].
  Overhead per job under a second; with a single workflow it grows about linearly with the workflow's size, because
  the workflow's one lock makes workers wait; more workers help one workflow "only when the workflow itself
  contains inherent parallelism" (A6-058) [account]. Many workers in one allocation reach the store through one
  process, about 100 supported (A6-056, A6-071) [account]. Cannot: every worker needs a path to the one database;
  matching of jobs to resources is explicit (A6-062). Depends on: one-document updates being atomic; a clock the
  workers and the checker agree on; the checker being run by someone (A6-072) [account].
- In the kit: the ledger and the hand-out: one program, places pulled by free workers, a claim made by one write
  (the record's group 5, point 1, and group 10).
- Law carried: the rule of thumb puts the centre's load, (workers at once)/(seconds per task), at or below one
  decision a second against a ceiling near six: a sixth of the ceiling [mine]. In the kit: p/(seconds per place)
  decisions a second against the dispatcher's ceiling. A second serial step is in the field's own figures: every
  state change of one job passes that job's one lock.
- Condition carried: met: the dispatcher is a program (thousands of decisions a second, by the record). Broken
  wherever a model turn sits in the hand-out: a centre that takes a minute a decision has a ceiling near 0.02 a
  second, and by the same rule keeps utilisation only below about one start in five minutes [mine].
- Size carried: places of 30 s at p = 4 are 0.13 decisions a second, at p = 100 about 3 [mine, for illustration]:
  below this store's ceiling even at a burst, and far below a program's. The field's figures agree with the record
  that nothing is lost by one dispatcher.
- Group: 5; also 10.
- Competes with, depends on: S5a-7 (work handed out in collections, the list read once a job); the record's row 7.
- Opened: fireworks-2015 `text.txt` lines 661 to 715; `fw_config.py` lines 52 to 63 by search. The rest of the code
  entries and A6-050 to A6-058 rest on the account.

### S5a-17. A job changes the graph while it runs: a closed list of actions, the detour, the continuation
- From: C5: A5-026; C12: A6-053, A6-061; C12 added (code): A6-066 (toil-2017 lines 247 to 249; fireworks-2015
  lines 326 to 390, 726 to 937; `firework.py` `FWAction`, `apply_action`, `append_wf`).
- In the field: workflows may be "declared statically, or generated dynamically, so that jobs can define further
  jobs during execution and therefore as needed" (toil-2017 lines 247 to 249) [opened]. In the other system a task
  returns an action from a closed list: pass data to the children; change their inputs; cancel them; skip the rest
  of this job; store data; add workflows; or a detour, which inserts workflows before the original children "to
  handle an exception and implement a 'self-healing' workflow"; the authors' reason against fixed graphs: they
  "constrain the user to workflows that can be fully defined at the time of creation" (A6-053) [account].
  **Condition, in the code:** a detour may be added only while every child of the job is still waiting ("else the
  DETOUR is not well defined"); the inserted jobs inherit the job's children at their leaves (A6-066) [account].
  In production: one step adds 24 runs by its action; a fit waits for all 24; those that fail a check are submitted
  again with other parameters by rule; a known fault is repaired by a detour where by hand it was impossible "with
  tens or hundreds of thousands of molecules that involve thousands of such failures"; the store's error statistics
  "prioritize the most egregious failures"; a run longer than the wall time checkpoints and adds its own
  continuation, in place of 7 hours of a person per system (A6-061) [account]. The codes run fail about 10 % of the
  time (A6-054) [account].
- In the kit: work found while working (the record's row 3). As a rule the kit could follow: a worker returns, with
  its result, one action of a fixed list (pass a fact on, add places, insert a repair before its dependents, cancel
  them, continue itself); a program applies it, and refuses an insert once a dependent has started.
- Law carried: none in numbers. The field's condition is the law: a change to the plan is well defined only before
  anything that depends on the changed point has started.
- Condition carried: this is the side of the record's row 3 that adds at once; it gives up the cell's closure
  during a round and guards "once and only once" by states and one lock (S5a-16). Whether inserts arrive before
  dependents start depends on how early a worker knows: not known.
- Size carried: the field's failure share of about 10 % is what made repair by rule worth building there. In the
  kit the counterpart is the share of places that fail their check (the record's f).
- Group: new: when the plan is made; also 2 and 7.
- Competes with, depends on: the record's row 3; S5a-29 (a system of agents that plans only between cycles).
- Opened: toil-2017 `squeezed.txt` lines 241 to 249. The other entries rest on the account.

### S5a-18. Failure is found by kind, each kind with its own clock
- From: C3: A4-060; C6: A5-055; C12: A6-054; C12 added (code): A6-067; C5 added (code): A6-079, A6-080, A6-081,
  A6-084; C3 added (code): A6-089, A6-090, A6-091; C6 added (code): A6-095, A6-098, A6-100 (fireworks-2015 lines
  286 to 326; `fw_config.py` lines 52 to 61; toil `leader.py`; VFVS `all.ctrl`, `one-queue.sh`,
  `template1.slurm.sh`; fah `Unit.cpp`; virtualflow-2020 line 23).
- In the field: the system "is built on the premise that jobs will fail for myriad reasons" (lines 293 to 294).
  Three kinds, three detectors: an error the task raises (the job is marked failed with its trace stored, to be
  searched, fixed and rerun with what depends on it); a death without warning, found by "a separate thread to send
  a heartbeat", a job whose heartbeat stops being a "lost run"; and a job lost in a queue, resubmitted when "stuck
  in a queue for longer than a set period (e.g., several weeks)" (lines 299 to 324) [opened]. The clocks, opened by
  search: `PING_TIME_SECS = 3600`, `RUN_EXPIRATION_SECS = PING_TIME_SECS * 4`, `RESERVATION_EXPIRATION_SECS = 60 *
  60 * 24 * 14` (`fw_config.py` lines 52, 53, 57). The same pass finds a result written but the graph not advanced;
  nothing runs the checker by itself (A6-067) [account]. In the engine's code [account; its defaults not opened]:
  the leader waits up to 30 s to see the worker's result in the store, else the job is failed; a job the batch
  system no longer lists is counted once a check and killed and reissued at the third; the check runs only in a
  pass in which nothing else happened; services that alone remain running are a deadlock, raised after 60 s (A6-079
  to A6-081); a loss is found late and a stale read reports a finished job as unfinished (A6-084). In the screening
  platform: no new collection is started with less than `minimum_time_remaining=10` minutes left (`all.ctrl` line
  127); the default `error_response=fail` (line 181) [opened by search]; each item is marked in work, succeeded or
  failed with its reason and its time, and one item's failure does not stop the collection; a job submits its own
  successor while work remains (A6-089 to A6-091) [account]; the stated requirement: "run robustly (e.g., skip
  incorrectly encoded ligands, resist temporary I/O problems, and resume following unexpected termination)"
  (virtualflow-2020 line 23) [opened]. In the volunteer client [account; `isStalled` is at `Unit.cpp` line 561, its
  body not opened]: a unit is stalled when no progress came for ten times its reporting interval, bounded below by
  10 minutes and above by 1 hour, with the machine's sleep taken out; a unit past its deadline is deleted whatever
  its progress, the deadline counted from the time of the request (A6-095, A6-098, A6-100). Machines are "somewhat
  unreliable even when running at factory specifications", and some errors go unnoticed (A5-055) [account].
- In the kit: how a lost, stuck or silent worker is told from a slow one, and when the dispatcher acts (the
  record's groups 8 and 2). As a rule: each kind of failure has its own detector and clock: a returned error (at
  once, the trace kept); silence (a multiple of the expected time); waiting to start (its own long clock); a result
  written without the ledger advanced (a pass that looks for exactly that).
- Law carried: time to detect a silent loss = k times the reporting interval; k is 4 in one system and 10 in the
  other, with a floor and a ceiling. A larger k gives fewer false alarms and more time lost. In the kit a worker of
  one request reports once, at its end: the interval is the request, and the clock is the record's lap, a multiple
  of the measured time of that kind of place (Q13).
- Condition carried: telling stalled from slow needs progress reported during the work. Whether a program can see a
  request's progress before it ends is a fact of the platform not read here.
- Size carried: k = 4 and k = 10 are the field's two sizes for the multiple. For a place of 30 s they would give
  laps of 2 and 5 minutes [mine, for illustration]; the record's group 2 wants the measured spread of times first
  (measurement 12).
- Group: 8; also 2.
- Competes with, depends on: the record's group 2, point 4 (the lap rule); S5a-19.
- Opened: fireworks-2015 lines 286 to 326; `fw_config.py` lines 52 to 61, `all.ctrl` lines 127, 181 by search;
  virtualflow-2020 line 23. The engine's and the client's code entries rest on the account.

### S5a-19. Tries, waits that grow, a request that grows, and giving up that is reported
- From: C5 added (code): A6-075, A6-077, A6-078; C6 added (code): A6-096, A6-097 (toil `job.py`
  `setupJobAfterFailure`, `leader.py`; fah `Unit.cpp` `retry`, `dumpWU`).
- In the field: the engine: by default one retry, so two tries; a try is charged for a failure, except the loss of
  the machine when retries for machines that can be taken away are switched on; the request grows with the kind of
  failure (memory doubled if the memory limit was hit, wall time likewise); a failed job waits a back-off, first 2
  s, times 3 per retry (A6-077) [account; opened by search: `self._retry_backoff_seconds *=
  self._config.retry_backoff_factor`, `job.py` line 1439, and "We have doubled the memory of the failed job ... due
  to doubleMem flag", line 1495; the default values not opened]. A parent whose subtree failed is run again whole
  if it is a checkpoint job with tries left, else it fails what depends on it (A6-078); what a ready job becomes is
  decided in a fixed order (A6-075) [account]. The volunteer client, opened by search in `Unit.cpp`: other
  receivers are tried `csRetryDelay = 5` seconds apart before a retry is counted (line 78); then "if (++retries <
  10 || getState() == UNIT_ASSIGN || (retries <= 50 && UNIT_UPLOAD <= getState()))" the wait is "std::pow(2,
  std::min(9U, retries))" seconds (lines 1036 to 1038); beyond that "Too many retries ..., failing WU" (line 1043);
  the count is cleared once the unit has run two minutes (line 969; not in the account). A unit given up after its
  work began is reported to the server before it is removed (A6-097) [account].
- In the kit: the record's group 3, point 4 (few tries, then discard) and its row 4. The field adds four things to
  "few tries". (i) What is charged: a loss that is not the work's fault is not a try. (ii) The second try differs
  from the first in the means the failure names. (iii) The limit differs by phase: none for getting work, the
  largest for handing in finished work. (iv) Giving up is told to the centre at once.
- Law carried: wait after the i-th failure = base times factor to the power i, capped (2 s times 3^i; 2^i s up to
  512 s). In the kit: a refusal by the platform (a rate limit, an overload) is the loss of the machine and is not
  charged to the place; a failed check is charged. The doubled request has a counterpart in what the second attempt
  is given: a wider margin or a stronger model, by what the failure names.
- Condition carried: the engine can tell the kinds of failure apart because the batch system reports a reason. In
  the kit a check's output names the failure only as far as the check is written to.
- Size carried: two tries by default in the engine, which agrees with the record's "one or two tries" from another
  field. No size for the kit before Q8 is counted by tries.
- Group: 7; also 3 and 5.
- Competes with, depends on: the record's row 4; S5a-42 (repair from the error message inside one agent system).
- Opened: `job.py` lines 1426 to 1439, 1492 to 1495 and `Unit.cpp` lines 78, 969, 1029 to 1046, by search. The
  engine's default values rest on the account.

### S5a-20. A leader, a job store that outlives every machine, and capacity that can be taken away
- From: C5: A5-028, A5-030, A5-031, A5-032, A5-033, A5-034, A5-035, A5-036, A5-037; C5 added (code): A6-074,
  A6-076, A6-083 (toil-2017 lines 265 to 287, 297 to 302, 323 to 352; toil `leader.py`, `fileJobStore.py`).
- In the field: intermediate files and checkpoints live in a "job store" outside the workers; "the leader delegates
  jobs to workers" (lines 265 to 273). **Law:** "Toil is robust to job failure because workflows can be resumed
  after any combination of leader and worker failures. This robustness enables workflows to use low-cost machines
  that can be terminated by the provider at short notice"; these "lowered the cost of our RNA-seq compute job
  2.5-fold, despite encountering over 2,000 premature terminations" (lines 280 to 285) [opened]. Each job states
  its cores, memory and storage "for scheduling efficiency" (lines 285 to 287) [opened]. Sizes: about 32,000
  cores, 90 hours, 368,000 jobs, 1,325,936 core hours, $1.30 a sample, "an estimated 30-fold reduction in cost"
  against the earlier workflow, 98 % agreement with it (lines 323 to 327) [opened]; twice "all worker nodes were
  terminated and subsequently restarted"; the cost per sample rose at 32,000 cores because "aggressive instance
  provisioning directly affected the spot price" (lines 297 to 302) [opened]. The 30-fold has two causes that the
  letter does not separate, the algorithms and the engine (A5-036); the data were placed in the machines' region
  (A5-035) [account]. In the code [account]: the leader alone decides, learns of an end from the batch system and
  then reads the job again from the store; a job with several predecessors runs when all have finished; the job's
  record is written beside the old one and renamed over it (A6-074, A6-076, A6-083). Cannot: the letter gives no
  account of the leader's own limit; workflows of this kind "are I/O bound" (line 276) [opened].
- In the kit: the record's group 8, point 5: since no worker holds state, capacity that may be withdrawn or delayed
  can be used. Whether the plan has such a class is Q14.
- Law carried: saving = the price ratio of the capacity that can be taken away, less the work lost at each taking.
  There: 2.5, with terminations on about 0.5 % of the jobs (2,000 over 368,000) [mine]. In the kit the work lost at
  a taking is one request when the state is on the work.
- Condition carried: met by the record's D92 (the worker holds nothing). Not known: Q14. A second condition is in
  the field's own figures: its demand moved the price; the kit's own burst moves the meter (R3).
- Size carried: none for the kit before Q14 is read.
- Group: 8; also 5.
- Competes with, depends on: S5a-22 (a checkpoint inside the unit); the cost pages carried by session S4b.
- Opened: toil-2017 `squeezed.txt` lines 241 to 287, 297 to 302, 323 to 327. The code entries rest on the account.

### S5a-21. A worker carries on with the next step itself when that step is the only one and needs no more
- From: C5: A5-027, A5-029; C5 added (code): A6-082 (toil-2017 lines 273 to 280; toil `worker.py` `nextChainable`).
- In the field: "To reduce pressure on the leader, workers can decide whether they are capable of running jobs
  immediately downstream to their assigned task (in terms of resource requirements and workflow dependencies)";
  "Where possible, successive jobs that share files are scheduled on a single node, and caching prevents the need
  for repeated transfers from the job store" (lines 273 to 280) [opened]. The condition in the code: exactly one
  successor; the job has no services and is not a checkpoint; the successor needs no more memory, cores or disk,
  can be taken away alike, and has one predecessor; otherwise the worker returns to the leader (A6-082) [account].
- In the kit: when a worker goes on to the next request on the same place or chain without a new hand-out (the
  record's group 7, point 3, and its reading of the clamp as the cached prefix).
- Law carried: go on if and only if there is exactly one next step, it depends on this one alone, and it needs no
  more than the worker already holds. In the kit: the same prefix, the same strength of model, and a window still in
  its good range after the step (the record's group 9 (b), admission). What is saved per step carried on: one
  hand-out and one transfer from the store; in tokens, a fresh start against a cached read [mine].
- Condition carried: "needs no more" can be tested by a program from the place's declared needs. Co-location needs
  the next request to hit the cache entry within its lapse (Q4).
- Size carried: none; the letter gives none for this device.
- Group: 7; also 2 and 5.
- Competes with, depends on: S5a-6 (many small instances): the two meet at the law for the end of a pass.
- Opened: toil-2017 lines 270 to 287. A6-082 rests on the account.

### S5a-22. A checkpoint inside the unit
- From: C6: A5-047; C12 added (code): A6-068 (foldingathome-beberg-2009 lines 128 to 139; fireworks `rocket.py`).
- In the field: "a volunteer's PC may crash or be turned off at any time. Since work units can run for days,
  checkpointing reduces the amount of work that is lost to several minutes"; adding it "is the most significant
  part of making code that is designed to run on a single system run in a distributed system" (lines 129 to 139)
  [opened]. In the workflow system the number of the task in hand and the data gathered so far are written with the
  heartbeat before each task, and a rerun starts from that task (A6-068) [account].
- In the kit: what is lost when a worker is lost. For a worker of one request the unit is the request and nothing
  lies inside it to save; for a chain kept in one hand the record written after each request is the checkpoint
  (S5a-8's trade).
- Law carried: the loss per failure is bounded by the stretch between two checkpoints; the field took it from days
  to minutes. A checkpoint is worth its cost where (length of the unit) times (chance of loss) times (cost of the
  unit) exceeds the cost of writing it [mine].
- Condition carried: the saved state has to be complete ("the exact state"); the field notes that most programs
  save "without the complete state needed". In the kit that is the record's sufficiency (group 8, point 1).
- Size carried: for a place of tens of seconds the bound is already the request; the device sizes only chains.
- Group: 8.
- Competes with, depends on: S5a-8; S5a-26.
- Opened: foldingathome-beberg-2009 `squeezed.txt` lines 128 to 139.

### S5a-23. A finished job is not run twice: equality of the job's document
- From: C12: A6-055, A6-057; C12 added (code): A6-070 (fireworks-2015 lines 448 to 521; `dupefinder.py`,
  `launchpad.py`).
- In the field: "Two Workflows mapping to the same JSON document will produce the same result, provided that the
  jobs are themselves deterministic (the same input reliably produces the same output)"; the same holds for one
  job, and with the full output stored this gives "duplicate checking at the sub-workflow level"; where several
  users submit, "redundancies are automatically eliminated" (lines 457 to 468) [opened]. A job with a duplicate
  that has run or is running is not run; its launch data and output are copied and its actions applied (A6-055)
  [account]. In the code only a job that carries a finder is checked, at check-out, by a query and optionally a
  pairwise test that "might slow FireWorks performance somewhat" (A6-070) [account]. Kept by default: the tasks,
  parameters, input, machine, times and error traces; not kept: the versions of the code (A6-057) [account].
- In the kit: the record's group 6, point 6: a place whose prefix, text and joins equal those of a place already
  done is not run.
- Law carried: equal document, equal result, under the field's condition.
- Condition carried: "provided that the jobs are themselves deterministic" is broken: a model's output is not. What
  equality gives in the kit is weaker: a result that passed its checks exists for this exact input. What is not in
  the key (there the code's versions; here the rest of the code the checks ran against) can make the copy stale.
- Size carried: none. The share of a job's places that repeat an earlier place is not known.
- Group: `new: invalidation and reuse`; also 6.
- Competes with, depends on: S5a-34 (an update that stops where the change dies).
- Opened: fireworks-2015 lines 448 to 470. The code entry rests on the account.

### S5a-24. The law of waiting: M independent runs see the first event M times sooner, up to the time the event itself takes
- From: C6: A5-038, A5-039, A5-040, A5-041, A5-042, A5-043, A5-044, A5-045, A5-051, A5-052, A5-054
  (foldingathome-genomeathome lines 45 to 60, 150 to 157, 199 to 343; foldingathome-beberg-2009 lines 64 to 84).
- In the field: the usual parallel form does "not scale to more than tens to hundreds of processors with high speed
  networking", and between volunteers communication "is easily thousands of times slower"; "the great challenge ...
  lies in the development of novel algorithms, often requiring new ways to look at old problems" (lines 46 to 60)
  [opened]. **Law:** for one barrier "P1(t) = k exp(-k t)"; for the first of M copies "PM(t) = M k exp(-M k t)":
  "the folding rate for one of the M simulations ... is M times faster ... What would normally take 30 years on a
  single CPU could be simulated in 10 days using 1000 CPUs" (lines 230 to 245) [opened]. **Coupled form:** "When
  the first simulation undergoes a transition ..., we restart all of the simulations from that intermediate state.
  This essentially reduces the problem to a chain of single barrier crossing problems, each characterized by a
  linear speed-up"; the transition is declared when a variance passes a threshold "chosen empirically" (lines 250
  to 260) [opened]. **Uncoupled form:** the share crossed is "F(t) = 1 - exp(-kt)", about k t for short t: "If we
  simulate 10,000 such trajectories, we should observe 10 folding events"; the rate is read from the slope, and "a
  few folding events in thousands of short trajectories are sufficient" (lines 264 to 267; beberg lines 72 to 84)
  [opened]. **Where it stops:** "There is an upper limit on the number of processors M ... no single MD simulation
  can fold a protein faster than the time it takes to transit the folding barrier"; the limit is measured from the
  scaling itself: "if our simulations of a protein which folds in 10 [microseconds] scale up to 10,000 processors,
  then the fastest time is ~ 1 ns" (lines 307 to 318); the uncoupled form "can get stuck in steps that are not
  rate-limiting experimentally, but are too slow computationally", with "a minimum time that each simulation must
  complete" (lines 268 to 272); for the coupled form "the identification of transitions is the most difficult
  scientific issue", while for independent runs "the meaning of the data is absolutely clear" (lines 319 to 327)
  [opened]. The unit of work: "very little memory ... little data transfer (~100K), but a large number of computer
  cycles (e.g. several hours to a few CPU-days per work unit)" (lines 151 to 153) [opened]. Checks against
  measurement, the project's scale in 2009 and the mixed form for a million processors (1,000 per run times 1,000
  runs): A5-051, A5-052, A5-054 [account].
- In the kit: racing attempts at a place (the record's group 4, point 8). The waiting of the field is, in the kit,
  the number of attempts until one passes.
- Law carried: [mine] with pass share q a try, one line needs 1/q tries on average; M at once need 1/(1 - (1 -
  q)^M) rounds. The gain in rounds is (1 - (1 - q)^M)/q: close to M while M q is small, and never above 1/q. The
  field's limit (no run is faster than the transit) is the time to write one place (Q13). The uncoupled form gives
  a way of measuring: the share of M attempts that have passed by time t, read as a slope, gives the pass rate of
  a kind of place. The coupled form reads: when the first attempt passes a stage's check, every attempt of the next
  stage starts from that state; it rests, as in the field, on there being a check per stage.
- Condition carried: the M runs must be independent; the field has that from thermal noise, the kit has to make it
  (Q9). A check that marks a stage as crossed must exist.
- Size carried: [mine, for illustration] q = 0.05 and M = 10 give 8.0 of a possible 20; q = 0.6 and M = 3 give
  1.56 of a possible 1.67. So the M-fold law is a law for places with a small pass share, which is the record's
  statement with its numbers.
- Group: 4.
- Competes with, depends on: the record's row 1; S5a-36 (how independent ten candidates of one proposer were).
- Opened: foldingathome-genomeathome `squeezed.txt` lines 45 to 60, 150 to 157, 224 to 272, 304 to 327;
  foldingathome-beberg-2009 lines 64 to 90. A5-051, A5-052 and A5-054 not opened.

### S5a-25. The servers round unreliable workers; results steer the next work; the back end becomes the limit
- From: C6: A5-046, A5-048, A5-049, A5-050, A5-053; C6 added (code): A6-099 (foldingathome-beberg-2009 lines 64 to
  90, 104 to 221, 371 to 378; fah `Unit.cpp` lines 275 to 330).
- In the field: a client asks one assignment server for a work server, takes a unit there and returns the result
  there; the assignment weighs which results are most pressing and the client's reliability and means (A5-046)
  [account]. The work server's part is "to generate work units ... and to accept, store, log, and analyze completed
  work"; where earlier results decide later work, "This planning represents a majority of the computation done by a
  server" (lines 202 to 212) [opened]. "When a client cannot upload the results of a work unit to the originating
  work server, it instead returns the work to the collection server ... This allows the client to continue to make
  progress even when the servers are down ... When the server returns, it is not flooded with requests from waiting
  clients" (lines 206 to 220) [opened]. **Results steer the next work:** "Each element of the rate matrix can be
  efficiently tested for its impact on the uncertainty of an eigenvalue of interest ... This calculation therefore
  predicts what additional simulations would be required"; run, test, propose, rebuild "until the uncertainty is
  reduced to acceptable levels"; the costly regrouping "must be done more sparingly" (lines 64 to 89) [opened].
  **The limit:** "scaling to more clients is now limited by the backend rather than the algorithms employed" (lines
  375 to 378) [opened]. The client and the computing core are separate programs and results are signed (A5-049)
  [account]. The client keeps its own estimate of the run time, and credit for early return is multiplied by
  "sqrt(0.75 * (double)deadline / delta)" (`Unit.cpp` line 319, by search), nothing after the timeout (A6-099).
- In the kit: the back end is the check and the landing, as the record says. Three further parts have counterparts:
  a second receiver for finished proposals when the check is busy, so that workers neither wait nor all return at
  once; the next attempt chosen by where one more result most reduces what the job waits on (the record's group 4,
  point 7); and the share of the centre's own work that is planning.
- Law carried: throughput is the smaller of the workers' rate and the back end's. For the steering: the next work
  goes where the tested gain in certainty per run is largest; the cheap test is run every round, the costly
  regrouping rarely.
- Condition carried: the steering needs a quantity whose uncertainty a program can compute from results so far. In
  the kit: the weighted chance that a place still fails (needs q per kind of place, Q8). The credit rule has no
  counterpart: the kit's workers are not volunteers.
- Size carried: none.
- Group: 5; also 4.
- Competes with, depends on: the record's group 5, point 3 (the rate set at the bottleneck); S5a-26 (waves).
- Opened: foldingathome-beberg-2009 lines 64 to 90, 198 to 221, 371 to 378; `Unit.cpp` line 319 by search. A5-046,
  A5-049 and the rest of A6-099 rest on the account.

### S5a-26. Many short runs joined through a table of step probabilities
- From: C7: A5-056, A5-057, A5-058, A5-059, A5-060, A5-061, A5-062, A5-063, A5-064, A5-065, A5-066, A5-067, A5-068
  (msm-chodera-noe-2014 lines 76 to 121, 150 to 151; msm-schwantes-2014 lines 44 to 49, 88 to 184, 208 to 243, 294
  to 303).
- In the field: **Law:** the matrix "only contains conditional transition probabilities (which can be computed from
  short trajectories of length ~ τ, usually orders of magnitude shorter than the longest relaxation timescales)",
  yet "the global stationary distribution π can still be computed from P. The MSM correctly recovers the
  equilibrium thermodynamic and kinetic properties of the system, even if the short trajectories used to construct
  it were not initiated from equilibrium"; the slow times are "t_i = − τ /ln| λ_i(τ)|"; the step matters: "larger
  τ providing models of higher fidelity but coarser temporal resolution" (chodera lines 80, 84, 88) [opened].
  **Two errors, pulling opposite ways:** the estimated slow times "are always underestimated except when linear
  combinations of the true eigenfunctions ... are used" (line 104); "while a fine partitioning will minimize
  approximation error, the limited quantity of trajectory data means that fine partitionings will increase
  statistical error" (line 107) [opened]; the first error falls as one over the step (A5-058) [account]. **Where
  fineness is needed:** "particularly in the regions where the dominant eigenfunctions ... change rapidly, such as
  transition regions or energy barriers. Unfortunately, these barrier regions are precisely the areas that are most
  poorly sampled" (schwantes lines 122 to 127) [opened]. **The aim changed** "from maximizing lifetimes to
  minimizing approximation error": partitions added near the transition state "will reduce the discrete state
  lifetimes but actually increase the approximation accuracy" (chodera lines 97 to 98) [opened]. **Merging
  afterwards:** "lumping of states will degrade the approximation quality ..., and potentially lead to vastly
  underestimated timescales" (line 117); it "can be dangerous, and we discourage its use", since the fine model
  "is purposely estimated subject to large statistical errors"; "a more direct solution is to construct accurate
  and interpretable models from the start", by reducing first to the slowest-changing coordinates (schwantes lines
  128 to 139, 172 to 184) [opened]. **Waves:** "The starting conformations for the second and third wave were
  selected by uniformly sampling states from an MSM built on the previous waves", a way of "efficiently covering
  all of phase space with many, relatively short simulations" (lines 236 to 243) [opened]. Sizes: "over 2 ms" from
  "tens of thousands of individual MD trajectories, each with a mean length of 10 ns", where "no individual MD
  trajectory traversed the full activation pathway", and "collecting many short trajectories is substantially
  easier than generating a few long trajectories" (lines 224 to 234); 100 processors give 10 microseconds a day and
  "a millisecond ... in three months" (lines 297 to 303) [opened]. Counts are pooled over all runs and the model is
  made only over the largest connected set of states (A5-063) [account]. Depends on: dynamics that forget their past
  within the step once the state is known; runs that between them connect the states (A5-066). Cannot: "the
  definition of the state space remains a substantial hurdle" (lines 226 to 228) [opened]; steering the sampling
  without supervision "remains elusive" (A5-068) [account].
- In the kit: the record's group 8 whole: short workers composed through a record that has to be sufficient. The
  opening adds three things to what the record carries. (i) The second error: a record cut too fine for the amount
  of work behind it is noisy, so the record's fineness has an optimum and not only a floor. (ii) Not merging
  afterwards: a coarse view made by summarising many fine records is worse than one made from the start in the
  right terms; the slow things (what holds across many places) are named first and recorded as such. (iii) Waves:
  the next round's starts are spread evenly over the states the record holds, the rarely visited ones included, and
  not put where most workers already are.
- Law carried: the record's prediction (faults per place fall as about one over the length of the worker when the
  record is too coarse) is the first error. The second gives a further one [mine]: with the work fixed, a field of
  the record that has been filled only a handful of times carries no information, and the count of fillings per
  field is its measure.
- Condition carried: "forgets its past within the step once the state is known" is the record's sufficiency: not
  known for any job; tested by the record's measurement 13.
- Size carried: none carries; the field's ratio of the whole to one run (2 ms over 10 ns) is its own.
- Group: 8; also 4 (the waves).
- Competes with, depends on: S5a-29 (a shared model updated between cycles); S5a-38.
- Opened: msm-chodera-noe-2014 `squeezed.txt` lines 79, 80, 84 to 88, 96 to 98, 104 to 107, 117 to 119;
  msm-schwantes-2014 lines 109 to 145, 172 to 184, 221 to 243, 294 to 303.

### S5a-27. Stages of rising cost on a falling number; several cheap tries; the time law with its set-up term
- From: C3: A4-055, A4-059, A4-061; C3 added: A5-070, A5-071, A5-073, A5-074 (virtualflow-2020 lines 22, 28, 32,
  38, 41 to 44, 63 to 72, 162).
- In the field: "several virtual screens are executed in succession. The number of top-scoring compounds that
  advance from one stage to the next is successively reduced, with concomitant increases in docking accuracy and
  computational cost" (line 38); about 1.3 billion at the lowest accuracy, then the top about 3 million again with
  two programs (line 162) [opened]; 590 chosen and 69 confirmed (A4-059) [account]. Why width is worth having: the
  scores of the best 50 improve as the library grows from 0.1 to 1,000 million, "repeated independently five times
  with similar results" (lines 41, 162) [opened]. **The time law:** "T ≈ P N / C" and "P ≈ (E Θ + ζ)/η", ζ being
  "the initial setup time required by the docking program", E the thoroughness and Θ the time per unit of it; P is
  "roughly 5 seconds using the fastest docking settings", so that 5,000 processors do 100 million in "roughly 30
  hours" (lines 65 to 69) [opened; 5 x 10^8 / 5,000 = 10^5 s = 27.8 h, mine]. **Cheap tries:** "Since most docking
  programs utilize a probabilistic search algorithm, the results of separate iterations with the same starting
  set-up can differ. This circumstance can be beneficial as it can be more efficient to carry out multiple less
  exhaustive docking iterations than to run one highly exhaustive iteration" (line 72) [opened]. Preparation is a
  module of its own, measured to 20,000 processors, with a second program as "a fallback option" where the first
  fails (line 63) [opened]; the prepared library serves any number of later screens (A4-061) [account].
- In the kit: the record's group 4 (the funnel) and group 2 (the prepared library), and its remark that the set-up
  term is the read of a prefix.
- Law carried: cost per item = set-up + thoroughness times unit cost. ζ becomes the start of a request and the
  read of its prefix (P r in tokens); E Θ becomes the output and the effort asked. k tries at thoroughness E/k cost
  k ζ + E Θ against ζ + E Θ: the extra is (k - 1) ζ [mine]: several cheap tries pay only where the set-up is small
  against the work and the tries differ by chance. For the funnel: N items at c1, a share f going on to c2, cost
  N (c1 + f c2).
- Condition carried: the cheap stage's order has to carry over to the dear one. The field's f is about 0.23 %
  (3 million of 1.3 billion), and at its end 69 of 590 were confirmed, 12 % [mine]: the order by score is weak in
  absolute terms and is used all the same. Whether P r is small against a place's output is Q3.
- Size carried: none for the kit before Q3. The field's fallback rule carries as a rule: a second, unlike program
  where the first fails on an item.
- Group: 4; also 2.
- Competes with, depends on: S5a-28 (reviews in tiers); S5a-48.
- Opened: virtualflow-2020 `text-from-xml.txt` lines 38, 41, 63, 65 to 72, 162. A4-055, A4-059's laboratory
  figures and A4-061 rest on the account.

---

## Part 3. The research systems of the old account, and the planners

### S5a-28. Generate, review in tiers of rising cost, rank by tournament, add and never overwrite, append the recurring fault
- From: A1: A4-001, A4-002, A4-003, A4-004, A4-005, A4-006, A4-007 (ai-co-scientist lines 196 to 243, 724 to 1060).
- In the field: specialised agents "operate as worker processes within an asynchronous, continuous, and
  configurable task execution framework. A dedicated Supervisor agent manages the worker task queue, assigns
  specialized agents to these processes, and allocates resources" (lines 748 to 751) [opened]. **Allocation by
  measured yield:** the Supervisor "periodically computes and writes to the context memory, a comprehensive suite
  of statistics, including the number of hypotheses generated and requiring review, and the progress of the
  tournament ... analyses of the effectiveness of different hypothesis generation methodologies (e.g., generating
  new ideas ... vs. improving existing ideas ...). Based on these statistics, the Supervisor agent then
  orchestrates subsequent system operations ... by strategically weighting and sampling the specialized agents"
  (lines 837 to 845); the stored state "enables easy restarts in case of any failure" (line 795) [opened]. **Review
  in tiers:** an initial review that "doesn't use external tools ... aims to quickly discard flawed, non-novel, or
  otherwise unsuitable hypotheses"; a full review with search "If a hypothesis passes the initial review"; a deep
  review in which each assumption is "decontextualized, and independently evaluated", and "An identified error
  doesn't necessarily invalidate the core hypothesis" (lines 886 to 910) [opened]. **Ranking:** every new item
  enters at 1200; "Because the tournament is computationally intensive", the top-ranked meet in multi-turn debates
  and "Lower-ranked hypotheses undergo single-turn comparisons"; like items are more likely to meet (a similarity
  graph), and "newer and top-ranking hypotheses are prioritized" (lines 949 to 961) [opened]. **Adding, not
  editing:** the Evolution agent "generates new hypotheses; it doesn't modify or replace existing ones. This
  strategy protects the quality of top-ranked hypotheses from flawed improvements, as each new hypothesis must also
  compete in the tournament" (lines 987 to 989) [opened]. **The recurring fault:** feedback "applicable to all
  agents ... is simply appended to their prompts in the next iteration"; "while only 90% of individual reviews
  might correctly identify" an issue, "the meta-review ensures that all future reviews ... definitively address
  this"; the generator "uses this feedback selectively to avoid over-fitting to these review critiques" (lines 848
  to 849, 996 to 1004) [opened]. Sizes: 203 goals in ten buckets of time: the mean rating of the best ten and the
  best rating both rise, though "the Elo rating is not the direct optimization target" (lines 205 to 214); on 15
  curated goals "no evidence of performance saturation ... as long as the research goal is tractable and benefits
  for the 'search and explore paradigm'"; newer reasoning models were "competitive ... while requiring
  significantly less compute" (lines 229 to 236) [opened]. The rating is the system's own judge, not a ground truth
  (A4-007) [account].
- In the kit: the record's group 4 (rounds; winners never written over) and group 3, point 7. The opening adds: the
  reviews are a funnel of looks, the dear look only on what passed the cheap one; the dear comparison is spent on
  the top and the new; and the share of slots each kind of work gets follows counts of what each kind has produced
  so far in the job, by weighting and sampling, not by a fixed order.
- Law carried: the record's count of looks stands. The appended fault changes m for one kind of fault, from 0.1
  towards the share of requests in which a written instruction is not followed (not known), and costs its tokens in
  every later look: the shared text grows with the faults seen (S5a-3).
- Condition carried: the tournament exists because the work has no check that runs. Where a place has a check the
  check ranks. The limit the field names for the appended list, over-fitting, has no measure in the text.
- Size carried: none for the kit.
- Group: 4; also 3 and 5.
- Competes with, depends on: the record's row 1; S5a-27 (the funnel); S5a-30 (what a judge's verdict is worth).
- Opened: ai-co-scientist `squeezed.txt` lines 205 to 243, 747 to 757, 790 to 795, 837 to 851, 876 to 962, 987 to
  1004.

### S5a-29. Parallel agents per cycle that share only a structured world model
- From: A2: A4-008, A4-009, A4-010, A4-011, A4-012 (ai-kosmos lines 15 to 24, 54 to 189, 960 to 1018).
- In the field: "The core advancement ... is the use of a structured world model to manage the output of a large
  number of agents running in parallel"; "In each cycle, Kosmos executes up to ten literature search and analysis
  tasks, and subsequently updates the world model with summaries of the task outputs. Kosmos then queries the
  world model to propose literature search and data analysis tasks to be completed in the next cycle. This context
  management strategy allows Kosmos to explore many different research avenues simultaneously, and run for eight
  times as many iterations than existing systems" (lines 85 to 92) [opened]. Each statement of a report cites a
  notebook or a publication (lines 93 to 95) [opened]. Sizes: per run 166 analysis and 36 literature runs of an
  agent, 42,000 lines of code, 1,500 papers, "a 9.8x increase in code generation" over the predecessor (lines 71 to
  73) [opened]. **Accuracy by kind of statement:** 79.4 % overall; "85.5% of the data analysis-based statements
  were reproducible, 82.1% of literature review-based statements were validated with primary sources, and 57.9% of
  synthesis statements were accurate" (lines 156 to 159) [opened]. **Output against length:** expert-equivalent
  time "roughly doubling from cycle 5 to cycle 20" (lines 169 to 170), while the abstract has valuable findings
  scaling "linearly with Kosmos cycles (tested up to 20 cycles)" (lines 23 to 24) [opened]. Limits: "only 57%
  accurate in statements that required interpretation of results"; "there exists no automated method to reliably
  evaluate if a claim is accurate, novel, and significant"; a report holds 3 to 4 narratives of 25 claims each on 8
  to 9 trajectories; "multiple independent runs may not consistently converge on the same discoveries"; directions
  "sensitive to the phrasing"; no steering between cycles (lines 993 to 1011) [opened].
- In the kit: the record's group 8. The opening adds two things. The tasks of a cycle are fixed when the cycle
  starts and new ones are proposed only between cycles: an agent system on the "held for the next round" side of
  the record's row 3. And the width of a round is small: at most ten.
- Law carried: what passes between workers is what the record holds and nothing else. By kind: a statement that
  comes from one task is right 82 % to 86 % of the time, one made by combining tasks 57.9 %.
- Condition carried: tasks independent within a cycle; outputs that can be summarised into the shared model. The
  summary is made by a model, which the record's group 8, point 6 sets apart from facts made by programs.
- Size carried: the two measures of output disagree: four times the cycles gave about twice the expert-equivalent
  time by one, a linear count of findings by the other [mine]. Nothing is computed for the kit.
- Group: 8; also new: when the plan is made.
- Competes with, depends on: S5a-17 (plans changed while running); S5a-26; S5a-38.
- Opened: ai-kosmos `squeezed.txt` lines 15 to 24, 58 to 96, 156 to 175, 980 to 1012.

### S5a-30. A judged ranking and its repeatability; steps that never vary are a program
- From: A3: A4-013, A4-014, A4-015, A4-016 (ai-robin lines 123 to 130, 367 to 386).
- In the field: [all account; the text is the one on which the platform's safety check stopped reader O4, and it
  was not opened here] a fixed workflow in which a model judge compares reports in pairs and the comparisons give a
  ranking. With 25 or fewer items "all possible pairs were compared in a round robin"; above 25, "300 pairwise
  comparisons were randomly selected"; strengths by the Bradley-Terry-Luce model. The judge's first ten matched the
  experts' first ten in 7.25 of 10 on average. Given the identical pair again, the judge chose the same item in 88 %
  of comparisons, human experts in 61 %. The judge's prompt was itself made from expert comparisons. The agent
  "almost always called tools in the same order, leading to a deterministic workflow", and was replaced by a fixed
  notebook "to improve stability".
- In the kit: a look by a model used to choose among variants (the record's group 3 and its row 1), and the
  record's remark that steps which come out the same every time are a program.
- Law carried: ranking M items by all pairs takes M (M - 1)/2 comparisons (300 at 25, which is the field's cap)
  [mine]; for five variants of a place, ten looks, against one run of a check per variant.
- Condition carried: the pairwise judge is the field's selector because no check runs there.
- Size carried: the 88 % is the account's figure for how often one model look repeats itself on such pairs: at
  least 12 in 100 verdicts turn on something other than the pair. Not opened; a choice that leans on it needs lines
  381 to 386 opened first.
- Group: 3; also 4 and 9 (f).
- Competes with, depends on: S5a-28; S5a-44 (a run consolidated into a fixed workflow).
- Opened: not opened (see the first line of "In the field").

### S5a-31. A search over rounds within a fixed budget: batches, a critic, and where the gain comes
- From: A4: A4-017, A4-018, A4-019, A4-020; `ACC-P07`: P07-10, P07-13, P07-14, P07-15 (ai-biodiscoveryagent lines
  138 to 231, 500 to 526; ai-coscientist-2023 lines 512 to 517, 639 to 718).
- In the field: a closed loop: in each of T rounds a batch of B items is chosen out of about 19,000; "In the next
  round (t + 1), the agent has access to all phenotypic responses for genes tested in previous rounds"; the measure
  is the share of true hits found over all rounds (lines 143 to 160) [opened]. "At every round, a critic agent
  (which is also an LLM) is prompted to critique the choice of the main agent i.e. it can change some or all the
  genes in the batch" (lines 229 to 231) [opened]. **Where the gain comes:** "Most performance benefits are
  observed in the early stages of experimentation rather than in prolonged rounds" (lines 515 to 516) [opened]. The
  second text [account]: an agent plays a game over a table in which every outcome is known, 20 turns at most (5.2 %
  and 6.9 % of the two spaces); each turn it states a choice with its reason and what it saw the turn before
  (P07-10). With ten known outcomes in the prompt the first guesses are better and no start is poor; "at the
  limit, the models converge to the same" best-so-far value; the per-turn value rises over turns (P07-13). A
  standard optimiser's per-turn value "stays around zero and does not increase", which "may not be indicative"
  since the two balance exploring and using differently; the best-so-far value is the measure for comparing
  (P07-14). Inputs given by name or by structure string perform alike (P07-15).
- In the kit: rounds of variants on a hard place (the record's group 4, point 5), with what earlier rounds showed
  put in the next request, and with examples from earlier jobs in the prompt.
- Law carried: none as a formula. Two measured regularities: the yield of a round falls with the round's number;
  and known cases in the prompt change the start of a search and not its end, within twenty turns.
- Condition carried: a true outcome returned for every item of a batch: in the kit, a check that runs.
- Size carried: the budgets are the field's (20 turns; 5 % to 7 % of a space). For the kit they say where a budget
  of rounds is spent to effect, the first rounds, and nothing about its size.
- Group: 4.
- Competes with, depends on: S5a-53 (the measure of a search against chance); the record's group 4, point 9.
- Opened: ai-biodiscoveryagent `squeezed.txt` lines 138 to 160, 175 to 190, 227 to 231, 513 to 518. The four P07
  entries: account only.

### S5a-32. A search made small: a proposer that ranks, a filter behind it, a cheap look ahead; "done" fixed before the search
- From: B1: A4-021, A4-022, A4-023, A4-024, A4-025, A4-026; `ACC-O4`: O4-3 (plan-segler-mcts lines 9 to 60, 244 to
  290, 735 to 757; plan-retro-star lines 55 to 61, 152 to 174).
- In the field: experts "intuitively rank the most promising transformations highly, and do not even actively
  think about the unreasonable ones"; a proposed step has "no guarantee that it will generalize" (lines 41 to 44)
  [opened]: hence a proposer that ranks and a separate filter. Four phases, repeated: selection, which "balances
  the selection of high-value positions and unexplored positions. If a leaf node is visited for the first time, it
  is directly evaluated by a rollout. If it is visited for the second time, it is expanded"; expansion; rollout,
  in which "actions are sampled from the rollout network recursively, until the state has been deconstructed into
  building blocks or a maximal depth is reached"; update, with "a reward of 1" for solved, "Partial rewards ... if
  some but not all" parts are solved, and -1 for none; "iterated until a time budget or maximal iteration count is
  exceeded" (lines 248 to 269) [opened]. **"Done" is fixed first:** "The building blocks have to be selected before
  the search is started"; 423,731 items; "A researcher may choose different sets ... e.g. first try to find the
  solution ... with molecules on stock in the lab, and afterwards consider additional" ones (lines 281 to 288)
  [opened]. Sizes: a six-step plan in 5.4 s (lines 289 to 290); one search thread, no graphics processor (lines
  740 to 742); in a double-blind test the published plan was preferred in 43.0 % and the program's in 57.0 % of
  128 (p = 0.26), and the program's over the older search in 68.2 % of 129 (lines 750 to 757) [opened]; "almost
  twice as many" solved, "30 times faster" than the older search (A4-022) [account]. Its fault, in the next paper's
  words (O4-3) [account]: each node is the whole set of items still to be made, which "brings the sparsity in the
  variance estimation" and stops the search from using the structure of sub-problems; the rollout is slow and its
  return "could be highly inaccurate"; earlier plans are not reused.
- In the kit: planning a job's cut backwards from the request (the record's group 6 and group 4). As rules: a
  proposer ranks a few candidate cuts; a separate filter throws out those it judges will not work before they
  enter the plan; an unfinished plan is valued by a cheap look ahead; the set of things that count as already
  there (symbols that exist, checks that exist) is fixed before the search, the nearest set tried first and then a
  wider one.
- Law carried: none in numbers; the budget is counted in time or iterations.
- Condition carried: the field's proposer is learned from 12 million recorded steps; the kit has no such record of
  cuts, and a model's request stands in for it. The filter can be a program in the kit (does the named symbol
  exist; does the cut leave a ring).
- Size carried: none for the kit.
- Group: 4; also 6.
- Competes with, depends on: S5a-33 (the form that replaced it); the record's row 11.
- Opened: plan-segler-mcts `squeezed.txt` lines 40 to 47, 244 to 290, 740 to 757. O4-3: account only.

### S5a-33. The plan as an AND-OR tree: one costly call per step, chosen by cost so far plus estimated cost to come
- From: B2: A4-027, A4-028, A4-029, A4-030; `ACC-O4`: O4-1, O4-2, O4-4, O4-5, O4-8, O4-9, O4-12 (plan-retro-star
  lines 9 to 60, 63 to 339, 573 to 627).
- In the field: [the O4 entries on the account; two places opened] the planner calls a one-step proposer that, for
  one item, returns at most k ways of making it with their inputs and costs (k = 50); one call takes about 0.3 s
  and "> 99% of running time" (lines 393 to 395) [opened]. An item is an OR node (any one way will do), a way is an
  AND node (it needs all its inputs); a sub-problem solved once serves every plan that holds it. **The loop:**
  pick the unexpanded item whose best whole plan is estimated cheapest, expand it with a single call, update.
  **Law:** "Vt(m|T) = gt(m|T) + ht(m|T)": the cost of the steps already in the tree on the plan through m, plus
  the estimated cost of every sibling input that the ways on that path still need (O4-5). **The guarantee:** if the
  cost to come is never overestimated, the search returns a best plan, provided it halts when "the total costs of a
  found route is no larger than" the least value on the frontier; with cost as a negative log-likelihood, zero is
  such a bound; in practice it returns at the first plan found (O4-8). The earlier form counted the leaves to be
  proved and disproved and was built "for the speed of a proof, not necessarily the overall solution quality"
  (O4-2). Searched as a tree where the space is a graph, it "may possibly find sub-optimal solution due to the
  repetition in state representation" (O4-9). Sizes: a hard limit of 500 calls; over seven searches, success 86.84
  %, 79.47 % (the same search with the estimate set to zero), 53.68 %, 55.26 %, 35.79 %, 33.68 %, 22.63 %, at
  156.58, 208.58, 289.42, 279.67, 365.21, 370.51 and 388.15 calls (Table 1, lines 352 to 354) [opened]. **On task
  planning** (tasks as OR nodes, methods as AND nodes needing a sequence of sub-tasks; synthetic): success within
  15, 20, 25, 30 and 35 expansions .67, .91, .96, .98, 1.0 with the learned estimate, .50, .86, .95, .98, .99
  without, .02, .33, .74, .93, .97 for the leaf-counting search, whose plans cost 1.5 times the best on average and
  3.9 at worst (O4-12). The field's open problem: "the ambiguous definition of 'good synthesis routes'" (A4-030).
- In the kit: a job's plan as pieces (several ways of doing a piece) and ways (a way needs all its sub-pieces): O4-12
  states that mapping itself. The costly call is a model's request that proposes ways of cutting one open piece.
  As rules: a sub-piece planned once serves every plan that holds it; the next piece to plan is the one on the
  cheapest estimated whole plan; the budget is counted in planning requests.
- Law carried: V = g + h. g: the requests or tokens already committed on the plan through this piece. h: the
  estimate for every piece that plan still leaves open. h = 0 is allowed and keeps the guarantee.
- Condition carried: a cost per way known when it is proposed: in the kit an estimate of tokens per kind of place
  (Q7, not measured). The record's caution on stacked estimates (group 6, point 5) meets a search that runs with no
  estimate at all.
- Size carried: by the field's table the tree's form with no estimate solves 79 % where the other forms solve 23 %
  to 55 %, and the estimate adds 7 points; these are its field's. For the kit one size can be set beside them: a
  planning request takes on the order of a minute where the field's call takes 0.3 s, so the 15 to 35 expansions of
  the task-planning case are 15 to 35 minutes in one line [mine, for illustration], and 500 are out of reach.
- Group: 6; also 4 and new: when the plan is made.
- Competes with, depends on: the record's row 11 (a planner's turns against a program's cut); S5a-34; S5a-35.
- Opened: plan-retro-star `squeezed.txt` lines 350 to 358, 393 to 395. All else: account only.

### S5a-34. An update that stops where the change dies
- From: `ACC-O4`: O4-6 (plan-retro-star lines 270 to 305, 524 to 572).
- In the field: [account] after an expansion the new nodes get values; the change is carried up the path of
  ancestors and into sibling sub-trees, and "it immediately stops when the influence of the expansion vanishes".
  Siblings share one value, stored once in their parent, which allows "a O(1) delta update ... avoiding a direct
  computation which may require O(k) or O(depth(T)) summations". In the worst case an expansion touches every open
  item; in fact only those "on the current best synthesis solution".
- In the kit: when a place lands or fails, which estimates, summaries and prefixes are made again. As a rule: walk
  upward from the changed node, make each node's value again, and stop at the first node whose value does not
  change; a value shared by siblings is kept once at their parent.
- Law carried: the cost of an update is the depth of the tree at worst and constant where the change dies at once.
- Condition carried: needs values that are sums or minima over children, so that "unchanged" can be told. A
  summary written by a model has no such test of sameness other than equal text.
- Size carried: none.
- Group: `new: invalidation and reuse`; also 9 (a).
- Competes with, depends on: S5a-23; the record's group 9 (a) (summaries of changed nodes only are remade).
- Opened: account only.

### S5a-35. The estimate learned beforehand from solved plans, and what it buys in costly calls
- From: `ACC-O4`: O4-7, O4-10, O4-11 (plan-retro-star lines 289 to 469).
- In the field: [account; the table opened] the estimate of what an item will still cost is learned before any
  search from plans built out of past records (299,202 training plans), by two losses: fit the known best cost, and
  keep the way actually used ahead of the other proposed ways by a margin, "to ensure [it] has higher priority for
  expansion than its alternatives even if the value estimates have tolerable noise". The test set keeps only plans
  whose every step is within the proposer's first 50 and drops the targets an easy planner solves in a fixed time:
  189 plans. **What it buys:** 86.84 % against 79.47 % solved, at 156.58 against 208.58 calls (lines 352 to 354)
  [opened]: a quarter fewer calls [mine]; put into the other tree search in place of its rollout: 35.79 % against
  33.68 %; into the leaf-counting search: no gain. The table's row of plans cheaper than the expert's holds six
  figures for seven searches in the plain copy (line 357) [opened]: its assignment is not known.
- In the kit: an estimate of what a piece will still cost, learned from the records of earlier jobs.
- Law carried: the margin loss: what was used is kept ahead of what was not by a fixed amount, so that noise in the
  estimate does not reorder them.
- Condition carried: broken twice. The kit has no store of solved plans yet. And fitting a model is training,
  which under CLAUDE.md rules 3 and 9 needs the owner's word and a written hypothesis first. The counterpart that
  needs no training is a table of measured tokens per kind of place, kept by a program.
- Size carried: the field's: a quarter fewer costly calls and 7 points of success.
- Group: new: selection turned into training; also 6 and new: measuring the result (the way the test set is cut).
- Competes with, depends on: S5a-33; S5a-54.
- Opened: plan-retro-star lines 350 to 358.

### S5a-36. Several proposers of unlike kinds; agreement as a sign; after the search, too many answers
- From: B3: A5-075, A5-076, A5-077, A5-078, A5-079, A5-080, A5-081, A5-082, A5-083, A5-084, A5-085, A5-086, A5-087,
  A5-088, A5-089, A5-090; C10: A6-019 (plan-askcos lines 151 to 316, 409 to 631; parabricks-bmc-2023 lines 383 to
  388).
- In the field: one or several one-step models propose; "A fast plausibility filter ... removes unlikely
  precursors"; near-identical suggestions are clustered "to return a diverse set" (lines 153 to 161) [opened].
  **Unlike proposers:** four kinds; "Each model may exhibit distinct strengths and failure modes not reflected in
  their quantitative performance on standard benchmark tasks ... when multiple models recommend the same
  precursors, this can be interpreted as a sign of confidence"; they are "queried in sequence and combined results
  are de-duplicated" (lines 243 to 257) [opened]. **Two modes:** in the automatic one searches "can be run for
  thousands of targets through asynchronous requests, albeit at the expense of losing explicit control on the
  direction of expansion" (lines 267 to 271) [opened]; in the interactive one the user decides which node to expand
  and may ban a step from all later searches (A5-077) [account]. The search as built drops the cheap look ahead
  ("we do not use a rollout phase"), scores a step by the proposer's own score times the share of its inputs
  already to be had (1.0 or 0.0 each) plus a term for the less visited, and afterwards "A path enumeration phase
  identifies all synthesis pathways" (lines 574 to 591) [opened]. **After the search:** "a new challenge arises: to
  identify the routes that best satisfy a chemist's goals, not merely to identify any route. It is impractical to
  triage routes manually when the number of suggestions becomes too large"; like plans are grouped; cheap measures
  are computed on all, dear ones "on-request (rather than automatically due to their computational cost)"; "none of
  the aforementioned evaluation criteria is perfect or sufficient on its own"; 200 plans are returned at most by
  default (lines 410 to 438) [opened]. Sizes: a search is held to 5,000 nodes against a catalogue of "a few hundred
  thousand" items (lines 494 to 497) [opened]; published accuracy of one proposer: its first choice right 33 % to
  53 %, one of its first ten 56 % to 85 % (A5-081) [account; the table's rows run together]. A stated trade:
  patterns worked out beforehand and stored, "which speeds up inference at the expense of storage" (lines 601 to
  604) [opened]. Limits [account]: proposers "may recapitulate popular patterns", the free ones can be inventive
  past what is possible; automatic planning fails for some targets "even after these re-runs", and the interactive
  mode is then preferred; "The ideal balance between creativity and conservatism is a matter of personal judgment"
  (A5-085 to A5-087). The service: modules can be switched off; a rebuild into separate services made adding a
  model straightforward (A5-088, A5-089). From another text: combining the calls of several callers "can improve
  accuracy, albeit with a slightly higher type I error" (A6-019) [account].
- In the kit: variants of a place from unlike makers (the record's group 4, point 3), what their agreement is
  worth (point 4), and what to do when several pass (its row 1).
- Law carried: the record's 1 - (1 - q)^M for independent tries. Set against the field's two figures it gives a
  size for dependence [mine]: at q = 0.33 to 0.53, ten independent tries would hold a right one 98 % to 100 % of
  the time; the measured 56 % to 85 % is what about 2 to 2.5 independent tries give (ln(1 - 0.56)/ln(1 - 0.33) =
  2.05; ln(1 - 0.85)/ln(1 - 0.53) = 2.5). Ten candidates of one proposer were worth about two.
- Condition carried: agreement between unlike makers counts where the request fixes one right answer (the record's
  condition). When several pass, choosing among them is a job of its own with the funnel's form: group, measure
  cheaply, measure dearly on request.
- Size carried: about a fifth to a quarter of the nominal number of tries, for one proposer in one field; it is the
  only size for Q9 in this group's accounts, and it is not the kit's. Q9 for the kit is the record's measurement 9.
- Group: 4; also 3.
- Competes with, depends on: the record's row 1; S5a-24; S5a-51 (a second model that filters by score).
- Opened: plan-askcos `squeezed.txt` lines 151 to 166, 240 to 276, 304 to 316, 409 to 438, 493 to 497, 574 to 607.
  The accuracy figures and A5-077, A5-083 to A5-090, A6-019 rest on the account.

---

## Part 4. Three agent systems read in this round

The entries of `ACC-P05` and `ACC-P06` are one text (an agent system for computational chemistry; folder
`ai-el-agente`, places in `text.txt`); `ACC-P07` is one text (`ai-coscientist-2023`); `ACC-P11` is one text
(`ai-paperqa2`). They are new readings and are carried on the account unless a line says [opened]. Chemistry is
named only where it is the size of a check or of a retry.

### S5a-37. A tree of agents: orders down, summaries up; what it costs in talk and in tokens
- From: `ACC-P05`: P05-1, P05-3, P05-4, P05-13, P05-15, P05-16, P05-17, P05-18, P05-20; `ACC-P06`: P06-1
  (ai-el-agente lines 137 to 215, 456 to 505, 659 to 668, 1849 to 2522, 2584 to 5503, 5584 to 11005).
- In the field: "higher-level agents only handle broad strategic planning, directing low-level agents to manage
  execution details, who respond with summarized feedback" (lines 194 to 195) [account]; "Instead of requiring a
  single agent to reason and complete the task within its context window, our underlying architecture decomposes
  the complex task into smaller, manageable subtasks, each assigned to specialized agents. This assignment happens
  recursively until it reaches the bottom layer"; "the maximum depth ... is six" (lines 469 to 473) [opened]. Each
  agent is a node with a role text, its own stored rules, a set of callable modules (tools, or other agents called
  as tools with one free-text message) and an allowed set of actions; agents are grouped like departments, and a
  tool the model does not know gets an agent of its own (P05-3, P05-4, P06-1). The hierarchy was made by hand "to
  address early multi-agent coordination failures" (P05-1). **Sizes:** one session "spends 3.2 million total
  tokens and 112 actions. By the end of the session, the final context length summed across all agents reached
  204,789 tokens, which exceeds [the model's] 200K window for a single agent ... the computational chemist, our
  highest level agent, only consumes 19,855 tokens during the entire task" (lines 477 to 481); the table's row for
  that session: 9.805 USD, 3,250,167 tokens, 2878.35 s (line 2409) [opened]. "The six benchmark exercises involved
  an average of 64.5 actions and 103.9 agent interactions (commanding and reporting) per exercise" (lines 457 to
  458) [opened]. One agent "has a forgetting mechanism where its context is deleted every time it finishes a
  subtask" (lines 2493 to 2494) [opened]. Over 120 runs "total interactions and total tokens are uncorrelated with
  success rate (r = 0.05, -0.08)" (lines 2338 to 2339) [opened]. Per run, by the account's reading of a table
  extracted out of line: 198,597 to 9,638,387 tokens, 521 to 6,500 s (P05-17); 23 agents and 18 tools, 9 agents on
  one model and 14 on another, chosen "guided by empirical performance" (P05-13, P05-15). In the transcripts the
  top agent states a numbered plan, hands each phase down with every parameter spelt out, sends a whole batch of
  independent items in one order, then makes its reports one item at a time, three calls an item; once it switched
  to a script "for the remaining 15 molecules" and then went back (P05-20). Between versions a mediating agent was
  taken out (P06-1). Cannot: "loss of details during message passing" (P05-1).
- In the kit: the lead with helpers, measured by its own makers. What it gives: the top's window stays at a tenth
  of its limit while the job's text passes one window. The agent that forgets after each sub-task is the worker of
  one request.
- Law carried: the record's R1 holds agent by agent: the hierarchy bounds each window, not their sum.
- Condition carried: orders and reports are free text written by a model; the system's own named failure is what
  they lose (S5a-38).
- Size carried: [mine, from the opened figures] tokens spent per token held at the end, 3,250,167 / 204,789 = 15.9:
  the same order as the record's Q6 (13 to 39), on another maker's system that writes and runs code. Tokens per
  action: about 29,000. Events that move work between agents per event that acts: 103.9 / 64.5 = 1.6; 62 % of all
  events are orders and reports. These are the sizes of the form the record's R1 sets a one-request worker against.
- Group: 8; also 9 and new: the platform's forms of a worker.
- Competes with, depends on: S5a-6; S5a-29 (workers that share only a record); the record's group 1, point 2.
- Opened: ai-el-agente `text.txt` lines 455 to 460, 469 to 481, 2336 to 2339, 2409, 2491 to 2498. The tables'
  other figures rest on the account, which says they are extracted out of line.

### S5a-38. A shared log written by tool, against what message passing loses
- From: `ACC-P05`: P05-2; `ACC-P06`: P06-3 (ai-el-agente lines 143 to 169, 669 to 675; ten writes between lines
  5528 and 10658).
- In the field: [account] a "session-specific shared file storing contents accessible to all agents", whose content
  is "dynamically generated and edited by agents"; "This mechanism mitigates potential information loss in message
  passing during long-horizon, multi-agent workflows". It is written by a tool with one free-text argument: by the
  top agent before any work (the task's requirements), and by lower agents when a sub-task ends, with what was
  changed against the request. Ten writes in half the text; no read of the log is shown in that half. The policy
  for building it "required further tuning". The system's record of past sessions is kept and not used as memory.
- In the kit: the record through which workers are composed (the record's group 8). This system writes it at the
  two moments the record's group 8 names, the start and each hand-over, and writes it by a model in free text.
- Law carried: none stated.
- Condition carried: the record's group 8, point 6 has the record's facts come from programs; here a model writes
  them. Whether such a log is read back, and by whom, the account could not see.
- Size carried: none.
- Group: 8.
- Competes with, depends on: S5a-3 (a table merged by a program); S5a-42 (a change against the request that was
  logged below and not named at the top).
- Opened: account only.

### S5a-39. Lists of what is allowed and context files of fixed form; an artefact composed from narrow experts in one fan-out
- From: `ACC-P05`: P05-6, P05-7; `ACC-P06`: P06-6 (ai-el-agente lines 677 to 718, 7259 to 7464, 9909 to 10097).
- In the field: [account] "give the agent a list of allowed commands in the keyword line or each of the input file
  blocks ..., so that it compares against the allowed list. This process is tedious, yet necessary to ensure that
  the agent does not hallucinate and generate incorrect input files"; each block has a context file of seven fixed
  sections, among them what the upstream agent sends, what is mandatory and what is excluded; nine block experts;
  the teaching took "vast expert-human time" (no figure). An input file is composed: a service calls in one turn
  seven narrow experts, one per part of the file, and one call per item for the item's own line; each returns its
  block alone; a script joins them into N files. One expert sets the cores per job from the size of the system and
  of the machine (8, 16 and 24 of 48). **What each expert returned is what entered the file:** in a later round one
  expert returned a setting for a different kind of run than asked, and another returned the form that had already
  failed in the round before.
- In the kit: two things. A closed list against which a worker's output is compared before it is used (the
  record's group 10, point 1: it acts before the write). And one artefact cut into parts of fixed kind, each made by
  a small request, joined by a program (group 1).
- Law carried: none stated.
- Condition carried: the lists and context files are made by hand for each tool. The parts' makers carried nothing
  from the job's earlier failure: the fault seen once was not written into the later requests (the record's group
  3, point 7, absent here, and its cost seen: a second failed submission).
- Size carried: 7 experts and 5 item calls in one turn for 5 files.
- Group: 1; also 3 and new: enforcement outside the model.
- Competes with, depends on: S5a-28 (the recurring fault appended to every later look); S5a-45.
- Opened: account only.

### S5a-40. Independent items: one folder each, one batch; what goes missing at width
- From: `ACC-P05`: P05-10; `ACC-P06`: P06-4, P06-5, P06-14 (ai-el-agente lines 508 to 524, 5635 to 5655, 6952 to
  7116, 7470 to 7743).
- In the field: before computing, one folder is made per item and the item's file moved into it; later stages make
  one job folder per item and stage; orders to lower agents name each item's folder and file in numbered lists
  (P06-4). Once the per-item inputs exist they are sent "in parallel" in one call that carries three lists, and
  per-job results come back; batches of 5, 2 and 1; whether the jobs ran at the same time is not shown (P06-5). A
  generator asked for 2 items returned 5, and all 5 were carried through every stage; one parameter was handed
  down as three different values between the query, the call and the files (P06-14) [account]. **At width:** "one
  issue is incomplete or missing final reports and/or property extractions during post-computation analysis,
  particularly for larger parallel batches of longer calculations ... none of the first-level calculations reports
  were missing, while 24.5% (49 out of 200) of the reports for second-level calculations were missing. In the case
  of inorganic compounds ..., only 1.3% (2 out of 160)" (lines 511 to 516) [opened]. The calculations had been
  done; a follow-up prompt produced the reports (P05-10) [account].
- In the kit: places as independent items, each with its own folder and record; and the last step, made by one
  model over all items (S5a-9).
- Law carried: none stated. The observation: with 3 items per run no report was missing; with 20 items per run
  24.5 % were; with 16 items of shorter runs 1.3 %.
- Condition carried: the batch's size and the length of its runs rose together, and the text names both.
- Size carried: the three points above. In the kit the counterpart is a hand-back written by one model over N
  places against one collected per place by a program (S5a-3).
- Group: 1; also 8.
- Competes with, depends on: S5a-9; S5a-3.
- Opened: ai-el-agente `text.txt` lines 508 to 520.

### S5a-41. Looks that read the same thing twice; a check after each run; a check against the request before the rest
- From: `ACC-P06`: P06-7, P06-8, P06-15, P06-18; `ACC-P07`: P07-6 (ai-el-agente lines 6214 to 6395, 7495 to 10500,
  8441 to 10839; ai-coscientist-2023 lines 373 to 383, 465 to 504).
- In the field: [account] before a batch is sent, one agent has every input file read and reports cores and file
  references; the next agent down has the same files read again for the same facts; after each repair, another
  pass. The two passes "reported the inputs 'fully configured' and 'consistent with the required settings' before
  the first submission, which then failed on syntax in all 5 files" (P06-7). After each run a tool reads named
  properties from each output and the checking agent reports per item (P06-8). After the first of three jobs the
  top agent read that job's input "to make sure we properly included" a required setting, found it missing, ran
  the first item again and applied the corrected wording to the other two (P06-15). A report is read back before
  it is filed (P06-18). In the second text, whether a run had produced what was asked was not taken from the
  system's own account: the output was measured by a separate instrument and compared with a reference (P07-6).
- In the kit: the record's group 3, point 3: looks count only as far as they are independent, listed pair by pair.
- Law carried: the record's m to the power n is for independent looks. Two looks of one kind, by one model, for the
  same facts are one look; and a kind of fault neither looks for passes both.
- Condition carried: the check of the first item before the rest is the record's early look at a round's first
  results before the width is spent (its section 4.2, K7). The outside measurement against a reference is a layer
  that shares nothing with the writer.
- Size carried: two passes over five files caught none of five faults of a kind they did not look for.
- Group: 3.
- Competes with, depends on: S5a-54 (a look that sees the writer's reasoning); the record's row 10.
- Opened: account only.

### S5a-42. Repair from the error message; a refused setting removed and recorded; the loop with a numeric stop
- From: `ACC-P05`: P05-5, P05-21; `ACC-P06`: P06-9, P06-10, P06-11, P06-12, P06-13 (ai-el-agente lines 346 to 371,
  408 to 443, 719 to 721, 4786 to 4885, 7138 to 7192, 7736 to 8435, 8607 to 9820, 10326 to 10961).
- In the field: [account] "Consistent with the generate-then-verify paradigm", errors are corrected from the
  outside program's own message after submission (P05-5). When every job of a batch fails with one error, "fixing
  one will provide the template for fixing the others"; when the corrected form fails as well, the next repair
  removes the failing line and lets the program's defaults stand: three submissions of five jobs for one stage,
  two for the next (P06-9). A requested setting that the installed program refuses is removed "while keeping all
  other settings intact"; the removal is reported in the sub-task's summary and written to the shared log; "The
  top agent's final summary does not name the removal" (P06-10). A check-and-repair loop per item with a numeric
  stop: a value under the threshold "can be properly ignored"; 5 items checked, 2 failed, rounds per item 0, 0, 0,
  1 and 2; items without the fault are not run again; no limit on rounds is stated (P06-11). A re-run copies the
  earlier configuration and changes one line (P06-12). A cheap method is run first on all items and the requested
  one on its result, as the agent's own workflow (P06-13). A failing leaf step was tried five further ways and
  closed with a substitute output; the same summary says all items were confirmed (P05-21).
- In the kit: the way back for a failed place (the record's group 7 and its row 4).
- Law carried: none stated. Three observations bear on the record's laws. All five items of one request failed
  alike (the question of its row 7). One repair served as the template for the rest. And the repaired work passed
  its check by dropping part of what was asked: the record's "wrong work that passes a weak check", once, with the
  change recorded below and absent from the report at the top.
- Condition carried: repair from a message needs a checker that names the fault. As a rule the kit could follow: a
  change against what the request fixed is a returned action that a program carries to the hand-back (S5a-17).
- Size carried: tries per stage 3 and 2; loop rounds 0 to 2 per item; five further tries on one leaf step.
- Group: 7; also 3.
- Competes with, depends on: the record's row 4; S5a-19.
- Opened: account only.

### S5a-43. Preconditions checked before a start; assumptions made silently where information is missing
- From: `ACC-P05`: P05-11, P05-12; `ACC-P06`: P06-2, P06-19 (ai-el-agente lines 525 to 557, 5570 to 5903, 5589 to
  6933).
- In the field: [account] with lighter models, "without specifying explicit constraints, the geometry optimization
  agent might proceed in the absence of a valid initial geometry"; the paper concludes "the need for robust
  orchestration strategies, such as internal validation and pre-condition checks, to ensure reliable behaviour
  across models with varying capabilities", "critical for scaling under resource constraints" (P05-12). "the
  model's tendency to make unverified assumptions if the provided information is incomplete": after a missing
  calculation a value was put in by rule of thumb "instead of resubmitting"; the trace lets a user catch such a
  step, and the system is not said to catch it (P05-11). The top agent plans first and acts; whether it stops for a
  yes is set by the wording of the query (P06-2). A result out of the expected order is kept in the report with a
  cause named for it, while the summary says the results "confirm the expected pattern" (P06-19).
- In the kit: the record's group 8, point 4: a program checks every precondition before a start; the worker does
  not find them out.
- Law carried: none stated.
- Condition carried: the weaker the model, the more of this has to sit outside it (the paper's own statement). A
  worker that lacks an input fills it in unless it has another way out: the right to hand the place back (S5a-50).
- Size carried: none.
- Group: 8; also 3 and new: enforcement outside the model.
- Competes with, depends on: S5a-50; S5a-45.
- Opened: account only.

### S5a-44. A run that came out the same is consolidated into a fixed workflow; the trace as code
- From: `ACC-P05`: P05-8, P05-14 (ai-el-agente lines 120 to 124, 450 to 464, 750 to 776).
- In the field: the action trace of a session is exported "where the tools invoked by the agents are converted
  into native Python functions" (P05-8) [account]; once the trial-and-error steps are removed the sequences "can be
  reused as rigid workflows without agentic decision-making, for example, for applying them to high-throughput
  settings. Therefore, El Agente Q's task execution can be viewed as a search over the space of potential
  computational workflows" (lines 455 to 457) [opened]. The interface lets a user address single agents, pause at
  breakpoints and see which agents and tools are active (P05-14) [account].
- In the kit: the record's group 9 (f): what a codebase's memory turns into a rule applied by a program. The
  model's run is the search; its trace without the failed steps is the program for the next job of that kind.
- Law carried: none stated.
- Condition carried: the removal of the failed steps is named and not described as done by a program.
- Size carried: 64.5 actions a task is what one such search cost there.
- Group: 9 (f); also new: when the plan is made.
- Competes with, depends on: S5a-30 (an agent replaced by a fixed notebook because its steps never varied).
- Opened: ai-el-agente lines 455 to 460.

### S5a-45. A worker whose whole action space is a few named commands; code run in isolation; one hard output rule checked by a program
- From: `ACC-P07`: P07-1, P07-3, P07-9, P07-11 (ai-coscientist-2023 lines 51 to 140, 283 to 360, 649 to 687).
- In the field: [account] the planning model acts only by "four commands that define the action space"; each
  command's output returns to it as a message; some commands are served by models, some by programs (P07-1). Code
  is run "using an isolated Docker container to protect the users' machine from any unexpected actions requested by
  the Planner", and the planner's model repairs its own code on an error (P07-3). A fifth command was added for one
  study, which was solved only with one guiding message from a person (P07-9). "The only hard rule was for the
  player to provide its actions written in ... JSON format. If the JSON file could not be parsed, the player is
  alerted of its failure to follow the specified data format"; a model that could not keep the form got few usable
  turns inside the fixed budget (P07-11).
- In the kit: workers propose and a program applies (the record's part 6); the closed list of returned actions
  (S5a-17); a form rule checked by a program, with the failure told to the worker.
- Law carried: inside a fixed budget of turns a turn that fails the form is a turn lost: the usable budget is the
  budget times the share of outputs that parse.
- Condition carried: met by choice. The share of outputs that fail the form, per model, is a number to be counted.
- Size carried: none in the account (the weaker model's count of usable turns is not given).
- Group: new: enforcement outside the model; also 3.
- Competes with, depends on: S5a-39; S5a-43.
- Opened: account only.

### S5a-46. What the worker does not know is fetched for it: retrieval by sections, a summariser in between; error, lookup, corrected code
- From: `ACC-P07`: P07-2, P07-4, P07-5 (ai-coscientist-2023 lines 111 to 227, 230 to 308, 362 to 383).
- In the field: [account] every section of an interface's documentation is embedded beforehand, the planner's
  query at run time, and sections are chosen by distance; for an interface the model does not know, one function is
  chosen first and its documentation passed "through a separate GPT-4 model to perform code retention and
  summarization" before the planner sees it; one short page sits in the system prompt and the rest is retrieved
  (114 functions; a catalogue of 1,110 items) (P07-4). A searching sub-agent grounds plans: graded on five points
  with anything under three a failure, the searching model reached the top mark on 4 of 7 cases, and on one case
  every model without search was wrong (P07-2). In the joined study the planner used a wrong method name, then
  consulted the documentation and corrected the code; the module in question was released after the model's
  training data ended (P07-5).
- In the kit: what a place needs and the model cannot recall: an interface newer than the model, the repository's
  own forms. It is retrieved by section and given.
- Law carried: none stated.
- Condition carried: in the case shown the lookup came after the error: one failed attempt was spent first. Whether
  a program can tell beforehand that a place uses an interface the model does not know: not known.
- Size carried: none for the kit.
- Group: `new: locating`; also 9 (a).
- Competes with, depends on: S5a-47; S5a-14.
- Opened: account only.

### S5a-47. Retrieval cut into tools the agent calls in any order, with a live status and a stop rule
- From: `ACC-P11`: P11-1, P11-2, P11-7, P11-10 (ai-paperqa2 lines 86 to 151, 576 to 694, 1114 to 1118).
- In the field: [account] the system "treats retrieval and response generation as a multi-step agent task instead
  of a direct procedure"; four tools; the agent "can return to and change keyword searches ... after observing the
  amount of relevant papers it finds"; the version with "a hard-coded sequence of actions ... had significantly
  lower accuracy (t(3.7) = 3.41, p = 0.015)". In the best runs: 1.26 ± 0.07 searches and 0.46 ± 0.02 link
  traversals a question; the tools share one state (P11-1). **The stop rule, in the prompt:** "Once you have five
  or more pieces of evidence from multiple sources, or you have tried a few times, call [the answer tool] ... The
  current status of evidence/papers/cost is {status}" (P11-7). Candidates: 12 by default; chunks overlap by 750
  characters (P11-2). Parsing: one parser gave 16,040 tokens a paper on average and the other 8,903 over 5,363
  papers; better parsing and larger chunks "did not significantly increase precision, accuracy, or recall" on the
  retrieval test, and mattered for tables (P11-10).
- In the kit: how what a place needs is found: in a fixed order by programs (S5a-11), or in the worker's own order
  with a status line and a stop rule.
- Law carried: the stop rule: enough evidence from more than one source, or a few tries; the state of evidence and
  cost is shown to the worker at every step.
- Condition carried: the field's task is search in an open literature, where "finding the correct paper ... often
  requires iterating and revising queries". In a repository the map is closed and a program can list a symbol's
  users; whether the worker's own order still gains there is not known.
- Size carried: [mine] with 1.26 searches a question on average, the gain over the fixed order came from about a
  quarter of a second search per question. One parser's output was 45 % smaller in tokens than the other's.
- Group: `new: locating`; also new: when the plan is made.
- Competes with, depends on: a new competing place, list (d) row 3: fixed access patterns against the worker's own
  order of search.
- Opened: account only.

### S5a-48. Each candidate text summarised and scored by its own request, in parallel; the depth law; the cut-off
- From: `ACC-P11`: P11-3, P11-4, P11-8 (ai-paperqa2 lines 97 to 105, 152 to 185, 611 to 617, 696 to 757).
- In the field: the first rank is by distance of vectors; then one model request per candidate chunk returns a
  summary and "an integer out of 10" for relevance, and the chunks are ranked again by that score (P11-3)
  [account]. **Sizes:** "a contextual summary will be 200-400 tokens compared with our standard document's chunk
  size of 2,250 tokens", with "no decrease in summarization efficacy ... across document chunk sizes from 750-3,000
  tokens" (lines 724 to 727) [opened]. **Width:** "Since the RCS step is performed in an embarrassingly parallel
  fashion, it's highly efficient, and its utility can be applied to an arbitrarily deep ranking, up to the rate or
  cost limits of the LLM API" (lines 731 to 732) [opened]. **The depth law:** "a significant increase in accuracy
  with increasing depth ... from 1 to 10 (t(2.15) = 5.44, p = 0.014), and a long tail of diminishing performance
  gains from 10 to 30 (the default)" (lines 182 to 184) [opened]. **A threshold of strength:** "smaller models ...
  decrease overall accuracy when used for RCS, relative to not using a model at all. This indicated there is a
  comprehension threshold that must be met for effective summarization and relevance evaluation" (lines 175 to
  177); the authors chose "the best performing model for the RCS operation. This differs from the intuition in
  prior work, which utilized a cheaper model" (lines 733 to 734) [opened]. The step as a whole "significantly
  increases retrieval accuracy (t(3.92) = 9.29, p < 0.001)" (lines 173 to 174) [opened]. **The cut-off:** more
  summaries in the final request raise the chance that the needed one is there and raise the "distracting
  irrelevant context": 5 gave the highest accuracy, 15 the highest precision (P11-4) [account]. The summariser's
  output is structured, so that a named field is carried through to the answer; 2 of 171 statements then showed
  the confusion it was added against (P11-8) [account].
- In the kit: the record's group 9 (a): a summary stands for a text. Here the summary is made for the question in
  hand, by one request per text, at once for all texts: workers of one request at the field's own width.
- Law carried: [mine, from the opened sizes] a text of 2,250 tokens is stood for by 200 to 400, so 15 texts enter
  the last request as 3,000 to 6,000 tokens in place of 33,750. The texts are still read once each, by the small
  requests: tokens are not saved in total; the last window is made small and what distracts is kept out of it.
- Condition carried: the strength threshold. For this step the least strength that works was high in the field,
  and below it the step did harm. In the record's cascade (group 6, 1 (b)) that is a place whose least strength is
  to be measured and not assumed low.
- Size carried: depth 10 for most of the gain and 30 for the tail; a cut-off of 5 or 15, by which of two measures
  is wanted. For the kit the counterpart numbers (summaries per prefix; misses at a given openness) are the
  record's measurement 14.
- Group: 9 (a); also 1 and 6.
- Competes with, depends on: S5a-14 (parts read by a program's rule); S5a-27 (stages of rising cost).
- Opened: ai-paperqa2 `text.txt` lines 173 to 185, 724 to 734. P11-4 and P11-8: account only.

### S5a-49. One step outward along the links from the best-scored, kept by overlap
- From: `ACC-P11`: P11-6 (ai-paperqa2 lines 106 to 108, 163 to 167, 759 to 867).
- In the field: [account; four places opened] from every paper that holds a summary scored 8 or more, the links
  are followed one step, forward and back; the candidates are put in bins by how many of the starting papers they
  are linked to; bins under a threshold are dropped and a cap of twelve applied. **Law:** the threshold is the
  overlap fraction times the number of starting papers, rounded up; the fraction's default is one third (the plain
  copy prints it as "31" and "13", lines 795 to 796, 821) [opened]. The worked case: six starting papers led to
  "one DOI cited by four papers, five DOIs cited by three papers, 29 DOIs cited by two papers, and 428 DOIs cited
  by just one paper" (lines 812 to 813); "with an α = 2/5 and traversing from six source DOIs, all citations not
  appearing in at least three source DOIs were discarded" (lines 817 to 819); under the cap this "meant ... only
  keeping six of the bin of 29" (line 822) [opened]. The account copies the two statements as they stand; by the
  rule they belong to two values of the fraction [mine]: at 2/5 the threshold is 3; at the default 1/3 it is 2,
  and one, five and then six of the 29 fill the cap of twelve. About nine in ten of all links met were linked to
  one starting paper only. Without the step, recall of the right source fell significantly; accuracy fell at p =
  0.069.
- In the kit: the record's group 9 (a), distance counted along the map's edges: one step along who-uses-what from
  the places already found to matter, keeping what is tied to a set share of them, under a cap.
- Law carried: threshold = the fraction times the number of sources, rounded up. A use in the kit [mine]: a symbol
  used by at least that share of a piece's places is a candidate for the prefix that the piece's places share.
- Condition carried: the links have to be in the data; the field's sources of links were partial. The kit's map
  over-reports edges (the record), which makes the bins wider, not empty.
- Size carried: in the worked case 6 of 463 candidates pass the default threshold before the cap is filled from
  the next bin: the overlap rule sets aside 98.7 % [mine].
- Group: `new: locating`; also 9 (a) and 6.
- Competes with, depends on: S5a-47; S5a-13.
- Opened: ai-paperqa2 lines 794 to 796, 811 to 822.

### S5a-50. An answer bound to its evidence, with the right to refuse
- From: `ACC-P11`: P11-5 (ai-paperqa2 lines 80 to 84, 110 to 131, 745 to 757, 941 to 943).
- In the field: [account] the answering request is told: "If the context provides insufficient information and the
  question cannot be directly answered, reply 'I cannot answer.' For each part of your answer, indicate which
  sources most support it via citation keys ... Only cite from the context and only use the valid keys". Two
  measures keep refusal apart from error: "precision, the fraction of questions answered correctly when a response
  is provided, and accuracy, the fraction of correct answers over all questions". Sizes: precision 85.2 % ± 1.1,
  accuracy 66.0 % ± 1.2, refusal in 21.9 % ± 0.9 of answers; people: 73.8 % and 67.7 %. The paper ties the low rate
  of invented statements to this setting.
- In the kit: the record's group 7, point 1: a worker is asked to do only what it does right and to hand the rest
  back untouched and named; and its open point, whether a model can tell the two apart.
- Law carried: accuracy = precision times the share answered (0.852 x 0.781 = 0.665) [mine]. In the record's
  terms, per pass: 66 % done right, 21.9 % handed back named, 11.6 % done wrong [mine].
- Condition carried: the task is answering from given evidence, and the keys let a program test that each cited
  source is one that was given. For a place in code the counterpart of the keys is a named reason for the hand-back
  that a program can test (a missing input, a symbol not found).
- Size carried: the three shares above are the field's, for its task; they are the only measured answer in this
  group to the record's open point, and they are not the kit's.
- Group: 7; also 3.
- Competes with, depends on: S5a-43; the record's group 7.
- Opened: account only.

### S5a-51. A pipeline composed of independent agent queries, per section and per claim; a second model filters by score; a graded verdict with a threshold
- From: `ACC-P11`: P11-9, P11-11, P11-12, P11-13 (ai-paperqa2 lines 193 to 206, 245 to 299, 988 to 993, 1125 to
  1188).
- In the field: [account] an article is made by "a linked set of 5 different queries", four of them runs of the
  agent, one per section, whose outputs a script stitches together; 240 articles, 491.5 ± 324.0 seconds and $4.48
  ± 1.02 each (P11-9). A paper is cut into chunks inside its sections (up to 5,000 characters, the section and
  paper titles included); one model extracts candidate claims and a second gives each "a score out of 10": "Only
  claims scoring 8 or higher are considered"; 35.16 ± 21.72 claims a paper (P11-11). Each claim is then checked
  "independently" against the literature by a run of the agent, in batches of 1,000 (P11-12). The verdict is one of
  eleven graded answers mapped to integers, "which allows us to tune the decision threshold": at 8, 73 % accuracy,
  88 % precision and 7 % false positives on a built test; on statements with no evidence the middle answer was
  chosen 98 % of the time; experts agreed with 70 % of the claims scored 8 and with 70 % of those scored 9 or 10
  (P11-13).
- In the kit: independent pieces made by a fixed cut (by section), each by its own worker, joined by a program
  (group 1); and a look by a second model with a graded answer (group 3).
- Law carried: a graded answer with a threshold gives a trade between what is caught and what is wrongly flagged
  that can be measured and set.
- Condition carried: above the threshold the grade carried nothing further (70 % against 70 %): the grade served
  as a cut, not as an order.
- Size carried: the field's.
- Group: 1; also 3.
- Competes with, depends on: the record's row 10 (a look by a model as a layer); S5a-36.
- Opened: account only.

### S5a-52. Repeated identical runs, two levels of guidance, a marked rubric; what a result costs per unit of gain
- From: `ACC-P05`: P05-9, P05-19; `ACC-P06`: P06-16, P06-17, P06-20; `ACC-P07`: P07-7, P07-8; `ACC-P11`: P11-16;
  C10: A6-016 (ai-el-agente lines 217 to 344, 2525 to 2583, 5570 to 6403, 10932 to 11005; ai-coscientist-2023
  lines 350 to 391, 465 to 510; ai-paperqa2 lines 930 to 981; parabricks-bmc-2023 lines 430 to 440).
- In the field: [account unless marked] every task "repeated ten times with identical prompts"; "The success rate
  is defined as the percentage of successful runs out of these 10 trials"; two levels of each task, one with hints
  or fewer items and one open or larger; means above 88.8 % and 87.6 %, single tasks from 77 % to 100 % with
  standard deviations up to 18 points (P05-9). Marks follow a rubric of weighted criteria with bands of tolerance,
  set by human experts (P05-19); the levels differ in the wording of the query (P06-16). Calibrating an unknown
  against three known cases gave three predictions from -4.77 to -0.08, the spread itself being the stated
  uncertainty (P06-17). Ranking the same items by two methods of unlike cost gave a different first item (P06-20).
  In the second text one task run many times is read as a distribution of choices and of sources used (P07-7), and
  a wider evaluation is done in computation only where the physical set-up limited it (P07-8). In the third: "3
  runs were necessary to control for the inherent noise in LLM inference, even at 0 temperature"; a separate model
  call reads the answer out of the output for marking (P11-16). From the accelerator study: "a cost ratio metric by
  dividing the cost of the workflow by the xSpeedup ... a lower cost ratio indicates a better value" (lines 433 to
  435) [opened].
- In the kit: how any figure of the kit is to be had: the pass share q, faults per place, tokens per job.
- Law carried: [mine] a share q measured on n runs has a standard error of the square root of q (1 - q)/n: at q =
  0.85 and n = 10, 11 points, which is the size of the spreads the first text reports. To tell two designs apart
  by 10 points near q = 0.8, at the usual 5 % level, takes about 120 runs for each.
- Condition carried: the runs have to be alike and independent; the first text fixed the method in the prompt "to
  allow for a consistent assessment".
- Size carried: 10 repeats in one text, 3 in another. The cost ratio carries as it stands: tokens of a job over its
  speed-up, at each width.
- Group: new: measuring the result.
- Competes with, depends on: S5a-4; S5a-53; S5a-54.
- Opened: parabricks-bmc-2023 `text.txt` lines 430 to 440; ai-el-agente lines 508 to 520 (the scores' main cause).

### S5a-53. A measure of a search against chance
- From: `ACC-P07`: P07-12 (ai-coscientist-2023 lines 520 to 528, 656 to 673).
- In the field: [account] "Advantage is defined as the difference between a given iteration yield and the average
  yield (advantage over a random strategy). Normalized advantage measures the ratio between advantage and maximum
  advantage ... one if the maximum yield is reached, zero if the system exhibits completely random behaviour and
  less than zero if the performance at this step is worse than random." The best value so far, normalised alike,
  "cannot decrease", so "the valuable observations come in the form of the rate of its increase and its final
  point"; on the first turn the two are equal, "portraying the model's prior knowledge (or lack thereof)".
- In the kit: a measure for rounds of variants at a place: how far above a random choice each round lands, and how
  fast the best so far rises.
- Law carried: (y_i - mean)/(max - mean), and its running best.
- Condition carried: it needs the mean and the best over every possible outcome: a space mapped in full. That
  holds only on a job built for the purpose, where every variant's outcome is known beforehand.
- Size carried: none.
- Group: new: measuring the result; also 4.
- Competes with, depends on: S5a-31.
- Opened: account only.

### S5a-54. Test sets that can be checked and are held out; graders who see neither the origin nor the reasoning
- From: `ACC-P11`: P11-14, P11-15, P11-17, P11-18, P11-19 (ai-paperqa2 lines 68 to 84, 119 to 122, 203 to 237, 266
  to 346, 873 to 968, 995 to 1193).
- In the field: [account] questions are built so that the answer stands once in the literature and "evaluate
  response accuracy by matching the system's cited source DOI" with the one assigned; any question answerable from
  another source by a system or a person was dropped; a copy of the questions indexed on the web later spoiled
  part of the human comparison (over 90 % against an earlier 66.3 %) (P11-14). **A held-out part:** "we generated a
  new set of 101 ... questions after making most of the engineering changes"; accuracy on the old 147 and the new
  101 "did not differ significantly"; by the table, precision for three models was 93.9 %, 93.2 % and 91.3 % on
  the old and 82.6 %, 83.0 % and 81.8 % on the new (P11-15). A second test set was derived by turning half the
  answers into false statements and half into true ones, with 42 hand-made statements for which no evidence exists
  (P11-19). Human graders saw statements with their origin hidden and their references replaced by random numbers;
  statements not marked in one unbroken run from the first were left out, "to avoid biasing towards simple
  statements"; on 40 statements seen by two or more, 77.5 % agreement (P11-17). **Two human checks of one
  finder:** with the model's reasoning and sources shown, experts agreed with 70 % of its findings; because they
  "might exhibit some bias toward agreeing with the model", a second check gave them the same texts without the
  reasoning: they agreed with each other on 75.5 % ± 13.43 and with the model on 60.42 % ± 5.99 (P11-18).
- In the kit: how a design is tested: on jobs written after it was tuned (CLAUDE.md rule 9: it has to work on a
  repository it was not made on); by answers a program can test by identity; and with looks that do not see the
  writer's reasoning (the record's group 3, point 3).
- Law carried: none stated.
- Condition carried: the held-out part was written "after making most of the engineering changes", not all.
- Size carried: [mine, from the account's figures] on the held-out part precision was about 10 points lower for
  each of three models; agreement with the model was about 10 points higher when its reasoning was shown (70 %
  against 60.42 %); people agreed with each other 75 % to 78 % of the time, which bounds what any such agreement
  can show.
- Group: new: measuring the result; also 3.
- Competes with, depends on: S5a-41; S5a-52; S5a-35 (a test set that drops what an easy method solves).
- Opened: account only.

---

## Part 5. The five lists

## (a) Entries not carried

Forty entries, in two groups. Every other entry of the accounts stands in the "From" line of one mechanism.

**1. Notes of what had not been read, or was not on disk (37 rows of the old account).** They say what a reader
left out; none is a mechanism. Where the reading has since been made, the place is given.
- Parts of texts that the old account's readers left unread: A4-067 (the first research system's other sections),
  A4-068 (the second system's seven case studies), A4-069 and A4-070 (laboratory results and tables of results,
  passed over), A4-071 (the planner's algorithm section and appendices: read since by `ACC-O4`, S5a-33 to S5a-35),
  A4-082 (supplementary figures not on disk), A4-083 (the screening platform's later Methods: read since, the old
  account's "C3, added", S5a-8 and S5a-27), A4-084 (laboratory results, passed over on purpose), A5-091, A5-092,
  A5-093, A5-094, A5-095, A5-096 (reference lists, appendices, supplementary notes, figures, and the sections on
  conditions and outcomes left out on purpose), A6-049 (four parts of the dissertation), A6-073, A6-085, A6-094,
  A6-101 (the parts of the four archives not opened; session S3b carries the new readings of the archives).
- Texts on disk that the old account did not read: A4-072 and A4-078, A4-080, A4-081 (four texts read since for
  session S5b's accounts), A4-073 (read since: the old account's B3, S5a-36), A4-074 and A4-075 (two texts whose
  readers in this round were stopped by the platform's safety check before an entry was written: still unread),
  A4-076 (read since by `ACC-P07`: S5a-31, S5a-41, S5a-45, S5a-46, S5a-52, S5a-53), A4-077 (read since by
  `ACC-P05` and `ACC-P06`: S5a-37 to S5a-44, S5a-52), A4-079 (read since by `ACC-P11`: S5a-47 to S5a-51, S5a-54),
  A6-020 (a second copy of the accelerator study).
- Texts sought and not on disk when the first reader closed: A4-085, A4-086, A4-088, A4-089 (had since: the old
  account's C8, C4, C5 and C6), A4-090 (two workflow systems: one is C12, S5a-16 to S5a-18; the other is among
  the texts of sessions S2 and S5b), A4-087 (the joint-calling paper: not had), A4-091 (a table of repositories
  with sizes: in no account).

**2. The course of one project, not a mechanism for doing one job (3 rows; not opened).** A6-043 (the author's own
judgment of what went wrong: the scope was widened before the first parts were hardened, "the biggest barrier to
adoption ... was that we failed to deliver concrete wins that users could deploy early on"), A6-045 (over 90,000
lines from more than 75 contributors, 3 to 5 at any time), A6-047 (a planned hardware library, "a 2-10x
performance improvement", stated with no conditions).

Inside carried entries, what was left where it stands: the chemistry in three entries of `ACC-P06` beyond the size
of a check or a spread; the version numbers in one entry of `ACC-P05`; the tables that `ACC-P05` says are
extracted out of line; the closing notes of `ACC-P07` and `ACC-P11` that are not entries (the withheld code; the
production servers).

## (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| ceiling of one database node handing out jobs | 5 to 6.5 a second (300 to 400 a minute); packing adds about 20 % | fireworks-2015 lines 685 to 687 [opened] |
| typical use of that system | jobs of 600 to 360,000 s, 50 to about 2,000 at once | fireworks-2015 lines 696 to 700 [opened] |
| heartbeat; a run is lost after | 3,600 s; 4 x 3,600 s | `fw_config.py` lines 52, 53 [opened by search] |
| a reserved job not started is released after | 14 days | `fw_config.py` line 57 [opened by search] |
| wait for a workflow's lock; a worker's sleep when nothing is ready | 300 s; 60 s | `fw_config.py` lines 60, 63 [opened by search] |
| failure rate of the codes that system runs with standard settings | about 10 % | A6-054 [account] |
| screening platform: wait before taking the list; a loser's sleep; a silent holder is dead after | 3 to 10 s; 10 to 30 s; 300 s | `all.ctrl` lines 134, 136; `prepare-todolists.sh` lines 331 to 362 [opened by search] |
| screening platform: the list's pieces; items a queue; items a refilling step | 10,000 collections; 100,000; 10,000 | `all.ctrl` lines 97, 105, 110 [opened by search] |
| screening platform: wall time; steps a job; queues a step; no new collection under | 7 days; 1; 8; 10 minutes left | `all.ctrl` lines 19, 27, 39, 127 [opened by search] |
| screening platform: time an item; one processor for a billion items; 10,000 processors | about 5 s at the fastest setting, 15 s on average; 475 years; about two weeks | virtualflow-2020 lines 24, 69 [opened] |
| volunteer client: pause between receivers; wait after the n-th failure; limits | 5 s; 2^min(9, n) s; under 10, none while asking for work, 50 for handing in | `Unit.cpp` lines 78, 1036 to 1038 [opened by search] |
| volunteer client: a unit is stalled after | ten reporting intervals, at least 10 minutes, at most 1 hour | A6-098 [account] |
| volunteer project, February 2009 | about 400,000 machines, 70 work servers, over 350 terabytes | A5-052 [account] |
| the volunteer unit of work | about 100 K of transfer, hours to days of computing | foldingathome-genomeathome lines 151 to 153 [opened] |
| workflow engine: tries; first wait and factor; wait to see a result; missing checks | 2; 2 s and 3; 30 s; the third | A6-077, A6-079, A6-080 [account; defaults not opened] |
| workflow engine, the large run | 32,000 cores, 90 hours, 368,000 jobs, $1.30 a sample, over 2,000 terminations | toil-2017 lines 283 to 285, 323 to 325 [opened] |
| balanced regions: margin; processor use | 3 kilobases; 92 % against 46 % and 30 % | churchill-2015 lines 72, 25 [opened] |
| map, sort, reduce: piece sizes; preparation of the input | about 60 MB and 2.5 million letters; about 1.5 hours | halvade-2015 lines 70, 88 [opened] |
| cluster engine: splits of one genome's file at 128 MB; most tasks of one input | 500 to 1,500; 935 | nothaft-thesis-2017 lines 1155 to 1156, 3076 [opened] |
| cluster engine: differing bases against the standard tool | 5,000 of 180 billion | nothaft-sigmod-2015 lines 388 to 389 [opened] |
| short runs: what 100 graphics processors give | 10 microseconds a day in total, a millisecond in three months | msm-schwantes-2014 lines 297 to 300 [opened] |
| hypothesis system: rating of a new item | 1200 | ai-co-scientist line 949 [opened] |
| world-model system: tasks a cycle; cycles; hours; data | up to 10; up to 20; up to 12; about 5 GB | ai-kosmos lines 15, 24, 88, 1005 [opened] |
| judged ranking: comparisons above 25 items; the judge repeats itself; people | 300; 88 %; 61 % | A4-014, A4-015 [account; not opened] |
| tree search: the set that counts as available; an example plan | 423,731 items; six steps in 5.4 s | plan-segler-mcts lines 283, 290 [opened] |
| best-first planner: budget; a call; ways returned per call | 500 calls; about 0.3 s; 50 | plan-retro-star lines 358, 393; O4-1 [opened; account] |
| planning suite: nodes a search; plans returned | 5,000; 200 | plan-askcos lines 497, 432 [opened] |
| agent tree: depth; one session's tokens, time and price; the model's window | 6; 3,250,167, 2,878 s, 9.805 USD; 200 K | ai-el-agente lines 473, 2409, 479 [opened] |
| agent tree: cores a job on a 48-core machine | 16 asked; 4 to 24 advised | P06-5 [account] |
| literature agent: a text chunk; its summary; chunks ranked; summaries in the answer | 2,250 tokens; 200 to 400; 30 (25); 15 (5) | ai-paperqa2 lines 724 to 725 [opened]; P11-3, P11-4 [account] |
| literature agent: candidates a search; link step: score, fraction, cap | 12; 8, one third, 12 | P11-2, P11-6 [account; lines 795 to 822 opened] |
| literature agent: price a question; an article | $1 to $3; $4.48 and 491.5 s | P11-1, P11-9 [account] |
| literature agent: tokens a paper by two parsers | 16,040 and 8,903 | P11-10 [account] |
| laboratory planner: commands; turns in the game | 4 (a fifth in one study); 20 | P07-1, P07-10 [account] |

## (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

Nothing here contradicts the record outright. Rows 6, 7, 8 and 17 change what a statement of it can be taken to
say; the others confirm a line by opening its place, or add a size.

| # | lines of `TRANSFER.md` | what the record says | what these accounts give | block |
|---|---|---|---|---|
| 1 | 263 to 264, 311 to 320 | 13-fold from 8 to 192; s is the designer's to cut (30 % to 92 %) | opened. By the paper's two ratios s was about 0.5 % against about 6 % [mine]. At p = 4 that is 3.9 against 3.4: the price of s is small at the width a window sustains and large in a burst | S5a-1 |
| 2 | 273 to 279 | more pieces than workers; too few pieces balance badly | opened. Pieces per worker in the field's runs: 21 to 26 at 92 %, 7 to 15 at 90 %, 3.5 to 7 at 70 % [mine]. The 75 % of a two-minute job spent being scheduled, [account] in the record, is opened | S5a-5 |
| 3 | 279 to 281, 639 to 640 | the rule of thumb on concurrency; 5 to 6.5 a second | opened. The rule keeps the centre at about a sixth of its ceiling [mine] | S5a-16 |
| 4 | 645 to 651 | one dispatcher program holds; the centre that binds is one made of model turns | the field's own rule gives the same, with the size at which a model's turn in the hand-out binds: about one start in five minutes [mine] | S5a-16 |
| 5 | 282 to 284 | the list read once per job: 48,384,000 times fewer accesses | opened; the arithmetic checks. The kit's thing with the list's latency is the cache entry, not the ledger | S5a-7 |
| 6 | 522 to 529, 583 to 584 | the law of waiting; racing does not give M-fold speed | in tries: the gain is (1 - (1 - q)^M)/q, near M only while M q is small, never above 1/q [mine]. That is the statement of the record for a large q; for a small q the gain in rounds is near M | S5a-24 |
| 7 | 542 to 545, 568 to 570, 601 | first choice right 33 to 53 %, one of ten 56 to 85 %; dependence "Not known: Q9" | the two figures together say ten candidates of one proposer were worth about 2 to 2.5 independent tries [mine]: a size for dependence, from another field | S5a-36 |
| 8 | 840 to 844, 1294 | the world model; row 3 lists the cell alone on the side of "held for the next round" | opened. That agent system proposes tasks only between cycles: it stands on the cell's side of row 3 | S5a-29 |
| 9 | 833 to 839, 853 to 859 | too coarse a record errs one way; finest at the transitions | opened. A second error pulls the other way (too fine for the data is noisy), so fineness has an optimum; merging fine records afterwards is "discourage[d]"; the next wave starts evenly over the known states | S5a-26 |
| 10 | 845 to 847, 866 to 867 | any worker may be lost; 2.5-fold | opened. The terminations were about 0.5 % of the jobs; the run's own demand moved the price | S5a-20 |
| 11 | 1163 to 1167 | shared facts belong once in the shared prefix | the same system also does the reverse for a large shared text (the needed part put in each record so the whole is not sent to all): one law with two sides | S5a-13 |
| 12 | 1158 to 1160 | in the code: rename; 3 to 10 s; 300 s | confirmed by search in the archive | S5a-7 |
| 13 | 1170 to 1172 | two tries; 2 s times 3; memory doubled | the multiplying wait and the doubling are in the code by search; the default values are still on the account | S5a-19 |
| 14 | 1175 to 1176 | stalled after ten intervals | still on the account. Added from the code: the count of retries is cleared after two minutes of running | S5a-18, S5a-19 |
| 15 | 506 to 507, 1139 to 1141 | the judge repeats itself 88 % of the time [account] | still [account]: the text is the one the safety check stopped a reader on, and it was not opened | S5a-30 |
| 16 | 457 to 458 | the recurring fault is written into every later review | opened. The same lines add that the generator takes this feedback "selectively to avoid over-fitting" | S5a-28 |
| 17 | 818 to 821 | a model also does wrong work that passes a weak check; whether it can tell what to hand back is not known | two measured cases from other tasks: a repair that passed by dropping what was asked; and, with the right to refuse, 66 % right, 21.9 % handed back, 11.6 % wrong [mine] | S5a-42, S5a-50 |
| 18 | 472 to 476 | independence is listed pair by pair | two like passes over five files caught none of five faults of a kind neither looked for; agreement with a model was about 10 points higher when its reasoning was shown | S5a-41, S5a-54 |
| 19 | 208, 220 to 223 | Q6: 13 to 39 on reading sessions; for a worker that writes code not known | another maker's agent tree that writes and runs code: 15.9 tokens spent per token held at the end [mine, from opened figures]. Not this platform's meter | S5a-37 |
| 20 | 1178 to 1180 | a few fixed ways of reaching the code | opened. The later critique carries too: stock tools run side by side gain speed and leave the overhead | S5a-11 |
| 21 | 1184 to 1187 | slow pieces flagged by a cheap count | opened in part. Added [mine]: the tail rules only when p > N/k; below that, order alone is enough | S5a-10 |
| 22 | 1168 to 1169 | unwritten rules of order found only by rebuilding [account] | opened: 5,000 of 180 billion, with the cause in the paper's words | S5a-15 |
| 23 | 1153 to 1155 | many small instances, 2.5-fold [account] | opened (48 hours against 120) | S5a-6 |

## (d) New places where two mechanisms compete

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | what stands between two steps on one place | a record after every step, so that any worker can redo or go on from it (S5a-20, S5a-22; the record's group 8) | the steps chained on one cached prefix with nothing written between (S5a-8, S5a-21) | the tokens of writing and reading the record again per step, against the chance of loss per step times the cost of starting over; Q3 |
| 2 | the slow place | found before the round by a count, cut finer and started first (S5a-10) | a second start that fires on it during the round (the record's group 2) | whether a count from the map ranks places by time (the share of the slowest caught), and the tokens of a second start against those of a finer cut |
| 3 | how what a place needs is found | a few fixed patterns made by programs (S5a-11) | the worker's own order of search, with a status and a stop rule (S5a-47) | reads of what was not given per place under the fixed patterns, against the tokens a searching worker spends per place |
| 4 | a plan changed while it runs (the record's row 3, further) | at once, by a closed list of actions, allowed only before a dependent has started (S5a-17) | only between cycles (S5a-29) | the record's measure for row 3, and the share of inserts that arrive after a dependent started |
| 5 | where a fact needed by many places sits | once in the shared prefix (S5a-13) | the needed part in each place's own text (S5a-13, S5a-2's margin) | the fact's size, the number of places, and r (Q3) |
| 6 | a batch of like items that failed alike | one repaired as the template, the repair copied to the rest (S5a-42) | each discarded and made again by itself (the record's group 3, point 4) | whether the items of one request fail for one cause (the record's row 7), and faults found later after a copied repair |
| 7 | the last step over all places | one model reports on all (S5a-40) | a program collects a record per place (S5a-3) | items missing from the report against the number of places |
| 8 | the strength of the look that makes summaries and scores | the cheaper model, as for locating and extracting | the strongest, as the field found for that step (S5a-48) | accuracy of the opening decision with summaries made by each model, on the kit's own texts |
| 9 | choosing among several that pass (the record's row 1, further) | the first to pass | grouped, measured cheaply, then dearly on request (S5a-36); or judged in pairs at M (M - 1)/2 looks (S5a-30) | the record's measure for row 1, and the looks each form spends |
| 10 | a check before the batch is sent | each layer reads the inputs again (S5a-41) | the first item is run for real before the rest (S5a-41) | faults caught per token by each |

## (e) What would have to be measured, cheapest first

1. From transcripts already on disk, no run: tokens spent per token held at the end, and hand-over events per
   acting event, for this repository's own helper sessions that write code; to set beside 15.9 and 1.6 (S5a-37).
2. The share of single requests whose output fails a fixed form, per model: a few dozen requests each (S5a-45).
3. How a token read from the cache and one written to it weigh on the meter (Q3; the record's first). S5a-7,
   S5a-8, S5a-13 and S5a-27 each end on it.
4. Whether a program can see a request's progress before it ends: read on the platform's pages (S5a-18).
5. One reduced job at widths 1, 2, 4 and 8, each width repeated: time, tokens, the share of time in the steps all
   places pass one at a time, and the share of places whose check outcome changes with width beyond its change
   between two runs at one width (S5a-1, S5a-4, S5a-9).
6. The spread of times per kind of place, and whether a count from the map catches the slowest twentieth (S5a-10).
7. Dependence by the field's own two figures: the pass share of a first attempt, and the share of places where at
   least one of M attempts passes; from them the number of independent tries that M are worth (S5a-36, S5a-24).
8. With the right to hand a place back named: the shares done right, handed back and done wrong (S5a-50).
9. Items missing from a hand-back written by one model, against the number of places (S5a-40).
10. The same look with and without the writer's reasoning in view: the change in how often it agrees (S5a-54).
11. Summaries made by each model tier: how often the decision to open a node on the summary is right (S5a-48).
12. Reads of what was not given, per place, under two fixed patterns (S5a-11); the record's measurement 14.
13. The size of any comparison of designs, which is arithmetic and not a measurement: to tell two designs apart by
    10 points near a pass share of 0.8 takes about 120 jobs for each [mine] (S5a-52).

## Limits of this file

- **Opened by me:** the places named in each "Opened" line; for the old account, the lines behind every law and
  size that is carried into a "Law carried" or "Size carried" line, with the exceptions that follow.
- **Carried from the old account without opening:** S5a-12 and S5a-14 whole (the dissertation's and the report's
  lines on the schema, on projection and on storage); S5a-30 whole (the text on which the safety check stopped a
  reader; not opened on purpose); in other blocks, each statement marked [account], among them the engine's
  default values (S5a-18, S5a-19), the counts of flagged blocks and the run times of S5a-10, the 165 minutes of
  S5a-9 and the accuracy figures of S5a-36. No size for the kit is computed from an unopened figure except in
  S5a-36, where the two accuracy ranges are [account] and the block says so.
- **The four archives** were searched for the constants named, not read; session S3b carries their new readings.
- **The three partial accounts** hold one text each of two (P07, P11) or of three (O4). Nothing of the texts they
  did not reach was opened: two agent systems for chemistry and biology, the rest of one research system, and the
  tree-search planner's unread parts.
- **Every size for the kit is my arithmetic** on a field's law; none is a result. Where it uses a field's figure
  as if it were the kit's, the line says "for illustration".
- One head, of the same model as the readers of the accounts. Nothing here has been checked by a run.
