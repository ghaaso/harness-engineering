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
